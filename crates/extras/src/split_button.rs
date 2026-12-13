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
mod tests;
