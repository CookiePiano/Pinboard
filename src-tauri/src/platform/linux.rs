use crate::model::PinMode;
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle};
use std::sync::OnceLock;
use tauri::{AppHandle, WebviewWindow};

static SUPPORTS_POSITION: OnceLock<bool> = OnceLock::new();

pub fn init(_app: &AppHandle) {}

pub fn drag_note(window: &WebviewWindow, phase: &str) -> tauri::Result<()> {
    if phase == "start" { window.start_dragging() } else { Ok(()) }
}

pub fn prepare_window(_window: &WebviewWindow, _tool: bool) {}

fn classify_window_handle(result: Result<RawWindowHandle, HandleError>) -> Option<bool> {
    match result {
        Ok(RawWindowHandle::Wayland(_)) => Some(false),
        Ok(_) => Some(true),
        Err(_) => None,
    }
}

pub fn supports_window_position(window: &WebviewWindow) -> bool {
    if let Some(&supported) = SUPPORTS_POSITION.get() {
        return supported;
    }
    // Avoid tao's raw_display_handle (leaks XOpenDisplay per call) and avoid
    // querying window_handle on hidden/unmapped Wayland windows (null wl_surface).
    if !window.is_visible().unwrap_or(false) {
        return false;
    }
    let Some(supported) = classify_window_handle(window.window_handle().map(|handle| handle.as_raw())) else {
        return false;
    };
    *SUPPORTS_POSITION.get_or_init(|| supported)
}

fn pin_hints(mode: PinMode, focused: bool, is_settings: bool) -> Option<(bool, bool)> {
    if is_settings {
        return None;
    }
    if focused {
        Some((true, false))
    } else {
        Some((mode == PinMode::Top, mode == PinMode::Desktop))
    }
}

fn apply_pin_hints(window: &WebviewWindow, above: bool, below: bool) {
    // Clear the conflicting hint first so the WM never sees both ABOVE and BELOW set.
    if above {
        let _ = window.set_always_on_bottom(false);
        let _ = window.set_always_on_top(true);
    } else {
        let _ = window.set_always_on_top(false);
        let _ = window.set_always_on_bottom(below);
    }
}

/// On X11 (or XWayland) the window manager honors above/below hints. Pure Wayland ignores them.
pub fn set_pin_mode(window: &WebviewWindow, mode: PinMode) {
    let focused = window.is_focused().unwrap_or(false);
    let is_settings = window.label() == crate::windows::SETTINGS_LABEL;
    if let Some((above, below)) = pin_hints(mode, focused, is_settings) {
        apply_pin_hints(window, above, below);
    }
}

pub fn on_focus(window: &WebviewWindow) {
    let is_settings = window.label() == crate::windows::SETTINGS_LABEL;
    if let Some((above, below)) = pin_hints(PinMode::Normal, true, is_settings) {
        apply_pin_hints(window, above, below);
    }
}

pub fn on_blur(window: &WebviewWindow, mode: PinMode) {
    let is_settings = window.label() == crate::windows::SETTINGS_LABEL;
    if let Some((above, below)) = pin_hints(mode, false, is_settings) {
        apply_pin_hints(window, above, below);
    }
}

pub fn forget(_window: &WebviewWindow) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_window_never_overrides_wm_stacking() {
        for mode in [PinMode::Normal, PinMode::Top, PinMode::Desktop] {
            assert_eq!(pin_hints(mode, true, true), None);
            assert_eq!(pin_hints(mode, false, true), None);
        }
    }

    #[test]
    fn focused_note_stays_lifted_until_blur_restores_pin_mode() {
        for mode in [PinMode::Normal, PinMode::Top, PinMode::Desktop] {
            assert_eq!(pin_hints(mode, true, false), Some((true, false)));
        }
        assert_eq!(pin_hints(PinMode::Normal, false, false), Some((false, false)));
        assert_eq!(pin_hints(PinMode::Top, false, false), Some((true, false)));
        assert_eq!(pin_hints(PinMode::Desktop, false, false), Some((false, true)));
    }

    #[test]
    fn classifies_window_handles_without_caching_unavailable_handles() {
        let wayland = RawWindowHandle::Wayland(raw_window_handle::WaylandWindowHandle::new(
            std::ptr::NonNull::dangling(),
        ));
        let xlib = RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(42));
        assert_eq!(classify_window_handle(Ok(wayland)), Some(false));
        assert_eq!(classify_window_handle(Ok(xlib)), Some(true));
        assert_eq!(classify_window_handle(Err(HandleError::Unavailable)), None);
    }
}
