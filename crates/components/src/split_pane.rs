mod handle;

use std::{cell::Cell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, Bounds, Context, Corners, ElementId, Entity, HitboxBehavior,
    InteractiveElement, IntoElement, ParentElement, Pixels, Refineable, RenderOnce, Role,
    SharedString, Size, StatefulInteractiveElement, StyleRefinement, Styled, Window,
    accesskit::{ActionData, Orientation},
    canvas, div, fill, point,
    prelude::FluentBuilder,
    px, size,
};
use gpui_base::TestSupportExt as _;
use gpui_material_foundation::{
    InteractionFeedback, InteractionSource, InteractionState, Shape, ThemeScope, color,
    current_material_theme, sanitize_non_negative_px,
};
use gpui_material_theme::{ColorRole, CornerRole, Direction};

use crate::{DragHandleColors, DragHandleShapes, DragHandleSizes};

use handle::{RatioRequest, SplitHandleState, SplitResizeBinding, pointer_listeners};

const DEFAULT_RATIO: f32 = 0.5;
const DEFAULT_KEYBOARD_STEP: f32 = 0.05;
const HANDLE_GUTTER: Pixels = px(16.);
const PASSIVE_DIVIDER: Pixels = px(1.);
const REST_THICKNESS: Pixels = px(4.);
const REST_LENGTH: Pixels = px(48.);
const ACTIVE_THICKNESS: Pixels = px(12.);
const ACTIVE_LENGTH: Pixels = px(52.);
const DEFAULT_HANDLE_LABEL: &str = "Resize panes";

/// Direction along which [`SplitPane`] arranges its two child panes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SplitAxis {
    /// Arranges the first and second panes side-by-side (mirrored in RTL).
    #[default]
    Horizontal,
    /// Arranges the first and second panes stacked top-to-bottom.
    Vertical,
}

/// Retained split-ratio state for [`SplitPane`].
pub struct SplitPaneState {
    ratio: f32,
    default_ratio: f32,
}

impl Default for SplitPaneState {
    fn default() -> Self {
        Self::new(DEFAULT_RATIO)
    }
}

impl SplitPaneState {
    /// Creates split state initialized to `ratio` (clamped to `0.0..=1.0`, defaulting to `0.5`).
    pub fn new(ratio: f32) -> Self {
        let ratio = sanitize_ratio(ratio, DEFAULT_RATIO);
        Self {
            ratio,
            default_ratio: ratio,
        }
    }

    /// Returns the current split ratio in `0.0..=1.0`.
    pub fn ratio(&self) -> f32 {
        self.ratio
    }

    /// Returns the reset target ratio used by double-click or `Enter`.
    pub fn default_ratio(&self) -> f32 {
        self.default_ratio
    }

    /// Updates the split ratio (clamped to `0.0..=1.0`) and notifies observers on change.
    pub fn set_ratio(&mut self, ratio: f32, cx: &mut Context<Self>) {
        if !ratio.is_finite() {
            return;
        }
        let clamped = ratio.clamp(0.0, 1.0);
        if (clamped - self.ratio).abs() > f32::EPSILON {
            self.ratio = clamped;
            cx.notify();
        }
    }

    /// Updates the reset target ratio used by [`Self::reset`].
    pub fn set_default_ratio(&mut self, default_ratio: f32) {
        self.default_ratio = sanitize_ratio(default_ratio, self.default_ratio);
    }

    /// Resets the current ratio back to [`Self::default_ratio`] and notifies observers on change.
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.set_ratio(self.default_ratio, cx);
    }
}

/// Composable, arbitrarily nestable two-pane Material 3 split layout with a draggable
/// and keyboard-accessible splitter handle.
#[derive(IntoElement)]
pub struct SplitPane {
    id: ElementId,
    axis: SplitAxis,
    first: AnyElement,
    second: AnyElement,
    state: Option<Entity<SplitPaneState>>,
    controlled_ratio: Option<f32>,
    default_ratio: Option<f32>,
    min_first: Pixels,
    min_second: Pixels,
    resizable: bool,
    keyboard_step: f32,
    handle_label: Option<SharedString>,
    handle_sizes: DragHandleSizes,
    handle_colors: DragHandleColors,
    handle_shapes: DragHandleShapes,
    interaction_source: Option<Entity<InteractionSource>>,
    on_ratio_change: Option<RatioRequest>,
    style: StyleRefinement,
}

impl SplitPane {
    /// Creates a horizontal split pane dividing `first` and `second`.
    pub fn new(
        id: impl Into<ElementId>,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            axis: SplitAxis::Horizontal,
            first: first.into_any_element(),
            second: second.into_any_element(),
            state: None,
            controlled_ratio: None,
            default_ratio: None,
            min_first: px(0.),
            min_second: px(0.),
            resizable: true,
            keyboard_step: DEFAULT_KEYBOARD_STEP,
            handle_label: None,
            handle_sizes: DragHandleSizes::default(),
            handle_colors: DragHandleColors::default(),
            handle_shapes: DragHandleShapes::default(),
            interaction_source: None,
            on_ratio_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Creates a side-by-side ([`SplitAxis::Horizontal`]) split pane.
    pub fn horizontal(
        id: impl Into<ElementId>,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self::new(id, first, second).axis(SplitAxis::Horizontal)
    }

    /// Creates a top-to-bottom ([`SplitAxis::Vertical`]) split pane.
    pub fn vertical(
        id: impl Into<ElementId>,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self::new(id, first, second).axis(SplitAxis::Vertical)
    }

    /// Sets the split orientation ([`SplitAxis::Horizontal`] or [`SplitAxis::Vertical`]).
    pub fn axis(mut self, axis: SplitAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Binds a caller-owned [`SplitPaneState`] entity for uncontrolled ratio persistence.
    pub fn state(mut self, state: &Entity<SplitPaneState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Sets a controlled split ratio in `0.0..=1.0`.
    ///
    /// When set, user drags and keyboard edits report the requested ratio through
    /// [`Self::on_ratio_change`] without mutating internal state.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.controlled_ratio = Some(sanitize_ratio(ratio, DEFAULT_RATIO));
        self
    }

    /// Sets the initial ratio (for uncontrolled usage) and the reset ratio for
    /// double-clicking the handle or pressing `Enter`.
    pub fn default_ratio(mut self, ratio: f32) -> Self {
        self.default_ratio = Some(sanitize_ratio(ratio, DEFAULT_RATIO));
        self
    }

    /// Sets the minimum logical pixel extent of the first pane along the split axis.
    pub fn min_first(mut self, min: Pixels) -> Self {
        self.min_first = sanitize_non_negative_px(min);
        self
    }

    /// Sets the minimum logical pixel extent of the second pane along the split axis.
    pub fn min_second(mut self, min: Pixels) -> Self {
        self.min_second = sanitize_non_negative_px(min);
        self
    }

    /// Enables or disables interactive resizing. Defaults to `true`.
    ///
    /// When `false`, the splitter renders a passive hairline divider with no focus stop or drag capture.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Sets the ratio increment applied per arrow key press or accessibility step.
    /// Defaults to `0.05` (5%).
    pub fn keyboard_step(mut self, step: f32) -> Self {
        if step.is_finite() && step > 0.0 && step <= 1.0 {
            self.keyboard_step = step;
        }
        self
    }

    /// Sets the accessible label exposed on the splitter handle (defaults to `"Resize panes"`).
    pub fn handle_accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.handle_label = (!label.trim().is_empty()).then_some(label);
        self
    }

    /// Overrides the resting, pressed, and dragged Material handle pill sizes.
    pub fn handle_sizes(mut self, sizes: DragHandleSizes) -> Self {
        self.handle_sizes = sizes;
        self
    }

    /// Overrides the resting, pressed, and dragged Material handle pill fill colors.
    pub fn handle_colors(mut self, colors: DragHandleColors) -> Self {
        self.handle_colors = colors;
        self
    }

    /// Overrides the resting, pressed, and dragged Material handle pill corner shapes.
    pub fn handle_shapes(mut self, shapes: DragHandleShapes) -> Self {
        self.handle_shapes = shapes;
        self
    }

    /// Observes hover, press, drag, and keyboard focus of the splitter handle under `(id, "handle")`.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }

    /// Invoked whenever pointer dragging, keyboard keys, double-click reset, or
    /// assistive technology requests a new ratio in `0.0..=1.0`.
    pub fn on_ratio_change(
        mut self,
        callback: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_ratio_change = Some(Rc::new(callback));
        self
    }
}

impl Styled for SplitPane {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn sanitize_ratio(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        fallback
    }
}

/// Resolves `(effective_ratio, min_ratio, max_ratio)` given container and minimum extents.
fn clamp_ratio(
    ratio: f32,
    total_extent: Pixels,
    handle_extent: Pixels,
    min_first: Pixels,
    min_second: Pixels,
) -> (f32, f32, f32) {
    let ratio = sanitize_ratio(ratio, DEFAULT_RATIO);
    let min_first = sanitize_non_negative_px(min_first);
    let min_second = sanitize_non_negative_px(min_second);
    let usable = (total_extent - handle_extent).max(px(0.));
    let usable_f = f32::from(usable);
    if usable_f <= 0.0 || !usable_f.is_finite() {
        return (ratio, 0.0, 1.0);
    }
    let min_first_f = f32::from(min_first);
    let min_second_f = f32::from(min_second);
    if min_first_f + min_second_f <= usable_f {
        let min_r = (min_first_f / usable_f).clamp(0.0, 1.0);
        let max_r = (1.0 - min_second_f / usable_f).clamp(min_r, 1.0);
        (ratio.clamp(min_r, max_r), min_r, max_r)
    } else {
        let sum = min_first_f + min_second_f;
        let balanced = if sum > 0.0 {
            (min_first_f / sum).clamp(0.0, 1.0)
        } else {
            DEFAULT_RATIO
        };
        (balanced, balanced, balanced)
    }
}

fn default_pill_size(axis: SplitAxis, active: bool) -> Size<Pixels> {
    let (thickness, length) = if active {
        (ACTIVE_THICKNESS, ACTIVE_LENGTH)
    } else {
        (REST_THICKNESS, REST_LENGTH)
    };
    match axis {
        SplitAxis::Horizontal => size(thickness, length),
        SplitAxis::Vertical => size(length, thickness),
    }
}

fn sanitize_pill_size(value: Option<Size<Pixels>>, fallback: Size<Pixels>) -> Size<Pixels> {
    value.map_or(fallback, |value| {
        size(
            if f32::from(value.width).is_finite() && value.width > px(0.) {
                value.width
            } else {
                fallback.width
            },
            if f32::from(value.height).is_finite() && value.height > px(0.) {
                value.height
            } else {
                fallback.height
            },
        )
    })
}

fn parse_a11y_ratio(data: Option<&ActionData>) -> Option<f32> {
    match data? {
        ActionData::NumericValue(value) if value.is_finite() => Some((*value as f32) / 100.0),
        ActionData::Value(text) => {
            let trimmed = text.trim();
            if let Some(percent) = trimmed.strip_suffix('%') {
                percent.trim().parse::<f32>().ok().map(|v| v / 100.0)
            } else {
                let parsed = trimmed.parse::<f32>().ok()?;
                if parsed > 1.0 {
                    Some(parsed / 100.0)
                } else {
                    Some(parsed)
                }
            }
        }
        _ => None,
    }
}

impl RenderOnce for SplitPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let direction = theme.layout.direction;
        let outline = color(theme.colors.color(ColorRole::Outline));
        let outline_variant = color(theme.colors.color(ColorRole::OutlineVariant));
        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let ring = color(theme.colors.color(ColorRole::Secondary));

        let initial_default = self.default_ratio.unwrap_or(DEFAULT_RATIO);
        let internal_state = if self.state.is_none() && self.controlled_ratio.is_none() {
            Some(
                window.use_keyed_state((self.id.clone(), "split-pane-ratio"), cx, |_, _| {
                    SplitPaneState::new(initial_default)
                }),
            )
        } else {
            None
        };
        let backing_state = self.state.clone().or(internal_state);
        let raw_ratio = if let Some(controlled) = self.controlled_ratio {
            controlled
        } else if let Some(state) = &backing_state {
            state.read(cx).ratio()
        } else {
            initial_default
        };
        let reset_ratio = self
            .default_ratio
            .or_else(|| backing_state.as_ref().map(|s| s.read(cx).default_ratio()))
            .unwrap_or(DEFAULT_RATIO);

        let measured_bounds = window
            .use_keyed_state((self.id.clone(), "split-pane-bounds"), cx, |_, _| {
                Rc::new(Cell::new(Bounds::<Pixels>::default()))
            })
            .read(cx)
            .clone();
        let current_bounds = measured_bounds.get();
        let total_extent = match self.axis {
            SplitAxis::Horizontal => current_bounds.size.width,
            SplitAxis::Vertical => current_bounds.size.height,
        };
        let handle_extent = if self.resizable {
            HANDLE_GUTTER
        } else {
            PASSIVE_DIVIDER
        };
        let usable_extent = (total_extent - handle_extent).max(px(0.));
        let (effective_ratio, min_ratio, max_ratio) = clamp_ratio(
            raw_ratio,
            total_extent,
            handle_extent,
            self.min_first,
            self.min_second,
        );

        let axis = self.axis;
        let first_id: ElementId = (self.id.clone(), "first").into();
        let second_id: ElementId = (self.id.clone(), "second").into();
        let handle_id: ElementId = (self.id.clone(), "handle").into();

        let apply_mins_on_unmeasured = f32::from(total_extent) <= 0.0;
        let first_pane = {
            let mut pane = div()
                .id(first_id)
                .test_support()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .child(self.first);
            if effective_ratio <= 0.0 {
                pane = pane.flex_none();
                pane = match axis {
                    SplitAxis::Horizontal => pane.w(px(0.)).h_full(),
                    SplitAxis::Vertical => pane.h(px(0.)).w_full(),
                };
            } else if effective_ratio >= 1.0 {
                pane = pane.flex_1();
                pane = match axis {
                    SplitAxis::Horizontal => pane.h_full(),
                    SplitAxis::Vertical => pane.w_full(),
                };
            } else {
                pane.style().flex_basis = Some(px(0.).into());
                pane.style().flex_grow = Some(effective_ratio);
                pane.style().flex_shrink = Some(1.0);
                pane = match axis {
                    SplitAxis::Horizontal => pane
                        .h_full()
                        .when(apply_mins_on_unmeasured && self.min_first > px(0.), |el| {
                            el.min_w(self.min_first)
                        }),
                    SplitAxis::Vertical => pane
                        .w_full()
                        .when(apply_mins_on_unmeasured && self.min_first > px(0.), |el| {
                            el.min_h(self.min_first)
                        }),
                };
            }
            pane
        };

        let second_pane = {
            let mut pane = div()
                .id(second_id)
                .test_support()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .child(self.second);
            if effective_ratio >= 1.0 {
                pane = pane.flex_none();
                pane = match axis {
                    SplitAxis::Horizontal => pane.w(px(0.)).h_full(),
                    SplitAxis::Vertical => pane.h(px(0.)).w_full(),
                };
            } else if effective_ratio <= 0.0 {
                pane = pane.flex_1();
                pane = match axis {
                    SplitAxis::Horizontal => pane.h_full(),
                    SplitAxis::Vertical => pane.w_full(),
                };
            } else {
                pane.style().flex_basis = Some(px(0.).into());
                pane.style().flex_grow = Some(1.0 - effective_ratio);
                pane.style().flex_shrink = Some(1.0);
                pane = match axis {
                    SplitAxis::Horizontal => pane
                        .h_full()
                        .when(apply_mins_on_unmeasured && self.min_second > px(0.), |el| {
                            el.min_w(self.min_second)
                        }),
                    SplitAxis::Vertical => pane
                        .w_full()
                        .when(apply_mins_on_unmeasured && self.min_second > px(0.), |el| {
                            el.min_h(self.min_second)
                        }),
                };
            }
            pane
        };

        let separator = if self.resizable {
            let handle_state = window.use_keyed_state(
                (self.id.clone(), "split-handle-state"),
                cx,
                SplitHandleState::new,
            );
            let tracker = self
                .interaction_source
                .as_ref()
                .map(|source| InteractionSource::track(source, &handle_id, window, cx));
            let (focus, interaction) = handle_state.update(cx, |state, cx| {
                if (state.direction != direction || state.axis != axis || !state.resizable)
                    && state.press.is_some()
                {
                    state.end(window);
                }
                state.axis = axis;
                state.direction = direction;
                state.resizable = true;
                state.tracker = tracker;
                state.record(window, cx);
                (state.focus.clone(), state.snapshot(window))
            });

            let parent_view = window.current_view();
            let on_ratio_change = self.on_ratio_change.map(|callback| {
                let bound = ThemeScope::bind_arg(
                    move |ratio: f32, window: &mut Window, cx: &mut App| {
                        callback(ratio, window, cx);
                    },
                    window,
                    cx,
                );
                Rc::new(move |ratio: f32, window: &mut Window, cx: &mut App| {
                    bound(ratio, window, cx);
                }) as RatioRequest
            });
            let controlled = self.controlled_ratio.is_some();
            let request: RatioRequest = Rc::new(move |next_ratio: f32, window, cx| {
                if !controlled && let Some(state) = &backing_state {
                    state.update(cx, |state, cx| state.set_ratio(next_ratio, cx));
                }
                if let Some(callback) = &on_ratio_change {
                    callback(next_ratio, window, cx);
                }
                cx.notify(parent_view);
            });

            let binding = Rc::new(SplitResizeBinding {
                axis,
                direction,
                ratio: effective_ratio,
                default_ratio: reset_ratio,
                min_ratio,
                max_ratio,
                usable_extent,
                request,
            });

            let resting =
                sanitize_pill_size(self.handle_sizes.resting, default_pill_size(axis, false));
            let pressed =
                sanitize_pill_size(self.handle_sizes.pressed, default_pill_size(axis, true));
            let dragged =
                sanitize_pill_size(self.handle_sizes.dragged, default_pill_size(axis, true));
            let (mark, tint, shape) = if interaction.dragged {
                (
                    dragged,
                    self.handle_colors.dragged.unwrap_or(on_surface),
                    self.handle_shapes
                        .dragged
                        .unwrap_or(CornerRole::Medium.shape()),
                )
            } else if interaction.pressed {
                (
                    pressed,
                    self.handle_colors.pressed.unwrap_or(on_surface),
                    self.handle_shapes
                        .pressed
                        .unwrap_or(CornerRole::Medium.shape()),
                )
            } else {
                (
                    resting,
                    self.handle_colors.resting.unwrap_or(outline),
                    self.handle_shapes
                        .resting
                        .unwrap_or(CornerRole::Full.shape()),
                )
            };

            let pointer_state = handle_state.clone();
            let pointer_binding = binding.clone();
            let handle_canvas = canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, cx| {
                    let max_w = (bounds.size.width - px(2.)).max(px(2.));
                    let max_h = (bounds.size.height - px(2.)).max(px(2.));
                    let pill = size(mark.width.min(max_w), mark.height.min(max_h));
                    let mark_bounds = Bounds::new(
                        bounds.center() - point(pill.width / 2., pill.height / 2.),
                        pill,
                    );
                    let [top_left, top_right, bottom_right, bottom_left] = shape
                        .radii(f32::from(pill.width), f32::from(pill.height), direction)
                        .map(px);
                    window.paint_quad(fill(mark_bounds, tint).corner_radii(Corners {
                        top_left,
                        top_right,
                        bottom_right,
                        bottom_left,
                    }));
                    if (interaction.hovered || interaction.focus_visible)
                        && let Some(path) = Shape::rounded(mark_bounds, shape, direction)
                    {
                        let mut feedback = InteractionState::default();
                        feedback.hovered = interaction.hovered;
                        feedback.focus_visible = interaction.focus_visible;
                        InteractionFeedback::new(feedback, on_surface, ring).paint(
                            &path,
                            None,
                            cx.background_executor().now(),
                            cx.reduce_motion(),
                            window,
                        );
                    }
                    pointer_listeners(pointer_state, hitbox, pointer_binding, window);
                },
            )
            .size_full();

            let label = self
                .handle_label
                .unwrap_or_else(|| SharedString::from(DEFAULT_HANDLE_LABEL));
            let step = self.keyboard_step;
            let inc_binding = binding.clone();
            let dec_binding = binding.clone();
            let set_binding = binding.clone();
            let key_binding = binding;
            let a11y_id = SharedString::from(format!("{}-handle", self.id));
            let value_pct = (effective_ratio * 100.0).round();
            let min_pct = (min_ratio * 100.0).round();
            let max_pct = (max_ratio * 100.0).round();
            let step_pct = (step * 100.0).round().max(1.0);
            let value_text = SharedString::from(format!("{}%", value_pct as u32));

            div()
                .id(handle_id)
                .test_support()
                .flex_none()
                .when(axis == SplitAxis::Horizontal, |el| {
                    el.w(HANDLE_GUTTER).h_full().cursor_col_resize()
                })
                .when(axis == SplitAxis::Vertical, |el| {
                    el.h(HANDLE_GUTTER).w_full().cursor_row_resize()
                })
                .track_focus(&focus)
                .role(Role::Splitter)
                .accessibility_id(a11y_id)
                .aria_label(label)
                .aria_orientation(match axis {
                    SplitAxis::Horizontal => Orientation::Vertical,
                    SplitAxis::Vertical => Orientation::Horizontal,
                })
                .aria_value(value_text)
                .aria_numeric_value(f64::from(value_pct))
                .aria_min_numeric_value(f64::from(min_pct))
                .aria_max_numeric_value(f64::from(max_pct))
                .aria_numeric_value_step(f64::from(step_pct))
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    inc_binding.request_ratio(inc_binding.ratio + step, window, cx);
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    dec_binding.request_ratio(dec_binding.ratio - step, window, cx);
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    if let Some(ratio) = parse_a11y_ratio(data) {
                        set_binding.request_ratio(ratio, window, cx);
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let next = match (axis, event.keystroke.key.as_str()) {
                        (SplitAxis::Horizontal, "left") => {
                            let delta = if direction == Direction::Rtl {
                                step
                            } else {
                                -step
                            };
                            key_binding.ratio + delta
                        }
                        (SplitAxis::Horizontal, "right") => {
                            let delta = if direction == Direction::Rtl {
                                -step
                            } else {
                                step
                            };
                            key_binding.ratio + delta
                        }
                        (SplitAxis::Vertical, "up") => key_binding.ratio - step,
                        (SplitAxis::Vertical, "down") => key_binding.ratio + step,
                        (_, "home") => key_binding.min_ratio,
                        (_, "end") => key_binding.max_ratio,
                        (_, "enter") => key_binding.default_ratio,
                        _ => return,
                    };
                    key_binding.request_ratio(next, window, cx);
                    cx.stop_propagation();
                })
                .child(handle_canvas)
                .into_any_element()
        } else {
            div()
                .id(handle_id)
                .test_support()
                .flex_none()
                .bg(outline_variant)
                .when(axis == SplitAxis::Horizontal, |el| {
                    el.w(PASSIVE_DIVIDER).h_full()
                })
                .when(axis == SplitAxis::Vertical, |el| {
                    el.h(PASSIVE_DIVIDER).w_full()
                })
                .into_any_element()
        };

        let measure = measured_bounds;
        let bounds_probe = canvas(
            move |bounds, window, _| {
                let previous = measure.replace(bounds);
                if previous.size != bounds.size {
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let mut root = div()
            .id(self.id)
            .test_support()
            .size_full()
            .min_w_0()
            .min_h_0()
            .relative()
            .flex()
            .when(axis == SplitAxis::Horizontal, |el| {
                if direction == Direction::Rtl {
                    el.flex_row_reverse()
                } else {
                    el.flex_row()
                }
            })
            .when(axis == SplitAxis::Vertical, Styled::flex_col)
            .child(bounds_probe)
            .child(first_pane)
            .child(separator)
            .child(second_pane);
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_ratio_enforces_minimum_pane_sizes_and_tiny_containers() {
        // 416px total - 16px handle = 400px usable. min_first = 100 (0.25), min_second = 100 (0.75).
        let (eff, min_r, max_r) = clamp_ratio(0.1, px(416.), px(16.), px(100.), px(100.));
        assert!((min_r - 0.25).abs() < 1e-5);
        assert!((max_r - 0.75).abs() < 1e-5);
        assert!((eff - 0.25).abs() < 1e-5);

        let (eff, _, _) = clamp_ratio(0.95, px(416.), px(16.), px(100.), px(100.));
        assert!((eff - 0.75).abs() < 1e-5);

        let (eff, _, _) = clamp_ratio(0.5, px(416.), px(16.), px(100.), px(100.));
        assert!((eff - 0.5).abs() < 1e-5);

        // When container is narrower than min_first + min_second, split proportionally.
        let (eff, min_r, max_r) = clamp_ratio(0.8, px(116.), px(16.), px(100.), px(300.));
        assert!((eff - 0.25).abs() < 1e-5);
        assert!((min_r - 0.25).abs() < 1e-5);
        assert!((max_r - 0.25).abs() < 1e-5);

        // Unmeasured container (0px) preserves sanitized ratio.
        let (eff, min_r, max_r) = clamp_ratio(0.35, px(0.), px(16.), px(80.), px(80.));
        assert!((eff - 0.35).abs() < 1e-5);
        assert_eq!(min_r, 0.0);
        assert_eq!(max_r, 1.0);

        // Non-finite ratio falls back safely to 0.5.
        let (eff, _, _) = clamp_ratio(f32::NAN, px(416.), px(16.), px(0.), px(0.));
        assert_eq!(eff, 0.5);
    }

    #[test]
    fn parse_a11y_ratio_handles_numeric_and_percentage_values() {
        assert_eq!(
            parse_a11y_ratio(Some(&ActionData::NumericValue(60.0))),
            Some(0.6)
        );
        assert_eq!(
            parse_a11y_ratio(Some(&ActionData::Value("45%".into()))),
            Some(0.45)
        );
        assert_eq!(
            parse_a11y_ratio(Some(&ActionData::Value("0.3".into()))),
            Some(0.3)
        );
        assert_eq!(
            parse_a11y_ratio(Some(&ActionData::NumericValue(f64::NAN))),
            None
        );
    }
}
