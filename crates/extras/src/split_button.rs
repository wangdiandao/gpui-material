use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt as _;
use gpui_material_components::{
    ButtonVariant, ControlSize, Icon, IconName, Menu, MenuColor, MenuItem, MenuSurfaceStyle,
    SemanticTone,
    button_composition::{ButtonPart, Segment, group_label_width, split_trailing_size},
};
use gpui_material_foundation::{InteractionSource, animate, current_material_theme};
use gpui_material_theme::{Direction, LogicalEdges, MotionKind, MotionSpeed};

use crate::ButtonSegmentStyle;

fn split_leading_padding(size: ControlSize) -> LogicalEdges {
    let (start, end) = match size {
        ControlSize::ExtraSmall => (12., 10.),
        ControlSize::Small => (16., 12.),
        ControlSize::Medium => (24., 24.),
        ControlSize::Large => (48., 48.),
        ControlSize::ExtraLarge => (64., 64.),
    };
    LogicalEdges::new(0., end, 0., start)
}

type Command = Rc<dyn Fn(&mut Window, &mut App)>;
type Change = Rc<dyn Fn(bool, &mut Window, &mut App)>;

enum Leading {
    Label,
    IconAndLabel(AnyElement),
    Icon(AnyElement),
    Content(AnyElement),
}

enum Trailing {
    Arrow,
    Icon(AnyElement),
    Content(AnyElement),
}

enum TrailingAction {
    Menu(Vec<MenuItem>),
    Invoke(Command),
    Toggle { selected: bool, change: Change },
}

#[derive(Default)]
struct Part {
    style: ButtonSegmentStyle,
    source: Option<Entity<InteractionSource>>,
}

impl Part {
    fn apply(self, button: ButtonPart) -> ButtonPart {
        button
            .shapes(self.style.shapes)
            .colors(self.style.colors)
            .elevations(self.style.elevations)
            .when_some(self.style.border, ButtonPart::border)
            .when_some(self.style.padding, ButtonPart::content_padding)
            .when_some(self.source.as_ref(), ButtonPart::interaction_source)
    }
}

#[derive(IntoElement)]
struct SplitChevron {
    id: ElementId,
    active: bool,
}

impl RenderOnce for SplitChevron {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let spec = theme
            .motion
            .spec(MotionKind::Spatial, MotionSpeed::Fast, cx.reduce_motion());
        let progress = animate(
            (self.id.clone(), "chevron-rotation"),
            f32::from(self.active),
            spec,
            window,
            cx,
        );
        let angle = gpui::radians(std::f32::consts::PI * progress);
        #[cfg(test)]
        tests::record_chevron_angle(&self.id, angle);
        Icon::new(IconName::ArrowDropDown).rotate(angle)
    }
}

/// Two adjoining actions with independent focus, content, and appearance.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    accessible_label: Option<SharedString>,
    leading_name: SharedString,
    trailing_name: SharedString,
    leading_content: Leading,
    trailing_content: Trailing,
    leading_style: Part,
    trailing_style: Part,
    trailing_action: TrailingAction,
    menu_anchor: Anchor,
    menu_appearance: MenuSurfaceStyle,
    menu_color: MenuColor,
    size: ControlSize,
    height: Option<Pixels>,
    variant: ButtonVariant,
    leading_tone: SemanticTone,
    trailing_tone: SemanticTone,
    spacing: Pixels,
    disabled: bool,
    trailing_disabled: bool,
    on_activate: Option<Command>,
    focus: Option<(FocusHandle, FocusHandle)>,
}

impl SplitButton {
    /// Creates a split button with a primary `leading_name`, a `trailing_name` for the secondary
    /// control, and default dropdown `menu` items.
    pub fn new(
        id: impl Into<ElementId>,
        leading_name: impl Into<SharedString>,
        trailing_name: impl Into<SharedString>,
        menu: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        Self {
            id: id.into(),
            accessible_label: None,
            leading_name: leading_name.into(),
            trailing_name: trailing_name.into(),
            leading_content: Leading::Label,
            trailing_content: Trailing::Arrow,
            leading_style: Part::default(),
            trailing_style: Part::default(),
            trailing_action: TrailingAction::Menu(menu.into_iter().collect()),
            menu_anchor: Anchor::TopLeft,
            menu_appearance: MenuSurfaceStyle::default(),
            menu_color: MenuColor::Standard,
            size: ControlSize::default(),
            height: None,
            variant: ButtonVariant::default(),
            leading_tone: SemanticTone::Default,
            trailing_tone: SemanticTone::Default,
            spacing: px(2.),
            disabled: false,
            trailing_disabled: false,
            on_activate: None,
            focus: None,
        }
    }

    /// Sets an accessible name for the outer split button group (`Role::Group`).
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Sets the [`ControlSize`] shared by both segments.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the resting visual height of both segments in logical pixels.
    ///
    /// Non-finite or non-positive values clear the override and fall back to the active
    /// [`ControlSize`] tier height. The interactive hit target remains at least the Material
    /// minimum interactive target size.
    pub fn height(mut self, height: Pixels) -> Self {
        let value = f32::from(height);
        self.height = if value.is_finite() && value > 0. {
            Some(height)
        } else {
            None
        };
        self
    }

    /// Sets the [`ButtonVariant`] shared by both segments.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Applies a Material 3 semantic tone to both segments.
    pub fn tone(mut self, tone: SemanticTone) -> Self {
        self.leading_tone = tone;
        self.trailing_tone = tone;
        self
    }

    /// Applies a Material 3 semantic tone to the leading segment.
    pub fn leading_tone(mut self, tone: SemanticTone) -> Self {
        self.leading_tone = tone;
        self
    }

    /// Applies a Material 3 semantic tone to the trailing segment.
    pub fn trailing_tone(mut self, tone: SemanticTone) -> Self {
        self.trailing_tone = tone;
        self
    }

    /// Sets the space between segments. Invalid lengths use the default 2 dp.
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = if f32::from(spacing).is_finite() {
            spacing.max(px(0.))
        } else {
            px(2.)
        };
        self
    }

    /// Sets availability for the leading action.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Alias for [`Self::trailing_disabled`] when the trailing segment opens a menu.
    pub fn menu_disabled(self, disabled: bool) -> Self {
        self.trailing_disabled(disabled)
    }

    /// Sets the logical anchor corner used to align the trailing dropdown [`Menu`] against its
    /// trigger (default [`Anchor::TopLeft`]).
    ///
    /// For example, pass [`Anchor::TopRight`] to right-align the menu under a split button placed
    /// near the trailing edge of a title bar or toolbar. Left and right anchors mirror
    /// automatically in RTL layouts.
    pub fn menu_anchor(mut self, anchor: Anchor) -> Self {
        self.menu_anchor = anchor;
        self
    }

    /// Applies surface styling overrides to the trailing dropdown [`Menu`].
    pub fn menu_appearance(mut self, appearance: MenuSurfaceStyle) -> Self {
        self.menu_appearance = appearance;
        self
    }

    /// Sets the semantic color preset for the trailing dropdown [`Menu`].
    pub fn menu_color(mut self, color: MenuColor) -> Self {
        self.menu_color = color;
        self
    }

    /// Disables the trailing segment (menu trigger, command, or toggle) when `true`.
    pub fn trailing_disabled(mut self, disabled: bool) -> Self {
        self.trailing_disabled = disabled;
        self
    }

    /// Registers a callback invoked when the leading primary segment is activated.
    pub fn on_activate(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_activate = Some(Rc::new(callback));
        self
    }

    /// Replaces the trailing menu or toggle with a command.
    pub fn on_trailing_activate(
        mut self,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.trailing_action = TrailingAction::Invoke(Rc::new(callback));
        self
    }

    /// Replaces the trailing menu or command with a caller-controlled toggle.
    pub fn trailing_toggle(
        mut self,
        selected: bool,
        callback: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.trailing_action = TrailingAction::Toggle {
            selected,
            change: Rc::new(callback),
        };
        self
    }

    /// Displays an icon before the leading segment's label.
    pub fn leading_icon(mut self, icon: impl IntoElement) -> Self {
        self.leading_content = Leading::IconAndLabel(icon.into_any_element());
        self
    }

    /// Renders the leading segment with an icon only, keeping `leading_name` as its accessible name.
    pub fn leading_icon_only(mut self, icon: impl IntoElement) -> Self {
        self.leading_content = Leading::Icon(icon.into_any_element());
        self
    }

    /// Replaces the leading label's presentation and retains its accessible name.
    pub fn leading_content(mut self, content: impl IntoElement) -> Self {
        self.leading_content = Leading::Content(content.into_any_element());
        self
    }

    /// Replaces the default dropdown arrow icon on the trailing segment.
    pub fn trailing_icon(mut self, icon: impl IntoElement) -> Self {
        self.trailing_content = Trailing::Icon(icon.into_any_element());
        self
    }

    /// Replaces the trailing icon's presentation and retains its accessible name.
    pub fn trailing_content(mut self, content: impl IntoElement) -> Self {
        self.trailing_content = Trailing::Content(content.into_any_element());
        self
    }

    /// Applies appearance overrides to the leading segment.
    pub fn leading_style(mut self, style: ButtonSegmentStyle) -> Self {
        self.leading_style.style = style;
        self
    }

    /// Applies appearance overrides to the trailing segment.
    pub fn trailing_style(mut self, style: ButtonSegmentStyle) -> Self {
        self.trailing_style.style = style;
        self
    }

    /// Connects an [`InteractionSource`] to observe interaction states on the leading segment.
    pub fn leading_interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.leading_style.source = Some(source.clone());
        self
    }

    /// Connects an [`InteractionSource`] to observe interaction states on the trailing segment.
    pub fn trailing_interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.trailing_style.source = Some(source.clone());
        self
    }

    /// Supplies independent focus handles for the leading and trailing segments.
    pub fn track_focus(mut self, primary: &FocusHandle, trailing: &FocusHandle) -> Self {
        self.focus = Some((primary.clone(), trailing.clone()));
        self
    }
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let direction = theme.layout.direction;
        let density = theme.layout.density;
        let (primary_focus, trailing_focus) = self.focus.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "split-focus"), cx, |_, cx| {
                    (cx.focus_handle(), cx.focus_handle())
                })
                .read(cx)
                .clone()
        });
        let primary_id = ElementId::from((self.id.clone(), "primary"));
        let mut leading_style = self.leading_style;
        let primary = if matches!(self.leading_content, Leading::Label)
            && leading_style.style.padding.is_none()
        {
            let padding = split_leading_padding(self.size);
            let width = group_label_width(
                self.size,
                self.leading_name.clone(),
                Some(padding),
                false,
                window,
                cx,
            );
            leading_style.style.padding = Some(padding);
            ButtonPart::new(primary_id, self.leading_name, width)
        } else {
            ButtonPart::intrinsic(primary_id, self.leading_name)
        };
        let primary = match self.leading_content {
            Leading::Label => primary,
            Leading::IconAndLabel(icon) => primary.leading_icon(icon),
            Leading::Icon(icon) => primary.icon(icon),
            Leading::Content(content) => primary.content(content),
        };
        let custom_height = self.height;
        let primary = leading_style
            .apply(primary)
            .size(self.size)
            .when_some(custom_height, ButtonPart::height)
            .variant(self.variant)
            .tone(self.leading_tone)
            .segment(Some(Segment::SplitLeading))
            .track_focus(&primary_focus)
            .disabled(self.disabled)
            .when_some(self.on_activate, |button, action| {
                button.on_activate(move |window, cx| action(window, cx))
            });

        let trailing_id = ElementId::from((self.id.clone(), "secondary"));
        let trailing_menu_label = self.trailing_name.clone();
        let chevron_id = self.id.clone();
        let restore = trailing_focus.clone();
        let trailing = move |active| {
            let part = if matches!(self.trailing_content, Trailing::Content(_))
                || self.trailing_style.style.padding.is_some()
            {
                ButtonPart::intrinsic(trailing_id, self.trailing_name)
            } else {
                ButtonPart::new(
                    trailing_id,
                    self.trailing_name,
                    px(density.interactive_size(split_trailing_size(self.size).1)),
                )
            };
            let part = match self.trailing_content {
                Trailing::Arrow => part.icon(SplitChevron {
                    id: chevron_id,
                    active,
                }),
                Trailing::Icon(icon) => part.icon(icon),
                Trailing::Content(content) => part.content(content),
            };
            self.trailing_style
                .apply(part)
                .size(self.size)
                .when_some(custom_height, ButtonPart::height)
                .variant(self.variant)
                .tone(self.trailing_tone)
                .segment(Some(Segment::SplitTrailing))
                .track_focus(&trailing_focus)
                .disabled(self.trailing_disabled)
        };
        let trailing = match self.trailing_action {
            TrailingAction::Menu(items) if self.trailing_disabled || items.is_empty() => {
                trailing(false).disabled(true).into_any_element()
            }
            TrailingAction::Menu(items) => {
                Menu::composed((self.id.clone(), "menu"), items, move |open, toggle| {
                    trailing(open)
                        .presentation_selected(open)
                        .on_accessible_activate(move |window, cx| {
                            restore.focus(window, cx);
                            toggle(window, cx);
                        })
                        .into_any_element()
                })
                .accessible_label(trailing_menu_label)
                .anchor(self.menu_anchor)
                .color(self.menu_color)
                .appearance(self.menu_appearance)
                .into_any_element()
            }
            TrailingAction::Invoke(command) => trailing(false)
                .on_activate(move |window, cx| command(window, cx))
                .into_any_element(),
            TrailingAction::Toggle { selected, change } => trailing(selected)
                .selected(Some(selected))
                .on_change(move |next, window, cx| change(next, window, cx))
                .into_any_element(),
        };
        let group_a11y_id = self.id.to_string();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .accessibility_id(group_a11y_id)
            .when_some(
                self.accessible_label
                    .filter(|label| !label.trim().is_empty()),
                |group, label| group.aria_label(label),
            )
            .flex()
            .items_center()
            .min_w_0()
            .max_w_full()
            .gap(self.spacing)
            .when(direction == Direction::Rtl, Styled::flex_row_reverse)
            .child(primary)
            .child(trailing)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::HashMap};

    use gpui::Radians;
    use gpui_material_components::{ButtonColors, ControlElevations};
    use gpui_material_theme::{Elevation, LogicalEdges};

    use super::*;

    thread_local! {
        static CHEVRON_ANGLES: RefCell<HashMap<ElementId, Radians>> = RefCell::new(HashMap::new());
    }

    pub(super) fn record_chevron_angle(id: &ElementId, angle: Radians) {
        CHEVRON_ANGLES.with(|angles| {
            angles.borrow_mut().insert(id.clone(), angle);
        });
    }

    #[cfg(feature = "test-support")]
    fn last_chevron_angle(id: &ElementId) -> Option<Radians> {
        CHEVRON_ANGLES.with(|angles| angles.borrow().get(id).copied())
    }

    #[test]
    fn split_button_sets_outer_group_accessible_label_and_unified_segment_styles() {
        let leading = ButtonSegmentStyle {
            colors: ButtonColors {
                container: Some(gpui::hsla(0.2, 0.5, 0.5, 1.)),
                ..Default::default()
            },
            padding: Some(LogicalEdges::symmetric(14., 4.)),
            ..Default::default()
        };
        let trailing = ButtonSegmentStyle {
            elevations: ControlElevations {
                resting: Some(Elevation::Level2),
                ..Default::default()
            },
            ..Default::default()
        };
        let button = SplitButton::new("send", "Send", "More send options", [])
            .accessible_label("Send actions")
            .leading_style(leading)
            .trailing_style(trailing);

        assert_eq!(button.accessible_label.as_deref(), Some("Send actions"));
        assert_eq!(button.leading_style.style, leading);
        assert_eq!(button.trailing_style.style, trailing);
        assert_eq!(button.menu_anchor, Anchor::TopLeft);
        assert_eq!(button.height, None);
        assert_eq!(button.menu_color, MenuColor::Standard);
        assert_eq!(button.menu_appearance.shape, None);
        assert_eq!(button.menu_appearance.container, None);
        assert_eq!(button.menu_appearance.shadow_elevation, None);
    }

    #[test]
    fn split_button_sets_menu_appearance_color_anchor_and_sanitizes_height() {
        let appearance = MenuSurfaceStyle::expressive();
        let button = SplitButton::new("send", "Send", "More send options", [])
            .menu_anchor(Anchor::TopRight)
            .menu_appearance(appearance)
            .menu_color(MenuColor::Vibrant)
            .height(px(34.));

        assert_eq!(button.menu_anchor, Anchor::TopRight);
        assert_eq!(button.height, Some(px(34.)));
        assert_eq!(button.menu_color, MenuColor::Vibrant);
        assert_eq!(button.menu_appearance.shape, appearance.shape);
        assert_eq!(button.menu_appearance.container, appearance.container);
        assert_eq!(
            button.menu_appearance.shadow_elevation,
            appearance.shadow_elevation
        );

        for invalid in [px(0.), px(-10.), px(f32::NAN), px(f32::INFINITY)] {
            let cleared = SplitButton::new("send", "Send", "More send options", [])
                .height(px(52.))
                .height(invalid);
            assert_eq!(cleared.height, None);
        }
    }

    #[cfg(feature = "test-support")]
    mod gpui_tests {
        use std::time::Duration;

        use gpui::{
            AppContext as _, Context, InputEvent as _, KeyDownEvent, KeyUpEvent, Keystroke,
            MouseButton, MouseDownEvent, MouseUpEvent, Point, Render, TestAppContext,
            WindowOptions, rgb, size,
        };
        use gpui_material_foundation::{
            MaterialRoot, set_window_material_theme,
            test::{TestWindowExt as _, painted_quads},
        };
        use gpui_material_theme::{Appearance, MaterialTheme, MotionScheme};

        use super::*;

        fn click_point(window: &mut Window, cx: &mut App, position: Point<Pixels>) {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position,
                    click_count: 1,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position,
                    click_count: 1,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
        }

        fn press_key(window: &mut Window, cx: &mut App, name: &str) {
            let keystroke = Keystroke::parse_with_os(name, cx.platform_info().os).unwrap();
            window.dispatch_event(
                KeyDownEvent {
                    keystroke: keystroke.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }
                .to_platform_input(),
                cx,
            );
            window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
        }

        #[gpui::test]
        fn split_button_chevron_animates_with_spring_and_snaps_under_reduced_motion(
            cx: &mut TestAppContext,
        ) {
            struct ChevronProbe;

            impl Render for ChevronProbe {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    div().p_4().child(SplitButton::new(
                        "spring-split",
                        "Publish",
                        "Publish options",
                        [MenuItem::new("spring-draft", "Save draft")],
                    ))
                }
            }

            use gpui_material_foundation::test::TestAppContextExt as _;

            cx.update(|cx| {
                let mut theme = MaterialTheme::baseline(Appearance::Light);
                theme.motion = MotionScheme::Expressive;
                MaterialRoot::init(theme, cx);
                cx.set_reduce_motion(false);
            });
            let (handle, _) = cx.open_material_window(WindowOptions::default(), |window, cx| {
                let mut win_theme = MaterialTheme::baseline(Appearance::Light);
                win_theme.motion = MotionScheme::Expressive;
                set_window_material_theme(Some(win_theme), window, cx);
                cx.new(|_| ChevronProbe)
            });
            cx.simulate_window_resize(handle.into(), size(px(640.), px(400.)));
            cx.update_window(handle.into(), |_, window, _| window.activate_window())
                .unwrap();

            let split_id = ElementId::from("spring-split");
            let secondary_id = ElementId::from((split_id.clone(), "secondary"));

            // Initial closed state rests at 0 rad.
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();
            let resting = last_chevron_angle(&split_id).expect("chevron angle recorded");
            assert!(
                resting.0.abs() < 1e-4,
                "expected closed chevron at 0 rad, got {}",
                resting.0
            );

            // Click trailing trigger to open menu -> spring starts animating (not snapped).
            cx.update_window(handle.into(), |_, window, cx| {
                let trigger = window.find(secondary_id.clone());
                click_point(window, cx, trigger.bounds().center());
            })
            .unwrap();
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();

            // Advance 24 ms -> intermediate angle strictly between 0 and PI.
            cx.executor().advance_clock(Duration::from_millis(24));
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();
            let mid_open = last_chevron_angle(&split_id).expect("mid-open angle");
            assert!(
                mid_open.0 > 0.05 && mid_open.0 < std::f32::consts::PI - 0.05,
                "expected intermediate spring angle between 0 and PI while opening, got {}",
                mid_open.0
            );

            // Advance until settled -> angle reaches PI.
            cx.executor().advance_clock(Duration::from_secs(2));
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();
            let settled_open = last_chevron_angle(&split_id).expect("settled open angle");
            assert!(
                (settled_open.0 - std::f32::consts::PI).abs() < 1e-3,
                "expected settled open chevron at PI, got {}",
                settled_open.0
            );

            // Close via Escape -> spring animates smoothly back through an intermediate angle.
            cx.update_window(handle.into(), |_, window, cx| {
                press_key(window, cx, "escape");
                window.render_frame(cx);
            })
            .unwrap();
            cx.executor().advance_clock(Duration::from_millis(24));
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();
            let mid_close = last_chevron_angle(&split_id).expect("mid-close angle");
            assert!(
                mid_close.0 > 0.05 && mid_close.0 < std::f32::consts::PI - 0.05,
                "expected intermediate spring angle between 0 and PI while closing, got {}",
                mid_close.0
            );

            // Settle closed.
            cx.executor().advance_clock(Duration::from_secs(2));
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();
            let settled_closed = last_chevron_angle(&split_id).expect("settled closed angle");
            assert!(
                settled_closed.0.abs() < 1e-3,
                "expected settled closed chevron at 0, got {}",
                settled_closed.0
            );

            // With reduced motion enabled, opening and closing snap instantaneously with 0 ms elapsed.
            cx.update(|cx| cx.set_reduce_motion(true));
            cx.update_window(handle.into(), |_, window, cx| {
                let trigger = window.find(secondary_id.clone());
                click_point(window, cx, trigger.bounds().center());
                window.render_frame(cx);
            })
            .unwrap();
            let snapped_open = last_chevron_angle(&split_id).expect("reduced-motion open angle");
            assert!(
                (snapped_open.0 - std::f32::consts::PI).abs() < 1e-4,
                "reduced motion must snap open chevron immediately to PI, got {}",
                snapped_open.0
            );

            cx.update_window(handle.into(), |_, window, cx| {
                press_key(window, cx, "escape");
                window.render_frame(cx);
            })
            .unwrap();
            let snapped_closed =
                last_chevron_angle(&split_id).expect("reduced-motion closed angle");
            assert!(
                snapped_closed.0.abs() < 1e-4,
                "reduced motion must snap closed chevron immediately to 0, got {}",
                snapped_closed.0
            );
        }

        #[gpui::test]
        fn split_button_menu_anchor_forwards_to_popup(cx: &mut TestAppContext) {
            struct AnchorProbe {
                anchor: Anchor,
            }

            impl Render for AnchorProbe {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    div().pt_4().pl(px(300.)).child(
                        SplitButton::new(
                            "anchored-split",
                            "Export",
                            "Export options",
                            [MenuItem::new(
                                "export-wide-item",
                                "Export complete archive with metadata",
                            )],
                        )
                        .menu_anchor(self.anchor),
                    )
                }
            }

            use gpui_material_foundation::test::TestAppContextExt as _;

            cx.update(|cx| {
                MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
                cx.set_reduce_motion(true);
            });
            let (handle, view) = cx.open_material_window(WindowOptions::default(), |_, cx| {
                cx.new(|_| AnchorProbe {
                    anchor: Anchor::TopLeft,
                })
            });
            cx.simulate_window_resize(handle.into(), size(px(800.), px(500.)));
            cx.update_window(handle.into(), |_, window, _| window.activate_window())
                .unwrap();

            let secondary_id = ElementId::from((ElementId::from("anchored-split"), "secondary"));

            // Default Anchor::TopLeft aligns the menu's left edge with the trigger's left edge.
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                let trigger = window.find(secondary_id.clone());
                click_point(window, cx, trigger.bounds().center());
                window.render_frame(cx);
                window.render_frame(cx);

                let trigger = window.find(secondary_id.clone());
                let menu = window.find("menu");
                assert!(
                    (menu.bounds().left() - trigger.bounds().left()).abs() <= px(2.),
                    "TopLeft menu left ({:?}) should align with trigger left ({:?})",
                    menu.bounds(),
                    trigger.bounds()
                );
                assert!(menu.bounds().right() > trigger.bounds().right());

                press_key(window, cx, "escape");
                window.render_frame(cx);
            })
            .unwrap();

            // Anchor::TopRight aligns the menu's right edge with the trigger's right edge.
            view.update(cx, |this, cx| {
                this.anchor = Anchor::TopRight;
                cx.notify();
            });
            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                let trigger = window.find(secondary_id.clone());
                click_point(window, cx, trigger.bounds().center());
                window.render_frame(cx);
                window.render_frame(cx);

                let trigger = window.find(secondary_id.clone());
                let menu = window.find("menu");
                assert!(
                    (menu.bounds().right() - trigger.bounds().right()).abs() <= px(2.),
                    "TopRight menu right ({:?}) should align with trigger right ({:?})",
                    menu.bounds(),
                    trigger.bounds()
                );
                assert!(menu.bounds().left() < trigger.bounds().left());
            })
            .unwrap();
        }

        #[gpui::test]
        fn split_button_custom_height_applies_to_both_segments_and_preserves_hit_target(
            cx: &mut TestAppContext,
        ) {
            const TALL_PRIMARY: u32 = 0x2b59c3;
            const TALL_SECONDARY: u32 = 0x254d9e;
            const COMPACT_PRIMARY: u32 = 0x2e7d32;
            const COMPACT_SECONDARY: u32 = 0x1b5e20;
            const FALLBACK_PRIMARY: u32 = 0x8e24aa;
            const FALLBACK_SECONDARY: u32 = 0x6a1b9a;

            fn colored_style(hex: u32) -> ButtonSegmentStyle {
                ButtonSegmentStyle {
                    colors: ButtonColors {
                        container: Some(rgb(hex).into()),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }

            struct HeightProbe;

            impl Render for HeightProbe {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_4()
                        .p_4()
                        .child(
                            SplitButton::new("tall-split", "Deploy", "Deploy options", [])
                                .size(ControlSize::Small)
                                .height(px(58.))
                                .leading_style(colored_style(TALL_PRIMARY))
                                .trailing_style(colored_style(TALL_SECONDARY))
                                .on_activate(|_, _| {})
                                .on_trailing_activate(|_, _| {}),
                        )
                        .child(
                            SplitButton::new("compact-split", "Sync", "Sync options", [])
                                .size(ControlSize::Small)
                                .height(px(30.))
                                .leading_icon(Icon::new(IconName::Add))
                                .leading_style(colored_style(COMPACT_PRIMARY))
                                .trailing_style(colored_style(COMPACT_SECONDARY))
                                .on_activate(|_, _| {})
                                .on_trailing_activate(|_, _| {}),
                        )
                        .child(
                            SplitButton::new("fallback-split", "Reset", "Reset options", [])
                                .size(ControlSize::Small)
                                .height(px(0.))
                                .leading_style(colored_style(FALLBACK_PRIMARY))
                                .trailing_style(colored_style(FALLBACK_SECONDARY))
                                .on_activate(|_, _| {})
                                .on_trailing_activate(|_, _| {}),
                        )
                }
            }

            use gpui_material_foundation::test::TestAppContextExt as _;

            cx.update(|cx| {
                MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
                cx.set_reduce_motion(true);
            });
            let (handle, _) =
                cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| HeightProbe));
            cx.simulate_window_resize(handle.into(), size(px(640.), px(480.)));

            cx.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                let quads = painted_quads(window);
                let scale = window.scale_factor();

                let assert_segment = |split: &'static str,
                                      part: &'static str,
                                      hex: u32,
                                      expected_visual_h: f32,
                                      expected_target_h: f32| {
                    let node = window.find(ElementId::from((ElementId::from(split), part)));
                    assert_eq!(
                        node.bounds().size.height,
                        px(expected_target_h),
                        "{split}/{part} interactive hit target height mismatch"
                    );
                    let expected_bg: gpui::Hsla = rgb(hex).into();
                    let seg_bounds = node.bounds().scale(scale);
                    let quad = quads
                        .iter()
                        .find(|quad| {
                            seg_bounds.contains(&quad.bounds.center())
                                && quad.background.as_solid() == Some(expected_bg)
                        })
                        .unwrap_or_else(|| panic!("missing painted surface for {split}/{part}"));
                    assert_eq!(
                        quad.bounds.size.height,
                        px(expected_visual_h).scale(scale),
                        "{split}/{part} painted visual surface height mismatch"
                    );
                    let expected_outer_radius =
                        quad.bounds.size.width.min(quad.bounds.size.height) / 2.;
                    if part == "primary" {
                        assert_eq!(quad.corner_radii.top_left, expected_outer_radius);
                        assert_eq!(quad.corner_radii.bottom_left, expected_outer_radius);
                    } else {
                        assert_eq!(quad.corner_radii.top_right, expected_outer_radius);
                        assert_eq!(quad.corner_radii.bottom_right, expected_outer_radius);
                    }
                };

                assert_segment("tall-split", "primary", TALL_PRIMARY, 58., 58.);
                assert_segment("tall-split", "secondary", TALL_SECONDARY, 58., 58.);

                assert_segment("compact-split", "primary", COMPACT_PRIMARY, 30., 48.);
                assert_segment("compact-split", "secondary", COMPACT_SECONDARY, 30., 48.);

                assert_segment("fallback-split", "primary", FALLBACK_PRIMARY, 40., 48.);
                assert_segment("fallback-split", "secondary", FALLBACK_SECONDARY, 40., 48.);
            })
            .unwrap();
        }
    }
}
