// Modified by Longbridge for gpui-fast.
//! Key events dispatched with their XKB keycode.
//!
//! GPUI's key events name a key by what it types, which depends on the
//! layout. Wayland and X11 both report the physical key as an XKB keycode
//! (Wayland's evdev scan code plus 8 is what `wl_keyboard::key` handling
//! already turns into one; X11's `detail` is one), so each key press, repeat
//! and release is handed to the window inside `gpui::with_native_key_code`,
//! where the application reads it with `Window::fast_native_key_code`.
//! Text an input method commits isn't a key event and carries none.

/// Hands a key event to the window (`handle`) with `keycode`, the XKB keycode
/// of the key that produced it, stated for the length of the dispatch.
pub(crate) fn dispatch(keycode: u32, handle: impl FnOnce()) {
    gpui::with_native_key_code(keycode, handle)
}
