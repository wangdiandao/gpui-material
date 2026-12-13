mod render;

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, Hsla, IntoElement, Pixels, SharedString,
    Window, px,
};
use gpui_material_foundation::InteractionSource;
use gpui_material_theme::LogicalEdges;

pub(super) type ExpandedChangeHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

/// Expansion policy for [`Accordion`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AccordionMode {
    /// At most one item can be expanded at a time; activating the open item collapses it.
    #[default]
    Single,
    /// Exactly one item remains expanded; activating the currently open item is ignored.
    SingleRequired,
    /// Any number of items can be expanded independently.
    Multiple,
}

/// Visual grouping treatment for [`Accordion`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AccordionVariant {
    /// Contiguous surface container with horizontal dividers between items.
    #[default]
    Standard,
    /// Material 3 Expressive segmented surfaces with grouped outer/inner corners and a 2 dp gap.
    Segmented,
}

/// Per-instance color overrides for [`Accordion`]. Omitted fields use the window theme.
#[derive(Clone, Copy, Debug, Default)]
pub struct AccordionColors {
    /// Surface container color for collapsed items (and the standard outer container).
    pub container: Option<Hsla>,
    /// Optional container color override for expanded items.
    pub expanded_container: Option<Hsla>,
    /// Foreground color for item titles.
    pub title: Option<Hsla>,
    /// Foreground color for optional item supporting text.
    pub supporting: Option<Hsla>,
    /// Foreground color for leading, trailing, and chevron icons.
    pub icon: Option<Hsla>,
    /// Perimeter border color when [`Accordion::bordered`] is enabled.
    pub border: Option<Hsla>,
    /// Divider color between items and between headers and panels.
    pub divider: Option<Hsla>,
    /// Title color when disabled.
    pub disabled_title: Option<Hsla>,
    /// Icon color when disabled.
    pub disabled_icon: Option<Hsla>,
}

/// One controlled section inside an [`Accordion`].
pub struct AccordionItem {
    pub(super) id: SharedString,
    pub(super) title: SharedString,
    pub(super) supporting: Option<SharedString>,
    pub(super) leading: Option<AnyElement>,
    pub(super) trailing: Option<AnyElement>,
    pub(super) header_content: Option<AnyElement>,
    pub(super) content: Option<AnyElement>,
    pub(super) disabled: bool,
    pub(super) keep_mounted: bool,
    pub(super) heading_level: usize,
    pub(super) focus: Option<FocusHandle>,
    pub(super) interaction_source: Option<Entity<InteractionSource>>,
}

impl AccordionItem {
    /// Creates an accordion section with a stable `id` and accessible `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            supporting: None,
            leading: None,
            trailing: None,
            header_content: None,
            content: None,
            disabled: false,
            keep_mounted: false,
            heading_level: 3,
            focus: None,
            interaction_source: None,
        }
    }

    /// Sets optional supporting text displayed beneath the item title.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// Places a decorative leading icon or element at the logical start of the header.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Places a decorative trailing element before the disclosure chevron.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Replaces the visible header title block while preserving `title` as the accessible name.
    pub fn header_content(mut self, element: impl IntoElement) -> Self {
        self.header_content = Some(element.into_any_element());
        self
    }

    /// Sets the panel body displayed while this item is expanded.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Disables this item's trigger and skips it during roving keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keeps the panel mounted in the element tree while collapsed.
    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Sets the heading accessibility level (defaults to `3`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.max(1);
        self
    }

    /// Attaches a caller-owned [`FocusHandle`] to this item's trigger.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Observes this trigger's interaction state under `ElementId::from((accordion_id, item_id))`.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

/// Material 3 controlled single- or multi-expand accordion wrapping `gpui_base::Accordion`.
#[derive(IntoElement)]
pub struct Accordion {
    pub(super) id: ElementId,
    pub(super) items: Vec<AccordionItem>,
    pub(super) accessible_label: Option<SharedString>,
    pub(super) mode: AccordionMode,
    pub(super) variant: AccordionVariant,
    pub(super) expanded: Vec<SharedString>,
    pub(super) on_change: Option<ExpandedChangeHandler>,
    pub(super) disabled: bool,
    pub(super) bordered: bool,
    pub(super) spacing: Option<Pixels>,
    pub(super) content_padding: LogicalEdges,
    pub(super) colors: AccordionColors,
}

impl Accordion {
    /// Creates an accordion container from an ordered collection of [`AccordionItem`] entries.
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().collect(),
            accessible_label: None,
            mode: AccordionMode::Single,
            variant: AccordionVariant::Standard,
            expanded: Vec::new(),
            on_change: None,
            disabled: false,
            bordered: true,
            spacing: None,
            content_padding: LogicalEdges::all(16.),
            colors: AccordionColors::default(),
        }
    }

    /// Sets an optional accessible label on the `Role::Group` accordion root.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Sets the expansion mode (`Single`, `SingleRequired`, or `Multiple`).
    pub fn mode(mut self, mode: AccordionMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the visual variant (`Standard` or `Segmented`).
    pub fn variant(mut self, variant: AccordionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the controlled list of currently expanded item IDs.
    pub fn expanded<I, S>(mut self, ids: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.expanded = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Sets a single controlled expanded item ID (convenience for `Single`/`SingleRequired` modes).
    pub fn expanded_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.expanded = id.into_iter().map(Into::into).collect();
        self
    }

    /// Handles requested updates to the controlled expanded item IDs.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Convenience callback for single-expand modes reporting the requested active item ID.
    pub fn on_single_change(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        if self.mode == AccordionMode::Multiple {
            self.mode = AccordionMode::Single;
        }
        self.on_change = Some(Rc::new(move |ids, window, cx| {
            handler(ids.into_iter().next(), window, cx);
        }));
        self
    }

    /// Disables all items in the accordion (combined with per-item [`AccordionItem::disabled`]).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws a 1 px `OutlineVariant` border on the accordion surface(s) (defaults to `true`).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Overrides vertical spacing between items in [`AccordionVariant::Segmented`] (defaults to 2 dp).
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        if f32::from(spacing).is_finite() {
            self.spacing = Some(spacing.max(px(0.)));
        }
        self
    }

    /// Sets logical inner padding for expanded item panels (defaults to 16 dp on all sides).
    pub fn content_padding(mut self, padding: LogicalEdges) -> Self {
        self.content_padding = padding;
        self
    }

    /// Overrides container, title, supporting text, icon, border, and divider colors.
    pub fn colors(mut self, colors: AccordionColors) -> Self {
        self.colors = colors;
        self
    }
}

pub(super) fn next_expanded_ids(
    mode: AccordionMode,
    current: &[SharedString],
    item_order: &[SharedString],
    toggled: &SharedString,
) -> Option<Vec<SharedString>> {
    let is_open = current.iter().any(|id| id == toggled);
    match mode {
        AccordionMode::Single => Some(if is_open {
            Vec::new()
        } else {
            vec![toggled.clone()]
        }),
        AccordionMode::SingleRequired => {
            if is_open {
                None
            } else {
                Some(vec![toggled.clone()])
            }
        }
        AccordionMode::Multiple => {
            let mut next = Vec::with_capacity(current.len() + 1);
            for id in item_order {
                let currently_open = current.iter().any(|open| open == id);
                let should_be_open = if id == toggled {
                    !currently_open
                } else {
                    currently_open
                };
                if should_be_open {
                    next.push(id.clone());
                }
            }
            Some(next)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<SharedString> {
        list.iter().map(|s| SharedString::from(*s)).collect()
    }

    #[test]
    fn single_mode_switches_and_collapses_active_item() {
        let order = ids(&["a", "b", "c"]);
        assert_eq!(
            next_expanded_ids(AccordionMode::Single, &[], &order, &"b".into()),
            Some(ids(&["b"]))
        );
        assert_eq!(
            next_expanded_ids(AccordionMode::Single, &ids(&["b"]), &order, &"c".into()),
            Some(ids(&["c"]))
        );
        assert_eq!(
            next_expanded_ids(AccordionMode::Single, &ids(&["c"]), &order, &"c".into()),
            Some(Vec::new())
        );
    }

    #[test]
    fn single_required_mode_keeps_active_item_open() {
        let order = ids(&["a", "b"]);
        assert_eq!(
            next_expanded_ids(
                AccordionMode::SingleRequired,
                &ids(&["a"]),
                &order,
                &"a".into()
            ),
            None
        );
        assert_eq!(
            next_expanded_ids(
                AccordionMode::SingleRequired,
                &ids(&["a"]),
                &order,
                &"b".into()
            ),
            Some(ids(&["b"]))
        );
    }

    #[test]
    fn multiple_mode_toggles_items_preserving_accordion_order() {
        let order = ids(&["a", "b", "c"]);
        assert_eq!(
            next_expanded_ids(AccordionMode::Multiple, &ids(&["c"]), &order, &"a".into()),
            Some(ids(&["a", "c"]))
        );
        assert_eq!(
            next_expanded_ids(
                AccordionMode::Multiple,
                &ids(&["a", "c"]),
                &order,
                &"c".into()
            ),
            Some(ids(&["a"]))
        );
    }
}
