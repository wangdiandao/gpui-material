use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, ElementId, Entity, EntityInputHandler, Focusable, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px, radians, transparent_black,
};
use gpui_base::TestSupportExt;
use gpui_material_components::{Icon, IconButton, IconName, ListItem, TextField, TextFieldState};
use gpui_material_foundation::{
    Surface, ThemeScope, current_material_strings, current_material_theme_rc,
};
use gpui_material_theme::{ColorRole, CornerShape, Direction, Elevation, LogicalEdges};

use super::{
    SearchMotion, SearchPopupOptions, SearchStyle, SearchViewVariant, SearchWindowOptions, length,
    valid_dimension,
};
use crate::search::{SearchResult, SearchState, SearchValue};

mod results;

use results::{ResultBuilder, RowBuilder};

type InputBuilder = Box<dyn FnOnce(TextField) -> AnyElement>;

/// Expanded Material search editor and result region, also usable as an independent view.
#[derive(IntoElement)]
pub struct SearchView {
    id: ElementId,
    pub(super) label: SharedString,
    pub(super) state: Entity<SearchState>,
    pub(super) variant: SearchViewVariant,
    pub(super) close_label: Option<SharedString>,
    loading_label: Option<SharedString>,
    empty_label: Option<SharedString>,
    prompt: Option<SharedString>,
    input: Option<InputBuilder>,
    filters: Option<AnyElement>,
    row: Option<RowBuilder>,
    result_content: Option<ResultBuilder>,
    pub(super) focused_width: Option<Pixels>,
    docked_dimensions: (Pixels, Pixels),
    gap: Pixels,
    pub(super) style: SearchStyle,
    pub(super) motion: SearchMotion,
    pub(super) popup: SearchPopupOptions,
    pub(super) window: SearchWindowOptions,
    pub(super) sampled_in_bar: bool,
}

impl SearchView {
    /// Creates an expanded search view bound to `state`, falling back to
    /// [`gpui_material_theme::MaterialStrings`] for default close and status labels.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<SearchState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            variant: SearchViewVariant::default(),
            close_label: None,
            loading_label: None,
            empty_label: None,
            prompt: None,
            input: None,
            filters: None,
            row: None,
            result_content: None,
            focused_width: None,
            docked_dimensions: (px(440.), px(424.)),
            gap: px(0.),
            style: SearchStyle::default(),
            motion: SearchMotion::default(),
            popup: SearchPopupOptions::default(),
            window: SearchWindowOptions::default(),
            sampled_in_bar: false,
        }
    }

    pub(super) fn resolved_close_label(&self, window: &Window, cx: &App) -> SharedString {
        self.close_label.clone().unwrap_or_else(|| {
            SharedString::from(current_material_strings(window, cx).close_search.clone())
        })
    }

    /// Sets the presentation variant (`Docked`, `FullScreen`, or `FullScreenContained`).
    pub fn variant(mut self, variant: SearchViewVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides the close-button label and the loading, empty-result, and idle prompt messages.
    pub fn labels(
        mut self,
        close: SharedString,
        loading: SharedString,
        empty: SharedString,
        prompt: SharedString,
    ) -> Self {
        self.close_label = Some(close);
        self.loading_label = Some(loading);
        self.empty_label = Some(empty);
        self.prompt = Some(prompt);
        self
    }

    /// Configures the editor. Keep the provided field in the returned content.
    pub fn input<E: IntoElement + 'static>(
        mut self,
        build: impl FnOnce(TextField) -> E + 'static,
    ) -> Self {
        self.input = Some(Box::new(move |field| build(field).into_any_element()));
        self
    }

    /// Places a filter bar or chip row directly above the search results list.
    pub fn filters(mut self, content: impl IntoElement) -> Self {
        self.filters = Some(content.into_any_element());
        self
    }

    /// Decorates a provider row. Search installs the stable ID's focus and selection after this callback.
    pub fn result_row(
        mut self,
        build: impl Fn(ListItem, &SearchResult, &mut Window, &mut App) -> ListItem + 'static,
    ) -> Self {
        self.row = Some(Rc::new(build));
        self
    }

    /// Takes over the entire result region while still using the SearchState provider.
    pub fn result_content<E: IntoElement + 'static>(
        mut self,
        build: impl FnOnce(&Entity<SearchState>, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.result_content = Some(Box::new(move |state, window, cx| {
            build(state, window, cx).into_any_element()
        }));
        self
    }

    /// Sets the maximum width of the search input editor in logical pixels.
    pub fn focused_width(mut self, width: Pixels) -> Self {
        self.focused_width = valid_dimension(width);
        self
    }

    /// Sets the preferred width and height of the docked popup panel. Defaults to `440px x 424px`.
    pub fn docked_size(mut self, width: Pixels, height: Pixels) -> Self {
        self.docked_dimensions = (
            valid_dimension(width).unwrap_or(px(440.)),
            valid_dimension(height).unwrap_or(px(424.)),
        );
        self
    }

    /// Adds a vertical gap between the input header and results surface in [`SearchViewVariant::Docked`].
    pub fn result_gap(mut self, gap: Pixels) -> Self {
        self.gap = length(gap);
        self
    }

    /// Applies visual style overrides to the search view surfaces and editor.
    pub fn style(mut self, style: SearchStyle) -> Self {
        self.style = style;
        self
    }

    /// Configures expand and collapse transition durations.
    pub fn motion(mut self, motion: SearchMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Configures popup anchoring, dismissal, focus trapping, and scrim for [`SearchViewVariant::Docked`].
    pub fn popup_options(mut self, options: SearchPopupOptions) -> Self {
        self.popup = options;
        self
    }

    /// Configures overlay insets, dismissal, and scrim for full-screen variants.
    pub fn window_options(mut self, options: SearchWindowOptions) -> Self {
        self.window = options;
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn render_input_region(
        &mut self,
        editor: &Entity<TextFieldState>,
        editor_width: Option<Pixels>,
        header_height: Pixels,
        direction: Direction,
        duration: Duration,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let close = self.state.clone();
        let down_state = self.state.clone();
        let down_editor = editor.clone();
        let (has_query, editor_focus, state_placeholder) = {
            let state = editor.read(cx);
            (
                !state.value().is_empty(),
                state.focus_handle(cx),
                state.presentation().placeholder().clone(),
            )
        };
        let mut field_colors = self.style.input_colors.unwrap_or_default();
        if field_colors.unfocused.container.is_none() {
            field_colors.unfocused.container = Some(transparent_black());
        }
        if field_colors.focused.container.is_none() {
            field_colors.focused.container = Some(transparent_black());
        }
        if field_colors.disabled.container.is_none() {
            field_colors.disabled.container = Some(transparent_black());
        }
        if field_colors.invalid.container.is_none() {
            field_colors.invalid.container = Some(transparent_black());
        }
        if let Some(content) = self.style.content {
            if field_colors.unfocused.text.is_none() {
                field_colors.unfocused.text = Some(content);
            }
            if field_colors.focused.text.is_none() {
                field_colors.focused.text = Some(content);
            }
        }
        let mut field = TextField::filled((self.id.clone(), "editor"), self.label.clone(), editor)
            .show_label(false)
            .min_height(px(0.))
            .content_padding(LogicalEdges::symmetric(0., 4.))
            .indicator_width(px(0.), px(0.))
            .colors(field_colors);
        if state_placeholder.is_empty() && !self.label.is_empty() {
            let hint = self.label.clone();
            let hint_view = div()
                .w_full()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(hint.clone());
            field = field.placeholder_content(hint, hint_view);
        }
        let field = match self.input.take() {
            Some(builder) => builder(field),
            None => field.into_any_element(),
        };
        let on_close = ThemeScope::bind_action(
            move |window, cx| {
                dismiss_search(&close, duration, window, cx);
            },
            window,
            cx,
        );
        let clear_button = has_query.then(|| {
            let clear_state = self.state.clone();
            let clear_focus = editor_focus;
            let clear_label =
                SharedString::from(current_material_strings(window, cx).clear.clone());
            let on_clear = ThemeScope::bind_action(
                move |window, cx| {
                    clear_state.update(cx, |state, cx| {
                        state.set_query("", window, cx);
                    });
                    clear_focus.focus(window, cx);
                },
                window,
                cx,
            );
            IconButton::new(
                (self.id.clone(), "clear-search"),
                clear_label,
                Icon::new(IconName::Close),
            )
            .on_activate(on_clear)
        });
        div()
            .id((self.id.clone(), "input-region"))
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .min_h(header_height)
            .px_2()
            .gap_2()
            .when(direction == Direction::Rtl, Styled::flex_row_reverse)
            .child(
                IconButton::new(
                    (self.id.clone(), "close-search"),
                    self.resolved_close_label(window, cx),
                    Icon::new(IconName::ArrowForward)
                        .rotate(radians(std::f32::consts::PI))
                        .mirror_in_rtl(true),
                )
                .on_activate(on_close),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when_some(editor_width, |editor, width| editor.max_w(width))
                    .capture_key_down(move |event, window, cx| {
                        if event.keystroke.key != "down" || event.keystroke.modifiers.modified() {
                            return;
                        }
                        if down_editor.update(cx, |input, cx| {
                            input.marked_text_range(window, cx).is_some()
                        }) {
                            return;
                        }
                        let target = {
                            let model = down_state.read(cx);
                            model.rows().first().and_then(|row| {
                                model
                                    .result_focus
                                    .get(&row.id)
                                    .cloned()
                                    .map(|focus| (row.id.clone(), focus, model.scroll.clone()))
                            })
                        };
                        if let Some((first_id, focus, scroll)) = target {
                            if scroll.bounds_for_item(0).is_some() {
                                scroll.scroll_to_reveal_item(0);
                            } else {
                                scroll.scroll_to(gpui::ListOffset {
                                    item_ix: 0,
                                    offset_in_item: px(0.),
                                });
                            }
                            down_state.update(cx, |state, _| {
                                state.active_result = Some(first_id);
                            });
                            focus.focus(window, cx);
                            window.refresh();
                            cx.stop_propagation();
                        }
                    })
                    .child(field),
            )
            .children(clear_button)
    }
}

impl RenderOnce for SearchView {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let rem_size = window.rem_size();
        let font_revision = gpui_material_foundation::font_cache_revision(cx);
        let (needs_animation, needs_layout) = {
            let state = self.state.read(cx);
            let needs_layout = match &state.result_layout {
                Some((typography, cached_rem, cached_rev)) => {
                    *cached_rem != rem_size
                        || *cached_rev != font_revision
                        || *typography != theme.typography
                }
                None => true,
            };
            (!self.sampled_in_bar && state.is_animating(), needs_layout)
        };
        let animate = if needs_animation || needs_layout {
            let measurement =
                needs_layout.then(|| (theme.typography.clone(), rem_size, font_revision));
            self.state.update(cx, |state, cx| {
                let animate = if needs_animation {
                    state.sample_animation(window, cx)
                } else {
                    false
                };
                if let Some(measurement) = measurement {
                    state.result_layout = Some(measurement);
                    state.invalidate_result_measurements();
                }
                animate
            })
        } else {
            false
        };
        if animate && window.is_visible() {
            window.request_animation_frame();
        }
        let model = self.state.read(cx);
        let progress = if model.presented() {
            model.progress()
        } else {
            1.
        };
        let editor = model.input.clone();
        let layout = theme.layout;
        let direction = layout.direction;
        let size = window.viewport_size();
        let docked = self.variant == SearchViewVariant::Docked;
        let contained = self.variant == SearchViewVariant::FullScreenContained;
        let split = docked && (self.gap > px(0.) || self.style.results_shape.is_some());
        let geometry = self.window.insets;
        let (left, right) = layout.horizontal(length(geometry.left), length(geometry.right));
        let width = if docked {
            self.docked_dimensions
                .0
                .min((size.width - px(16.)).max(px(0.)))
        } else {
            (size.width - left - right).max(px(0.))
        };
        let height = if docked {
            self.docked_dimensions.1.min(size.height * 0.65)
        } else {
            (size.height - length(geometry.top) - length(geometry.bottom)).max(px(0.))
        };
        let editor_limit = if contained {
            (width - px(24.)).max(px(0.))
        } else {
            width
        };
        let editor_width = self
            .focused_width
            .or(contained.then_some(px(720.)))
            .map(|width| width.min(editor_limit));
        let dismiss = self.state.clone();
        let duration = self.motion.collapse;
        let close_on_escape = if docked {
            self.popup.dismiss_on_escape
        } else {
            self.window.dismiss_on_escape
        };

        let header_height = px(layout
            .density
            .interactive_size(if docked { 56. } else { 72. }));
        let input = self.render_input_region(
            &editor,
            editor_width,
            header_height,
            direction,
            duration,
            window,
            cx,
        );
        let results = self.render_results_region(duration, split, window, cx);

        let panel = panel_surface(self.style, docked, false).w(width).h(height);
        let panel = if split {
            div()
                .flex()
                .flex_col()
                .w(width)
                .h(height)
                .child(panel_surface(self.style, true, false).child(input))
                .child(div().flex_none().h(self.gap.min(height * 0.35)))
                .child(
                    panel_surface(self.style, true, true)
                        .flex_1()
                        .min_h_0()
                        .child(results),
                )
                .into_any_element()
        } else {
            panel
                .child(if contained {
                    div()
                        .flex()
                        .justify_center()
                        .p_3()
                        .child(
                            panel_surface(self.style, false, false)
                                .shape(self.style.shape.unwrap_or(CornerShape::Full))
                                .w(editor_width.unwrap_or(width))
                                .child(input),
                        )
                        .into_any_element()
                } else {
                    input.into_any_element()
                })
                .child(results)
                .into_any_element()
        };
        div()
            .id(self.id)
            .test_support()
            .when(!docked, |view| {
                view.pl(left)
                    .pr(right)
                    .pt(length(geometry.top))
                    .pb(length(geometry.bottom))
            })
            .opacity(progress)
            .capture_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape"
                    && close_on_escape
                    && dismiss_search(&dismiss, duration, window, cx)
                {
                    cx.stop_propagation();
                }
            })
            .child(panel)
    }
}

fn panel_surface(style: SearchStyle, docked: bool, results: bool) -> Surface {
    Surface::new(ColorRole::SurfaceContainerHigh)
        .flex()
        .flex_col()
        .when_some(style.container, Surface::container_color)
        .when_some(style.content, Surface::content_color)
        .when_some(
            if results {
                style.results_shape.or(style.shape)
            } else {
                style.shape
            }
            .or(docked.then_some(CornerShape::Radii([28.; 4]))),
            Surface::shape,
        )
        .when_some(style.tonal_elevation, Surface::tonal_elevation)
        .when_some(
            style
                .shadow_elevation
                .or(docked.then_some(Elevation::Level3)),
            Surface::shadow_elevation,
        )
}

pub(super) fn dismiss_search(
    state: &Entity<SearchState>,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    state.update(cx, |state, cx| {
        let composing = state.input.update(cx, |input, cx| {
            input.marked_text_range(window, cx).is_some()
        });
        if !composing {
            state.animate_to(SearchValue::Collapsed, duration, window, cx);
        }
        !composing
    })
}
