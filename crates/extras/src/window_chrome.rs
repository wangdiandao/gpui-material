//! Cross-platform client-drawn window title bars and controls backed by GPUI.

mod caption;
mod platform;
#[cfg(test)]
mod tests;

use gpui::{
    AnyElement, App, Div, ElementId, Font, Hsla, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, div, prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt as _;
use gpui_material_foundation::{color, current_material_theme, font_for_style};
use gpui_material_theme::{ColorRole, Direction, TypeRole, TypographyEmphasis};

pub use caption::{CaptionButtonColors, CaptionButtonLabels, CaptionButtons};
pub use platform::{
    ChromePlatform, DEFAULT_LINUX_CAPTION_BUTTON_WIDTH, DEFAULT_MACOS_TRAFFIC_LIGHT_PADDING,
    DEFAULT_TITLE_BAR_HEIGHT, DEFAULT_WINDOWS_CAPTION_BUTTON_WIDTH, title_bar_window_options,
    title_bar_window_options_with_height,
};

use platform::{
    CloseHandler, read_window_title, sanitize_nonnegative, sanitize_positive, should_show_title_bar,
};

/// Optional color overrides for [`TitleBar`]. Omitted fields resolve from the
/// current window Material theme.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TitleBarColors {
    /// Background fill color of the title bar strip. Defaults to `ColorRole::Surface`.
    pub background: Option<Hsla>,
    /// Title text and foreground color when the window is active. Defaults to `ColorRole::OnSurface`.
    pub active_foreground: Option<Hsla>,
    /// Title text and foreground color when the window is inactive. Defaults to `ColorRole::OnSurfaceVariant`.
    pub inactive_foreground: Option<Hsla>,
    /// Optional 1px bottom border color separating the title bar from window content.
    pub border: Option<Hsla>,
}

/// Cross-platform client-drawn title bar with a drag region, customizable title
/// typography, optional leading/center/content/trailing slots, macOS traffic-light
/// spacing, and platform-appropriate window controls.
#[derive(IntoElement)]
pub struct TitleBar {
    id: ElementId,
    title: Option<SharedString>,
    show_title: bool,
    height: Pixels,
    title_role: TypeRole,
    title_font: Option<Font>,
    title_font_family: Option<SharedString>,
    title_font_size: Option<Pixels>,
    leading: Option<AnyElement>,
    center: Option<AnyElement>,
    content: Option<AnyElement>,
    trailing: Option<AnyElement>,
    traffic_light_padding: Pixels,
    colors: TitleBarColors,
    caption_colors: CaptionButtonColors,
    caption_labels: Option<CaptionButtonLabels>,
    caption_button_width: Option<Pixels>,
    show_caption_buttons: Option<bool>,
    on_close: Option<CloseHandler>,
    platform: ChromePlatform,
}

impl TitleBar {
    /// Creates a title bar with a stable identity in the window view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            show_title: true,
            height: DEFAULT_TITLE_BAR_HEIGHT,
            title_role: TypeRole::TitleSmall,
            title_font: None,
            title_font_family: None,
            title_font_size: None,
            leading: None,
            center: None,
            content: None,
            trailing: None,
            traffic_light_padding: DEFAULT_MACOS_TRAFFIC_LIGHT_PADDING,
            colors: TitleBarColors::default(),
            caption_colors: CaptionButtonColors::default(),
            caption_labels: None,
            caption_button_width: None,
            show_caption_buttons: None,
            on_close: None,
            platform: ChromePlatform::current(),
        }
    }

    /// Sets an explicit title string. When omitted, reads the live window title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Shows or hides the title text inside the drag region. Defaults to `true`.
    ///
    /// When `false`, title text rendering is suppressed without falling back to
    /// the live window title, while keeping the drag region active.
    pub fn show_title(mut self, show: bool) -> Self {
        self.show_title = show;
        self
    }

    /// Sets the logical height of the title bar. Defaults to [`DEFAULT_TITLE_BAR_HEIGHT`] (48 px).
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = sanitize_positive(height, DEFAULT_TITLE_BAR_HEIGHT);
        self
    }

    /// Selects the Material typography role for the title text. Defaults to `TypeRole::TitleSmall`.
    pub fn title_role(mut self, role: TypeRole) -> Self {
        self.title_role = role;
        self
    }

    /// Overrides the full GPUI [`Font`] used for the title text.
    pub fn title_font(mut self, font: Font) -> Self {
        self.title_font = Some(font);
        self
    }

    /// Overrides only the title font family while preserving weight and theme metrics.
    pub fn title_font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.title_font_family = Some(family.into());
        self
    }

    /// Overrides the title font size in logical pixels.
    pub fn title_font_size(mut self, size: Pixels) -> Self {
        self.title_font_size = Some(size);
        self
    }

    /// Places leading client-area content after any macOS traffic-light inset and
    /// before the title/drag region.
    pub fn leading(mut self, content: impl IntoElement) -> Self {
        self.leading = Some(content.into_any_element());
        self
    }

    /// Places centered client-area content flanked by symmetric drag regions.
    ///
    /// Useful for a floating navigation pill or segmented switcher centered in
    /// the title bar while preserving drag areas on both sides.
    pub fn center(mut self, content: impl IntoElement) -> Self {
        self.center = Some(content.into_any_element());
        self
    }

    /// Places client-area content between the drag region and trailing/caption controls.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Places trailing client-area content before the caption buttons.
    pub fn trailing(mut self, content: impl IntoElement) -> Self {
        self.trailing = Some(content.into_any_element());
        self
    }

    /// Sets the logical physical-left inset reserved for macOS traffic light buttons
    /// when not fullscreen. Defaults to [`DEFAULT_MACOS_TRAFFIC_LIGHT_PADDING`] (78 px).
    pub fn traffic_light_padding(mut self, padding: Pixels) -> Self {
        self.traffic_light_padding =
            sanitize_nonnegative(padding, DEFAULT_MACOS_TRAFFIC_LIGHT_PADDING);
        self
    }

    /// Overrides the title bar surface, foreground, and optional bottom divider colors.
    pub fn colors(mut self, colors: TitleBarColors) -> Self {
        self.colors = colors;
        self
    }

    /// Overrides the caption button palette.
    pub fn caption_colors(mut self, colors: CaptionButtonColors) -> Self {
        self.caption_colors = colors;
        self
    }

    /// Overrides the localized accessible names for the caption buttons.
    pub fn caption_labels(mut self, labels: CaptionButtonLabels) -> Self {
        self.caption_labels = Some(labels);
        self
    }

    /// Overrides the logical width of each caption button.
    pub fn caption_button_width(mut self, width: Pixels) -> Self {
        self.caption_button_width = Some(width);
        self
    }

    /// Explicitly shows or hides caption buttons (still hidden in fullscreen).
    pub fn show_caption_buttons(mut self, show: bool) -> Self {
        self.show_caption_buttons = Some(show);
        self
    }

    /// Installs a custom close callback invoked when the Close button activates.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(handler));
        self
    }

    /// Overrides the target chrome platform rules. Defaults to [`ChromePlatform::current`].
    pub fn platform(mut self, platform: ChromePlatform) -> Self {
        self.platform = platform;
        self
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let platform = self.platform;
        if !should_show_title_bar(window, platform, self.show_caption_buttons) {
            return div().id(self.id).test_support();
        }

        let theme = current_material_theme(window, cx);
        let rtl = theme.layout.direction == Direction::Rtl;
        let tone = |role| color(theme.colors.color(role));

        let background = self
            .colors
            .background
            .unwrap_or_else(|| tone(ColorRole::Surface));
        let foreground = if window.is_window_active() {
            self.colors
                .active_foreground
                .unwrap_or_else(|| tone(ColorRole::OnSurface))
        } else {
            self.colors
                .inactive_foreground
                .unwrap_or_else(|| tone(ColorRole::OnSurfaceVariant))
        };

        let fullscreen = window.is_fullscreen();
        let show_traffic_light_inset = platform.uses_traffic_lights() && !fullscreen;
        let has_leading = self.leading.is_some();
        let start_has_inset = (!rtl && show_traffic_light_inset) || has_leading;
        let title_start_pad = if start_has_inset { px(8.) } else { px(16.) };

        let title_element =
            resolve_title_text(self.show_title, self.title, || read_window_title(window)).map(
                |title_text| {
                    let type_style = theme
                        .typography
                        .style(self.title_role, TypographyEmphasis::Baseline);
                    let mut resolved_font = self
                        .title_font
                        .unwrap_or_else(|| font_for_style(&theme.typography, type_style, cx));
                    if let Some(family) = self.title_font_family {
                        resolved_font.family = family;
                    }
                    let font_size = self.title_font_size.map_or(px(type_style.size), |size| {
                        sanitize_positive(size, px(type_style.size))
                    });
                    div()
                        .id((self.id.clone(), "title"))
                        .role(Role::Label)
                        .aria_value(title_text.clone())
                        .aria_label(title_text.clone())
                        .min_w_0()
                        .truncate()
                        .font(resolved_font)
                        .text_size(font_size)
                        .child(title_text)
                        .test_support()
                },
            );

        let caption_buttons = CaptionButtons::new((self.id.clone(), "caption-buttons"))
            .colors(self.caption_colors)
            .when_some(self.caption_labels, CaptionButtons::labels)
            .with_button_width_override(self.caption_button_width)
            .platform(platform)
            .with_show_override(self.show_caption_buttons)
            .with_close_handler(self.on_close);

        let mut content_row = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_stretch()
            .when(rtl, |row| row.flex_row_reverse())
            .when_some(self.leading, |row, leading| {
                row.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .when(!show_traffic_light_inset && !rtl, |slot| slot.pl(px(8.)))
                        .when(rtl, |slot| slot.pr(px(8.)))
                        .child(leading),
                )
            });

        if let Some(center) = self.center {
            // Keep padding on an inner flex wrapper so both flex_1 drag regions
            // share identical outer flex basis and stay symmetric even with a title.
            let left_drag_region = drag_region(
                (self.id.clone(), "drag-region").into(),
                px(16.),
                platform,
                fullscreen,
            )
            .when_some(title_element, |region, title| {
                region.child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .when(rtl, |slot| {
                            slot.flex_row_reverse().pr(title_start_pad).pl(px(8.))
                        })
                        .when(!rtl, |slot| slot.pl(title_start_pad).pr(px(8.)))
                        .child(title),
                )
            })
            .test_support();

            let center_wrapper = div().flex().flex_shrink_0().items_center().child(center);

            let right_drag_region = drag_region(
                (self.id.clone(), "drag-region-end").into(),
                px(16.),
                platform,
                fullscreen,
            )
            .test_support();

            content_row = content_row
                .child(left_drag_region)
                .child(center_wrapper)
                .child(right_drag_region);
        } else {
            let single_drag_region = drag_region(
                (self.id.clone(), "drag-region").into(),
                px(32.),
                platform,
                fullscreen,
            )
            .when(rtl, |region| region.flex_row_reverse().pr(title_start_pad))
            .when(!rtl, |region| region.pl(title_start_pad))
            .when_some(title_element, |region, title| region.child(title))
            .test_support();

            content_row = content_row.child(single_drag_region);
        }

        let content_row = content_row
            .when_some(self.content, |row, content| {
                row.child(div().flex().min_w_0().items_center().child(content))
            })
            .when_some(self.trailing, |row, trailing| {
                row.child(div().flex().min_w_0().items_center().child(trailing))
            })
            .child(caption_buttons);

        // Keep the outer bar in physical LTR order so macOS traffic-light padding
        // always stays on the physical left, even when the logical content row is RTL.
        div()
            .id(self.id.clone())
            .flex()
            .w_full()
            .h(self.height)
            .min_h(self.height)
            .flex_shrink_0()
            .items_stretch()
            .bg(background)
            .text_color(foreground)
            .when_some(self.colors.border, |bar, border| {
                bar.border_b_1().border_color(border)
            })
            .when(show_traffic_light_inset, |bar| {
                bar.child(
                    div()
                        .id((self.id.clone(), "traffic-light-inset"))
                        .w(self.traffic_light_padding)
                        .h_full()
                        .flex_shrink_0()
                        .test_support(),
                )
            })
            .child(content_row)
            .test_support()
    }
}

fn resolve_title_text(
    show_title: bool,
    explicit: Option<SharedString>,
    window_title: impl FnOnce() -> SharedString,
) -> Option<SharedString> {
    if !show_title {
        return None;
    }
    let text = explicit.unwrap_or_else(window_title);
    (!text.trim().is_empty()).then_some(text)
}

fn drag_region(
    id: ElementId,
    min_width: Pixels,
    platform: ChromePlatform,
    fullscreen: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_1()
        .min_w(min_width)
        .items_center()
        .when(!fullscreen, |region| {
            let region = region.window_control_area(WindowControlArea::Drag);
            match platform {
                ChromePlatform::MacOs => {
                    region.on_mouse_down(MouseButton::Left, |event: &MouseDownEvent, window, _| {
                        if event.click_count == 2 {
                            window.titlebar_double_click();
                        }
                    })
                }
                ChromePlatform::Linux => region
                    .on_mouse_down(MouseButton::Left, |event: &MouseDownEvent, window, _| {
                        if event.click_count == 2 {
                            if window.is_resizable() && window.window_controls().maximize {
                                window.zoom_window();
                            }
                        } else {
                            window.start_window_move();
                        }
                    })
                    .on_mouse_down(MouseButton::Right, |event: &MouseDownEvent, window, _| {
                        if window.window_controls().window_menu {
                            window.show_window_menu(event.position);
                        }
                    }),
                ChromePlatform::Windows => region,
            }
        })
}
