use super::{
    state::{apply_paste, delete_at, replace_at, sanitize_code, sanitize_digits},
    *,
};

#[test]
fn sanitize_and_paste_handle_ascii_fullwidth_and_noise() {
    assert_eq!(sanitize_digits("12-34 ５６78", 6), "123456");
    assert_eq!(
        apply_paste("12", 1, "98", 4, false),
        Some(("198".to_owned(), 3))
    );
    assert_eq!(
        apply_paste("1234", 2, "654321", 4, false),
        Some(("6543".to_owned(), 3))
    );
    assert_eq!(apply_paste("12", 0, "abc", 4, false), None);

    // Alphanumeric mode normalizes ASCII & fullwidth letters to uppercase.
    assert_eq!(sanitize_code("ab-12 ｃＤ!34", 6, true), "AB12CD");
    assert_eq!(
        apply_paste("A1", 1, "b9", 4, true),
        Some(("AB9".to_owned(), 3))
    );
    assert_eq!(
        apply_paste("A1B2", 0, "xy-9z", 4, true),
        Some(("XY9Z".to_owned(), 3))
    );
}

#[test]
fn slot_replace_and_delete_preserve_cursor_bounds() {
    assert_eq!(replace_at("1234", 1, '9', 4), ("1934".to_owned(), 2));
    assert_eq!(replace_at("1234", 3, '0', 4), ("1230".to_owned(), 3));
    assert_eq!(delete_at("1234", 1, 4), Some(("134".to_owned(), 1)));
    assert_eq!(delete_at("1", 0, 4), Some((String::new(), 0)));
    assert_eq!(delete_at("12", 2, 4), None);
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn otp_input_exposes_a11y_role_value_and_handles_keyboard_paste_and_masked_modes(
    cx: &mut gpui::TestAppContext,
) {
    use std::cell::RefCell;

    use gpui::{
        AppContext as _, ClipboardItem, Context, IntoElement, ParentElement, Render, Role, Styled,
        WindowOptions, div, size,
    };
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
    use gpui_material_theme::{Appearance, MaterialTheme};

    struct Fixture {
        plain: Entity<OtpInputState>,
        masked: Entity<OtpInputState>,
        disabled: Entity<OtpInputState>,
        changes: Rc<RefCell<Vec<String>>>,
        completed: Rc<RefCell<Vec<String>>>,
    }

    impl Render for Fixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            let completed = self.completed.clone();
            div()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .size_full()
                .child(
                    OtpInput::new("otp-plain", "Verification code", &self.plain)
                        .on_change(move |value, _, _| {
                            changes.borrow_mut().push(value.to_string());
                        })
                        .on_complete(move |value, _, _| {
                            completed.borrow_mut().push(value.to_string());
                        }),
                )
                .child(OtpInput::new("otp-pin", "Security PIN", &self.masked).masked(true))
                .child(OtpInput::new("otp-disabled", "Locked code", &self.disabled).disabled(true))
        }
    }

    let changes = Rc::new(RefCell::new(Vec::new()));
    let completed = Rc::new(RefCell::new(Vec::new()));
    let changes_init = changes.clone();
    let completed_init = completed.clone();
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
        cx.set_reduce_motion(true);
    });
    let (handle, view) = cx.open_material_window(WindowOptions::default(), move |window, cx| {
        let plain = cx.new(|cx| OtpInputState::new(4, window, cx));
        let masked = cx.new(|cx| OtpInputState::new(4, window, cx).default_value("42", window, cx));
        let disabled =
            cx.new(|cx| OtpInputState::new(4, window, cx).default_value("9081", window, cx));
        cx.new(|cx| {
            cx.observe(&plain, |_, _, cx| cx.notify()).detach();
            cx.observe(&masked, |_, _, cx| cx.notify()).detach();
            cx.observe(&disabled, |_, _, cx| cx.notify()).detach();
            Fixture {
                plain,
                masked,
                disabled,
                changes: changes_init,
                completed: completed_init,
            }
        })
    });
    cx.simulate_window_resize(handle.into(), size(px(640.), px(480.)));

    let part = |parent: &'static str, suffix: &'static str| -> ElementId {
        (ElementId::from(parent), suffix).into()
    };

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let plain_input = window.find(part("otp-plain", "input"));
        assert_eq!(plain_input.role(), Some(Role::TextInput));
        assert_eq!(plain_input.label(), Some("Verification code"));
        assert_eq!(plain_input.value(), Some(""));
        assert_eq!(plain_input.focused(), Some(false));

        let pin_input = window.find(part("otp-pin", "input"));
        assert_eq!(pin_input.role(), Some(Role::PasswordInput));
        assert_eq!(pin_input.label(), Some("Security PIN"));
        assert_eq!(pin_input.value(), Some("••"));

        let disabled_input = window.find(part("otp-disabled", "input"));
        assert_eq!(disabled_input.role(), Some(Role::TextInput));
        assert_eq!(disabled_input.label(), Some("Locked code"));
        assert_eq!(disabled_input.value(), Some("9081"));
        assert_eq!(disabled_input.focused(), None);

        // Focus by clicking slot 0, type digits, navigate, replace, delete, and paste.
        window.click(part("otp-plain", "slot-0"), cx);
        assert_eq!(
            window.find(part("otp-plain", "input")).focused(),
            Some(true)
        );

        for key in ["1", "2", "3"] {
            window.press(key, cx);
        }
        assert_eq!(window.find(part("otp-plain", "input")).value(), Some("123"));

        window.press("left", cx);
        window.press("9", cx);
        assert_eq!(window.find(part("otp-plain", "input")).value(), Some("129"));

        window.press("home", cx);
        window.press("delete", cx);
        assert_eq!(window.find(part("otp-plain", "input")).value(), Some("29"));

        cx.write_to_clipboard(ClipboardItem::new_string("76-54".to_owned()));
        window.press(
            if cfg!(target_os = "macos") {
                "cmd-v"
            } else {
                "ctrl-v"
            },
            cx,
        );
        assert_eq!(view.read(cx).plain.read(cx).value(cx).as_ref(), "7654");
        assert_eq!(
            window.find(part("otp-plain", "input")).value(),
            Some("7654")
        );

        // Disabled OTP does not accept click focus or typing.
        window.blur(cx);
        window.click(part("otp-disabled", "slot-0"), cx);
        assert!(window.focused(cx).is_none());
        window.press("0", cx);
        assert_eq!(view.read(cx).disabled.read(cx).value(cx).as_ref(), "9081");
    })
    .unwrap();

    assert!(changes.borrow().iter().any(|v| v == "7654"));
    assert_eq!(completed.borrow().as_slice(), &["7654"]);
}
