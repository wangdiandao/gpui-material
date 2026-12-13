use gpui::{App, Axis, FocusHandle, KeyDownEvent, Window};
use gpui_material_theme::Direction;

/// Returns `true` for an unmodified, non-repeated `"enter"` or `"space"` key press.
pub fn is_activation_key(event: &KeyDownEvent) -> bool {
    !event.is_held
        && !event.keystroke.modifiers.modified()
        && matches!(event.keystroke.key.as_str(), "enter" | "space")
}

/// Returns `true` for an unmodified, non-repeated `"escape"` key press.
pub fn is_dismiss_key(event: &KeyDownEvent) -> bool {
    !event.is_held && !event.keystroke.modifiers.modified() && event.keystroke.key == "escape"
}

/// Moves within an ordered focus group, skipping disabled items and wrapping.
/// Supports axis arrows (`left`/`right` or `up`/`down`) plus `home` and `end`.
/// The caller owns selection and sets the active item's tab stop.
pub fn move_roving_focus(
    items: &[(&FocusHandle, bool)],
    key: &str,
    axis: Axis,
    direction: Direction,
    window: &mut Window,
    cx: &mut App,
) -> Option<usize> {
    match key {
        "home" => {
            return items.iter().enumerate().find_map(|(ix, (focus, enabled))| {
                enabled.then(|| {
                    focus.focus(window, cx);
                    ix
                })
            });
        }
        "end" => {
            return items
                .iter()
                .enumerate()
                .rev()
                .find_map(|(ix, (focus, enabled))| {
                    enabled.then(|| {
                        focus.focus(window, cx);
                        ix
                    })
                });
        }
        _ => {}
    }
    let backward = match key {
        "left" if axis == Axis::Horizontal => direction == Direction::Ltr,
        "right" if axis == Axis::Horizontal => direction == Direction::Rtl,
        "up" if axis == Axis::Vertical => true,
        "down" if axis == Axis::Vertical => false,
        _ => return None,
    };
    let len = items.len();
    let current = items.iter().position(|(focus, _)| focus.is_focused(window));
    let start = current.unwrap_or(if backward { 0 } else { len.saturating_sub(1) });
    (1..=len).find_map(|offset| {
        let ix = if backward {
            (start + len - offset) % len
        } else {
            (start + offset) % len
        };
        let (focus, enabled) = items[ix];
        enabled.then(|| {
            focus.focus(window, cx);
            ix
        })
    })
}

/// Watches an active GPUI drag for unexpected native capture loss.
///
/// On Windows, this polls Win32 capture ownership on the UI thread while
/// upstream GPUI lacks capture-loss notifications; on other platforms it is a
/// lightweight no-op guard. Keep the guard for the drag lifetime and drop it
/// on completion or cancellation.
pub struct DragCapture {
    #[cfg(windows)]
    _watch: Option<gpui::Task<()>>,
}

impl DragCapture {
    /// Call from GPUI's drag start handler. The callback runs once on the window thread
    /// after GPUI's drag is cancelled. Handle Esc, disable and window blur at the owner.
    pub fn watch(
        window: &Window,
        cx: &App,
        on_lost: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::watch_capture(
            window,
            cx,
            |_, cx| cx.has_active_drag(),
            move |window, cx| {
                window.release_pointer();
                cx.stop_active_drag(window);
                on_lost(window, cx);
            },
        )
    }

    /// Watches a direct pointer gesture after calling `Window::capture_pointer`.
    /// The owner retains this guard until the gesture ends or is cancelled.
    pub fn watch_pointer(
        window: &Window,
        cx: &App,
        on_lost: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::watch_capture(
            window,
            cx,
            |window, _| window.captured_hitbox().is_some(),
            move |window, cx| {
                window.release_pointer();
                on_lost(window, cx);
            },
        )
    }

    fn watch_capture(
        window: &Window,
        cx: &App,
        is_active: fn(&Window, &App) -> bool,
        on_lost: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Self {
        #[cfg(windows)]
        {
            use std::time::Duration;
            use windows::Win32::UI::Input::KeyboardAndMouse::GetCapture;

            // GPUI takes capture before starting a native mouse drag. GetCapture
            // is thread-local, and this task resumes on the window's UI thread.
            #[allow(unsafe_code)]
            // SAFETY: Win32 `GetCapture` has no pointer/aliasing preconditions and reads
            // the current UI thread's capture HWND without mutating state.
            let capture = unsafe { GetCapture() };
            let watch = (!capture.is_invalid()).then(|| {
                let executor = cx.background_executor().clone();
                let mut on_lost = Some(on_lost);
                window.spawn(cx, async move |cx| {
                    loop {
                        executor.timer(Duration::from_millis(16)).await;
                        let keep_watching = cx.update(|window, cx| {
                            if !is_active(window, cx) {
                                return false;
                            }
                            #[allow(unsafe_code)]
                            // SAFETY: `window.spawn` runs this closure on the window's UI
                            // thread, where `GetCapture` safely returns the thread-local HWND.
                            let current = unsafe { GetCapture() };
                            if current == capture {
                                return true;
                            }
                            if let Some(on_lost) = on_lost.take() {
                                on_lost(window, cx);
                            }
                            false
                        });
                        if !keep_watching.unwrap_or(false) {
                            break;
                        }
                    }
                })
            });
            Self { _watch: watch }
        }
        #[cfg(not(windows))]
        {
            let _ = (window, cx, is_active, on_lost);
            Self {}
        }
    }

    /// Cancels the current GPUI drag and releases its captured pointer.
    pub fn cancel(self, window: &mut Window, cx: &mut App) {
        window.release_pointer();
        cx.stop_active_drag(window);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{KeyDownEvent, Keystroke, Modifiers};

    use super::{is_activation_key, is_dismiss_key};

    fn key_event(key: &str, modifiers: Modifiers, is_held: bool) -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke {
                modifiers,
                key: key.to_owned(),
                key_char: None,
            },
            is_held,
            prefer_character_input: false,
        }
    }

    #[test]
    fn activation_and_dismiss_key_helpers_enforce_unmodified_non_held_presses() {
        let none = Modifiers::default();
        let ctrl = Modifiers {
            control: true,
            ..Default::default()
        };
        let shift = Modifiers {
            shift: true,
            ..Default::default()
        };

        assert!(is_activation_key(&key_event("enter", none, false)));
        assert!(is_activation_key(&key_event("space", none, false)));
        assert!(!is_activation_key(&key_event("enter", none, true)));
        assert!(!is_activation_key(&key_event("space", ctrl, false)));
        assert!(!is_activation_key(&key_event("enter", shift, false)));
        assert!(!is_activation_key(&key_event("escape", none, false)));
        assert!(!is_activation_key(&key_event("tab", none, false)));

        assert!(is_dismiss_key(&key_event("escape", none, false)));
        assert!(!is_dismiss_key(&key_event("escape", none, true)));
        assert!(!is_dismiss_key(&key_event("escape", ctrl, false)));
        assert!(!is_dismiss_key(&key_event("enter", none, false)));
    }
}
