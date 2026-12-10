// Modified by Longbridge for gpui-fast.
//! The platform's own code for the key whose event is being dispatched.
//!
//! A [`Keystroke`](crate::Keystroke) names a key by what it types (`key`,
//! `key_char`), which depends on the keyboard layout. An application that
//! forwards keys to something keyed by the physical key, such as libghostty's
//! embedded key API, which takes XKB keycodes on Linux, needs the code the
//! platform reported instead. Upstream's key events carry no such code, and
//! adding a field to `Keystroke` or `KeyDownEvent` would break every struct
//! literal that builds one, so the platform states the code for the length of
//! the dispatch and the application reads it with
//! [`Window::fast_native_key_code`].
//!
//! The Linux platform (Wayland and X11) dispatches each key press, repeat and
//! release inside [`with_native_key_code`] with its XKB keycode (the evdev
//! scan code plus 8, the same on both), which covers the key's listeners,
//! actions and the text it inserts through the input handler. Every other
//! platform leaves it unset, so their key events read `None` as before.

use std::cell::Cell;

use crate::Window;

thread_local! {
    /// The code [`with_native_key_code`] states for the event being
    /// dispatched on this thread, if any.
    static NATIVE_KEY_CODE: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Runs `dispatch` with `code` as the native key code of the key event it
/// dispatches, then restores the code that was stated before, also when
/// `dispatch` panics. A platform calls it around handing a key event to the
/// window; tests call it around simulating one.
///
/// On Linux, `code` is the XKB keycode: the physical key, whatever the layout.
pub fn with_native_key_code<R>(code: u32, dispatch: impl FnOnce() -> R) -> R {
    let _restore = Restore(NATIVE_KEY_CODE.replace(Some(code)));
    dispatch()
}

/// Puts the code stated before back when dropped.
pub(crate) struct Restore(Option<u32>);

impl Drop for Restore {
    fn drop(&mut self) {
        NATIVE_KEY_CODE.set(self.0);
    }
}

/// States no code until the returned guard drops. `Window::replay_pending_input`
/// holds it while it dispatches again the keystrokes of a pending multi-key
/// binding that didn't match: they were typed earlier, inside the dispatch of
/// the key that ended the binding or from the binding's timeout, so the code
/// stated then isn't theirs.
pub(crate) fn state_none() -> Restore {
    Restore(NATIVE_KEY_CODE.replace(None))
}

impl Window {
    /// The platform's code for the physical key whose event is being
    /// dispatched: the XKB keycode on Linux (Wayland and X11), stated while a
    /// key-down (a repeat too) or key-up event is dispatched, including the
    /// text the key inserts through the input handler. `None` outside one,
    /// for text an input method commits, for the keystrokes of a pending
    /// multi-key binding GPUI dispatches again once it fails to match, and
    /// on platforms that don't report it (macOS, Windows, the web).
    pub fn fast_native_key_code(&self) -> Option<u32> {
        NATIVE_KEY_CODE.get()
    }
}
