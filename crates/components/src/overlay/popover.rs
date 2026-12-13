use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Bounds, Context, ElementId, Entity, EntityId,
    FocusHandle, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::{
    Popover as BasePopover, PopoverState as BasePopoverState, TestSupportExt as _,
    actions::{Cancel, Confirm},
};
use gpui_material_foundation::{
    OverlayMotion, ScaledOverlay, ThemeScope, ZLayer, current_material_theme_rc, logical_anchor,
    sanitize_non_negative_px, suppress_ancestor_tooltips,
};
use gpui_material_theme::{ColorRole, CornerRole, CornerShape, Elevation, LogicalEdges};

use crate::menu_appearance::{MenuColor, MenuSurfaceStyle, Paint, menu_pivot};

/// Callback invoked by a Material [`Popover`] to request dismissal or trigger activation.
pub type PopoverAction = Rc<dyn Fn(&mut Window, &mut App)>;

type OpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ComposedTriggerBuilder = Box<dyn FnOnce(bool, PopoverAction) -> AnyElement>;
type ContentBuilder = Box<dyn FnOnce(PopoverAction, &mut Window, &mut App) -> AnyElement>;

// `gpui_base::Popover` delegates deferred rendering to `gpui_base::Popup`,
// whose deferred priority (`POPUP_PRIORITY = 100`) matches `ZLayer::MENU_BASE`.
const _: () = assert!(ZLayer::MENU_BASE == 100);

/// Retained open-state entity for a Material [`Popover`].
///
/// Attach with [`Popover::state`] to open, dismiss, or toggle the popover
/// programmatically while keeping pointer, keyboard, and outside-click
/// dismissal synchronized.
#[derive(Default)]
pub struct PopoverState {
    open: bool,
}

impl PopoverState {
    /// Creates a closed popover state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether the popover is currently open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the popover and notifies observers if its state changed.
    pub fn open(&mut self, cx: &mut Context<Self>) {
        self.set_open(true, cx);
    }

    /// Dismisses the popover and notifies observers if its state changed.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.set_open(false, cx);
    }

    /// Toggles the popover open state and notifies observers.
    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        self.set_open(!self.open, cx);
    }

    /// Sets the popover open state and notifies observers if it changed.
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            cx.notify();
        }
    }
}

#[derive(Default)]
struct PopoverBounds {
    trigger: Cell<Bounds<Pixels>>,
    popup: Cell<Bounds<Pixels>>,
    open: Rc<Cell<bool>>,
}

impl PopoverBounds {
    fn contains(&self, point: &Point<Pixels>) -> bool {
        self.trigger.get().contains(point) || self.popup.get().contains(point)
    }
}

struct StateObserver {
    entity_id: EntityId,
    _subscription: Subscription,
}

/// A Material 3 anchored popover surface for non-modal interactive content.
///
/// Wraps `gpui_base::Popover` with Material surface styling (`SurfaceContainer`,
/// `CornerRole::Medium` corners, `Elevation::Level2` shadow, `ZLayer::MENU_BASE`
/// stacking), RTL anchor mirroring, [`ThemeScope`] inheritance, ancestor tooltip
/// suppression, `Escape` and outside-click dismissal, and AccessKit expand/collapse
/// semantics.
///
/// Visibility can be:
/// - **Uncontrolled** (default): omit `.open(...)` and `.state(...)` (optionally set
///   `.default_open(true)`).
/// - **Retained entity state**: attach a caller-owned `Entity<PopoverState>` via
///   `.state(&state)`.
/// - **Controlled**: supply `.open(bool)` and handle requests via `.on_open_change(...)`.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<AnyElement>,
    composed_trigger: Option<ComposedTriggerBuilder>,
    content: Option<ContentBuilder>,
    state: Option<Entity<PopoverState>>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChangeCallback>,
    on_dismiss_request: Option<PopoverAction>,
    disabled: bool,
    anchor: Anchor,
    offset: Pixels,
    boundary: Option<Bounds<Pixels>>,
    overlay_closable: bool,
    dismiss_on_escape: bool,
    appearance: MenuSurfaceStyle,
    shape: Option<CornerShape>,
    padding: Option<LogicalEdges>,
    max_width: Option<Pixels>,
    accessible_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    track_focus: Option<FocusHandle>,
}

impl Popover {
    /// Creates a Material popover with a stable element identity.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            composed_trigger: None,
            content: None,
            state: None,
            open: None,
            default_open: false,
            on_open_change: None,
            on_dismiss_request: None,
            disabled: false,
            anchor: Anchor::TopLeft,
            offset: px(4.),
            boundary: None,
            overlay_closable: true,
            dismiss_on_escape: true,
            appearance: MenuSurfaceStyle::default(),
            shape: None,
            padding: None,
            max_width: None,
            accessible_label: None,
            accessibility_id: None,
            track_focus: None,
        }
    }

    /// Sets the trigger element that anchors and toggles the popover.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self.composed_trigger = None;
        self
    }

    /// Builds a trigger from the displayed open state and a toggle callback.
    ///
    /// Use this when connecting a Material `Button` or `IconButton` via
    /// `.on_accessible_activate(...)` so pointer and keyboard activation stay
    /// owned by the popover without double-toggling.
    pub fn trigger_with(
        mut self,
        build: impl FnOnce(bool, PopoverAction) -> AnyElement + 'static,
    ) -> Self {
        self.trigger = None;
        self.composed_trigger = Some(Box::new(build));
        self
    }

    /// Sets the content rendered inside the popover surface.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        let element = content.into_any_element();
        self.content = Some(Box::new(move |_, _, _| element));
        self
    }

    /// Lazily builds the content rendered inside the popover surface only while open.
    pub fn content_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |_, window, cx| {
            build(window, cx).into_any_element()
        }));
        self
    }

    /// Lazily builds the popover content with a dismiss callback while open.
    pub fn content_with_dismiss<E: IntoElement>(
        mut self,
        build: impl FnOnce(PopoverAction, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |dismiss, window, cx| {
            build(dismiss, window, cx).into_any_element()
        }));
        self
    }

    /// Attaches a caller-owned [`PopoverState`] entity for programmatic open/dismiss control.
    pub fn state(mut self, state: &Entity<PopoverState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Sets the displayed open state from caller-owned controlled state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial open state for an uncontrolled popover (default `false`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Receives user requests to open or close the popover.
    ///
    /// In controlled mode (`.open(...)`), apply the requested value and render again.
    pub fn on_open_change(
        mut self,
        callback: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    /// Receives user requests to dismiss the popover (Escape, outside click, or dismiss callback).
    pub fn on_dismiss_request(
        mut self,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss_request = Some(Rc::new(callback));
        self
    }

    /// Disables popover activation while still rendering the trigger element.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the logical anchor corner relative to the trigger (default [`Anchor::TopLeft`],
    /// mirrored horizontally in RTL).
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Sets the outward gap between the trigger and popover surface in logical pixels
    /// (default `4 px`).
    pub fn offset(mut self, offset: Pixels) -> Self {
        if f32::from(offset).is_finite() {
            self.offset = offset;
        }
        self
    }

    /// Keeps the popover within `boundary` in window coordinates rather than the full viewport.
    pub fn boundary(mut self, boundary: Bounds<Pixels>) -> Self {
        self.boundary = Some(boundary);
        self
    }

    /// Controls whether clicking outside the popover dismisses it (default `true`).
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Controls whether pressing `Escape` dismisses the popover (default `true`).
    pub fn dismiss_on_escape(mut self, dismiss: bool) -> Self {
        self.dismiss_on_escape = dismiss;
        self
    }

    /// Applies [`MenuSurfaceStyle`] overrides to the popover surface.
    ///
    /// Omitted fields default to `ColorRole::SurfaceContainer`, `CornerRole::Medium`,
    /// `Elevation::Level2`, and `LogicalEdges::all(12.)`.
    pub fn appearance(mut self, appearance: MenuSurfaceStyle) -> Self {
        self.appearance = appearance;
        self
    }

    /// Overrides the popover surface corner shape (default [`CornerRole::Medium`]).
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Overrides the logical inner padding of the popover surface (default `12 dp` all around).
    pub fn padding(mut self, padding: LogicalEdges) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Caps the maximum width of the popover surface in logical pixels.
    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = Some(sanitize_non_negative_px(width));
        self
    }

    /// Sets the accessible name exposed on the trigger container and popover surface.
    ///
    /// Blank or whitespace-only strings are ignored.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.accessible_label = (!label.trim().is_empty()).then_some(label);
        self
    }

    /// Overrides the `accessibility_id` exposed on the trigger container (defaults to `<id>-trigger`).
    ///
    /// Blank or whitespace-only strings are ignored.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        let id = id.into();
        self.accessibility_id = (!id.trim().is_empty()).then_some(id);
        self
    }

    /// Moves initial focus to `focus` when the popover opens.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.track_focus = Some(focus.clone());
        self
    }
}

fn resolve_surface_style(
    mut style: MenuSurfaceStyle,
    shape: Option<CornerShape>,
    padding: Option<LogicalEdges>,
) -> MenuSurfaceStyle {
    if let Some(shape) = shape {
        style.shape = Some(shape);
    } else if style.shape.is_none() {
        style.shape = Some(CornerRole::Medium.shape());
    }
    if let Some(padding) = padding {
        style.padding = Some(padding);
    } else if style.padding.is_none() {
        style.padding = Some(LogicalEdges::all(12.));
    }
    if style.container.is_none() {
        style.container = Some(ColorRole::SurfaceContainer);
    }
    if style.shadow_elevation.is_none() {
        style.shadow_elevation = Some(Elevation::Level2);
    }
    style
}

fn resolve_trigger_accessibility_id(
    popover_id: &ElementId,
    override_id: Option<SharedString>,
) -> SharedString {
    override_id
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| format!("{popover_id}-trigger").into())
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.trigger.is_none() && self.composed_trigger.is_none() {
            return div().id(self.id).test_support().into_any_element();
        }
        if self.disabled {
            return match self.composed_trigger {
                Some(build) => build(false, Rc::new(|_, _| {})),
                None => self.trigger.unwrap_or_else(|| div().into_any_element()),
            };
        }

        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let view = window.current_view();

        let default_open = self.default_open;
        let bounds = window
            .use_keyed_state((self.id.clone(), "popover-bounds"), cx, |_, _| {
                let bounds = PopoverBounds::default();
                bounds.open.set(default_open);
                Rc::new(bounds)
            })
            .read(cx)
            .clone();

        // Keep view synchronized when caller mutates `PopoverState` directly.
        if let Some(state_entity) = self.state.as_ref() {
            let observer =
                window.use_keyed_state((self.id.clone(), "popover-state-observer"), cx, |w, cx| {
                    let sub = w.observe(state_entity, cx, move |_, _, cx| {
                        cx.notify(view);
                    });
                    StateObserver {
                        entity_id: state_entity.entity_id(),
                        _subscription: sub,
                    }
                });
            if observer.read(cx).entity_id != state_entity.entity_id() {
                let entity_id = state_entity.entity_id();
                let sub = window.observe(state_entity, cx, move |_, _, cx| {
                    cx.notify(view);
                });
                observer.update(cx, |obs, _| {
                    obs.entity_id = entity_id;
                    obs._subscription = sub;
                });
            }
        }

        let controlled = self.open.is_some();
        let state_entity = self.state.clone();
        let open = if let Some(explicit) = self.open {
            explicit
        } else if let Some(entity) = state_entity.as_ref() {
            entity.read(cx).is_open()
        } else {
            bounds.open.get()
        };
        bounds.open.set(open);

        if open {
            suppress_ancestor_tooltips(window, cx);
        }

        let on_open_change: Option<OpenChangeCallback> = self.on_open_change.map(|cb| {
            let bound = ThemeScope::bind_arg(
                move |requested, window, cx| cb(requested, window, cx),
                window,
                cx,
            );
            Rc::new(bound) as OpenChangeCallback
        });
        let on_dismiss_request: Option<PopoverAction> = self.on_dismiss_request.map(|cb| {
            let bound = ThemeScope::bind_action(move |window, cx| cb(window, cx), window, cx);
            Rc::new(bound) as PopoverAction
        });

        let open_cell = bounds.open.clone();
        let state_for_request = state_entity.clone();
        let request: OpenChangeCallback = Rc::new(move |requested, window, cx| {
            if !controlled {
                open_cell.set(requested);
                if let Some(entity) = state_for_request.as_ref() {
                    entity.update(cx, |state, cx| state.set_open(requested, cx));
                }
                cx.notify(view);
            }
            if let Some(cb) = on_open_change.as_ref() {
                cb(requested, window, cx);
            }
            if !requested && let Some(cb) = on_dismiss_request.as_ref() {
                cb(window, cx);
            }
        });

        let toggle_action: PopoverAction = {
            let request = request.clone();
            let open_cell = bounds.open.clone();
            Rc::new(move |window, cx| {
                let current = if controlled { open } else { open_cell.get() };
                request(!current, window, cx);
            })
        };

        let motion = OverlayMotion::sample(&self.id, open, window, cx);
        let anchor = logical_anchor(self.anchor, direction);
        let surface_style = resolve_surface_style(self.appearance, self.shape, self.padding);

        let popover_id = self.id.clone();
        let trigger_label = self.accessible_label.clone();
        let trigger_a11y_id = resolve_trigger_accessibility_id(&self.id, self.accessibility_id);
        let surface_label = self.accessible_label;
        let surface_a11y_id: SharedString = format!("{}-surface", self.id).into();
        let max_width = self.max_width;
        let overlay_closable = self.overlay_closable;
        let dismiss_on_escape = self.dismiss_on_escape;

        let pos_bounds = bounds.clone();
        let out_bounds = bounds.clone();
        let pivot_bounds = bounds;

        let base_on_open_change = request.clone();
        let trigger_key_toggle = toggle_action.clone();
        let trigger_mouse_toggle = toggle_action.clone();
        let trigger_a11y_toggle = toggle_action.clone();
        let content_request = request;

        let content_builder = self.content;
        let composed_trigger = self.composed_trigger;
        let plain_trigger = self.trigger;

        let mut base = BasePopover::new((self.id.clone(), "base"))
            .open(open)
            .anchor(anchor)
            .offset(self.offset)
            .overlay_closable(!controlled && overlay_closable)
            .on_position(move |resolved, trigger_bounds| {
                pos_bounds.trigger.set(trigger_bounds);
                pos_bounds.popup.set(resolved.bounds);
            })
            .on_open_change(move |requested, window, cx| {
                base_on_open_change(*requested, window, cx);
            });

        if let Some(boundary) = self.boundary {
            base = base.boundary(boundary);
        }
        if let Some(focus) = self.track_focus.as_ref() {
            base = base.track_focus(focus);
        }

        let trigger_id = self.id.clone();
        base.trigger_with(move |is_open, _, _| {
            let inner = match composed_trigger {
                Some(build) => build(is_open, toggle_action),
                None => plain_trigger.unwrap_or_else(|| div().into_any_element()),
            };
            let action_kind = if is_open {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            };
            div()
                .id((trigger_id, "trigger"))
                .test_support()
                .role(Role::Group)
                .accessibility_id(trigger_a11y_id)
                .when_some(trigger_label, |el, label| el.aria_label(label))
                .aria_expanded(is_open)
                .on_a11y_action(action_kind, move |_, window, cx| {
                    trigger_a11y_toggle(window, cx);
                })
                .when(controlled, |el| {
                    el.on_action(move |_: &Confirm, window, cx| {
                        cx.stop_propagation();
                        trigger_key_toggle(window, cx);
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        trigger_mouse_toggle(window, cx);
                    })
                })
                .child(inner)
                .into_any_element()
        })
        .content(move |_: &mut BasePopoverState, window, cx| {
            let active_motion = motion.unwrap_or(OverlayMotion {
                scale: 1.,
                alpha: 1.,
            });
            let close_action: PopoverAction = if controlled {
                let content_request = content_request.clone();
                Rc::new(move |window, cx| content_request(false, window, cx))
            } else {
                let own = cx.entity().downgrade();
                Rc::new(move |window, cx| {
                    let _ = own.update(cx, |state: &mut BasePopoverState, cx| {
                        state.dismiss(window, cx);
                    });
                })
            };

            let body = content_builder
                .map(|build| build(close_action.clone(), window, cx))
                .unwrap_or_else(|| div().into_any_element());

            let paint = Paint {
                theme: &theme,
                motion: active_motion,
                direction,
            };
            let palette = MenuColor::Standard.palette(false, surface_style.container);
            let mut surface = paint
                .surface_shell(surface_style, palette, false)
                .id((popover_id, "surface"))
                .test_support()
                .role(Role::Region)
                .accessibility_id(surface_a11y_id)
                .when_some(surface_label, |el, label| el.aria_label(label))
                .opacity(active_motion.alpha)
                .child(body);

            if let Some(max_w) = max_width
                && max_w > px(0.)
            {
                surface = surface.max_w(max_w);
            }

            let escape_close = close_action.clone();
            let outside_close = close_action;
            let surface = surface
                .when(!dismiss_on_escape, |el| {
                    el.on_action(|_: &Cancel, _, cx| cx.stop_propagation())
                })
                .when(controlled && dismiss_on_escape, |el| {
                    el.on_action(move |_: &Cancel, window, cx| {
                        cx.stop_propagation();
                        escape_close(window, cx);
                    })
                })
                .when(controlled && overlay_closable, |el| {
                    el.on_mouse_down_out(move |event, window, cx| {
                        if !out_bounds.contains(&event.position) {
                            outside_close(window, cx);
                        }
                    })
                });

            let overlay = ScaledOverlay::new(surface, active_motion, move |menu| {
                menu_pivot(menu, pivot_bounds.trigger.get())
            });
            ThemeScope::inherit(overlay, window, cx)
        })
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popover_surface_defaults_to_m3_medium_surface_container_level2() {
        let style = resolve_surface_style(MenuSurfaceStyle::default(), None, None);
        assert_eq!(style.container, Some(ColorRole::SurfaceContainer));
        assert_eq!(style.shape, Some(CornerRole::Medium.shape()));
        assert_eq!(style.shadow_elevation, Some(Elevation::Level2));
        assert_eq!(style.padding, Some(LogicalEdges::all(12.)));
        assert_eq!(ZLayer::MENU_BASE, 100);
    }

    #[test]
    fn popover_shape_and_padding_overrides_take_precedence_over_appearance() {
        let custom = MenuSurfaceStyle::expressive();
        let resolved = resolve_surface_style(
            custom,
            Some(CornerRole::ExtraSmall.shape()),
            Some(LogicalEdges::symmetric(16., 8.)),
        );
        assert_eq!(resolved.container, Some(ColorRole::SurfaceContainerHigh));
        assert_eq!(resolved.shadow_elevation, Some(Elevation::Level3));
        assert_eq!(resolved.shape, Some(CornerRole::ExtraSmall.shape()));
        assert_eq!(resolved.padding, Some(LogicalEdges::symmetric(16., 8.)));
    }

    #[test]
    fn popover_sanitizes_blank_labels_and_invalid_lengths() {
        let popover = Popover::new("filter-pop")
            .accessible_label("   ")
            .accessibility_id("\t ")
            .offset(px(f32::NAN))
            .max_width(px(-20.));
        assert_eq!(popover.accessible_label, None);
        assert_eq!(popover.accessibility_id, None);
        assert_eq!(popover.offset, px(4.));
        assert_eq!(popover.max_width, Some(px(0.)));
        assert_eq!(
            resolve_trigger_accessibility_id(&ElementId::from("filter-pop"), Some("  ".into())),
            SharedString::from("filter-pop-trigger")
        );
        assert_eq!(
            resolve_trigger_accessibility_id(
                &ElementId::from("filter-pop"),
                Some("custom-pop".into()),
            ),
            SharedString::from("custom-pop")
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn popover_uncontrolled_state_controlled_escape_theme_scope_and_rtl(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::RefCell;

        use gpui::{
            AppContext, Render, VisualTestContext, WindowBounds, WindowOptions, point, size,
        };
        use gpui_material_foundation::{
            MaterialRoot,
            test::{TestAppContextExt as _, TestWindowExt as _},
        };
        use gpui_material_theme::{Appearance, Direction, MaterialTheme};

        use crate::Button;

        struct Host {
            state: Entity<PopoverState>,
            controlled_open: bool,
            controlled_events: Rc<RefCell<Vec<bool>>>,
            scoped_appearance_seen: Rc<Cell<Option<Appearance>>>,
            scoped_direction_seen: Rc<Cell<Option<Direction>>>,
            trigger_focus: FocusHandle,
        }

        impl Render for Host {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let owner = cx.entity().downgrade();
                let controlled_events = self.controlled_events.clone();
                let seen_appearance = self.scoped_appearance_seen.clone();
                let seen_direction = self.scoped_direction_seen.clone();
                let dark_rtl = {
                    let mut theme = MaterialTheme::baseline(Appearance::Dark);
                    theme.layout.direction = Direction::Rtl;
                    theme
                };
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_4()
                    .child(
                        Popover::new("uncontrolled-pop")
                            .accessible_label("Quick filters")
                            .trigger(
                                Button::new("uncontrolled-btn", "Filters")
                                    .track_focus(&self.trigger_focus),
                            )
                            .content_with_dismiss(|dismiss, _, _| {
                                div()
                                    .id("uncontrolled-body")
                                    .test_support()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child("Filter options")
                                    .child(
                                        Button::new("close-pop", "Close")
                                            .on_activate(move |window, cx| dismiss(window, cx)),
                                    )
                            }),
                    )
                    .child(
                        ThemeScope::new(
                            Popover::new("state-pop")
                                .state(&self.state)
                                .accessible_label("Scoped details")
                                .trigger(Button::new("state-btn", "Details"))
                                .content_with(move |window, cx| {
                                    let theme = current_material_theme_rc(window, cx);
                                    seen_appearance.set(Some(theme.colors.appearance()));
                                    seen_direction.set(Some(theme.layout.direction));
                                    div()
                                        .id("scoped-body")
                                        .test_support()
                                        .child("Scoped popover body")
                                }),
                        )
                        .theme(dark_rtl),
                    )
                    .child(
                        Popover::new("controlled-pop")
                            .open(self.controlled_open)
                            .accessible_label("Controlled info")
                            .on_open_change(move |requested, _, cx| {
                                controlled_events.borrow_mut().push(requested);
                                let _ = owner.update(cx, |host, cx| {
                                    host.controlled_open = requested;
                                    cx.notify();
                                });
                            })
                            .trigger(Button::new("ctrl-btn", "Controlled"))
                            .content(
                                div()
                                    .id("ctrl-body")
                                    .test_support()
                                    .child("Controlled body"),
                            ),
                    )
            }
        }

        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
        });
        let controlled_events = Rc::new(RefCell::new(Vec::new()));
        let scoped_appearance_seen = Rc::new(Cell::new(None));
        let scoped_direction_seen = Rc::new(Cell::new(None));
        let (handle, view) = cx.open_material_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(800.), px(600.)),
                })),
                ..Default::default()
            },
            {
                let controlled_events = controlled_events.clone();
                let scoped_appearance_seen = scoped_appearance_seen.clone();
                let scoped_direction_seen = scoped_direction_seen.clone();
                move |_, cx| {
                    let state = cx.new(|_| PopoverState::new());
                    let trigger_focus = cx.focus_handle();
                    cx.new(|_| Host {
                        state,
                        controlled_open: false,
                        controlled_events,
                        scoped_appearance_seen,
                        scoped_direction_seen,
                        trigger_focus,
                    })
                }
            },
        );
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        visual.simulate_accessibility_activation();
        for _ in 0..2 {
            visual.update(|window, cx| {
                window.activate_window();
                window.render_frame(cx);
            });
            visual.run_until_parked();
        }

        // 1. Uncontrolled popover opens on click and closes on Escape.
        let trigger_id = ElementId::from((ElementId::from("uncontrolled-pop"), "trigger"));
        let surface_id = ElementId::from((ElementId::from("uncontrolled-pop"), "surface"));
        visual.update(|window, _| {
            let trigger = window.find(trigger_id.clone());
            assert_eq!(trigger.role(), Some(Role::Group));
            assert_eq!(trigger.label(), Some("Quick filters"));
            assert_eq!(trigger.expanded(), Some(false));
            assert!(window.try_find(surface_id.clone()).is_none());
        });

        visual.update(|window, cx| {
            window.click("uncontrolled-btn", cx);
        });
        for _ in 0..2 {
            visual.update(|window, cx| window.render_frame(cx));
            visual.run_until_parked();
        }
        visual.update(|window, _| {
            assert_eq!(window.find(trigger_id.clone()).expanded(), Some(true));
            let surface = window.find(surface_id.clone());
            assert_eq!(surface.role(), Some(Role::Region));
            assert_eq!(surface.label(), Some("Quick filters"));
            assert!(window.try_find("uncontrolled-body").is_some());
        });

        visual.simulate_keystrokes("escape");
        for _ in 0..2 {
            visual.update(|window, cx| window.render_frame(cx));
            visual.run_until_parked();
        }
        visual.update(|window, _| {
            assert_eq!(window.find(trigger_id.clone()).expanded(), Some(false));
            assert!(window.try_find(surface_id.clone()).is_none());
        });

        // 2. PopoverState programmatic open inherits ThemeScope (Dark + RTL) inside deferred overlay.
        visual.update(|_, cx| {
            let state = view.read(cx).state.clone();
            state.update(cx, |s, cx| s.open(cx));
        });
        for _ in 0..2 {
            visual.update(|window, cx| window.render_frame(cx));
            visual.run_until_parked();
        }
        visual.update(|window, _| {
            assert!(window.try_find("scoped-body").is_some());
            assert_eq!(scoped_appearance_seen.get(), Some(Appearance::Dark));
            assert_eq!(scoped_direction_seen.get(), Some(Direction::Rtl));
        });
        visual.update(|_, cx| {
            let state = view.read(cx).state.clone();
            state.update(cx, |s, cx| s.dismiss(cx));
        });
        for _ in 0..2 {
            visual.update(|window, cx| window.render_frame(cx));
            visual.run_until_parked();
        }
        visual.update(|window, _| {
            assert!(window.try_find("scoped-body").is_none());
        });

        // 3. Controlled popover opens on trigger click and closes on Escape.
        visual.update(|window, cx| {
            window.click("ctrl-btn", cx);
        });
        for _ in 0..2 {
            visual.update(|window, cx| window.render_frame(cx));
            visual.run_until_parked();
        }
        visual.update(|window, cx| {
            assert!(view.read(cx).controlled_open);
            assert!(window.try_find("ctrl-body").is_some());
        });
        visual.simulate_keystrokes("escape");
        for _ in 0..2 {
            visual.update(|window, cx| window.render_frame(cx));
            visual.run_until_parked();
        }
        visual.update(|window, cx| {
            assert!(!view.read(cx).controlled_open);
            assert!(window.try_find("ctrl-body").is_none());
            assert_eq!(&*controlled_events.borrow(), &[true, false]);
        });
    }
}
