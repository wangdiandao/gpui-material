use std::{collections::HashMap, time::Duration};

use gpui::{
    App, AppContext, Context, ElementId, Entity, EntityInputHandler, EventEmitter, FocusHandle,
    Focusable, ListAlignment, ListState, SharedString, Subscription, Window, px,
};
use gpui_material_components::{IconName, TextFieldEvent, TextFieldState};
use gpui_material_foundation::RetargetTransition;
use gpui_material_theme::CubicBezier;

mod presentation;
mod scroll;

pub use presentation::{
    SearchBar, SearchMotion, SearchPopupOptions, SearchScrim, SearchStyle, SearchView,
    SearchViewVariant, SearchWindowOptions,
};
pub use scroll::SearchScrollState;

/// Identifies one committed query. Complete requests through [SearchState::complete].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchRequest {
    revision: u64,
    query: SharedString,
}

impl SearchRequest {
    /// Returns the query string associated with this search request.
    pub fn query(&self) -> &SharedString {
        &self.query
    }
}

/// A result row whose ID remains stable when results reorder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchResult {
    id: ElementId,
    label: SharedString,
    supporting: Option<SharedString>,
    group: Option<SharedString>,
    icon: Option<IconName>,
}

impl SearchResult {
    /// Creates a search result with a stable element `id` and primary `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            supporting: None,
            group: None,
            icon: None,
        }
    }

    /// Sets secondary supporting text displayed beneath the primary label.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// Groups consecutive rows under this heading.
    pub fn group(mut self, heading: impl Into<SharedString>) -> Self {
        self.group = Some(heading.into());
        self
    }

    /// Sets an optional leading icon for this result row.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Returns the group heading assigned to this result, if any.
    pub fn group_label(&self) -> Option<&SharedString> {
        self.group.as_ref()
    }

    /// Returns the stable element identifier of this result row.
    pub fn id(&self) -> &ElementId {
        &self.id
    }

    /// Returns the primary display label of this result row.
    pub fn label(&self) -> &SharedString {
        &self.label
    }
}

/// Result from the application's search provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchOutcome {
    /// Search completed with the supplied ordered list of results (possibly empty).
    Results(Vec<SearchResult>),
    /// Search failed with a localized error message shown in an alert status region.
    Error(SharedString),
}

/// Search providers subscribe to requests. Submissions and result selection
/// are separate commands and the application owns their consequences.
#[derive(Clone, Debug)]
pub enum SearchEvent {
    /// Emitted when the non-empty query changes and needs asynchronous resolution.
    Request(SearchRequest),
    /// Emitted when the user presses Enter with a non-empty query.
    Submit(SharedString),
    /// Emitted when the user activates a [`SearchResult`] row.
    Select(SearchResult),
}

enum Results {
    Idle,
    Loading,
    Ready(SearchOutcome),
}

struct SearchResponse {
    revision: u64,
    pending: Option<SearchRequest>,
    results: Results,
}

impl Default for SearchResponse {
    fn default() -> Self {
        Self {
            revision: 0,
            pending: None,
            results: Results::Idle,
        }
    }
}

impl SearchResponse {
    fn begin(&mut self, query: SharedString) -> Option<SearchRequest> {
        self.revision = self
            .revision
            .checked_add(1)
            .expect("search revision exhausted");
        self.pending = (!query.trim().is_empty()).then_some(SearchRequest {
            revision: self.revision,
            query,
        });
        self.results = if self.pending.is_some() {
            Results::Loading
        } else {
            Results::Idle
        };
        self.pending.clone()
    }

    fn finish(&mut self, request: &SearchRequest, outcome: SearchOutcome) -> bool {
        if self.pending.as_ref() != Some(request) {
            return false;
        }
        self.pending = None;
        self.results = Results::Ready(outcome);
        true
    }
}

/// Expansion endpoint of a [`SearchState`] presentation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SearchValue {
    /// Search view is dismissed and only the collapsed trigger is visible.
    #[default]
    Collapsed,
    /// Search view is presented and ready for query editing and result selection.
    Expanded,
}

impl SearchValue {
    fn progress(self) -> f32 {
        match self {
            Self::Collapsed => 0.,
            Self::Expanded => 1.,
        }
    }
}

/// Retains editing, IME, result and focus state while the search view expands.
/// The application performs asynchronous work and owns resulting navigation.
pub struct SearchState {
    input: Entity<TextFieldState>,
    trigger: FocusHandle,
    scope: FocusHandle,
    results_scope: FocusHandle,
    restore: Option<FocusHandle>,
    scroll: ListState,
    result_focus: HashMap<ElementId, FocusHandle>,
    active_result: Option<ElementId>,
    result_layout: Option<(gpui_material_theme::Typography, gpui::Pixels, u64)>,
    query: SharedString,
    response: SearchResponse,
    target: SearchValue,
    progress: f32,
    animation: RetargetTransition,
    last_sampled: Option<gpui_material_foundation::Instant>,
    _input: Subscription,
}

impl EventEmitter<SearchEvent> for SearchState {}

impl SearchState {
    /// Creates a collapsed search state with an owned [`TextFieldState`] editor.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextFieldState::new(window, cx));
        Self::with_editor(&input, window, cx)
    }

    /// Uses an editor created for this window while retaining the search provider contract.
    pub fn with_editor(
        input: &Entity<TextFieldState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscription = cx.subscribe_in(input, window, |state, input, event, window, cx| {
            if !state.is_open()
                || !matches!(
                    event,
                    TextFieldEvent::Change
                        | TextFieldEvent::PressEnter {
                            secondary: false,
                            shift: false
                        }
                )
            {
                return;
            }
            if input.update(cx, |input, cx| {
                input.marked_text_range(window, cx).is_some()
            }) {
                return;
            }
            let query = input.read(cx).value();
            state.update_query(query.clone(), cx);
            if matches!(event, TextFieldEvent::PressEnter { .. }) && !query.trim().is_empty() {
                cx.emit(SearchEvent::Submit(query));
            }
        });
        Self {
            input: input.clone(),
            trigger: cx.focus_handle(),
            scope: cx.focus_handle(),
            results_scope: cx.focus_handle().tab_stop(false),
            restore: None,
            scroll: ListState::new(0, ListAlignment::Top, px(100.)),
            result_focus: HashMap::new(),
            active_result: None,
            result_layout: None,
            query: "".into(),
            response: SearchResponse::default(),
            target: SearchValue::Collapsed,
            progress: 0.,
            animation: RetargetTransition::settled(0.),
            last_sampled: None,
            _input: subscription,
        }
    }

    /// Returns the latest committed query text.
    pub fn query(&self) -> &SharedString {
        &self.query
    }

    /// Returns `true` when the target state is [`SearchValue::Expanded`].
    pub fn is_open(&self) -> bool {
        self.target == SearchValue::Expanded
    }

    /// Returns the currently displayed state derived from [`Self::progress`].
    pub fn current_value(&self) -> SearchValue {
        if self.progress <= 0.02 {
            SearchValue::Collapsed
        } else {
            SearchValue::Expanded
        }
    }

    /// Returns the target endpoint ([`SearchValue::Collapsed`] or [`SearchValue::Expanded`]).
    pub fn target_value(&self) -> SearchValue {
        self.target
    }

    /// Returns the current expansion fraction in `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Returns whether an expand or collapse transition is currently animating.
    pub fn is_animating(&self) -> bool {
        self.animation.is_animating()
    }

    /// Returns the retained [`TextFieldState`] backing the search input.
    pub fn editor(&self) -> &Entity<TextFieldState> {
        &self.input
    }

    /// Returns the stable focus handle of the expanded editor.
    pub fn input_focus(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }

    /// Returns the retained default focus handle of the search trigger.
    pub fn trigger_focus(&self) -> &FocusHandle {
        &self.trigger
    }

    /// Opens the view and focuses its editor immediately.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.snap_to(1., window, cx);
    }

    /// Dismisses the view and restores its entry focus immediately.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.snap_to(0., window, cx);
    }

    /// Positions the presentation at a fraction from collapsed to expanded.
    pub fn snap_to(&mut self, fraction: f32, window: &mut Window, cx: &mut Context<Self>) {
        if !fraction.is_finite() {
            return;
        }
        let fraction = fraction.clamp(0., 1.);
        if fraction == self.progress && !self.animation.is_animating() {
            return;
        }
        if fraction > 0. {
            self.prepare_open(window, cx);
        } else {
            self.target = SearchValue::Collapsed;
            self.restore_focus(window, cx);
        }
        self.animation.snap_to(fraction);
        self.progress = fraction;
        self.last_sampled = None;
        cx.notify();
    }

    /// Animates to an endpoint. Retargeting uses the currently displayed fraction.
    pub fn animate_to(
        &mut self,
        target: SearchValue,
        duration: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if duration.is_zero() || cx.reduce_motion() {
            self.snap_to(target.progress(), window, cx);
            return;
        }
        self.sample_animation(window, cx);
        if target == self.target
            && (self.animation.is_animating() || self.progress == target.progress())
        {
            return;
        }
        if target == SearchValue::Expanded {
            self.prepare_open(window, cx);
        }
        self.target = target;
        let now = cx.background_executor().now();
        self.animation.animate_to(
            target.progress(),
            duration,
            CubicBezier::EASE_IN_OUT,
            now,
            false,
        );
        self.progress = self.animation.value();
        self.last_sampled = None;
        if !self.animation.is_animating() && target == SearchValue::Collapsed {
            self.restore_focus(window, cx);
        }
        cx.notify();
    }

    /// Returns the latest completed [`SearchOutcome`], or `None` while idle or loading.
    pub fn results(&self) -> Option<&SearchOutcome> {
        match &self.response.results {
            Results::Ready(outcome) => Some(outcome),
            _ => None,
        }
    }

    /// Selects a caller-rendered result and dismisses using the retained focus path.
    pub fn select_result(
        &mut self,
        result: SearchResult,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_with_motion(result, Duration::ZERO, window, cx);
    }

    fn select_with_motion(
        &mut self,
        result: SearchResult,
        duration: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.animate_to(SearchValue::Collapsed, duration, window, cx);
        cx.emit(SearchEvent::Select(result));
    }

    /// Returns the virtualized [`ListState`] used to scroll search results.
    pub fn scroll_state(&self) -> &ListState {
        &self.scroll
    }

    /// Uses a caller-owned virtual result viewport.
    pub fn set_scroll_state(&mut self, scroll: &ListState, cx: &mut Context<Self>) {
        self.scroll = scroll.clone();
        self.invalidate_result_measurements();
        cx.notify();
    }

    fn presented(&self) -> bool {
        self.is_open() || self.animation.is_animating()
    }

    fn prepare_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open() {
            return;
        }
        if self.restore.is_none() {
            self.restore = window.focused(cx).or_else(|| Some(self.trigger.clone()));
        }
        self.target = SearchValue::Expanded;
        self.input_focus(cx).focus(window, cx);
        if self.input.update(cx, |input, cx| {
            input.marked_text_range(window, cx).is_none()
        }) {
            let query = self.input.read(cx).value();
            self.update_query(query, cx);
        }
    }

    fn restore_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = self.restore.take() {
            focus.focus(window, cx);
        }
    }

    fn sample_animation(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.animation.is_animating() {
            return false;
        }
        let now = cx.background_executor().now();
        if self.last_sampled == Some(now) {
            return false;
        }
        self.last_sampled = Some(now);
        let old = self.progress;
        let (value, running) = self.animation.sample(now, cx.reduce_motion());
        self.progress = value;
        if !running {
            if self.target == SearchValue::Collapsed {
                self.restore_focus(window, cx);
            }
            cx.notify();
            false
        } else {
            if old != self.progress {
                cx.notify();
            }
            true
        }
    }

    /// Synchronizes the query from the application. Query changes issue a
    /// request, followed by the normal completion path.
    pub fn set_query(
        &mut self,
        query: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = query.into();
        self.input.update(cx, |input, cx| {
            if input.value() != query {
                input.set_value(query.clone(), window, cx);
            }
        });
        self.update_query(query, cx);
    }

    /// Accepts only the latest pending request. Returns false for superseded
    /// requests and duplicate completions.
    pub fn complete(
        &mut self,
        request: &SearchRequest,
        outcome: SearchOutcome,
        cx: &mut Context<Self>,
    ) -> bool {
        let accepted = self.response.finish(request, outcome);
        if accepted {
            self.sync_result_focus(cx);
            cx.notify();
        }
        accepted
    }

    fn update_query(&mut self, query: SharedString, cx: &mut Context<Self>) {
        if query == self.query {
            return;
        }
        self.query = query.clone();
        if let Some(request) = self.response.begin(query) {
            cx.emit(SearchEvent::Request(request));
        } else {
            self.result_focus.clear();
            self.active_result = None;
            self.scroll
                .splice_focusable(0..self.scroll.item_count(), std::iter::empty());
        }
        self.scroll.reset(0);
        cx.notify();
    }

    fn rows(&self) -> &[SearchResult] {
        match &self.response.results {
            Results::Ready(SearchOutcome::Results(rows)) => rows,
            _ => &[],
        }
    }

    fn sync_result_focus(&mut self, cx: &App) {
        let mut previous = std::mem::take(&mut self.result_focus);
        self.result_focus = self
            .rows()
            .iter()
            .map(|row| {
                let focus = previous
                    .remove(&row.id)
                    .unwrap_or_else(|| cx.focus_handle());
                (row.id.clone(), focus)
            })
            .collect();
        if self
            .active_result
            .as_ref()
            .is_some_and(|id| !self.result_focus.contains_key(id))
        {
            self.active_result = None;
        }
        self.invalidate_result_measurements();
    }

    fn invalidate_result_measurements(&self) {
        let mut anchor = self.scroll.logical_scroll_top();
        anchor.item_ix = anchor.item_ix.min(self.rows().len().saturating_sub(1));
        // Focus metadata keeps the focused row mounted when it scrolls out of
        // view; keyboard navigation still addresses the complete result model.
        self.scroll.splice_focusable(
            0..self.scroll.item_count(),
            self.rows()
                .iter()
                .map(|row| self.result_focus.get(&row.id).cloned()),
        );
        self.scroll.scroll_to(anchor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_revision_rejects_stale_duplicate_and_cleared_results() {
        let mut state = SearchResponse::default();
        let first = state.begin("alpha".into()).unwrap();
        let second = state.begin("beta".into()).unwrap();
        assert_eq!(second.query(), "beta");
        assert!(!state.finish(&first, SearchOutcome::Error("stale".into())));
        assert!(state.finish(&second, SearchOutcome::Results(vec![])));
        assert!(!state.finish(&second, SearchOutcome::Error("duplicate".into())));
        let third = state.begin("alpha".into()).unwrap();
        assert!(state.begin(" ".into()).is_none());
        assert!(!state.finish(&third, SearchOutcome::Error("cleared".into())));
        assert!(matches!(state.results, Results::Idle));
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn clearing_query_to_idle_releases_result_focus_handles(cx: &mut gpui::TestAppContext) {
        use std::{cell::RefCell, rc::Rc};

        use gpui::{IntoElement, Render, WindowOptions, div};
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        struct Empty;
        impl Render for Empty {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        use gpui_material_foundation::test::TestAppContextExt as _;

        let latest = Rc::new(RefCell::new(None::<SearchRequest>));
        let capture = latest.clone();
        let search_state = Rc::new(RefCell::new(None));
        let search_state_slot = search_state.clone();
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            gpui_material_components::init_components(cx);
        });
        let window: gpui::AnyWindowHandle = cx
            .open_material_window(WindowOptions::default(), move |window, cx| {
                let state = cx.new(|cx| SearchState::new(window, cx));
                cx.subscribe(&state, move |_, event, _| {
                    if let SearchEvent::Request(request) = event {
                        capture.replace(Some(request.clone()));
                    }
                })
                .detach();
                *search_state_slot.borrow_mut() = Some(state);
                cx.new(|_| Empty)
            })
            .0
            .into();
        let state = search_state.borrow_mut().take().unwrap();
        cx.update_window(window, |_, window, cx| {
            state.update(cx, |state, cx| {
                state.set_query("design", window, cx);
            });
        })
        .unwrap();
        let request = latest.borrow().clone().unwrap();
        cx.update(|cx| {
            state.update(cx, |state, cx| {
                let rows = vec![
                    SearchResult::new("row-1", "Row 1"),
                    SearchResult::new("row-2", "Row 2"),
                ];
                assert!(state.complete(&request, SearchOutcome::Results(rows), cx));
                assert_eq!(state.result_focus.len(), 2);
                assert_eq!(state.scroll.item_count(), 2);
            });
        });
        cx.update_window(window, |_, window, cx| {
            state.update(cx, |state, cx| {
                state.set_query("", window, cx);
                assert!(matches!(state.response.results, Results::Idle));
                assert!(state.result_focus.is_empty());
                assert!(state.active_result.is_none());
                assert_eq!(state.scroll.item_count(), 0);
            });
        })
        .unwrap();
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn inline_search_bar_edits_directly_without_overlay_and_supports_clear_and_slots(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{
            IntoElement, Modifiers, ParentElement as _, Render, Role, Styled as _,
            VisualTestContext, div,
        };
        use gpui_base::test_support::find;
        use gpui_material_components::Button;
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        struct InlineHarness {
            input: Entity<TextFieldState>,
            trailing_clicks: usize,
        }

        impl Render for InlineHarness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let owner = cx.entity();
                div().w(px(420.)).p_0().child(
                    SearchBar::inline("url-bar", "Paste URL", &self.input)
                        .clear_button(true)
                        .trailing(
                            Button::new("import-btn", "Import").on_activate(move |_, cx| {
                                owner.update(cx, |this, cx| {
                                    this.trailing_clicks += 1;
                                    cx.notify();
                                });
                            }),
                        ),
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
        let mut harness = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|cx| InlineHarness {
                input: cx.new(|cx| TextFieldState::new(window, cx)),
                trailing_clicks: 0,
            });
            harness = Some(view.clone());
            gpui_base::Root::new(view, window, cx)
        });
        let harness = harness.unwrap();
        draw(cx);

        let bar_id: ElementId = (ElementId::from("url-bar"), "inline-bar").into();
        let input_id: ElementId = (ElementId::from("url-bar"), "inline-input").into();
        let leading_id: ElementId = (ElementId::from("url-bar"), "leading").into();
        let trailing_id: ElementId = (ElementId::from("url-bar"), "trailing").into();
        let clear_id: ElementId = (input_id.clone(), "clear-button").into();

        // Renders directly inline with no overlay trigger/dialog and fills container width.
        let leading_center = cx.update(|window, _| {
            let bar = find(window, &[], &bar_id).expect("inline-bar rendered");
            assert_eq!(bar.role(), Some(Role::Search));
            assert_eq!(bar.label(), Some("Paste URL"));
            assert_eq!(bar.bounds().size.width, px(420.));
            let input_node = find(window, &[], &input_id).expect("inline-input rendered");
            assert_eq!(input_node.role(), Some(Role::TextInput));
            assert_eq!(input_node.label(), Some("Paste URL"));
            assert!(
                find(
                    window,
                    &[],
                    &(ElementId::from("url-bar"), "search-trigger").into()
                )
                .is_none()
            );
            assert!(
                find(
                    window,
                    &[],
                    &(ElementId::from("url-bar"), "docked-search").into()
                )
                .is_none()
            );
            assert!(find(window, &[], &clear_id).is_none());
            assert!(find(window, &[], &trailing_id).is_some());
            find(window, &[], &leading_id)
                .expect("default leading icon")
                .bounds()
                .center()
        });

        // Clicking the leading search icon focuses the inline editor without opening any overlay.
        cx.simulate_click(leading_center, Modifiers::default());
        draw(cx);
        cx.update(|window, cx| {
            let focus = harness.read(cx).input.read(cx).focus_handle(cx);
            assert!(focus.is_focused(window));
            assert!(
                find(
                    window,
                    &[],
                    &(ElementId::from("url-bar"), "docked-search").into()
                )
                .is_none()
            );
        });

        // Typing writes directly into TextFieldState and reveals the clear button.
        cx.simulate_input("https://example.com");
        draw(cx);
        let clear_center = cx.update(|window, cx| {
            assert_eq!(
                harness.read(cx).input.read(cx).value(),
                "https://example.com"
            );
            find(window, &[], &clear_id)
                .expect("clear button visible for non-empty input")
                .bounds()
                .center()
        });

        // Clicking the clear button empties TextFieldState and keeps focus in the editor.
        cx.simulate_click(clear_center, Modifiers::default());
        draw(cx);
        cx.update(|window, cx| {
            let input = harness.read(cx).input.read(cx);
            assert_eq!(input.value(), "");
            assert!(input.focus_handle(cx).is_focused(window));
            assert!(find(window, &[], &clear_id).is_none());
        });

        // Clicking custom trailing action works cleanly without opening an overlay.
        let trailing_btn_center = cx.update(|window, _| {
            find(window, &[], &"import-btn".into())
                .expect("trailing button rendered")
                .bounds()
                .center()
        });
        cx.simulate_click(trailing_btn_center, Modifiers::default());
        draw(cx);
        cx.update(|_, cx| {
            assert_eq!(harness.read(cx).trailing_clicks, 1);
        });
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn inline_search_bar_supports_widths_track_focus_style_disabled_and_rtl(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{IntoElement, ParentElement as _, Render, Styled as _, VisualTestContext, div};
        use gpui_base::test_support::find;
        use gpui_material_components::{Button, Icon, Text};
        use gpui_material_foundation::{MaterialRoot, set_window_material_theme};
        use gpui_material_theme::{CornerShape, Direction, Elevation, MaterialTheme};

        struct StyledInlineHarness {
            input: Entity<TextFieldState>,
            custom_focus: FocusHandle,
            disabled: bool,
        }

        impl Render for StyledInlineHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(500.)).p_4().child(
                    SearchBar::inline("filter-bar", "Filter records", &self.input)
                        .placeholder("Filter by keyword")
                        .leading(Icon::new(IconName::Description))
                        .trailing(Button::new("filter-go", "Go").on_activate(|_, _| {}))
                        .widths(px(220.), px(320.))
                        .track_focus(&self.custom_focus)
                        .disabled(self.disabled)
                        .style(SearchStyle {
                            container: Some(gpui::rgb(0x223344).into()),
                            content: Some(gpui::rgb(0xeeeeee).into()),
                            shape: Some(CornerShape::Radii([12.; 4])),
                            shadow_elevation: Some(Elevation::Level2),
                            ..Default::default()
                        })
                        .input(|field| field.prefix(Text::new("q:").id("inline-prefix"))),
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
        let mut harness = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|cx| StyledInlineHarness {
                input: cx.new(|cx| TextFieldState::new(window, cx)),
                custom_focus: cx.focus_handle(),
                disabled: false,
            });
            harness = Some(view.clone());
            gpui_base::Root::new(view, window, cx)
        });
        let harness = harness.unwrap();
        draw(cx);

        let bar_id: ElementId = (ElementId::from("filter-bar"), "inline-bar").into();
        let input_id: ElementId = (ElementId::from("filter-bar"), "inline-input").into();
        let leading_id: ElementId = (ElementId::from("filter-bar"), "leading").into();
        let trailing_id: ElementId = (ElementId::from("filter-bar"), "trailing").into();

        // Unfocused width uses collapsed width, custom input prefix renders, and LTR places leading left of trailing.
        cx.update(|window, _| {
            let bar = find(window, &[], &bar_id).unwrap();
            assert_eq!(bar.role(), Some(gpui::Role::Search));
            assert_eq!(bar.label(), Some("Filter records"));
            assert_eq!(bar.bounds().size.width, px(220.));
            assert!(find(window, &[], &"inline-prefix".into()).is_some());
            let leading = find(window, &[], &leading_id).unwrap().bounds();
            let trailing = find(window, &[], &trailing_id).unwrap().bounds();
            assert!(leading.right() < trailing.left());
        });

        // Focusing the tracked focus handle delegates focus into the inline editor and expands width.
        cx.update(|window, cx| {
            harness.read(cx).custom_focus.clone().focus(window, cx);
        });
        draw(cx);
        cx.simulate_input("rust");
        draw(cx);
        cx.update(|window, cx| {
            let state = harness.read(cx);
            assert!(state.input.read(cx).focus_handle(cx).is_focused(window));
            assert_eq!(state.input.read(cx).value(), "rust");
            assert_eq!(
                find(window, &[], &bar_id).unwrap().bounds().size.width,
                px(320.)
            );
        });

        // Switching to RTL mirrors leading to the right and trailing to the left.
        cx.update(|window, cx| {
            let mut theme = MaterialTheme::default();
            theme.layout.direction = Direction::Rtl;
            set_window_material_theme(Some(theme), window, cx);
        });
        draw(cx);
        cx.update(|window, _| {
            let leading = find(window, &[], &leading_id).unwrap().bounds();
            let input = find(window, &[], &input_id).unwrap().bounds();
            let trailing = find(window, &[], &trailing_id).unwrap().bounds();
            assert!(leading.left() > input.right());
            assert!(input.left() > trailing.right());
        });

        // Disabling blurs focus and suppresses keyboard typing.
        cx.update(|_, cx| {
            harness.update(cx, |this, cx| {
                this.disabled = true;
                cx.notify();
            });
        });
        draw(cx);
        cx.simulate_input("ignored");
        draw(cx);
        cx.update(|window, cx| {
            let state = harness.read(cx);
            assert!(!state.input.read(cx).focus_handle(cx).is_focused(window));
            assert_eq!(state.input.read(cx).value(), "rust");
        });
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn overlay_search_bar_mounts_slots_inside_56dp_pill_and_view_clear_clears_query(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{
            Bounds, IntoElement, Modifiers, ParentElement as _, Point, Render, Role, Styled as _,
            VisualTestContext, WindowBounds, WindowOptions, div, size,
        };
        use gpui_base::test_support::find;
        use gpui_material_components::{Button, Icon};
        use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
        use gpui_material_theme::MaterialTheme;

        struct OverlayHarness {
            state: Entity<SearchState>,
        }

        impl Render for OverlayHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(440.)).h(px(500.)).p_4().child(
                    SearchBar::new("pill-search", "Search docs", &self.state)
                        .leading(Icon::new(IconName::Search).size(px(24.)))
                        .trailing(Button::new("avatar-btn", "Me").on_activate(|_, _| {}))
                        .expanded_view(|view| {
                            view.popup_options(SearchPopupOptions {
                                trap_focus: true,
                                ..Default::default()
                            })
                        }),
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
            cx.set_reduce_motion(true);
        });
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: size(px(800.), px(640.)),
            })),
            ..Default::default()
        };
        let (handle, harness) = cx.open_material_window(options, |window, cx| {
            cx.new(|cx| OverlayHarness {
                state: cx.new(|cx| SearchState::new(window, cx)),
            })
        });
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        visual.simulate_accessibility_activation();
        let cx = &mut visual;
        draw(cx);

        let trigger_id: ElementId = (ElementId::from("pill-search"), "search-trigger").into();
        let leading_id: ElementId = (ElementId::from("pill-search"), "leading").into();
        let trailing_id: ElementId = (ElementId::from("pill-search"), "trailing").into();

        // Collapsed overlay trigger is a 56dp pill with leading & trailing slots mounted INSIDE it.
        let trigger_center = cx.update(|window, _| {
            let pill = find(window, &[], &trigger_id).expect("search-trigger pill");
            let leading = find(window, &[], &leading_id).expect("leading slot");
            let trailing = find(window, &[], &trailing_id).expect("trailing slot");
            assert_eq!(pill.role(), Some(Role::Button));
            assert!(
                pill.bounds().size.height >= px(56.),
                "expected >= 56dp pill height, got {:?}",
                pill.bounds().size.height
            );
            assert!(
                leading.bounds().left() >= pill.bounds().left()
                    && leading.bounds().right() <= pill.bounds().right(),
                "expected leading slot {:?} inside pill {:?}",
                leading.bounds(),
                pill.bounds()
            );
            assert!(
                trailing.bounds().left() >= pill.bounds().left()
                    && trailing.bounds().right() <= pill.bounds().right(),
                "expected trailing slot {:?} inside pill {:?}",
                trailing.bounds(),
                pill.bounds()
            );
            pill.bounds().center()
        });

        // Clicking opens docked SearchView with modal focus trap and conditional Clear button.
        cx.simulate_click(trigger_center, Modifiers::default());
        draw(cx);
        let view_id: ElementId = (ElementId::from("pill-search"), "search-view").into();
        let input_region_id: ElementId = (view_id.clone(), "input-region").into();
        let clear_id: ElementId = (view_id, "clear-search").into();
        cx.update(|window, cx| {
            assert!(harness.read(cx).state.read(cx).is_open());
            let header = find(window, &[], &input_region_id).expect("search view header");
            assert!(header.bounds().size.height >= px(56.));
            assert!(find(window, &[], &clear_id).is_none());
            let tree = window.debug_a11y_tree_json().expect("a11y tree");
            assert!(tree.contains("\"role\": \"Dialog\""), "{tree}");
            assert!(tree.contains("docked-search-trap"), "{tree}");
        });

        // Setting a query shows the trailing Clear button; clicking it empties the query.
        cx.update(|window, cx| {
            let state = harness.read(cx).state.clone();
            state.update(cx, |s, cx| s.set_query("material", window, cx));
        });
        draw(cx);
        let clear_center = cx.update(|window, _| {
            find(window, &[], &clear_id)
                .expect("clear button visible for non-empty query")
                .bounds()
                .center()
        });
        cx.simulate_click(clear_center, Modifiers::default());
        draw(cx);
        cx.update(|window, cx| {
            assert_eq!(harness.read(cx).state.read(cx).query(), "");
            assert!(find(window, &[], &clear_id).is_none());
        });
    }
}
