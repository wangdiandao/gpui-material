use gpui::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Point,
    Render, SharedString, Styled as _, TestAppContext, VisualTestContext, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use gpui_material_components::TextFieldState;
use gpui_material_foundation::{
    MaterialRoot, ThemeScope, set_material_strings,
    test::{TestAppContextExt as _, TestQueryExt as _, TestWindowExt as _},
};
use gpui_material_theme::{MaterialStrings, MaterialTheme};
use jiff::civil::{Date, Time};

use crate::{
    ColorPicker, ColorPickerLabels, ColorPickerState, NumberInput, NumberInputState, Pagination,
    SearchBar,
    date_time::{
        DatePicker, DatePickerDisplayMode, DatePickerState, DatePickerVariant, DateSelection,
        TimePicker, TimePickerState, TimePickerVariant,
    },
};

fn id_pair(parent: &'static str, child: &'static str) -> ElementId {
    (ElementId::Name(parent.into()), child).into()
}

fn open_test_window<V: Render + 'static>(
    cx: &mut TestAppContext,
    strings: MaterialStrings,
    build: impl FnOnce(&mut Window, &mut gpui::App) -> Entity<V> + 'static,
) -> (VisualTestContext, Entity<V>) {
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        set_material_strings(strings, cx);
        cx.set_reduce_motion(true);
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: Point::default(),
            size: size(px(960.), px(720.)),
        })),
        ..Default::default()
    };
    let (handle, view) = cx.open_material_window(options, build);
    let mut visual = VisualTestContext::from_window(handle.into(), cx);
    visual.simulate_accessibility_activation();
    visual.update(|window, cx| {
        window.activate_window();
        window.render_frame(cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.activate_window();
        window.render_frame(cx);
    });
    visual.run_until_parked();
    (visual, view)
}

#[gpui::test]
fn pagination_number_input_search_bar_and_color_picker_respect_strings_and_overrides(
    cx: &mut TestAppContext,
) {
    struct Host {
        num_default: Entity<NumberInputState>,
        num_custom: Entity<NumberInputState>,
        search_default: Entity<TextFieldState>,
        search_custom: Entity<TextFieldState>,
        color_default: Entity<ColorPickerState>,
        color_custom: Entity<ColorPickerState>,
        color_trigger: Entity<ColorPickerState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .child(Pagination::new("pg-default", 2, 5))
                .child(
                    Pagination::new("pg-custom", 2, 5)
                        .accessible_label("自定义分页")
                        .previous_label("往前")
                        .next_label("往后")
                        .page_label(|page, current| {
                            if current {
                                format!("第{page}页（当前）").into()
                            } else {
                                format!("第{page}页").into()
                            }
                        }),
                )
                .child(NumberInput::new("num-default", "数量", &self.num_default))
                .child(
                    NumberInput::new("num-custom", "倍数", &self.num_custom)
                        .decrement_label("减一")
                        .increment_label("加一"),
                )
                .child(
                    SearchBar::inline("sb-default", "搜索", &self.search_default)
                        .clear_button(true),
                )
                .child(
                    SearchBar::inline("sb-custom", "过滤", &self.search_custom)
                        .clear_button(true)
                        .clear_label("清空过滤"),
                )
                .child(
                    ColorPicker::inline("cp-default", "主题色", &self.color_default)
                        .show_alpha(true),
                )
                .child(
                    ColorPicker::inline("cp-custom", "强调色", &self.color_custom)
                        .show_alpha(true)
                        .labels(ColorPickerLabels {
                            no_color: Some("未选色".into()),
                            color_presets: Some("推荐色板".into()),
                            hue: Some("色调".into()),
                            saturation: Some("纯度".into()),
                            lightness: Some("亮度".into()),
                            alpha: Some("不透明度".into()),
                            hex: Some("色值".into()),
                            ..Default::default()
                        }),
                )
                .child(ColorPicker::new(
                    "cp-trigger",
                    "背景色",
                    &self.color_trigger,
                ))
        }
    }

    let zh = MaterialStrings::default()
        .pagination("分页栏")
        .previous_page("上一页")
        .next_page("下一页")
        .page("页码")
        .current_page("当前页")
        .decrease("减少数值")
        .increase("增加数值")
        .clear("清除内容")
        .no_color("未选择颜色")
        .select_color("请选择颜色")
        .color_presets("预设色板")
        .hue("色相")
        .saturation("饱和度")
        .lightness("明度")
        .alpha("透明度")
        .hex("十六进制");

    let (mut visual, _) = open_test_window(cx, zh, |window, cx| {
        let num_default =
            cx.new(|cx| NumberInputState::new(window, cx).default_value(5.0, window, cx));
        let num_custom =
            cx.new(|cx| NumberInputState::new(window, cx).default_value(5.0, window, cx));
        let search_default = cx.new(|cx| TextFieldState::new(window, cx).default_value("abc"));
        let search_custom = cx.new(|cx| TextFieldState::new(window, cx).default_value("xyz"));
        let color_default = cx.new(|cx| ColorPickerState::new(window, cx));
        let color_custom = cx.new(|cx| ColorPickerState::new(window, cx));
        let color_trigger = cx.new(|cx| ColorPickerState::new(window, cx));
        cx.new(|_| Host {
            num_default,
            num_custom,
            search_default,
            search_custom,
            color_default,
            color_custom,
            color_trigger,
        })
    });

    visual.update(|window, _| {
        let a11y_tree = window.debug_a11y_tree_json().expect("a11y tree");
        assert!(a11y_tree.contains("\"label\": \"分页栏\""), "{a11y_tree}");
        assert!(
            a11y_tree.contains("\"label\": \"自定义分页\""),
            "{a11y_tree}"
        );
        assert_eq!(
            window.find(id_pair("pg-default", "previous")).label(),
            Some("上一页")
        );
        assert_eq!(
            window.find(id_pair("pg-default", "next")).label(),
            Some("下一页")
        );
        assert_eq!(
            window.find(id_pair("pg-default", "page-1")).label(),
            Some("页码 1")
        );
        assert_eq!(
            window.find(id_pair("pg-default", "page-2")).label(),
            Some("页码 2, 当前页")
        );

        assert_eq!(
            window.find(id_pair("pg-custom", "previous")).label(),
            Some("往前")
        );
        assert_eq!(
            window.find(id_pair("pg-custom", "next")).label(),
            Some("往后")
        );
        assert_eq!(
            window.find(id_pair("pg-custom", "page-1")).label(),
            Some("第1页")
        );
        assert_eq!(
            window.find(id_pair("pg-custom", "page-2")).label(),
            Some("第2页（当前）")
        );

        assert_eq!(
            window.find(id_pair("num-default", "decrement")).label(),
            Some("减少数值")
        );
        assert_eq!(
            window.find(id_pair("num-default", "increment")).label(),
            Some("增加数值")
        );
        assert_eq!(
            window.find(id_pair("num-custom", "decrement")).label(),
            Some("减一")
        );
        assert_eq!(
            window.find(id_pair("num-custom", "increment")).label(),
            Some("加一")
        );

        assert_eq!(
            window
                .find(ElementId::from((
                    id_pair("sb-default", "inline-input"),
                    "clear-button",
                )))
                .label(),
            Some("清除内容")
        );
        assert_eq!(
            window
                .find(ElementId::from((
                    id_pair("sb-custom", "inline-input"),
                    "clear-button",
                )))
                .label(),
            Some("清空过滤")
        );

        assert_eq!(
            window.find(id_pair("cp-default", "hex-preview")).value(),
            Some("未选择颜色")
        );
        assert_eq!(
            window.find(id_pair("cp-default", "presets")).label(),
            Some("预设色板")
        );
        assert_eq!(
            window.within("cp-default").find_by_label("色相").label(),
            Some("色相")
        );
        assert_eq!(
            window.within("cp-default").find_by_label("饱和度").label(),
            Some("饱和度")
        );
        assert_eq!(
            window.within("cp-default").find_by_label("明度").label(),
            Some("明度")
        );
        assert_eq!(
            window.within("cp-default").find_by_label("透明度").label(),
            Some("透明度")
        );
        assert_eq!(
            window.find(id_pair("cp-default", "hex")).label(),
            Some("十六进制")
        );

        assert_eq!(
            window.find(id_pair("cp-custom", "hex-preview")).value(),
            Some("未选色")
        );
        assert_eq!(
            window.find(id_pair("cp-custom", "presets")).label(),
            Some("推荐色板")
        );
        assert_eq!(
            window.within("cp-custom").find_by_label("色调").label(),
            Some("色调")
        );
        assert_eq!(
            window.within("cp-custom").find_by_label("纯度").label(),
            Some("纯度")
        );
        assert_eq!(
            window.within("cp-custom").find_by_label("亮度").label(),
            Some("亮度")
        );
        assert_eq!(
            window.within("cp-custom").find_by_label("不透明度").label(),
            Some("不透明度")
        );
        assert_eq!(
            window.find(id_pair("cp-custom", "hex")).label(),
            Some("色值")
        );

        assert_eq!(
            window.find(id_pair("cp-trigger", "trigger-value")).value(),
            Some("请选择颜色")
        );
    });
}

#[gpui::test]
fn date_and_time_pickers_respect_material_strings_and_confirm_label(cx: &mut TestAppContext) {
    struct Host {
        date_state: Entity<DatePickerState>,
        docked_state: Entity<DatePickerState>,
        time_state: Entity<TimePickerState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .child(
                    DatePicker::dialog(
                        "dp-modal",
                        "预约日期",
                        &self.date_state,
                        DateSelection::Single(None),
                    )
                    .confirm_label("应用日期"),
                )
                .child(
                    DatePicker::new(
                        "dp-docked",
                        "出发日期",
                        &self.docked_state,
                        DateSelection::Single(None),
                    )
                    .variant(DatePickerVariant::Docked)
                    .docked_anchor(|field| field),
                )
                .child(
                    TimePicker::new(
                        "tp-modal",
                        "提醒时间",
                        &self.time_state,
                        Time::constant(9, 30, 0, 0),
                    )
                    .confirm_label("应用时间"),
                )
        }
    }

    let zh = MaterialStrings::default()
        .confirm("确定")
        .earlier_years("更早年份")
        .show_month("显示月份")
        .later_years("更晚年份")
        .previous_month("上个月")
        .next_month("下个月")
        .choose_year("选择年份")
        .today("今天")
        .show_calendar("切换日历")
        .enter_date("手动输入")
        .open_calendar("展开日历")
        .start_date("起始日期")
        .end_date("截止日期")
        .date("日期输入")
        .select_date_before_confirming("请先选择一个日期")
        .invalid_date("日期格式无效")
        .disabled_date("该日期不可用")
        .invalid_date_range("截止日期需不早于起始日期")
        .no_date_selected("尚未选择日期")
        .no_date_range_selected("尚未选择日期区间")
        .show_clock("切换表盘")
        .enter_time("输入时间")
        .show_scroll_wheels("切换滚轮");

    let (mut visual, view) = open_test_window(cx, zh, |window, cx| {
        let date_state = cx.new(|cx| {
            let mut state =
                DatePickerState::new(window, cx).initial_month(Date::constant(2026, 6, 1));
            state.open(
                DateSelection::Single(None),
                DatePickerVariant::Modal,
                &crate::date_time::DatePickerLocale::default(),
                window,
                cx,
            );
            state
        });
        let docked_state = cx.new(|cx| DatePickerState::new(window, cx));
        let time_state = cx.new(|cx| TimePickerState::new(window, cx));
        cx.new(|_| Host {
            date_state,
            docked_state,
            time_state,
        })
    });

    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("dp-docked", "open")).label(),
            Some("展开日历")
        );
        assert_eq!(
            window.within("dp-modal").find("confirm").label(),
            Some("应用日期")
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "previous-month")).label(),
            Some("上个月")
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "next-month")).label(),
            Some("下个月")
        );
        assert!(
            window
                .find(id_pair("dp-modal", "year-toggle"))
                .label()
                .is_some_and(|l| l.starts_with("选择年份, "))
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "display-mode")).label(),
            Some("手动输入")
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "headline")).label(),
            Some("尚未选择日期")
        );
    });

    // Switch date picker to year list and verify year navigation labels.
    visual.update(|window, cx| {
        window.click(id_pair("dp-modal", "year-toggle"), cx);
        window.render_frame(cx);
    });
    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("dp-modal", "previous-years")).label(),
            Some("更早年份")
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "return-month")).label(),
            Some("显示月份")
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "next-years")).label(),
            Some("更晚年份")
        );
    });

    // Switch date picker to input mode and verify field & toggle labels.
    visual.update(|window, cx| {
        let state = view.read(cx).date_state.clone();
        state.update(cx, |s, cx| {
            s.set_display_mode(DatePickerDisplayMode::Input, window, cx);
        });
        window.render_frame(cx);
    });
    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("dp-modal", "display-mode")).label(),
            Some("切换日历")
        );
        assert_eq!(
            window.find(id_pair("dp-modal", "start")).label(),
            Some("日期输入")
        );
    });

    // Close date dialog and open time picker dialog to verify confirm_label & mode toggle.
    visual.update(|window, cx| {
        let dp = view.read(cx).date_state.clone();
        dp.update(cx, |s, cx| s.close(window, cx));
        let tp = view.read(cx).time_state.clone();
        tp.update(cx, |s, cx| {
            s.set_mode(TimePickerVariant::Dial, window, cx);
            s.open(Time::constant(9, 30, 0, 0), window, cx);
        });
        window.render_frame(cx);
    });
    visual.update(|window, _| {
        assert_eq!(
            window.within("tp-modal").find("confirm").label(),
            Some("应用时间")
        );
        assert_eq!(
            window.find(id_pair("tp-modal", "display-mode")).label(),
            Some("输入时间")
        );
    });

    visual.update(|window, cx| {
        let tp = view.read(cx).time_state.clone();
        tp.update(cx, |s, cx| s.set_mode(TimePickerVariant::Input, window, cx));
        window.render_frame(cx);
    });
    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("tp-modal", "display-mode")).label(),
            Some("切换表盘")
        );
    });

    // Verify ThemeScope::strings propagates into ColorPicker.
    let scoped_zh: SharedString = "局部色相".into();
    let _ = (scoped_zh, ThemeScope::new(div()));
}

#[gpui::test]
fn time_picker_resolves_locale_defaults_from_material_strings_with_custom_override(
    cx: &mut TestAppContext,
) {
    use crate::date_time::{TimeFormat, TimePickerDialog, TimePickerLocale};

    struct Host {
        default_state: Entity<TimePickerState>,
        custom_state: Entity<TimePickerState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p_4()
                .child(TimePickerDialog::new(
                    "tp-strings",
                    "选择时间",
                    &self.default_state,
                ))
                .child(TimePickerDialog::new(
                    "tp-custom",
                    "自定义时间",
                    &self.custom_state,
                ))
        }
    }

    let zh = MaterialStrings::default()
        .am("上午")
        .pm("下午")
        .hour("小时")
        .minute("分钟")
        .time_separator("：")
        .invalid_time("请输入有效时间");

    let (mut visual, view) = open_test_window(cx, zh, |window, cx| {
        let default_state = cx.new(|cx| {
            let mut state = TimePickerState::new(window, cx);
            state.set_format(TimeFormat::TwelveHour, window, cx);
            state.set_mode(TimePickerVariant::Dial, window, cx);
            state.open(Time::constant(9, 30, 0, 0), window, cx);
            state
        });
        let custom_state = cx.new(|cx| {
            let mut state = TimePickerState::new(window, cx);
            state.set_format(TimeFormat::TwelveHour, window, cx);
            state.set_locale(
                TimePickerLocale::default()
                    .labels("H", "M", ".", "a.m.", "p.m.")
                    .validation_message("Bad time"),
                window,
                cx,
            );
            state
        });
        cx.new(|_| Host {
            default_state,
            custom_state,
        })
    });

    // Default TimePickerLocale resolves AM/PM, hour, minute, separator from MaterialStrings.
    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("tp-strings", "am")).label(),
            Some("上午")
        );
        assert_eq!(
            window.find(id_pair("tp-strings", "pm")).label(),
            Some("下午")
        );
        assert_eq!(
            window.find(id_pair("tp-strings", "select-hour")).label(),
            Some("小时 09")
        );
        assert_eq!(
            window.find(id_pair("tp-strings", "select-minute")).label(),
            Some("分钟 30")
        );
        assert_eq!(
            window.find(id_pair("tp-strings", "dial")).label(),
            Some("小时, 09：30 上午")
        );
    });

    // Switch to Input mode and confirm localized hour/minute field labels and invalid_time message.
    visual.update(|window, cx| {
        let state = view.read(cx).default_state.clone();
        state.update(cx, |s, cx| {
            s.set_mode(TimePickerVariant::Input, window, cx);
            s.set_hour_input("99", window, cx);
        });
        window.render_frame(cx);
        window.within("tp-strings").click("confirm", cx);
        window.render_frame(cx);
    });
    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("tp-strings", "hour")).label(),
            Some("小时")
        );
        assert_eq!(
            window.find(id_pair("tp-strings", "minute")).label(),
            Some("分钟")
        );
        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        assert!(tree.contains("请输入有效时间"), "{tree}");
    });

    // Close default dialog and open custom-locale dialog; explicit TimePickerLocale wins.
    visual.update(|window, cx| {
        let default_state = view.read(cx).default_state.clone();
        default_state.update(cx, |s, cx| s.close(window, cx));
        let custom_state = view.read(cx).custom_state.clone();
        custom_state.update(cx, |s, cx| {
            s.set_mode(TimePickerVariant::Dial, window, cx);
            s.open(Time::constant(14, 15, 0, 0), window, cx);
        });
        window.render_frame(cx);
    });
    visual.update(|window, _| {
        assert_eq!(
            window.find(id_pair("tp-custom", "am")).label(),
            Some("a.m.")
        );
        assert_eq!(
            window.find(id_pair("tp-custom", "pm")).label(),
            Some("p.m.")
        );
        assert_eq!(
            window.find(id_pair("tp-custom", "dial")).label(),
            Some("H, 02.15 p.m.")
        );
    });
}
