use gpui::{
    AnyElement, App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, Size, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_material_foundation::current_material_theme;
use gpui_material_theme::{Direction, WidthClass};

use super::{AdaptivePane, AdaptivePaneLayout, AdaptivePaneState, PaneAdaptStrategy, PaneRole};

/// Which pane is visible in a single-pane [`ListDetail`] layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListDetailPane {
    /// Show the master list pane.
    #[default]
    List,
    /// Show the detail pane.
    Detail,
}

/// Shows a list or detail at compact and medium widths, and both at expanded
/// widths. The owner retains pane entities and scroll handles, selects the
/// narrow pane and supplies the back command.
#[derive(IntoElement)]
pub struct ListDetail {
    id: ElementId,
    list: Option<AnyElement>,
    detail: AnyElement,
    width: Pixels,
    active: ListDetailPane,
    list_width: Pixels,
}

impl ListDetail {
    /// Creates a list-detail layout for the given available width, list pane, and detail pane.
    pub fn new(
        id: impl Into<ElementId>,
        width: Pixels,
        list: impl IntoElement,
        detail: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            list: Some(list.into_any_element()),
            detail: detail.into_any_element(),
            width,
            active: ListDetailPane::List,
            list_width: px(360.),
        }
    }

    /// Creates the adaptive three-role form with the list at logical start.
    pub fn adaptive(
        id: impl Into<ElementId>,
        viewport: Size<Pixels>,
        state: &Entity<AdaptivePaneState>,
        list: AdaptivePane,
        detail: AdaptivePane,
    ) -> AdaptivePaneLayout {
        AdaptivePaneLayout::new(id, viewport, state)
            .order([PaneRole::Secondary, PaneRole::Primary, PaneRole::Tertiary])
            .pane(PaneRole::Secondary, list)
            .pane(PaneRole::Primary, detail)
    }

    /// Shows detail full-width when the app has hidden its list.
    pub fn detail_only(mut self, detail_only: bool) -> Self {
        if detail_only {
            self.list = None;
            self.active = ListDetailPane::Detail;
        }
        self
    }

    /// Selects which pane is displayed when the layout is in single-pane mode (default [`ListDetailPane::List`]).
    pub fn active_pane(mut self, pane: ListDetailPane) -> Self {
        self.active = pane;
        self
    }

    /// Sets the preferred width of the list pane in two-pane mode (default 360 px, capped at half the available width).
    pub fn list_width(mut self, width: Pixels) -> Self {
        self.list_width = width.max(px(0.));
        self
    }

    /// Returns whether `width` falls in a single-pane breakpoint (`Compact` or `Medium`).
    pub fn is_single_pane(width: Pixels) -> bool {
        matches!(
            WidthClass::from_width(width.into()),
            WidthClass::Compact | WidthClass::Medium
        )
    }
}

impl RenderOnce for ListDetail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let single = Self::is_single_pane(self.width);
        let rtl = current_material_theme(window, cx).layout.direction == Direction::Rtl;
        let show_detail = !single || self.active == ListDetailPane::Detail || self.list.is_none();
        let list = self.list.filter(|_| !single || !show_detail);
        let root_id = self.id.clone();
        div()
            .id(self.id)
            .test_support()
            .size_full()
            .flex()
            .gap(px(if single { 0. } else { 24. }))
            .when(rtl, Styled::flex_row_reverse)
            .children(list.map(|list| {
                div()
                    .id((root_id.clone(), "list-pane"))
                    .test_support()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when_else(single, Styled::flex_1, |pane| {
                        pane.w(self.list_width.min(self.width / 2.)).flex_none()
                    })
                    .child(list)
            }))
            .children(show_detail.then(|| {
                div()
                    .id((root_id, "detail-pane"))
                    .test_support()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .child(self.detail)
            }))
    }
}

/// A main workspace with an optional trailing support pane. In single-pane
/// mode the caller can show the supporting pane as a full-width view.
#[derive(IntoElement)]
pub struct SupportingPane {
    id: ElementId,
    primary: AnyElement,
    supporting: AnyElement,
    width: Pixels,
    show_support: bool,
}

impl SupportingPane {
    /// Creates a supporting-pane layout for the given available width, primary pane, and supporting pane.
    pub fn new(
        id: impl Into<ElementId>,
        width: Pixels,
        primary: impl IntoElement,
        supporting: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            primary: primary.into_any_element(),
            supporting: supporting.into_any_element(),
            width,
            show_support: false,
        }
    }

    /// Creates the adaptive form with a workspace and a supporting pane that
    /// reflows underneath it when the directive allows a tall single column.
    pub fn adaptive(
        id: impl Into<ElementId>,
        viewport: Size<Pixels>,
        state: &Entity<AdaptivePaneState>,
        primary: AdaptivePane,
        supporting: AdaptivePane,
    ) -> AdaptivePaneLayout {
        let supporting = if supporting.has_adaptation() {
            supporting
        } else {
            supporting.adapt(PaneAdaptStrategy::Reflow(PaneRole::Primary))
        };
        AdaptivePaneLayout::new(id, viewport, state)
            .pane(PaneRole::Primary, primary)
            .pane(PaneRole::Secondary, supporting)
    }

    /// Controls whether the supporting pane is shown full-width in single-pane mode (default `false`).
    pub fn show_support(mut self, show_support: bool) -> Self {
        self.show_support = show_support;
        self
    }
}

impl RenderOnce for SupportingPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = current_material_theme(window, cx).layout.direction == Direction::Rtl;
        let single = ListDetail::is_single_pane(self.width);
        let root_id = self.id.clone();
        div()
            .id(self.id)
            .test_support()
            .size_full()
            .flex()
            .gap(px(if single { 0. } else { 24. }))
            .when(rtl, Styled::flex_row_reverse)
            .children((!single || !self.show_support).then(|| {
                div()
                    .id((root_id.clone(), "primary-pane"))
                    .test_support()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .child(self.primary)
            }))
            .children((!single || self.show_support).then(|| {
                div()
                    .id((root_id, "supporting-pane"))
                    .test_support()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when_else(single, Styled::flex_1, |pane| {
                        pane.w((self.width / 3.).min(px(360.))).flex_none()
                    })
                    .child(self.supporting)
            }))
    }
}

/// An ordered, vertically scrolling feed. Supply the same scroll handle when
/// the number of columns changes. Cards are placed in reading order.
#[derive(IntoElement)]
pub struct Feed {
    id: ElementId,
    width: Pixels,
    scroll: gpui::ScrollHandle,
    cards: Vec<AnyElement>,
    accessible_label: Option<SharedString>,
}

impl Feed {
    /// Creates a responsive multi-column feed bound to the caller's scroll handle.
    pub fn new(id: impl Into<ElementId>, width: Pixels, scroll: &gpui::ScrollHandle) -> Self {
        Self {
            id: id.into(),
            width,
            scroll: scroll.clone(),
            cards: Vec::new(),
            accessible_label: None,
        }
    }

    /// Names the feed container (`Role::List`) for assistive technology.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Returns the number of columns used for `width` according to Material width classes.
    pub fn columns(width: Pixels) -> usize {
        match WidthClass::from_width(width.into()) {
            WidthClass::Compact => 1,
            WidthClass::Medium => 2,
            WidthClass::Expanded => 3,
            WidthClass::Large | WidthClass::ExtraLarge => 4,
        }
    }
}

impl ParentElement for Feed {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.cards.extend(elements);
    }
}

impl RenderOnce for Feed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let columns = Self::columns(self.width);
        let rtl = current_material_theme(window, cx).layout.direction == Direction::Rtl;
        let state = window.use_keyed_state((self.id.clone(), "feed-columns"), cx, |_, _| columns);
        state.update(cx, |previous, _| {
            if *previous != columns && !self.cards.is_empty() {
                let first_card = (self.scroll.top_item() * *previous).min(self.cards.len() - 1);
                self.scroll.scroll_to_top_of_item(first_card / columns);
            }
            *previous = columns;
        });
        let mut cards = self.cards.into_iter();
        let rows = std::iter::from_fn(move || {
            let card = cards.next()?;
            let row = std::iter::once(card).chain(cards.by_ref().take(columns - 1));
            let mut len = 0;
            let mut line = div()
                .flex()
                .flex_none()
                .gap(px(16.))
                .when(rtl, Styled::flex_row_reverse)
                .children(row.map(|card| {
                    len += 1;
                    div().flex_1().min_w_0().child(card)
                }));
            line.extend((len..columns).map(|_| div().flex_1().min_w_0().into_any_element()));
            Some(line)
        });
        let scrollbar_id = (self.id.clone(), "scrollbar");
        div()
            .relative()
            .flex_1()
            .w_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                gpui_material_foundation::isolated_scroll(self.id, &self.scroll)
                    .test_support()
                    .role(Role::List)
                    .when_some(self.accessible_label, |feed, label| feed.aria_label(label))
                    .flex_1()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .p(px(16.))
                    .children(rows),
            )
            .child(crate::Scrollbar::vertical(scrollbar_id, &self.scroll))
    }
}
