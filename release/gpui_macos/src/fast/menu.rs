// Modified by Longbridge for gpui-fast.
//! The app delegate's menu entry points: `handleGPUIMenuItem:` (and the
//! `cut:`/`copy:`/... aliases), `validateMenuItem:` and `menuWillOpen:`.
//!
//! Each of them takes a callback out of the platform state, runs it with the
//! platform lock released (the callback re-enters the platform), and puts it
//! back afterwards unless the callback installed a replacement meanwhile.
//! Upstream looked the item's action up while still holding the lock and only
//! released it when the lookup succeeded, so an item that is not in GPUI's
//! action table (an AppKit-installed menu item, whose tag defaults to 0)
//! re-locked the held, non-reentrant mutex and hung the main thread
//! (longbridge/gpui-kit#3938). macOS 26+ validates menu items on its own, via
//! `-[NSMenu _simulateOpening:]`, so this happened with the app idle.
//!
//! Here the lock is only ever held for one field access at a time: an unknown
//! item is ignored (and validates as disabled) without the callback being
//! taken at all.
//!
//! Upstream also kept every action a menu item was ever built with, in one
//! list the menu bar and the Dock menu shared and indexed by tag, so an app
//! that sets its menus often grew it for as long as it ran. [`ActionTable`]
//! keeps each menu's actions by generation instead: setting the bar again
//! replaces its actions, keeping the previous bar's so an item of a menu still
//! open when it was replaced does what it showed, and an item older than that
//! is ignored.

use gpui::Action;
use objc2::{msg_send, runtime::AnyObject};
use objc2_foundation::NSInteger;
use parking_lot::Mutex;

use crate::platform::MacPlatformState;

/// The menu fields of the platform state, so that tests can drive the entry
/// points with a state of their own.
pub(crate) trait MenuState {
    /// The action of the item tagged `tag`, if it's one GPUI built.
    fn menu_action(&self, tag: NSInteger) -> Option<&dyn Action>;
    fn menu_command(&mut self) -> &mut Option<Box<dyn FnMut(&dyn Action)>>;
    fn validate_menu_command(&mut self) -> &mut Option<Box<dyn FnMut(&dyn Action) -> bool>>;
    fn will_open_menu(&mut self) -> &mut Option<Box<dyn FnMut()>>;
}

impl MenuState for MacPlatformState {
    fn menu_action(&self, tag: NSInteger) -> Option<&dyn Action> {
        self.menu_actions
            .get(tag)
            .or_else(|| self.dock_actions.get(tag))
    }

    fn menu_command(&mut self) -> &mut Option<Box<dyn FnMut(&dyn Action)>> {
        &mut self.menu_command
    }

    fn validate_menu_command(&mut self) -> &mut Option<Box<dyn FnMut(&dyn Action) -> bool>> {
        &mut self.validate_menu_command
    }

    fn will_open_menu(&mut self) -> &mut Option<Box<dyn FnMut()>> {
        &mut self.will_open_menu
    }
}

/// `handleGPUIMenuItem:`: dispatches the item's action, if it has one.
///
/// # Safety
///
/// `item` is null or a valid object that responds to `tag`.
pub(crate) unsafe fn handle_menu_item<S: MenuState>(state: &Mutex<S>, item: *mut AnyObject) {
    if let Some(action) = unsafe { menu_action(state, item) } {
        with_callback(state, S::menu_command, |callback| callback(action.as_ref()));
    }
}

/// `validateMenuItem:`: whether the item's action is enabled. Items without a
/// GPUI action are disabled.
///
/// # Safety
///
/// `item` is null or a valid object that responds to `tag`.
pub(crate) unsafe fn validate_menu_item<S: MenuState>(
    state: &Mutex<S>,
    item: *mut AnyObject,
) -> bool {
    unsafe { menu_action(state, item) }.is_some_and(|action| {
        with_callback(state, S::validate_menu_command, |callback| {
            callback(action.as_ref())
        })
        .unwrap_or(false)
    })
}

/// `menuWillOpen:`.
pub(crate) fn menu_will_open<S: MenuState>(state: &Mutex<S>) {
    with_callback(state, S::will_open_menu, |callback| callback());
}

/// The action GPUI registered under the item's tag, cloned out of the lock.
unsafe fn menu_action<S: MenuState>(
    state: &Mutex<S>,
    item: *mut AnyObject,
) -> Option<Box<dyn Action>> {
    let tag: NSInteger = if item.is_null() {
        0
    } else {
        unsafe { msg_send![item, tag] }
    };
    state
        .lock()
        .menu_action(tag)
        .map(|action| action.boxed_clone())
}

/// One menu's actions (the bar's, or the Dock's) by item tag: the menu as last
/// built and the one before it. A tag is the table's kind in bit 62, the
/// generation in bits 32 to 61 (from 1, so AppKit's default tag 0 is never
/// GPUI's) and the item's index below.
pub(crate) struct ActionTable {
    dock: bool,
    generation: u32,
    current: Vec<Box<dyn Action>>,
    previous: Vec<Box<dyn Action>>,
}

const DOCK: i64 = 1 << 62;
const GENERATIONS: u32 = 1 << 30;

impl ActionTable {
    pub(crate) fn bar() -> Self {
        Self::new(false)
    }

    pub(crate) fn dock() -> Self {
        Self::new(true)
    }

    fn new(dock: bool) -> Self {
        ActionTable {
            dock,
            generation: 0,
            current: Vec::new(),
            previous: Vec::new(),
        }
    }

    /// Starts the menu again: the actions pushed from now on are its, the last
    /// menu's stay for items still on screen, and older ones go.
    pub(crate) fn begin(&mut self) -> &mut Self {
        self.previous = std::mem::take(&mut self.current);
        self.generation = self.generation % (GENERATIONS - 1) + 1;
        self
    }

    /// Adds an item's action, returning the item's tag.
    pub(crate) fn push(&mut self, action: Box<dyn Action>) -> NSInteger {
        let tag = self.tag(self.generation, self.current.len());
        self.current.push(action);
        tag
    }

    /// The action of the item tagged `tag`, if it's of this menu as last built
    /// or the one before.
    pub(crate) fn get(&self, tag: NSInteger) -> Option<&dyn Action> {
        let tag = i64::try_from(tag).ok().filter(|tag| *tag > 0)?;
        if (tag & DOCK != 0) != self.dock {
            return None;
        }
        let generation = ((tag & !DOCK) >> 32) as u32;
        let index = usize::try_from(tag & 0xffff_ffff).ok()?;
        let previous = (self.generation + GENERATIONS - 3) % (GENERATIONS - 1) + 1;
        let actions = if generation == self.generation && self.generation != 0 {
            &self.current
        } else if generation == previous && !self.previous.is_empty() {
            &self.previous
        } else {
            return None;
        };
        actions.get(index).map(|action| action.as_ref())
    }

    /// How many actions the table keeps.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.current.len() + self.previous.len()
    }

    fn tag(&self, generation: u32, index: usize) -> NSInteger {
        let kind = if self.dock { DOCK } else { 0 };
        (kind | (i64::from(generation) << 32) | index as i64) as NSInteger
    }
}

/// Runs the callback in `slot` without holding the lock, then restores it
/// unless the callback installed a new one. `None` when there is no callback,
/// including while it is already running further up the stack.
fn with_callback<S, C: ?Sized, R>(
    state: &Mutex<S>,
    slot: fn(&mut S) -> &mut Option<Box<C>>,
    run: impl FnOnce(&mut Box<C>) -> R,
) -> Option<R> {
    let mut callback = slot(&mut state.lock()).take()?;
    let result = run(&mut callback);
    slot(&mut state.lock()).get_or_insert(callback);
    Some(result)
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
