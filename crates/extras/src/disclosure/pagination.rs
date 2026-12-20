use std::{cell::Cell, f32::consts::PI, rc::Rc};

use gpui::{
    AccessibleAction, App, Axis, BorderStyle, Bounds, ContentMask, Corners, ElementId, FocusHandle,
    Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
    quad, radians, size,
};
use gpui_base::{
    Button as BaseButton, Pagination as BasePagination, PaginationItem as BasePaginationItem,
    PaginationState as BasePaginationState, TestSupportExt,
};
use gpui_material_components::{Icon, IconName, Text};
use gpui_material_foundation::{
    FocusRingPlacement, ThemeScope, animate, animate_with_status, clamp_sliding_span, color,
    control_feedback::{
        activate_feedback, feedback_overlay, feedback_target, keyed_focus_in_scope, ripple_state,
    },
    current_material_strings, current_material_theme_rc, mix_color, move_roving_focus,
};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY,
    Direction, MotionKind, MotionSpec, MotionSpeed, TypeRole,
};

type PageChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type PageLabelFormatter = Rc<dyn Fn(usize, bool) -> SharedString>;

/// Per-instance color overrides for [`Pagination`]. Omitted fields use the window theme.
#[derive(Clone, Copy, Debug, Default)]
pub struct PaginationColors {
    /// Background color for the active page pill (defaults to `PrimaryContainer`).
    pub active_container: Option<Hsla>,
    /// Foreground color for the active page number (defaults to `OnPrimaryContainer`).
    pub active_content: Option<Hsla>,
    /// Optional background color for inactive page pills (defaults to transparent).
    pub inactive_container: Option<Hsla>,
    /// Foreground color for inactive page numbers (defaults to `OnSurface`).
    pub inactive_content: Option<Hsla>,
    /// Foreground color for ellipsis indicators (defaults to `OnSurfaceVariant`).
    pub ellipsis: Option<Hsla>,
    /// Foreground color for disabled controls (defaults to `OnSurface` at 38% opacity).
    pub disabled_content: Option<Hsla>,
}

/// Material 3 desktop pagination bar wrapping `gpui_base::Pagination`.
///
/// Renders RTL-mirrored previous and next icon buttons, active `PrimaryContainer` page
/// pills, and ellipsis truncation for long page ranges. The application owns `current_page`
/// and applies requested updates from [`Self::on_change`].
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    current_page: usize,
    total_pages: usize,
    visible_pages: usize,
    show_first_last: bool,
    disabled: bool,
    accessible_label: Option<SharedString>,
    first_label: Option<SharedString>,
    previous_label: Option<SharedString>,
    next_label: Option<SharedString>,
    last_label: Option<SharedString>,
    page_label: Option<PageLabelFormatter>,
    shape: Option<CornerShape>,
    colors: PaginationColors,
    on_change: Option<PageChangeHandler>,
}

impl Pagination {
    /// Creates a controlled Material 3 pagination bar for 1-based `current_page` out of
    /// `total_pages`. Values below `1` are clamped into `1..=total_pages.max(1)`.
    pub fn new(id: impl Into<ElementId>, current_page: usize, total_pages: usize) -> Self {
        Self {
            id: id.into(),
            current_page,
            total_pages,
            visible_pages: 5,
            show_first_last: false,
            disabled: false,
            accessible_label: None,
            first_label: None,
            previous_label: None,
            next_label: None,
            last_label: None,
            page_label: None,
            shape: None,
            colors: PaginationColors::default(),
            on_change: None,
        }
    }

    /// Sets the visible page budget used before inserting ellipses (clamped to at least `5`).
    pub fn visible_pages(mut self, visible_pages: usize) -> Self {
        self.visible_pages = visible_pages.max(5);
        self
    }

    /// Shows or hides optional first-page and last-page jump buttons at the bar's ends
    /// (defaults to `false`).
    pub fn show_first_last(mut self, show: bool) -> Self {
        self.show_first_last = show;
        self
    }

    /// Disables previous/next/first/last buttons and all page pills.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the `Role::Navigation` landmark name (defaults to
    /// [`gpui_material_theme::MaterialStrings::pagination`], `"Pagination"`).
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Overrides the accessible name of the optional first-page button when
    /// [`Self::show_first_last`] is enabled.
    pub fn first_label(mut self, label: impl Into<SharedString>) -> Self {
        self.first_label = Some(label.into());
        self
    }

    /// Overrides the accessible name of the previous-page button (defaults to
    /// [`gpui_material_theme::MaterialStrings::previous_page`], `"Previous page"`).
    pub fn previous_label(mut self, label: impl Into<SharedString>) -> Self {
        self.previous_label = Some(label.into());
        self
    }

    /// Overrides the accessible name of the next-page button (defaults to
    /// [`gpui_material_theme::MaterialStrings::next_page`], `"Next page"`).
    pub fn next_label(mut self, label: impl Into<SharedString>) -> Self {
        self.next_label = Some(label.into());
        self
    }

    /// Overrides the accessible name of the optional last-page button when
    /// [`Self::show_first_last`] is enabled.
    pub fn last_label(mut self, label: impl Into<SharedString>) -> Self {
        self.last_label = Some(label.into());
        self
    }

    /// Customizes the accessible label of each numbered page button, receiving the 1-based
    /// `page` number and whether it is the currently active page.
    ///
    /// When omitted, formats using [`gpui_material_theme::MaterialStrings::page`] and
    /// [`gpui_material_theme::MaterialStrings::current_page`] (e.g. `"Page 2"` /
    /// `"Page 2, current page"`).
    pub fn page_label(mut self, format: impl Fn(usize, bool) -> SharedString + 'static) -> Self {
        self.page_label = Some(Rc::new(format));
        self
    }

    /// Overrides the corner shape of page number pills (defaults to `CornerRole::Full`).
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Overrides active, inactive, ellipsis, and disabled colors.
    pub fn colors(mut self, colors: PaginationColors) -> Self {
        self.colors = colors;
        self
    }

    /// Handles a requested 1-based page change.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn resolved_items(state: &BasePaginationState) -> Vec<BasePaginationItem> {
    let items = state.items();
    if items.is_empty() {
        vec![BasePaginationItem::Page(1)]
    } else {
        items
    }
}

struct PaginationIndicatorState {
    visible: Rc<Cell<bool>>,
    direction: Rc<Cell<Direction>>,
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let density = theme.layout.density;
        let reduced_motion = cx.reduce_motion();

        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));
        let primary_container = color(theme.colors.color(ColorRole::PrimaryContainer));
        let on_primary_container = color(theme.colors.color(ColorRole::OnPrimaryContainer));
        let focus_ring = color(theme.colors.color(ColorRole::Secondary));
        let disabled_fg = self
            .colors
            .disabled_content
            .unwrap_or_else(|| on_surface.opacity(DISABLED_CONTENT_OPACITY));

        let active_bg = self.colors.active_container.unwrap_or(primary_container);
        let active_fg = self.colors.active_content.unwrap_or(on_primary_container);
        let inactive_fg = self.colors.inactive_content.unwrap_or(on_surface);
        let ellipsis_fg = self.colors.ellipsis.unwrap_or(on_surface_variant);
        let pill_shape = self.shape.unwrap_or_else(|| CornerRole::Full.shape());
        let pill_size = px(density.visual_size(36.0).max(32.0));
        let indicator_color = if self.disabled {
            on_surface.opacity(DISABLED_CONTAINER_OPACITY)
        } else {
            active_bg
        };
        let indicator_motion =
            theme
                .motion
                .spec(MotionKind::Spatial, MotionSpeed::Fast, reduced_motion);
        let effects_motion =
            theme
                .motion
                .spec(MotionKind::Effects, MotionSpeed::Fast, reduced_motion);

        let indicator_state =
            window.use_keyed_state((self.id.clone(), "pagination-indicator"), cx, |_, _| {
                PaginationIndicatorState {
                    visible: Rc::new(Cell::new(false)),
                    direction: Rc::new(Cell::new(direction)),
                }
            });
        let (indicator_visible, indicator_direction) = {
            let state = indicator_state.read(cx);
            (state.visible.clone(), state.direction.clone())
        };
        let active_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let pages_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let animated_capsule: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));

        let mut base_state = BasePaginationState::new(self.current_page, self.total_pages)
            .visible_pages(self.visible_pages)
            .disabled(self.disabled);
        if let Some(on_change) = self.on_change {
            base_state = base_state.on_change(move |page, window, cx| {
                on_change(page, window, cx);
            });
        }

        let current_page = base_state.current_page();
        let total_pages = base_state.total_pages();
        let prev_target = base_state.previous_page();
        let next_target = base_state.next_page();
        let first_target = (self.show_first_last && prev_target.is_some()).then_some(1);
        let last_target = (self.show_first_last && next_target.is_some()).then_some(total_pages);
        let items = resolved_items(&base_state);

        let strings = current_material_strings(window, cx);
        let nav_label = self
            .accessible_label
            .unwrap_or_else(|| SharedString::from(strings.pagination.clone()));
        let first_label = self
            .first_label
            .unwrap_or_else(|| SharedString::from(format!("{} 1", strings.page)));
        let prev_label = self
            .previous_label
            .unwrap_or_else(|| SharedString::from(strings.previous_page.clone()));
        let next_label = self
            .next_label
            .unwrap_or_else(|| SharedString::from(strings.next_page.clone()));
        let last_label = self
            .last_label
            .unwrap_or_else(|| SharedString::from(format!("{} {total_pages}", strings.page)));
        let page_word = strings.page.clone();
        let current_page_suffix = strings.current_page.clone();
        drop(strings);

        let first_id = ElementId::from((self.id.clone(), "first"));
        let prev_id = ElementId::from((self.id.clone(), "previous"));
        let next_id = ElementId::from((self.id.clone(), "next"));
        let last_id = ElementId::from((self.id.clone(), "last"));
        let first_focus = self
            .show_first_last
            .then(|| keyed_focus_in_scope(&self.id, "first", None, window, cx));
        let prev_focus = keyed_focus_in_scope(&self.id, "previous", None, window, cx);
        let next_focus = keyed_focus_in_scope(&self.id, "next", None, window, cx);
        let last_focus = self
            .show_first_last
            .then(|| keyed_focus_in_scope(&self.id, "last", None, window, cx));

        let mut roving: Vec<(FocusHandle, bool)> = Vec::with_capacity(items.len() + 4);
        let first_roving_ix = first_focus.as_ref().map(|handle| {
            let ix = roving.len();
            roving.push((handle.clone(), first_target.is_some()));
            ix
        });
        let prev_roving_ix = roving.len();
        roving.push((prev_focus.clone(), prev_target.is_some()));

        let mut page_focuses: Vec<Option<(FocusHandle, usize)>> = Vec::with_capacity(items.len());
        let mut active_page_roving_ix: Option<usize> = None;
        for item in &items {
            match item {
                BasePaginationItem::Page(page) => {
                    let handle =
                        keyed_focus_in_scope(&self.id, format!("page-{page}"), None, window, cx);
                    let ix = roving.len();
                    if *page == current_page && !self.disabled {
                        active_page_roving_ix = Some(ix);
                    }
                    roving.push((handle.clone(), !self.disabled));
                    page_focuses.push(Some((handle, ix)));
                }
                BasePaginationItem::Ellipsis(_) => page_focuses.push(None),
            }
        }
        let next_roving_ix = roving.len();
        roving.push((next_focus.clone(), next_target.is_some()));
        let last_roving_ix = last_focus.as_ref().map(|handle| {
            let ix = roving.len();
            roving.push((handle.clone(), last_target.is_some()));
            ix
        });

        let active_tab_stop = roving
            .iter()
            .position(|(focus, enabled)| *enabled && focus.is_focused(window))
            .or(active_page_roving_ix)
            .or_else(|| roving.iter().position(|(_, enabled)| *enabled));

        let nav_icon_shape = CornerRole::Full.shape();
        let build_nav_button = |btn_id: ElementId,
                                label: SharedString,
                                icon_el: gpui::AnyElement,
                                focus: FocusHandle,
                                roving_ix: usize,
                                target: Option<usize>,
                                window: &mut Window,
                                cx: &mut App| {
            let enabled = target.is_some();
            let is_tab_stop = enabled && active_tab_stop == Some(roving_ix);
            let feedback = ripple_state(&btn_id, enabled, window, cx);
            let interaction = feedback.borrow().interaction(enabled, &focus, window);
            let fg = if enabled {
                on_surface_variant
            } else {
                disabled_fg
            };

            let mut button = BaseButton::new(btn_id)
                .accessibility_label(label)
                .disabled(!enabled)
                .track_focus(&focus)
                .tab_stop(is_tab_stop)
                .relative()
                .w(pill_size)
                .h(pill_size)
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(fg)
                .when(enabled, Styled::cursor_pointer)
                .child(
                    feedback_overlay(
                        feedback.clone(),
                        nav_icon_shape,
                        direction,
                        interaction,
                        fg,
                        focus_ring,
                    )
                    .focus_ring_placement(FocusRingPlacement::Outer),
                )
                .child(icon_el);

            if let Some(target_page) = target {
                let click_state = base_state.clone();
                let a11y_state = base_state.clone();
                let request_click = Rc::new(ThemeScope::bind_action(
                    move |window, cx| click_state.request_page(target_page, window, cx),
                    window,
                    cx,
                ));
                let request_a11y = Rc::new(ThemeScope::bind_action(
                    move |window, cx| a11y_state.request_page(target_page, window, cx),
                    window,
                    cx,
                ));
                button = feedback_target(button, feedback.clone(), true, Some(focus));
                let click_feedback = feedback;
                button = button
                    .on_click(move |event, window, cx| {
                        if click_feedback.borrow().blocks_activation(event) {
                            return;
                        }
                        activate_feedback(event, &click_feedback, window, cx);
                        request_click(window, cx);
                        cx.stop_propagation();
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        request_a11y(window, cx);
                    });
            }
            button
        };

        let double_chevron = |points_start: bool| {
            let icon = || {
                let mut ic = Icon::new(IconName::ChevronRight)
                    .size(px(16.))
                    .inherit_color()
                    .mirror_in_rtl(true);
                if points_start {
                    ic = ic.rotate(radians(PI));
                }
                ic
            };
            div()
                .flex()
                .items_center()
                .justify_center()
                .when(rtl, Styled::flex_row_reverse)
                .child(div().mr(px(-8.)).child(icon()))
                .child(icon())
                .into_any_element()
        };

        let first_button = first_focus.zip(first_roving_ix).map(|(focus, ix)| {
            build_nav_button(
                first_id,
                first_label,
                double_chevron(true),
                focus,
                ix,
                first_target,
                window,
                cx,
            )
        });

        let prev_button = build_nav_button(
            prev_id,
            prev_label,
            Icon::new(IconName::ChevronRight)
                .size(px(20.))
                .inherit_color()
                .rotate(radians(PI))
                .mirror_in_rtl(true)
                .into_any_element(),
            prev_focus,
            prev_roving_ix,
            prev_target,
            window,
            cx,
        );

        let next_button = build_nav_button(
            next_id,
            next_label,
            Icon::new(IconName::ChevronRight)
                .size(px(20.))
                .inherit_color()
                .mirror_in_rtl(true)
                .into_any_element(),
            next_focus,
            next_roving_ix,
            next_target,
            window,
            cx,
        );

        let last_button = last_focus.zip(last_roving_ix).map(|(focus, ix)| {
            build_nav_button(
                last_id,
                last_label,
                double_chevron(false),
                focus,
                ix,
                last_target,
                window,
                cx,
            )
        });

        let clear_active = active_bounds.clone();
        let clear_pages = pages_bounds.clone();
        let clear_capsule = animated_capsule.clone();
        let paint_capsule = animated_capsule.clone();
        let indicator_layer = canvas(
            move |_, _, _| {
                clear_active.set(None);
                clear_pages.set(None);
                clear_capsule.set(None);
            },
            move |row_bounds, _, window, _| {
                let Some(rect) = paint_capsule.get() else {
                    return;
                };
                if rect.size.width <= px(0.) || rect.size.height <= px(0.) {
                    return;
                }
                let [top_left, top_right, bottom_right, bottom_left] = pill_shape
                    .radii(
                        f32::from(rect.size.width),
                        f32::from(rect.size.height),
                        direction,
                    )
                    .map(px);
                let mask = ContentMask { bounds: row_bounds };
                window.with_content_mask(Some(mask), |window| {
                    window.paint_quad(quad(
                        rect,
                        Corners {
                            top_left,
                            top_right,
                            bottom_left,
                            bottom_right,
                        },
                        indicator_color,
                        px(0.),
                        gpui::transparent_black(),
                        BorderStyle::Solid,
                    ));
                });
            },
        )
        .absolute()
        .inset_0();

        let mut nav = BasePagination::new(
            ElementId::from((self.id.clone(), "nav")),
            base_state.clone(),
        )
        .accessibility_label(nav_label)
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.))
        .when(rtl, Styled::flex_row_reverse)
        .on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if !roving
                .iter()
                .any(|(focus, enabled)| *enabled && focus.is_focused(window))
            {
                return;
            }
            let refs: Vec<(&FocusHandle, bool)> = roving
                .iter()
                .map(|(focus, enabled)| (focus, *enabled))
                .collect();
            if move_roving_focus(
                &refs,
                event.keystroke.key.as_str(),
                Axis::Horizontal,
                direction,
                window,
                cx,
            )
            .is_some()
            {
                cx.stop_propagation();
            }
        })
        .child(indicator_layer)
        .children(first_button)
        .child(prev_button);

        let pill_radius = pill_shape.radii(36., 36., direction)[0];
        for (item, page_focus) in items.into_iter().zip(page_focuses) {
            match item {
                BasePaginationItem::Page(page) => {
                    let is_active = page == current_page;
                    let enabled = !self.disabled;
                    let pill_id = ElementId::from((self.id.clone(), format!("page-{page}")));
                    let (focus, roving_ix) =
                        page_focus.expect("page item always allocates focus handle");
                    let is_tab_stop = enabled && active_tab_stop == Some(roving_ix);
                    let feedback = ripple_state(&pill_id, enabled, window, cx);
                    let interaction = feedback.borrow().interaction(enabled, &focus, window);

                    let (bg, fg) = if !enabled {
                        (
                            (!is_active)
                                .then_some(self.colors.inactive_container)
                                .flatten(),
                            disabled_fg,
                        )
                    } else {
                        let active_progress = animate(
                            (pill_id.clone(), "page-active"),
                            f32::from(is_active),
                            effects_motion,
                            window,
                            cx,
                        )
                        .clamp(0., 1.);
                        resolve_page_pill_colors(
                            self.colors.inactive_container,
                            inactive_fg,
                            active_fg,
                            active_progress,
                        )
                    };
                    let aria_name: SharedString = if let Some(formatter) = &self.page_label {
                        formatter(page, is_active)
                    } else if is_active {
                        format!("{page_word} {page}, {current_page_suffix}").into()
                    } else {
                        format!("{page_word} {page}").into()
                    };

                    let state_for_click = base_state.clone();
                    let state_for_a11y = base_state.clone();
                    let request_click = Rc::new(ThemeScope::bind_action(
                        move |window, cx| state_for_click.request_page(page, window, cx),
                        window,
                        cx,
                    ));
                    let request_a11y = Rc::new(ThemeScope::bind_action(
                        move |window, cx| state_for_a11y.request_page(page, window, cx),
                        window,
                        cx,
                    ));

                    let mut pill = BaseButton::new(pill_id)
                        .accessibility_label(aria_name)
                        .disabled(!enabled)
                        .track_focus(&focus)
                        .tab_stop(is_tab_stop)
                        .relative()
                        .min_w(pill_size)
                        .h(pill_size)
                        .px(px(10.))
                        .rounded(px(pill_radius))
                        .when_some(bg, Styled::bg)
                        .aria_selected(is_active)
                        .when(enabled && !is_active, Styled::cursor_pointer)
                        .child({
                            let record_pages = pages_bounds.clone();
                            let record_active = is_active.then(|| active_bounds.clone());
                            canvas(
                                move |bounds, _, _| {
                                    let next = match record_pages.get() {
                                        Some(existing) => existing.union(&bounds),
                                        None => bounds,
                                    };
                                    record_pages.set(Some(next));
                                    if let Some(active_bounds) = &record_active {
                                        active_bounds.set(Some(bounds));
                                    }
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0()
                        })
                        .child(
                            feedback_overlay(
                                feedback.clone(),
                                pill_shape,
                                direction,
                                interaction,
                                fg,
                                focus_ring,
                            )
                            .focus_ring_placement(FocusRingPlacement::Outer),
                        )
                        .child(
                            Text::new(page.to_string())
                                .role(TypeRole::LabelLarge)
                                .emphasized(is_active)
                                .color_override(fg),
                        );

                    if enabled {
                        pill = feedback_target(pill, feedback.clone(), true, Some(focus.clone()));
                        let click_feedback = feedback.clone();
                        pill = pill
                            .on_click(move |event, window, cx| {
                                if click_feedback.borrow().blocks_activation(event) {
                                    return;
                                }
                                activate_feedback(event, &click_feedback, window, cx);
                                request_click(window, cx);
                                cx.stop_propagation();
                            })
                            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                request_a11y(window, cx);
                            });
                    }

                    nav = nav.child(pill);
                }
                BasePaginationItem::Ellipsis(range) => {
                    let ellipsis_id =
                        ElementId::from((self.id.clone(), format!("ellipsis-{}", range.start)));
                    nav = nav.child(
                        div()
                            .id(ellipsis_id)
                            .test_support()
                            .min_w(pill_size)
                            .h(pill_size)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Text::new("…").role(TypeRole::LabelLarge).color_override(
                                if self.disabled {
                                    disabled_fg
                                } else {
                                    ellipsis_fg
                                },
                            )),
                    );
                }
            }
        }

        let pag_id = self.id.clone();
        let read_active = active_bounds;
        let read_pages = pages_bounds;
        let write_capsule = animated_capsule;
        let indicator_probe = canvas(
            move |row_bounds, window, cx| {
                let Some(active) = read_active.get() else {
                    indicator_visible.set(false);
                    indicator_direction.set(direction);
                    write_capsule.set(None);
                    return;
                };
                let was_visible = indicator_visible.replace(true);
                let prev_direction = indicator_direction.replace(direction);
                let effective_motion =
                    if cx.reduce_motion() || !was_visible || prev_direction != direction {
                        MotionSpec::Instant
                    } else {
                        indicator_motion
                    };
                let target_center = f32::from(active.center().x - row_bounds.left());
                let target_width = f32::from(active.size.width);
                let center_sample = animate_with_status(
                    (pag_id.clone(), "indicator-center"),
                    target_center,
                    effective_motion,
                    window,
                    cx,
                );
                let width_sample = animate_with_status(
                    (pag_id.clone(), "indicator-width"),
                    target_width,
                    effective_motion,
                    window,
                    cx,
                );
                let animating = center_sample.is_running() || width_sample.is_running();
                let rect = if animating {
                    let width = px(width_sample.value.max(0.));
                    let left = row_bounds.left() + px(center_sample.value) - width / 2.;
                    let clamp_bounds = read_pages.get().unwrap_or(row_bounds);
                    let min_x = clamp_bounds.left().max(row_bounds.left());
                    let max_x = clamp_bounds.right().min(row_bounds.right());
                    let (clamped_left, clamped_width) =
                        clamp_sliding_span(left, width, min_x, max_x);
                    Bounds::new(
                        point(clamped_left, active.origin.y),
                        size(clamped_width, active.size.height),
                    )
                } else {
                    active
                };
                write_capsule.set(Some(rect));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        nav = nav
            .child(next_button)
            .children(last_button)
            .child(indicator_probe);

        div().id(self.id).test_support().child(nav)
    }
}

fn resolve_page_pill_colors(
    inactive_container: Option<Hsla>,
    inactive_fg: Hsla,
    active_fg: Hsla,
    active_progress: f32,
) -> (Option<Hsla>, Hsla) {
    let progress = active_progress.clamp(0., 1.);
    let bg = inactive_container
        .map(|fill| fill.opacity(1. - progress))
        .filter(|fill| fill.a.is_finite() && fill.a > 0.);
    (bg, mix_color(inactive_fg, active_fg, progress))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_page_still_yields_active_page_one() {
        let state = BasePaginationState::new(1, 1);
        assert_eq!(resolved_items(&state), vec![BasePaginationItem::Page(1)]);
    }

    #[test]
    fn long_page_range_inserts_ellipses() {
        let state = BasePaginationState::new(6, 12).visible_pages(5);
        let items = resolved_items(&state);
        assert!(items.contains(&BasePaginationItem::Page(1)));
        assert!(items.contains(&BasePaginationItem::Page(6)));
        assert!(items.contains(&BasePaginationItem::Page(12)));
        assert!(
            items
                .iter()
                .filter(|item| matches!(item, BasePaginationItem::Ellipsis(_)))
                .count()
                == 2
        );
    }

    #[test]
    fn page_pill_colors_crossfade_foreground_and_fade_inactive_container() {
        let inactive_bg = gpui::hsla(0.5, 0.2, 0.8, 0.8);
        let inactive_fg = gpui::hsla(0.0, 0.0, 0.2, 1.0);
        let active_fg = gpui::hsla(0.6, 0.7, 0.5, 1.0);

        let (bg0, fg0) = resolve_page_pill_colors(Some(inactive_bg), inactive_fg, active_fg, 0.0);
        assert_eq!(bg0, Some(inactive_bg));
        assert_eq!(fg0, inactive_fg);

        let (bg_mid, fg_mid) =
            resolve_page_pill_colors(Some(inactive_bg), inactive_fg, active_fg, 0.5);
        assert!((bg_mid.expect("mid inactive bg").a - 0.4).abs() < 1e-4);
        assert_eq!(fg_mid, mix_color(inactive_fg, active_fg, 0.5));

        let (bg1, fg1) = resolve_page_pill_colors(Some(inactive_bg), inactive_fg, active_fg, 1.0);
        assert_eq!(bg1, None);
        assert_eq!(fg1, active_fg);
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn pagination_inactive_container_fades_smoothly_and_snaps_under_reduce_motion(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::time::Duration;

        use gpui::{AppContext as _, Context, Render, VisualTestContext, hsla};
        use gpui_material_foundation::{MaterialRoot, test::painted_quads};
        use gpui_material_theme::MaterialTheme;

        struct PagHost {
            page: usize,
            inactive_bg: Hsla,
        }

        impl Render for PagHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Pagination::new("pag-fade", self.page, 3).colors(PaginationColors {
                    inactive_container: Some(self.inactive_bg),
                    ..Default::default()
                })
            }
        }

        let draw = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            });
            cx.run_until_parked();
        };

        let inactive_bg = hsla(0.55, 0.4, 0.75, 0.8);
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            gpui_material_components::init_components(cx);
            cx.set_reduce_motion(false);
        });
        let mut view_handle = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            let view = cx.new(|_| PagHost {
                page: 1,
                inactive_bg,
            });
            view_handle = Some(view.clone());
            gpui_base::Root::new(view, window, cx)
        });
        let view = view_handle.expect("pagination host view created");
        draw(cx);
        draw(cx);

        cx.update(|_, cx| {
            view.update(cx, |this, cx| {
                this.page = 2;
                cx.notify();
            });
        });
        draw(cx);
        let mut saw_fading_quad = false;
        for _ in 0..8 {
            cx.executor().advance_clock(Duration::from_millis(20));
            draw(cx);
            cx.update(|window, _| {
                if painted_quads(window).iter().any(|quad| {
                    let Some(bg) = quad.background.as_solid() else {
                        return false;
                    };
                    (bg.h - inactive_bg.h).abs() < 0.02
                        && (bg.s - inactive_bg.s).abs() < 0.02
                        && bg.a > 0.05
                        && bg.a < inactive_bg.a - 0.05
                }) {
                    saw_fading_quad = true;
                }
            });
            if saw_fading_quad {
                break;
            }
        }
        assert!(
            saw_fading_quad,
            "Pagination should fade inactive_container smoothly during page transitions"
        );

        cx.executor().advance_clock(Duration::from_millis(500));
        draw(cx);

        cx.update(|_, cx| {
            cx.set_reduce_motion(true);
            view.update(cx, |this, cx| {
                this.page = 3;
                cx.notify();
            });
        });
        draw(cx);
        cx.update(|window, _| {
            let count_exact = painted_quads(window)
                .iter()
                .filter(|quad| quad.background == inactive_bg.into())
                .count();
            assert_eq!(
                count_exact, 2,
                "reduced motion should snap both inactive page containers immediately"
            );
        });
    }
}
