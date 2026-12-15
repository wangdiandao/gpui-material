use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, Hsla, IntoElement, Pixels, SharedString, Window,
    prelude::FluentBuilder,
};
use gpui_material_components::{
    ButtonColors, ButtonShape, ButtonVariant, ControlBorder, ControlElevations, ControlShapes,
    ControlSize, IconButtonWidth, LogicalEdges, SemanticTone,
    button_composition::{ButtonPart, Segment},
};
use gpui_material_foundation::InteractionSource;
use gpui_material_theme::{CornerShape, MotionSpec};

use crate::ContentArrangement;

mod layout;
mod measure;
mod overflow;
mod render;

use layout::nonnegative;

type Command = Rc<dyn Fn(&mut Window, &mut App)>;
type SelectionChange = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type ToggleChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Decoration = Rc<dyn Fn() -> AnyElement>;
type TriggerContent = Box<dyn FnOnce(bool) -> AnyElement>;

/// Visual layout style for a [`ButtonGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupVariant {
    /// Separate pill/rounded buttons with dynamic neighbor expansion on press.
    #[default]
    Standard,
    /// Adjoining segmented buttons with shared inner corners.
    Connected,
}

/// Horizontal sizing mode for a [`ButtonGroup`] container row.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonGroupWidth {
    /// Stretches the group row to fill its parent's available width (default).
    ///
    /// Applies `.w_full().min_w_0()` so [`ContentArrangement`] and weighted members can
    /// distribute spare width across the container.
    #[default]
    Fill,
    /// Shrinks the group row to the intrinsic width of its visible members while
    /// clamping to the parent's width (`.max_w_full().min_w_0()`).
    ///
    /// Useful inside definite-width flex rows such as `justify_center()` containers or
    /// title-bar slots flanked by `flex_1()` drag regions. Still clamps and overflows
    /// cleanly to the overflow menu when the parent is narrower than the group's content.
    FitContent,
}

/// Visual and motion overrides for the sliding active capsule indicator on a [`ButtonGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonGroupIndicatorStyle {
    /// Fill color override for the sliding active capsule.
    ///
    /// When `None`, defaults to the active segment's checked container color for its
    /// [`ButtonVariant`] and [`SemanticTone`] (respecting per-item
    /// `style.colors.checked_container`).
    pub color: Option<Hsla>,
    /// Corner shape override for the sliding active capsule.
    ///
    /// When `None`, defaults to [`gpui_material_theme::CornerRole::Full`] (pill).
    pub shape: Option<CornerShape>,
    /// Optional uniform inset around the active segment's visual bounds in logical pixels.
    ///
    /// Negative or non-finite values are sanitized to `px(0.)`. Defaults to `px(0.)`.
    pub inset: Pixels,
    /// Motion specification used to animate the capsule's position and width between segments.
    ///
    /// When `None`, defaults to the active theme's fast spatial spring. Always collapses to
    /// [`MotionSpec::Instant`] under reduced motion.
    pub motion: Option<MotionSpec>,
}

/// Vertical cross-axis alignment for members inside a [`ButtonGroup`] row.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonGroupVerticalAlignment {
    /// Aligns the member to the top edge of the row.
    #[default]
    Top,
    /// Centers the member vertically within the row.
    Center,
    /// Aligns the member to the bottom edge of the row.
    Bottom,
}

/// Overrides connected shapes by a segment's logical position in the visible row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonGroupConnectedShapes {
    /// Corner shapes for the first visible segment in a connected group.
    pub leading: ControlShapes,
    /// Corner shapes for interior segments in a connected group.
    pub middle: ControlShapes,
    /// Corner shapes for the last visible segment in a connected group.
    pub trailing: ControlShapes,
    /// Corner shapes when only a single segment is visible.
    pub only: ControlShapes,
}

impl ButtonGroupConnectedShapes {
    fn for_segment(self, segment: Option<Segment>) -> ControlShapes {
        match segment {
            Some(Segment::Leading) => self.leading,
            Some(Segment::Middle) => self.middle,
            Some(Segment::Trailing) => self.trailing,
            Some(Segment::Only) => self.only,
            _ => ControlShapes::default(),
        }
    }
}

/// Per-segment appearance overrides shared by [`ButtonGroupItem`] and [`crate::SplitButton`].
/// Omitted fields keep group, size, variant, or Material defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonSegmentStyle {
    /// Corner shape overrides for resting, pressed, and checked states.
    pub shapes: ControlShapes,
    /// Container and content color overrides.
    pub colors: ButtonColors,
    /// Optional border override.
    pub border: Option<ControlBorder>,
    /// Elevation overrides across interaction states.
    pub elevations: ControlElevations,
    /// Optional content padding override.
    pub padding: Option<LogicalEdges>,
}

impl ButtonSegmentStyle {
    fn apply(self, button: ButtonPart, shapes: ControlShapes) -> ButtonPart {
        button
            .shapes(ControlShapes {
                resting: self.shapes.resting.or(shapes.resting),
                pressed: self.shapes.pressed.or(shapes.pressed),
                checked: self.shapes.checked.or(shapes.checked),
            })
            .colors(self.colors)
            .elevations(self.elevations)
            .when_some(self.border, ButtonPart::border)
            .when_some(self.padding, ButtonPart::content_padding)
    }
}

/// Selection is controlled by the caller. Required selection preserves the
/// last active choice once the caller has supplied or accepted a choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupSelection {
    /// No group-managed selection; members act as standalone command buttons.
    #[default]
    Actions,
    /// At most one member may be selected; clicking the active member clears it.
    Single,
    /// Exactly one member remains selected once a selection exists.
    SingleRequired,
    /// Any number of members (including zero) may be selected simultaneously.
    Multiple,
    /// One or more members may be selected; the last active member cannot be cleared.
    MultipleRequired,
}

/// Accessibility role semantics for a [`ButtonGroup`] container and its selectable members.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupRole {
    /// Generic button group container (`Role::Group`).
    ///
    /// Single-selection members ([`ButtonGroupSelection::Single`] or
    /// [`ButtonGroupSelection::SingleRequired`]) expose `Role::RadioButton` with toggled state
    /// and set position; multi-selection and standalone toggle members remain toggle buttons;
    /// pure actions expose `Role::Button`.
    #[default]
    Group,
    /// Radio group container (`Role::RadioGroup`).
    ///
    /// Single-selection members expose `Role::RadioButton` with toggled state and set position.
    RadioGroup,
    /// Tab list container (`Role::TabList`).
    ///
    /// Selectable members expose `Role::Tab` with selected state and set position.
    TabList,
}

impl ButtonGroupSelection {
    fn next(self, selection: &[SharedString], id: &SharedString) -> Option<Vec<SharedString>> {
        let contains = selection.contains(id);
        let required = matches!(self, Self::SingleRequired | Self::MultipleRequired);
        match self {
            Self::Actions => None,
            _ if contains && required && selection.len() == 1 => None,
            _ if contains => Some(
                selection
                    .iter()
                    .filter(|value| *value != id)
                    .cloned()
                    .collect(),
            ),
            Self::Single | Self::SingleRequired => Some(vec![id.clone()]),
            Self::Multiple | Self::MultipleRequired => {
                let mut next = selection.to_vec();
                next.push(id.clone());
                Some(next)
            }
        }
    }
}

/// One entry with a stable, caller-provided identifier.
pub struct ButtonGroupItem {
    id: SharedString,
    label: SharedString,
    disabled: bool,
    behavior: ItemBehavior,
    content: ItemContent,
    overflow_content: Option<Decoration>,
    variant: Option<ButtonVariant>,
    tone: Option<SemanticTone>,
    icon_width: IconButtonWidth,
    style: ButtonSegmentStyle,
    weight: f32,
    compression_limit: Option<Pixels>,
    vertical_alignment: Option<ButtonGroupVerticalAlignment>,
    source: Option<Entity<InteractionSource>>,
}

enum ItemBehavior {
    Grouped(Option<Command>),
    Action(Command),
    Toggle(bool, ToggleChange),
}

enum ItemContent {
    Label,
    LeadingIcon(Decoration),
    Icon(Decoration),
    Custom(Pixels, Decoration),
}

impl ButtonGroupItem {
    /// Creates a button group member with a stable `id` and visible/accessible `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
            behavior: ItemBehavior::Grouped(None),
            content: ItemContent::Label,
            overflow_content: None,
            variant: None,
            tone: None,
            icon_width: IconButtonWidth::Uniform,
            style: ButtonSegmentStyle::default(),
            weight: 0.,
            compression_limit: None,
            vertical_alignment: None,
            source: None,
        }
    }

    /// Disables activation and selection toggling for this member when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs in action groups. Selection groups use the group's on_change callback.
    pub fn on_activate(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.behavior = ItemBehavior::Grouped(Some(Rc::new(callback)));
        self
    }

    /// Adds a command that remains independent of the group's selection mode.
    pub fn action(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.behavior = ItemBehavior::Action(Rc::new(callback));
        self
    }

    /// Adds a toggle whose checked value is controlled independently of the group.
    pub fn toggle(
        mut self,
        selected: bool,
        callback: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.behavior = ItemBehavior::Toggle(selected, Rc::new(callback));
        self
    }

    /// Displays a leading icon alongside the member's label.
    pub fn leading_icon<E: IntoElement>(mut self, icon: impl Fn() -> E + 'static) -> Self {
        self.content = ItemContent::LeadingIcon(Rc::new(move || icon().into_any_element()));
        self
    }

    /// Renders this member as an icon-only button while retaining `label` for accessibility and overflow.
    pub fn icon_only<E: IntoElement>(mut self, icon: impl Fn() -> E + 'static) -> Self {
        self.content = ItemContent::Icon(Rc::new(move || icon().into_any_element()));
        self
    }

    /// Sets the width preset used when this member is rendered as an icon-only button.
    pub fn icon_width(mut self, width: IconButtonWidth) -> Self {
        self.icon_width = width;
        self
    }

    /// Replaces row content with decorative artwork of the supplied preferred width.
    pub fn content<E: IntoElement>(
        mut self,
        width: Pixels,
        content: impl Fn() -> E + 'static,
    ) -> Self {
        self.content = ItemContent::Custom(width, Rc::new(move || content().into_any_element()));
        self
    }

    /// Replaces the menu row's visible label. The member owns activation and its accessible name.
    pub fn overflow_item_content<E: IntoElement>(
        mut self,
        content: impl Fn() -> E + 'static,
    ) -> Self {
        self.overflow_content = Some(Rc::new(move || content().into_any_element()));
        self
    }

    /// Overrides the group's default [`ButtonVariant`] for this member.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Overrides the semantic tone for this member (both inline and in the overflow menu).
    pub fn tone(mut self, tone: SemanticTone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Applies per-member visual style overrides.
    pub fn style(mut self, style: ButtonSegmentStyle) -> Self {
        self.style = style;
        self
    }

    /// Shares available space with other weighted members. Zero weight keeps intrinsic sizing.
    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = if weight.is_finite() {
            weight.max(0.)
        } else {
            0.
        };
        self
    }

    /// Limits how many logical pixels a neighbor can borrow from this member.
    pub fn compression_limit(mut self, limit: Pixels) -> Self {
        self.compression_limit = nonnegative(limit);
        self
    }

    /// Overrides the group's vertical cross-axis alignment for this member.
    pub fn vertical_alignment(mut self, alignment: ButtonGroupVerticalAlignment) -> Self {
        self.vertical_alignment = Some(alignment);
        self
    }

    /// Shares the member's interaction state, including press-driven width changes.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.source = Some(source.clone());
        self
    }
}

/// An expressive row with controlled selection and a Material menu for
/// items that do not fit. Arrow keys move focus without changing selection.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    label: SharedString,
    items: Vec<ButtonGroupItem>,
    variant: ButtonGroupVariant,
    role: ButtonGroupRole,
    appearance: ButtonVariant,
    tone: SemanticTone,
    size: ControlSize,
    selection: ButtonGroupSelection,
    selected: Vec<SharedString>,
    on_change: Option<SelectionChange>,
    overflow_label: Option<SharedString>,
    shape: ButtonShape,
    shapes: ButtonGroupConnectedShapes,
    width: ButtonGroupWidth,
    alignment: ContentArrangement,
    vertical_alignment: ButtonGroupVerticalAlignment,
    spacing: Option<Pixels>,
    expanded_ratio: f32,
    show_selected_checkmark: bool,
    sliding_indicator: bool,
    indicator_style: Option<ButtonGroupIndicatorStyle>,
    overflow_trigger: Option<(Pixels, TriggerContent)>,
    overflow_content: Option<Decoration>,
    overflow_open: Option<bool>,
    on_overflow_open_change: Option<ToggleChange>,
}

impl ButtonGroup {
    /// Creates a standard button group with an element `id`, accessible `label`, and `items`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = ButtonGroupItem>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            variant: ButtonGroupVariant::default(),
            role: ButtonGroupRole::default(),
            appearance: ButtonVariant::default(),
            tone: SemanticTone::Default,
            size: ControlSize::default(),
            selection: ButtonGroupSelection::default(),
            selected: Vec::new(),
            on_change: None,
            overflow_label: None,
            shape: ButtonShape::Round,
            shapes: ButtonGroupConnectedShapes::default(),
            width: ButtonGroupWidth::default(),
            alignment: ContentArrangement::default(),
            vertical_alignment: ButtonGroupVerticalAlignment::default(),
            spacing: None,
            expanded_ratio: 0.15,
            show_selected_checkmark: false,
            sliding_indicator: false,
            indicator_style: None,
            overflow_trigger: None,
            overflow_content: None,
            overflow_open: None,
            on_overflow_open_change: None,
        }
    }

    /// Creates a connected Material 3 Expressive button group.
    pub fn connected(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = ButtonGroupItem>,
    ) -> Self {
        Self::new(id, label, items).variant(ButtonGroupVariant::Connected)
    }

    /// Sets whether members are rendered as separate (`Standard`) or adjoining (`Connected`) buttons.
    pub fn variant(mut self, variant: ButtonGroupVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the accessibility [`ButtonGroupRole`] for the group container and its selectable members.
    pub fn role(mut self, role: ButtonGroupRole) -> Self {
        self.role = role;
        self
    }

    /// Sets the default [`ButtonVariant`] applied to group members.
    pub fn appearance(mut self, appearance: ButtonVariant) -> Self {
        self.appearance = appearance;
        self
    }

    /// Applies a default semantic tone across members and overflow menu items unless overridden per item.
    pub fn tone(mut self, tone: SemanticTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the [`ControlSize`] shared by all members and the overflow trigger.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Configures caller-controlled selection `mode` and the currently `selected` item IDs.
    pub fn selection(
        mut self,
        mode: ButtonGroupSelection,
        selected: impl IntoIterator<Item = SharedString>,
    ) -> Self {
        self.selection = mode;
        self.selected = selected.into_iter().collect();
        self
    }

    /// Registers a callback invoked with the next list of selected item IDs when selection changes.
    pub fn on_change(
        mut self,
        callback: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// Configures required single selection (`ButtonGroupSelection::SingleRequired`) and
    /// delivers the newly selected item ID directly.
    pub fn single_select(
        mut self,
        selected: impl Into<SharedString>,
        on_select: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.selection = ButtonGroupSelection::SingleRequired;
        self.selected = vec![selected.into()];
        self.on_change = Some(Rc::new(move |next, window, cx| {
            if let Some(id) = next.into_iter().next() {
                on_select(id, window, cx);
            }
        }));
        self
    }

    /// Configures deselectable single selection (`ButtonGroupSelection::Single`) and
    /// delivers the newly selected item ID, or `None` when the active option is cleared.
    pub fn single_optional_select(
        mut self,
        selected: Option<SharedString>,
        on_select: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.selection = ButtonGroupSelection::Single;
        self.selected = selected.into_iter().collect();
        self.on_change = Some(Rc::new(move |next, window, cx| {
            on_select(next.into_iter().next(), window, cx);
        }));
        self
    }

    /// Sets the accessible name for the overflow menu trigger button. Defaults to `"More actions"`.
    pub fn overflow_label(mut self, label: impl Into<SharedString>) -> Self {
        self.overflow_label = Some(label.into());
        self
    }

    /// Sets the base [`ButtonShape`] for standard button groups.
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }

    /// Overrides segment corner shapes for [`ButtonGroupVariant::Connected`].
    pub fn connected_shapes(mut self, shapes: ButtonGroupConnectedShapes) -> Self {
        self.shapes = shapes;
        self
    }

    /// Sets the horizontal sizing mode for the group row (`Fill` by default, or `FitContent`).
    pub fn width(mut self, width: ButtonGroupWidth) -> Self {
        self.width = width;
        self
    }

    /// Shows a leading `18dp` checkmark icon on selected segments in
    /// [`ButtonGroupVariant::Connected`] groups for classic Material 3
    /// `SegmentedButton` compatibility. Defaults to `false`.
    pub fn show_selected_checkmark(mut self, enabled: bool) -> Self {
        self.show_selected_checkmark = enabled;
        self
    }

    /// Enables or disables a continuous sliding active capsule indicator behind the selected
    /// segment in single-selection groups ([`ButtonGroupSelection::Single`] or
    /// [`ButtonGroupSelection::SingleRequired`]). Defaults to `false`.
    pub fn sliding_indicator(mut self, enabled: bool) -> Self {
        self.sliding_indicator = enabled;
        self
    }

    /// Configures the sliding active capsule indicator's appearance and motion, and enables
    /// [`Self::sliding_indicator`].
    pub fn indicator_style(mut self, style: ButtonGroupIndicatorStyle) -> Self {
        self.indicator_style = Some(style);
        self.sliding_indicator = true;
        self
    }

    /// Sets the horizontal arrangement of visible members within the group row.
    pub fn alignment(mut self, alignment: ContentArrangement) -> Self {
        self.alignment = alignment;
        self
    }

    /// Sets the default vertical cross-axis alignment of members within the group row.
    pub fn vertical_alignment(mut self, alignment: ButtonGroupVerticalAlignment) -> Self {
        self.vertical_alignment = alignment;
        self
    }

    /// Overrides the horizontal gap between members in logical pixels.
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = nonnegative(spacing);
        self
    }

    /// Sets the press-expansion width ratio for [`ButtonGroupVariant::Standard`] members. Defaults to `0.15`.
    pub fn expanded_ratio(mut self, ratio: f32) -> Self {
        self.expanded_ratio = if ratio.is_finite() {
            ratio.max(0.)
        } else {
            0.15
        };
        self
    }

    /// Supplies decorative content for the named overflow trigger.
    pub fn overflow_trigger<E: IntoElement>(
        mut self,
        width: Pixels,
        content: impl FnOnce(bool) -> E + 'static,
    ) -> Self {
        self.overflow_trigger = Some((
            width,
            Box::new(move |open| content(open).into_any_element()),
        ));
        self
    }

    /// Adds repeatable decorative content before the overflow rows.
    pub fn overflow_content<E: IntoElement>(mut self, content: impl Fn() -> E + 'static) -> Self {
        self.overflow_content = Some(Rc::new(move || content().into_any_element()));
        self
    }

    /// Supplies the caller-owned open value for the overflow menu.
    pub fn overflow_open(mut self, open: bool) -> Self {
        self.overflow_open = Some(open);
        self
    }

    /// Registers a callback invoked when the overflow menu requests to open or close.
    pub fn on_overflow_open_change(
        mut self,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_overflow_open_change = Some(Rc::new(on_change));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_and_single_select_shortcuts_configure_expected_fields() {
        let required = ButtonGroup::connected(
            "period",
            "Period",
            [
                ButtonGroupItem::new("day", "Day"),
                ButtonGroupItem::new("week", "Week"),
            ],
        )
        .single_select("week", |_, _, _| {});
        assert_eq!(required.variant, ButtonGroupVariant::Connected);
        assert_eq!(required.selection, ButtonGroupSelection::SingleRequired);
        assert_eq!(required.selected, vec![SharedString::from("week")]);
        assert!(required.on_change.is_some());

        let optional_selected = ButtonGroup::connected(
            "filter",
            "Filter",
            [
                ButtonGroupItem::new("open", "Open"),
                ButtonGroupItem::new("closed", "Closed"),
            ],
        )
        .single_optional_select(Some("open".into()), |_, _, _| {});
        assert_eq!(optional_selected.variant, ButtonGroupVariant::Connected);
        assert_eq!(optional_selected.selection, ButtonGroupSelection::Single);
        assert_eq!(optional_selected.selected, vec![SharedString::from("open")]);
        assert!(optional_selected.on_change.is_some());

        let optional_empty = ButtonGroup::connected("filter-empty", "Filter", [])
            .single_optional_select(None, |_, _, _| {});
        assert_eq!(optional_empty.selection, ButtonGroupSelection::Single);
        assert!(optional_empty.selected.is_empty());
        assert!(optional_empty.on_change.is_some());
        assert_eq!(optional_empty.role, ButtonGroupRole::Group);

        let tabs = ButtonGroup::connected("tabs", "Tabs", []).role(ButtonGroupRole::TabList);
        assert_eq!(tabs.role, ButtonGroupRole::TabList);

        let radios =
            ButtonGroup::connected("radios", "Radios", []).role(ButtonGroupRole::RadioGroup);
        assert_eq!(radios.role, ButtonGroupRole::RadioGroup);
    }

    #[test]
    fn width_and_sliding_indicator_builders_configure_expected_fields() {
        let default_group = ButtonGroup::new("default", "Default", []);
        assert_eq!(default_group.width, ButtonGroupWidth::Fill);
        assert!(!default_group.sliding_indicator);
        assert_eq!(default_group.indicator_style, None);

        let fit = ButtonGroup::connected("fit", "Fit", [])
            .width(ButtonGroupWidth::FitContent)
            .sliding_indicator(true);
        assert_eq!(fit.width, ButtonGroupWidth::FitContent);
        assert!(fit.sliding_indicator);
        assert_eq!(fit.indicator_style, None);

        let style = ButtonGroupIndicatorStyle {
            color: Some(gpui::hsla(0.5, 0.5, 0.5, 1.0)),
            shape: Some(gpui_material_theme::CornerRole::Medium.shape()),
            inset: gpui::px(2.),
            motion: Some(MotionSpec::Instant),
        };
        let styled = ButtonGroup::connected("styled", "Styled", []).indicator_style(style);
        assert!(styled.sliding_indicator);
        assert_eq!(styled.indicator_style, Some(style));

        let disabled_after_style = styled.sliding_indicator(false);
        assert!(!disabled_after_style.sliding_indicator);
        assert_eq!(disabled_after_style.indicator_style, Some(style));

        assert_eq!(
            ButtonGroupIndicatorStyle::default(),
            ButtonGroupIndicatorStyle {
                color: None,
                shape: None,
                inset: gpui::px(0.),
                motion: None,
            }
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn connected_show_selected_checkmark_and_standard_default_8dp_spacing(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{
            AppContext as _, Context, ParentElement as _, Render, Styled as _, VisualTestContext,
            div, px,
        };
        use gpui_base::test_support::find;
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        struct GroupHost;

        impl Render for GroupHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .w(px(640.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        ButtonGroup::connected(
                            "seg",
                            "View mode",
                            [
                                ButtonGroupItem::new("day", "Day"),
                                ButtonGroupItem::new("week", "Week"),
                            ],
                        )
                        .single_select("day", |_, _, _| {})
                        .show_selected_checkmark(true),
                    )
                    .child(
                        ButtonGroup::new(
                            "std",
                            "Standard actions",
                            [
                                ButtonGroupItem::new("a", "One"),
                                ButtonGroupItem::new("b", "Two"),
                            ],
                        )
                        .width(ButtonGroupWidth::FitContent),
                    )
            }
        }

        let draw = |cx: &mut VisualTestContext| {
            for _ in 0..2 {
                cx.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                });
                cx.run_until_parked();
            }
        };

        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            gpui_material_components::init_components(cx);
        });
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|_| GroupHost);
            gpui_base::Root::new(view, window, cx)
        });
        draw(cx);

        cx.update(|window, _| {
            let check_day: ElementId = (
                ElementId::from((ElementId::from("seg"), "selected-checkmark")),
                SharedString::from("day"),
            )
                .into();
            let check_week: ElementId = (
                ElementId::from((ElementId::from("seg"), "selected-checkmark")),
                SharedString::from("week"),
            )
                .into();
            assert!(
                find(window, &[], &check_day).is_some(),
                "selected connected segment should render leading checkmark"
            );
            assert!(
                find(window, &[], &check_week).is_none(),
                "unselected connected segment must not render leading checkmark"
            );

            let first: ElementId = (ElementId::from("std"), SharedString::from("a")).into();
            let second: ElementId = (ElementId::from("std"), SharedString::from("b")).into();
            let b1 = find(window, &[], &first)
                .expect("first standard item")
                .bounds();
            let b2 = find(window, &[], &second)
                .expect("second standard item")
                .bounds();
            assert_eq!(
                b2.left() - b1.right(),
                px(8.),
                "standard ButtonGroup default spacing should be M3E 8dp"
            );
        });
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn sliding_indicator_hides_capsule_for_disabled_selected_item(cx: &mut gpui::TestAppContext) {
        use gpui::{
            AppContext as _, Context, ParentElement as _, Render, Styled as _, VisualTestContext,
            div, px,
        };
        use gpui_material_foundation::{MaterialRoot, color, test::painted_quads};
        use gpui_material_theme::{ColorRole, MaterialTheme};

        struct DisabledHost;

        impl Render for DisabledHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(400.)).child(
                    ButtonGroup::connected(
                        "disabled-slide",
                        "Disabled selection",
                        [
                            ButtonGroupItem::new("a", "Alpha").disabled(true),
                            ButtonGroupItem::new("b", "Beta"),
                        ],
                    )
                    .appearance(ButtonVariant::Filled)
                    .sliding_indicator(true)
                    .single_select("a", |_, _, _| {}),
                )
            }
        }

        let draw = |cx: &mut VisualTestContext| {
            for _ in 0..3 {
                cx.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                });
                cx.run_until_parked();
            }
        };

        let theme = MaterialTheme::default();
        let primary = color(theme.colors.color(ColorRole::Primary));
        cx.update(|cx| {
            MaterialRoot::init(theme, cx);
            gpui_material_components::init_components(cx);
        });
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|_| DisabledHost);
            gpui_base::Root::new(view, window, cx)
        });
        draw(cx);

        cx.update(|window, _| {
            let quads = painted_quads(window);
            assert!(
                !quads.iter().any(|q| q.background == primary.into()),
                "disabled selected segment must not paint an enabled Primary sliding capsule underneath its disabled container"
            );
        });
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn sliding_indicator_foreground_crossfades_smoothly_and_snaps_under_reduce_motion(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::{cell::Cell, time::Duration};

        use gpui::{
            AppContext as _, Context, ParentElement as _, Render, Styled as _, VisualTestContext,
            canvas, div, px,
        };
        use gpui_material_foundation::{MaterialRoot, color, mix_color};
        use gpui_material_theme::{ColorRole, MaterialTheme};

        struct CrossfadeHost {
            selected: SharedString,
            a_fg: Rc<Cell<Hsla>>,
            b_fg: Rc<Cell<Hsla>>,
        }

        impl Render for CrossfadeHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let probe = |slot: Rc<Cell<Hsla>>| {
                    move || {
                        let slot = slot.clone();
                        canvas(
                            |_, _, _| (),
                            move |_, (), window, _| {
                                slot.set(window.text_style().color);
                            },
                        )
                        .size_full()
                    }
                };
                div().w(px(400.)).child(
                    ButtonGroup::connected(
                        "fg-slide",
                        "Foreground crossfade",
                        [
                            ButtonGroupItem::new("a", "Alpha")
                                .content(px(90.), probe(self.a_fg.clone())),
                            ButtonGroupItem::new("b", "Beta")
                                .content(px(90.), probe(self.b_fg.clone())),
                        ],
                    )
                    .appearance(ButtonVariant::Filled)
                    .sliding_indicator(true)
                    .single_select(self.selected.clone(), |_, _, _| {}),
                )
            }
        }

        let draw = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            });
            cx.run_until_parked();
        };

        let theme = MaterialTheme::default();
        let on_primary = color(theme.colors.color(ColorRole::OnPrimary));
        let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));
        let a_fg = Rc::new(Cell::new(gpui::transparent_black()));
        let b_fg = Rc::new(Cell::new(gpui::transparent_black()));

        cx.update(|cx| {
            MaterialRoot::init(theme, cx);
            gpui_material_components::init_components(cx);
            cx.set_reduce_motion(false);
        });
        let a_slot = a_fg.clone();
        let b_slot = b_fg.clone();
        let mut view_handle = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|_| CrossfadeHost {
                selected: "a".into(),
                a_fg: a_slot,
                b_fg: b_slot,
            });
            view_handle = Some(view.clone());
            gpui_base::Root::new(view, window, cx)
        });
        let view = view_handle.expect("host view created");
        draw(cx);
        draw(cx);
        assert_eq!(a_fg.get(), on_primary);
        assert_eq!(b_fg.get(), on_surface_variant);

        // Switch selection from `a` to `b` with motion enabled -> intermediate blended colors.
        cx.update(|_, cx| {
            view.update(cx, |this, cx| {
                this.selected = "b".into();
                cx.notify();
            });
        });
        draw(cx);
        let mut saw_intermediate = false;
        for _ in 0..8 {
            cx.executor().advance_clock(Duration::from_millis(20));
            draw(cx);
            let a_now = a_fg.get();
            let b_now = b_fg.get();
            if a_now != on_primary
                && a_now != on_surface_variant
                && b_now != on_primary
                && b_now != on_surface_variant
            {
                saw_intermediate = true;
                break;
            }
        }
        assert!(
            saw_intermediate,
            "sliding_indicator should smoothly crossfade foreground ink instead of snapping"
        );

        // Let animation settle on `b`.
        cx.executor().advance_clock(Duration::from_millis(500));
        draw(cx);
        assert_eq!(a_fg.get(), mix_color(on_surface_variant, on_primary, 0.0));
        assert_eq!(b_fg.get(), mix_color(on_surface_variant, on_primary, 1.0));

        // Under reduced motion, switching `b` -> `a` snaps on the very next frame.
        cx.update(|_, cx| {
            cx.set_reduce_motion(true);
            view.update(cx, |this, cx| {
                this.selected = "a".into();
                cx.notify();
            });
        });
        draw(cx);
        assert_eq!(a_fg.get(), on_primary);
        assert_eq!(b_fg.get(), on_surface_variant);
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn sliding_indicator_custom_shape_inset_and_checkmark_render_and_hover_cleanly(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::time::Duration;

        use gpui::{
            AppContext as _, Context, MouseMoveEvent, ParentElement as _, Render, Styled as _,
            VisualTestContext, div, px,
        };
        use gpui_base::test_support::find;
        use gpui_material_foundation::{MaterialRoot, color, test::painted_quads};
        use gpui_material_theme::{ColorRole, CornerRole, MaterialTheme};

        struct ShapeInsetHost {
            selected: SharedString,
        }

        impl Render for ShapeInsetHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .w(px(460.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        ButtonGroup::connected(
                            "inset-slide",
                            "Inset sliding",
                            [
                                ButtonGroupItem::new("a", "Alpha"),
                                ButtonGroupItem::new("b", "Beta"),
                            ],
                        )
                        .appearance(ButtonVariant::Elevated)
                        .show_selected_checkmark(true)
                        .indicator_style(ButtonGroupIndicatorStyle {
                            shape: Some(CornerRole::Medium.shape()),
                            inset: px(4.),
                            ..Default::default()
                        })
                        .single_select(self.selected.clone(), |_, _, _| {}),
                    )
                    .child(
                        ButtonGroup::new(
                            "std-slide",
                            "Standard sliding",
                            [
                                ButtonGroupItem::new("x", "One"),
                                ButtonGroupItem::new("y", "Two"),
                            ],
                        )
                        .appearance(ButtonVariant::Elevated)
                        .sliding_indicator(true)
                        .single_select("x", |_, _, _| {}),
                    )
            }
        }

        let draw = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            });
            cx.run_until_parked();
        };

        let theme = MaterialTheme::default();
        let primary = color(theme.colors.color(ColorRole::Primary));
        cx.update(|cx| {
            MaterialRoot::init(theme, cx);
            gpui_material_components::init_components(cx);
            cx.set_reduce_motion(false);
        });
        let mut view_handle = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|_| ShapeInsetHost {
                selected: "a".into(),
            });
            view_handle = Some(view.clone());
            gpui_base::Root::new(view, window, cx)
        });
        let view = view_handle.expect("host view created");
        draw(cx);
        draw(cx);

        // Hover over active segment `a` and unselected segment `b` while settled and while sliding.
        let (a_center, b_center) = cx.update(|window, _| {
            let a_id: ElementId = (ElementId::from("inset-slide"), SharedString::from("a")).into();
            let b_id: ElementId = (ElementId::from("inset-slide"), SharedString::from("b")).into();
            let a = find(window, &[], &a_id).expect("segment a").bounds();
            let b = find(window, &[], &b_id).expect("segment b").bounds();
            let check_a: ElementId = (
                ElementId::from((ElementId::from("inset-slide"), "selected-checkmark")),
                SharedString::from("a"),
            )
                .into();
            assert!(
                find(window, &[], &check_a).is_some(),
                "selected segment with sliding_indicator and show_selected_checkmark renders checkmark"
            );
            assert!(
                painted_quads(window)
                    .iter()
                    .any(|q| q.background == primary.into()),
                "Elevated sliding indicator should paint Primary capsule"
            );
            (a.center(), b.center())
        });

        cx.simulate_event(MouseMoveEvent {
            position: a_center,
            pressed_button: None,
            modifiers: Default::default(),
        });
        draw(cx);

        // Trigger slide to `b` while hovering `b` — exercises suppress_state_layer during slide.
        cx.simulate_event(MouseMoveEvent {
            position: b_center,
            pressed_button: None,
            modifiers: Default::default(),
        });
        cx.update(|_, cx| {
            view.update(cx, |this, cx| {
                this.selected = "b".into();
                cx.notify();
            });
        });
        draw(cx);
        cx.executor().advance_clock(Duration::from_millis(40));
        draw(cx);
        cx.executor().advance_clock(Duration::from_millis(500));
        draw(cx);
    }
}
