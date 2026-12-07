// Modified by Longbridge for gpui-fast.
//! The native key code a platform states for the key event it dispatches.
//! See [`crate::fast::native_key_code`].

use crate::{
    self as gpui, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyBinding,
    KeyDownEvent, KeyUpEvent, Keystroke, Render, Styled as _, TestAppContext, Window, div,
    with_native_key_code,
};
use std::{cell::RefCell, rc::Rc};

/// What a focused element's key listeners read from the window.
#[derive(Debug, PartialEq)]
enum Seen {
    Down(String, Option<u32>),
    Up(String, Option<u32>),
}

struct Keys {
    focus: FocusHandle,
    seen: Rc<RefCell<Vec<Seen>>>,
}

impl Render for Keys {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let down = self.seen.clone();
        let up = self.seen.clone();
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(move |event, window, _| {
                down.borrow_mut().push(Seen::Down(
                    event.keystroke.key.clone(),
                    window.fast_native_key_code(),
                ))
            })
            .on_key_up(move |event, window, _| {
                up.borrow_mut().push(Seen::Up(
                    event.keystroke.key.clone(),
                    window.fast_native_key_code(),
                ))
            })
    }
}

fn press(key: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

fn release(key: &'static str) -> KeyUpEvent {
    KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    }
}

/// A key event dispatched with an XKB keycode (38 is the key left of the home
/// row's second key, `a` on US QWERTY and `q` on French AZERTY) keeps it in
/// its listeners; one dispatched without, as on macOS, reads `None`.
#[crate::test]
fn key_events_keep_the_code_they_were_dispatched_with(cx: &mut TestAppContext) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (view, cx) = cx.add_window_view({
        let seen = seen.clone();
        |_, cx| Keys {
            focus: cx.focus_handle(),
            seen,
        }
    });
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        focus.focus(window, cx)
    });

    with_native_key_code(38, || cx.simulate_event(press("q")));
    with_native_key_code(38, || cx.simulate_event(release("q")));
    cx.simulate_event(press("a"));
    cx.update(|window, _| {
        assert_eq!(window.fast_native_key_code(), None, "outside a dispatch");
    });

    assert_eq!(
        *seen.borrow(),
        [
            Seen::Down("q".into(), Some(38)),
            Seen::Up("q".into(), Some(38)),
            Seen::Down("a".into(), None),
        ]
    );
}

actions!(native_key_code_test, [GoTwice]);

/// A keystroke held for a multi-key binding and dispatched again once the
/// next key doesn't complete it was pressed earlier, so it reads no code
/// rather than the code of the key that ended the binding.
#[crate::test]
fn replayed_keystrokes_of_a_pending_binding_read_no_code(cx: &mut TestAppContext) {
    cx.update(|cx| cx.bind_keys([KeyBinding::new("g g", GoTwice, None)]));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (view, cx) = cx.add_window_view({
        let seen = seen.clone();
        |_, cx| Keys {
            focus: cx.focus_handle(),
            seen,
        }
    });
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        focus.focus(window, cx)
    });

    with_native_key_code(42, || cx.simulate_event(press("g")));
    assert_eq!(*seen.borrow(), [], "held for the binding");
    with_native_key_code(53, || cx.simulate_event(press("x")));

    assert_eq!(
        *seen.borrow(),
        [
            Seen::Down("g".into(), None),
            Seen::Down("x".into(), Some(53))
        ]
    );
}

/// The stated code is restored when the dispatch ends, nested or unwinding.
#[crate::test]
fn the_code_is_restored_after_a_dispatch(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| crate::EmptyView);
    let read = |cx: &mut crate::VisualTestContext| cx.update(|w, _| w.fast_native_key_code());

    let inner = with_native_key_code(24, || with_native_key_code(38, || read(cx)));
    assert_eq!(inner, Some(38));
    assert_eq!(read(cx), None);

    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        with_native_key_code(38, || panic!("a listener panicked"))
    }));
    assert!(unwound.is_err());
    assert_eq!(read(cx), None);
}
