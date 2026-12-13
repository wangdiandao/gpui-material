mod inline;
mod overlay;

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, ScrollHandle, SharedString, Styled, Window, canvas, div, px,
};
use gpui_base::TestSupportExt;
use gpui_material_components::{TextField, TextFieldState};

use super::{SearchMotion, SearchStyle, SearchView, SearchViewVariant, valid_dimension};
use crate::search::{SearchScrollState, SearchState};

type InlineInputBuilder = Box<dyn FnOnce(TextField) -> AnyElement>;

struct InlineSearchBar {
    label: SharedString,
    input: Entity<TextFieldState>,
    placeholder: Option<SharedString>,
    focused_width: Option<Pixels>,
    style: SearchStyle,
    clear_button: bool,
    clear_label: Option<SharedString>,
    disabled: bool,
    configure_input: Option<InlineInputBuilder>,
}

#[allow(clippy::large_enum_variant)]
enum SearchBarMode {
    Overlay(SearchView),
    Inline(InlineSearchBar),
}

/// A Material search entry that can occupy the existing AppBar search slot,
/// either as a collapsed trigger opening a [`SearchView`] overlay ([`SearchBar::new`])
/// or as a direct inline pill text input ([`SearchBar::inline`]).
#[derive(IntoElement)]
pub struct SearchBar {
    id: ElementId,
    mode: SearchBarMode,
    collapsed_width: Option<Pixels>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    trigger_content: Option<AnyElement>,
    track_focus: Option<FocusHandle>,
    scroll: Option<Entity<SearchScrollState>>,
    linked_scroll: Option<ScrollHandle>,
}

impl SearchBar {
    /// Creates a search bar trigger paired with an expandable [`SearchView`] backed by `state`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<SearchState>,
    ) -> Self {
        let id = id.into();
        Self {
            mode: SearchBarMode::Overlay(SearchView::new(
                (id.clone(), "search-view"),
                label,
                state,
            )),
            id,
            collapsed_width: None,
            leading: None,
            trailing: None,
            trigger_content: None,
            track_focus: None,
            scroll: None,
            linked_scroll: None,
        }
    }

    /// Creates a direct inline pill search bar backed by a caller-owned [`TextFieldState`].
    ///
    /// Unlike [`SearchBar::new`], inline mode renders an editable Material 3 pill input directly
    /// in place without opening a [`SearchView`] overlay, while still supporting [`Self::leading`],
    /// [`Self::trailing`], [`Self::widths`], [`Self::style`], [`Self::track_focus`], and scroll
    /// behavior.
    pub fn inline(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        input: &Entity<TextFieldState>,
    ) -> Self {
        Self {
            id: id.into(),
            mode: SearchBarMode::Inline(InlineSearchBar {
                label: label.into(),
                input: input.clone(),
                placeholder: None,
                focused_width: None,
                style: SearchStyle::default(),
                clear_button: false,
                clear_label: None,
                disabled: false,
                configure_input: None,
            }),
            collapsed_width: None,
            leading: None,
            trailing: None,
            trigger_content: None,
            track_focus: None,
            scroll: None,
            linked_scroll: None,
        }
    }

    /// Sets the expanded search view's presentation variant (`Docked`, `FullScreen`, or `FullScreenContained`).
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn variant(mut self, variant: SearchViewVariant) -> Self {
        if let SearchBarMode::Overlay(view) = &mut self.mode {
            view.variant = variant;
        }
        self
    }

    /// Sets localized accessibility and status labels for closing, loading, empty results, and idle prompt.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn labels(
        mut self,
        close: impl Into<SharedString>,
        loading: impl Into<SharedString>,
        empty: impl Into<SharedString>,
        prompt: impl Into<SharedString>,
    ) -> Self {
        if let SearchBarMode::Overlay(view) = self.mode {
            self.mode = SearchBarMode::Overlay(view.labels(
                close.into(),
                loading.into(),
                empty.into(),
                prompt.into(),
            ));
        }
        self
    }

    /// Applies explicit widths to the bar when unfocused (`collapsed`) and focused (`focused`).
    ///
    /// In [`SearchBar::inline`] mode, omitting widths fills available container width cleanly.
    pub fn widths(mut self, collapsed: Pixels, focused: Pixels) -> Self {
        self.collapsed_width = valid_dimension(collapsed);
        let focused = valid_dimension(focused);
        match &mut self.mode {
            SearchBarMode::Overlay(view) => view.focused_width = focused,
            SearchBarMode::Inline(inline) => inline.focused_width = focused,
        }
        self
    }

    /// Places a leading slot element at the logical start of the search bar.
    ///
    /// In [`SearchBar::inline`] mode, omitting this slot renders a default decorative
    /// [`gpui_material_components::IconName::Search`] icon inside the pill.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Places a trailing slot element at the logical end of the search bar.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Replaces the visible content inside the trigger button while retaining its accessible label.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn trigger_content(mut self, element: impl IntoElement) -> Self {
        self.trigger_content = Some(element.into_any_element());
        self
    }

    /// Applies visual style overrides to the search bar and any expanded search view.
    pub fn style(mut self, style: SearchStyle) -> Self {
        match &mut self.mode {
            SearchBarMode::Overlay(view) => view.style = style,
            SearchBarMode::Inline(inline) => inline.style = style,
        }
        self
    }

    /// Configures expand and collapse animation durations.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn motion(mut self, motion: SearchMotion) -> Self {
        if let SearchBarMode::Overlay(view) = &mut self.mode {
            view.motion = motion;
        }
        self
    }

    /// Customizes the inner [`SearchView`] directly via a builder closure.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn expanded_view(mut self, configure: impl FnOnce(SearchView) -> SearchView) -> Self {
        if let SearchBarMode::Overlay(view) = self.mode {
            self.mode = SearchBarMode::Overlay(configure(view));
        }
        self
    }

    /// Sets the placeholder text displayed in [`SearchBar::inline`] mode when the editor is empty.
    ///
    /// When omitted, inline mode falls back to the [`TextFieldState`]'s placeholder or the
    /// constructor `label`. Ignored in [`SearchBar::new`] mode.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.placeholder = Some(text.into());
        }
        self
    }

    /// Shows a Material clear icon button inside a [`SearchBar::inline`] pill whenever the editor
    /// is editable and non-empty. Ignored in [`SearchBar::new`] mode.
    pub fn clear_button(mut self, show: bool) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.clear_button = show;
        }
        self
    }

    /// Overrides the accessible label for the clear button in [`SearchBar::inline`] mode
    /// (defaults to [`gpui_material_theme::MaterialStrings::clear`], `"Clear"`). Ignored in
    /// [`SearchBar::new`] mode.
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.clear_label = Some(label.into());
        }
        self
    }

    /// Disables editing and pointer/keyboard interaction in [`SearchBar::inline`] mode.
    ///
    /// Ignored in [`SearchBar::new`] mode.
    pub fn disabled(mut self, disabled: bool) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.disabled = disabled;
        }
        self
    }

    /// Customizes the inner [`TextField`] directly. Keep the provided field in the returned element.
    pub fn input<E: IntoElement + 'static>(
        mut self,
        build: impl FnOnce(TextField) -> E + 'static,
    ) -> Self {
        match self.mode {
            SearchBarMode::Overlay(view) => {
                self.mode = SearchBarMode::Overlay(view.input(build));
            }
            SearchBarMode::Inline(mut inline) => {
                inline.configure_input =
                    Some(Box::new(move |field| build(field).into_any_element()));
                self.mode = SearchBarMode::Inline(inline);
            }
        }
        self
    }

    /// Connects a [`SearchScrollState`] to hide and reveal the search bar on scroll.
    pub fn scroll_behavior(mut self, state: &Entity<SearchScrollState>) -> Self {
        self.scroll = Some(state.clone());
        self
    }

    /// Links a GPUI [`ScrollHandle`] whose vertical offset drives [`Self::scroll_behavior`].
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.linked_scroll = Some(handle.clone());
        self
    }

    /// Attaches a caller-owned focus handle to the search bar.
    ///
    /// In [`SearchBar::new`] mode this binds the trigger button; in [`SearchBar::inline`] mode
    /// it tracks focus on the inline container and delegates direct focus to the underlying editor.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.track_focus = Some(focus.clone());
        self
    }
}

impl RenderOnce for SearchBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.mode {
            SearchBarMode::Overlay(view) => overlay::render_overlay_bar(
                self.id,
                view,
                self.collapsed_width,
                self.leading,
                self.trailing,
                self.trigger_content,
                self.track_focus,
                self.scroll,
                self.linked_scroll,
                window,
                cx,
            ),
            SearchBarMode::Inline(inline) => inline::render_inline_bar(
                self.id,
                inline,
                self.collapsed_width,
                self.leading,
                self.trailing,
                self.track_focus,
                self.scroll,
                self.linked_scroll,
                window,
                cx,
            ),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn scroll_trigger(
    id: ElementId,
    trigger: impl IntoElement,
    state: Entity<SearchScrollState>,
    linked: Option<ScrollHandle>,
    default_height: Pixels,
    held_open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let size = window
        .use_keyed_state((id.clone(), "search-scroll-height"), cx, |_, _| {
            Rc::new(Cell::new(default_height))
        })
        .read(cx)
        .clone();
    let linked_offset = linked.as_ref().map(|handle| -handle.offset().y);
    let distance = state.update(cx, |state, _| {
        state.measure(linked_offset, size.get(), held_open)
    });
    let visible_height = (size.get() - distance).max(px(0.));
    let shell = div()
        .id((id, "search-scroll"))
        .test_support()
        .relative()
        .h(visible_height)
        .child(
            div().relative().top(-distance).child(trigger).child(
                canvas(
                    move |bounds, window, _| {
                        if size.replace(bounds.size.height) != bounds.size.height
                            || linked
                                .as_ref()
                                .is_some_and(|handle| Some(-handle.offset().y) != linked_offset)
                        {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            ),
        );
    if distance > px(0.) {
        gpui_material_foundation::EdgeClip::new(shell)
            .edges(true, false, visible_height <= px(0.5), false)
            .into_any_element()
    } else {
        shell.into_any_element()
    }
}
