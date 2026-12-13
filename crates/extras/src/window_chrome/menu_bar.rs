use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Axis, Context, ElementId, Entity, EntityId,
    FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt as _;
use gpui_material_components::{Menu, MenuColor, MenuItem, MenuSurfaceStyle};
use gpui_material_foundation::{
    FocusRingPlacement, ThemeScope, apply_corner_shape, color,
    control_feedback::{feedback_overlay, feedback_target, keyed_focus_in_scope, ripple_state},
    current_material_theme_rc, move_roving_focus, suppress_ancestor_tooltips, text_style,
};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTENT_OPACITY, Density, Direction, TypeRole,
    TypographyEmphasis,
};

type LazyMenuItems = Box<dyn FnOnce(&mut Window, &mut App) -> Vec<MenuItem>>;
type ActiveMenuChangeCallback = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type ActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;

enum MenuBarItems {
    Eager(Vec<MenuItem>),
    Lazy(LazyMenuItems),
}

/// Retained active-menu state for a desktop [`MenuBar`].
///
/// Attach with [`MenuBar::state`] to open or close a top-level menu
/// programmatically while staying synchronized with pointer, hover-scrubbing,
/// and keyboard navigation.
#[derive(Default)]
pub struct MenuBarState {
    active_menu: Option<SharedString>,
}

impl MenuBarState {
    /// Creates a menu bar state with no open menu.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the ID of the currently open top-level menu, if any.
    pub fn active_menu(&self) -> Option<&SharedString> {
        self.active_menu.as_ref()
    }

    /// Returns `true` if any top-level menu is currently open.
    pub fn is_open(&self) -> bool {
        self.active_menu.is_some()
    }

    /// Returns `true` if the top-level menu with `id` is currently open.
    pub fn is_menu_open(&self, id: &str) -> bool {
        self.active_menu.as_deref() == Some(id)
    }

    /// Opens the top-level menu identified by `id` and notifies observers if changed.
    pub fn open_menu(&mut self, id: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.set_active_menu(Some(id.into()), cx);
    }

    /// Closes any open top-level menu and notifies observers if changed.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.set_active_menu(None, cx);
    }

    /// Replaces the active menu ID and notifies observers if changed.
    pub fn set_active_menu(&mut self, id: Option<SharedString>, cx: &mut Context<Self>) {
        if self.active_menu != id {
            self.active_menu = id;
            cx.notify();
        }
    }
}

/// One top-level menu entry in a desktop [`MenuBar`] (such as `File`, `Edit`, `View`, or `Help`).
pub struct MenuBarMenu {
    id: SharedString,
    label: SharedString,
    items: MenuBarItems,
    disabled: bool,
    accessibility_id: Option<SharedString>,
}

impl MenuBarMenu {
    /// Creates a top-level menu bar entry with eagerly constructed [`MenuItem`] entries.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: MenuBarItems::Eager(items.into_iter().collect()),
            disabled: false,
            accessibility_id: None,
        }
    }

    /// Creates a top-level menu bar entry whose [`MenuItem`] rows are built lazily only while open.
    pub fn new_with<I>(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        build: impl FnOnce(&mut Window, &mut App) -> I + 'static,
    ) -> Self
    where
        I: IntoIterator<Item = MenuItem>,
    {
        Self {
            id: id.into(),
            label: label.into(),
            items: MenuBarItems::Lazy(Box::new(move |window, cx| {
                build(window, cx).into_iter().collect()
            })),
            disabled: false,
            accessibility_id: None,
        }
    }

    /// Disables this top-level menu entry.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the `accessibility_id` exposed on this top-level menu item.
    ///
    /// Blank or whitespace-only overrides are ignored and fall back to `<bar_id>-<menu_id>`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        let id = id.into();
        self.accessibility_id = (!id.trim().is_empty()).then_some(id);
        self
    }
}

struct StateObserver {
    entity_id: EntityId,
    _subscription: Subscription,
}

/// A desktop application menu bar (`File`, `Edit`, `View`, `Help`, …) built on
/// Material 3 [`Menu`] popups.
///
/// Designed to mount seamlessly inside [`crate::window_chrome::TitleBar::leading`]
/// or as a standalone horizontal strip:
/// - Material state layers, ripples, and non-layout-shifting inset focus rings.
/// - Hover-scrubbing: while one menu is open, hovering another enabled trigger
///   immediately switches the open menu to that trigger.
/// - Roving keyboard navigation (`ArrowLeft`/`ArrowRight`, `Home`/`End`, RTL-aware),
///   `ArrowDown`/`Enter`/`Space` to open, `ArrowLeft`/`ArrowRight` across open top-level
///   menus, and `Escape` to close and restore trigger focus.
/// - AccessKit / UIA `Role::MenuBar` container with `Role::MenuItem` triggers exposing
///   `aria_expanded`, `AccessibleAction::Expand`/`Collapse`, and stable `accessibility_id`s.
#[derive(IntoElement)]
pub struct MenuBar {
    id: ElementId,
    menus: Vec<MenuBarMenu>,
    state: Option<Entity<MenuBarState>>,
    active_menu: Option<Option<SharedString>>,
    on_active_menu_change: Option<ActiveMenuChangeCallback>,
    menu_appearance: MenuSurfaceStyle,
    menu_color: MenuColor,
    disabled: bool,
    accessible_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl MenuBar {
    /// Creates an empty desktop menu bar with a stable element identity.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            menus: Vec::new(),
            state: None,
            active_menu: None,
            on_active_menu_change: None,
            menu_appearance: MenuSurfaceStyle::default(),
            menu_color: MenuColor::default(),
            disabled: false,
            accessible_label: None,
            accessibility_id: None,
        }
    }

    /// Appends one top-level menu entry to the menu bar.
    pub fn menu(mut self, menu: MenuBarMenu) -> Self {
        self.menus.push(menu);
        self
    }

    /// Appends multiple top-level menu entries to the menu bar.
    pub fn menus(mut self, menus: impl IntoIterator<Item = MenuBarMenu>) -> Self {
        self.menus.extend(menus);
        self
    }

    /// Attaches a retained [`MenuBarState`] entity for programmatic open/close control.
    pub fn state(mut self, state: &Entity<MenuBarState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Controls the currently open top-level menu ID from caller-owned state.
    ///
    /// Handle user open/close/scrub requests with [`Self::on_active_menu_change`].
    pub fn active_menu(mut self, id: Option<SharedString>) -> Self {
        self.active_menu = Some(id);
        self
    }

    /// Receives user requests to open, switch, or close the active top-level menu.
    pub fn on_active_menu_change(
        mut self,
        callback: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_menu_change = Some(Rc::new(callback));
        self
    }

    /// Applies [`MenuSurfaceStyle`] overrides to every popup menu opened from this bar.
    pub fn menu_appearance(mut self, appearance: MenuSurfaceStyle) -> Self {
        self.menu_appearance = appearance;
        self
    }

    /// Selects the Material [`MenuColor`] preset for popup menus opened from this bar.
    pub fn menu_color(mut self, color: MenuColor) -> Self {
        self.menu_color = color;
        self
    }

    /// Disables every top-level menu trigger in this menu bar.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name exposed on the `Role::MenuBar` container.
    ///
    /// Blank or whitespace-only strings are ignored.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.accessible_label = (!label.trim().is_empty()).then_some(label);
        self
    }

    /// Overrides the `accessibility_id` exposed on the `Role::MenuBar` container.
    ///
    /// Blank or whitespace-only strings fall back to the menu bar's [`ElementId`].
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        let id = id.into();
        self.accessibility_id = (!id.trim().is_empty()).then_some(id);
        self
    }
}

fn next_enabled_menu_index(enabled: &[bool], current: usize, step: isize) -> Option<usize> {
    let len = enabled.len();
    if len == 0 || step == 0 {
        return None;
    }
    let len_isize = len as isize;
    for offset in 1..=len {
        let candidate = (current as isize + step * offset as isize).rem_euclid(len_isize) as usize;
        if enabled[candidate] {
            return Some(candidate);
        }
    }
    None
}

fn resolve_bar_accessibility_id(
    bar_id: &ElementId,
    override_id: Option<SharedString>,
) -> SharedString {
    override_id
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| bar_id.to_string().into())
}

fn resolve_item_accessibility_id(
    bar_id: &ElementId,
    menu_id: &SharedString,
    override_id: Option<SharedString>,
) -> SharedString {
    override_id
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| format!("{bar_id}-{menu_id}").into())
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let view = window.current_view();

        let active_cell = window
            .use_keyed_state((self.id.clone(), "menu-bar-active"), cx, |_, _| {
                Rc::new(RefCell::new(None::<SharedString>))
            })
            .read(cx)
            .clone();

        if let Some(state_entity) = self.state.as_ref() {
            let observer =
                window.use_keyed_state((self.id.clone(), "menu-bar-observer"), cx, |w, cx| {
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

        let controlled = self.active_menu.is_some();
        let state_entity = self.state.clone();
        let requested_active = if let Some(explicit) = self.active_menu {
            explicit
        } else if let Some(entity) = state_entity.as_ref() {
            entity.read(cx).active_menu().cloned()
        } else {
            active_cell.borrow().clone()
        };

        let active_menu: Option<SharedString> = if self.disabled {
            None
        } else {
            requested_active.filter(|id| {
                self.menus
                    .iter()
                    .any(|menu| !menu.disabled && menu.id == *id)
            })
        };
        *active_cell.borrow_mut() = active_menu.clone();

        if active_menu.is_some() {
            suppress_ancestor_tooltips(window, cx);
        }

        let trigger_focuses: Rc<Vec<(SharedString, FocusHandle, bool)>> = Rc::new(
            self.menus
                .iter()
                .map(|menu| {
                    let focus = keyed_focus_in_scope(&self.id, menu.id.clone(), None, window, cx);
                    (menu.id.clone(), focus, !self.disabled && !menu.disabled)
                })
                .collect(),
        );

        let active_tab_stop: Option<usize> = if self.disabled {
            None
        } else {
            trigger_focuses
                .iter()
                .position(|(_, handle, enabled)| *enabled && handle.is_focused(window))
                .or_else(|| {
                    active_menu.as_ref().and_then(|open_id| {
                        trigger_focuses
                            .iter()
                            .position(|(id, _, enabled)| *enabled && id == open_id)
                    })
                })
                .or_else(|| trigger_focuses.iter().position(|(_, _, enabled)| *enabled))
        };

        let on_active_menu_change: Option<ActiveMenuChangeCallback> =
            self.on_active_menu_change.map(|cb| {
                let bound =
                    ThemeScope::bind_arg(move |next, window, cx| cb(next, window, cx), window, cx);
                Rc::new(bound) as ActiveMenuChangeCallback
            });

        let set_active: ActiveMenuChangeCallback = {
            let active_cell = active_cell.clone();
            let state_entity = state_entity.clone();
            let trigger_focuses = trigger_focuses.clone();
            Rc::new(move |next, window, cx| {
                if *active_cell.borrow() == next {
                    return;
                }
                // Move focus to the target trigger BEFORE switching popups so any closing
                // sibling popover does not see focus inside itself and restore focus away
                // from the newly opened menu, and so Escape restores focus to the new trigger.
                if let Some(ref target_id) = next
                    && let Some((_, focus, true)) =
                        trigger_focuses.iter().find(|(id, _, _)| id == target_id)
                {
                    focus.focus(window, cx);
                }
                if !controlled {
                    *active_cell.borrow_mut() = next.clone();
                    if let Some(entity) = state_entity.as_ref() {
                        entity.update(cx, |state, cx| state.set_active_menu(next.clone(), cx));
                    }
                    cx.notify(view);
                }
                if let Some(cb) = on_active_menu_change.as_ref() {
                    cb(next, window, cx);
                }
            })
        };

        let trigger_height = match theme.layout.density {
            Density::Compact => px(28.),
            Density::Standard => px(32.),
            Density::Comfortable => px(36.),
        };
        let trigger_shape = CornerRole::Small.shape();
        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let disabled_ink = on_surface.opacity(DISABLED_CONTENT_OPACITY);
        let active_bg = color(theme.colors.color(ColorRole::SecondaryContainer));
        let active_ink = color(theme.colors.color(ColorRole::OnSecondaryContainer));
        let focus_ring = color(theme.colors.color(ColorRole::Secondary));
        let bar_a11y_id = resolve_bar_accessibility_id(&self.id, self.accessibility_id);

        let nav_focuses = trigger_focuses.clone();
        let nav_active = active_cell.clone();
        let nav_set_active = set_active.clone();
        let bar_disabled = self.disabled;

        let mut bar = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::MenuBar)
            .accessibility_id(bar_a11y_id)
            .when_some(self.accessible_label, |el, label| el.aria_label(label))
            .flex()
            .items_center()
            .gap(px(2.))
            .when(rtl, Styled::flex_row_reverse)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if bar_disabled || event.keystroke.modifiers.modified() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                let open_id = nav_active.borrow().clone();
                if let Some(open_id) = open_id {
                    let step: isize = match (key, direction) {
                        ("right", Direction::Ltr) | ("left", Direction::Rtl) => 1,
                        ("left", Direction::Ltr) | ("right", Direction::Rtl) => -1,
                        _ => 0,
                    };
                    if step != 0
                        && let Some(current_idx) =
                            nav_focuses.iter().position(|(id, _, _)| *id == open_id)
                    {
                        let enabled: Vec<bool> =
                            nav_focuses.iter().map(|(_, _, enabled)| *enabled).collect();
                        if let Some(next_idx) = next_enabled_menu_index(&enabled, current_idx, step)
                        {
                            let next_id = nav_focuses[next_idx].0.clone();
                            nav_set_active(Some(next_id), window, cx);
                            cx.stop_propagation();
                            window.prevent_default();
                        }
                    }
                    return;
                }

                if matches!(key, "left" | "right" | "home" | "end") {
                    let items: Vec<_> = nav_focuses
                        .iter()
                        .map(|(_, focus, enabled)| (focus, *enabled))
                        .collect();
                    if move_roving_focus(&items, key, Axis::Horizontal, direction, window, cx)
                        .is_some()
                    {
                        cx.stop_propagation();
                        window.prevent_default();
                        window.refresh();
                    }
                }
            });

        let bar_id = self.id.clone();
        let menu_appearance = self.menu_appearance;
        let menu_color = self.menu_color;

        for (index, menu) in self.menus.into_iter().enumerate() {
            let item_disabled = self.disabled || menu.disabled;
            let is_open = !item_disabled && active_menu.as_ref() == Some(&menu.id);
            let focus = trigger_focuses[index].1.clone();
            let is_tab_stop = active_tab_stop == Some(index);
            let trigger_id: ElementId = (bar_id.clone(), menu.id.clone()).into();
            let item_a11y_id =
                resolve_item_accessibility_id(&bar_id, &menu.id, menu.accessibility_id);

            let ink = if item_disabled {
                disabled_ink
            } else if is_open {
                active_ink
            } else {
                on_surface
            };

            let feedback = ripple_state(&trigger_id, !item_disabled, window, cx);
            let interaction = feedback
                .borrow_mut()
                .interaction(!item_disabled, &focus, window);

            let toggle_open: ActionCallback = {
                let menu_id = menu.id.clone();
                let set_active = set_active.clone();
                let active_cell = active_cell.clone();
                Rc::new(ThemeScope::bind_action(
                    move |window, cx| {
                        let currently_open = active_cell.borrow().as_ref() == Some(&menu_id);
                        let next = (!currently_open).then(|| menu_id.clone());
                        set_active(next, window, cx);
                    },
                    window,
                    cx,
                ))
            };
            let open_this: ActionCallback = {
                let menu_id = menu.id.clone();
                let set_active = set_active.clone();
                Rc::new(ThemeScope::bind_action(
                    move |window, cx| {
                        set_active(Some(menu_id.clone()), window, cx);
                    },
                    window,
                    cx,
                ))
            };

            let expand_action = if is_open {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            };
            let a11y_expand = toggle_open.clone();
            let a11y_click = toggle_open;
            let down_open = open_this;

            let label_el = text_style(
                div().whitespace_nowrap(),
                TypeRole::LabelLarge.style(TypographyEmphasis::Baseline),
                1.,
                window,
                cx,
            )
            .child(menu.label.clone());

            let trigger = apply_corner_shape(
                div()
                    .id(trigger_id.clone())
                    .test_support()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(trigger_height)
                    .px(px(10.))
                    .text_color(ink)
                    .when(is_open, |el| el.bg(active_bg))
                    .role(Role::MenuItem)
                    .accessibility_id(item_a11y_id)
                    .aria_label(menu.label.clone())
                    .aria_expanded(is_open)
                    .when(item_disabled, |el| {
                        el.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                    })
                    .when(!item_disabled, |el| {
                        el.cursor_pointer()
                            .track_focus(&focus)
                            .tab_stop(is_tab_stop)
                            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                if !event.keystroke.modifiers.modified()
                                    && event.keystroke.key == "down"
                                    && !is_open
                                {
                                    cx.stop_propagation();
                                    window.prevent_default();
                                    down_open(window, cx);
                                }
                            })
                            .on_a11y_action(expand_action, move |_, window, cx| {
                                a11y_expand(window, cx);
                            })
                            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                a11y_click(window, cx);
                            })
                            .child(
                                feedback_overlay(
                                    feedback.clone(),
                                    trigger_shape,
                                    direction,
                                    interaction,
                                    ink,
                                    focus_ring,
                                )
                                .focus_ring_placement(FocusRingPlacement::Inset),
                            )
                    })
                    .child(label_el),
                trigger_shape,
                direction,
            );

            let trigger: AnyElement = if item_disabled {
                trigger.into_any_element()
            } else {
                let hover_menu_id = menu.id.clone();
                let hover_active = active_cell.clone();
                let hover_set_active = set_active.clone();
                div()
                    .id((bar_id.clone(), format!("hover-{}", menu.id)))
                    .on_hover(move |hovered, window, cx| {
                        if !*hovered {
                            return;
                        }
                        let current = hover_active.borrow().clone();
                        if let Some(open_id) = current
                            && open_id != hover_menu_id
                        {
                            hover_set_active(Some(hover_menu_id.clone()), window, cx);
                        }
                    })
                    .child(feedback_target(trigger, feedback, true, Some(focus)))
                    .into_any_element()
            };

            let popup_id: ElementId = (bar_id.clone(), format!("menu-{}", menu.id)).into();
            let menu_id_for_change = menu.id.clone();
            let active_for_change = active_cell.clone();
            let set_active_for_change = set_active.clone();

            let popup = match menu.items {
                MenuBarItems::Eager(items) => Menu::new(popup_id, trigger, items),
                MenuBarItems::Lazy(build) => Menu::new_with(popup_id, trigger, build),
            }
            .anchor(Anchor::TopLeft)
            .offset(px(4.))
            .color(menu_color)
            .appearance(menu_appearance)
            .accessible_label(menu.label)
            .accessibility_id(format!("{bar_id}-{}-menu-trigger", menu.id))
            .disabled(item_disabled)
            .open(is_open)
            .on_open_change(move |requested, window, cx| {
                if requested {
                    set_active_for_change(Some(menu_id_for_change.clone()), window, cx);
                } else if active_for_change.borrow().as_ref() == Some(&menu_id_for_change) {
                    set_active_for_change(None, window, cx);
                }
            });

            bar = bar.child(popup);
        }

        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_enabled_menu_index_wraps_and_skips_disabled() {
        let enabled = [true, false, true, true];
        assert_eq!(next_enabled_menu_index(&enabled, 0, 1), Some(2));
        assert_eq!(next_enabled_menu_index(&enabled, 2, 1), Some(3));
        assert_eq!(next_enabled_menu_index(&enabled, 3, 1), Some(0));
        assert_eq!(next_enabled_menu_index(&enabled, 0, -1), Some(3));
        assert_eq!(next_enabled_menu_index(&enabled, 2, -1), Some(0));
        assert_eq!(next_enabled_menu_index(&[false, false], 0, 1), None);
    }

    #[test]
    fn menu_bar_sanitizes_blank_accessibility_overrides() {
        let bar = MenuBar::new("app-menu")
            .accessible_label("   ")
            .accessibility_id(" \t ");
        assert_eq!(bar.accessible_label, None);
        assert_eq!(bar.accessibility_id, None);
        assert_eq!(
            resolve_bar_accessibility_id(&ElementId::from("app-menu"), Some(" ".into())),
            SharedString::from("app-menu")
        );
        assert_eq!(
            resolve_item_accessibility_id(
                &ElementId::from("app-menu"),
                &SharedString::from("file"),
                Some("  ".into()),
            ),
            SharedString::from("app-menu-file")
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn menu_bar_click_hover_scrubbing_keyboard_rtl_and_escape(cx: &mut gpui::TestAppContext) {
        use std::cell::Cell;

        use gpui::{
            AppContext, Bounds, Point, Render, VisualTestContext, WindowBounds, WindowOptions, size,
        };
        use gpui_material_foundation::{
            MaterialRoot,
            test::{TestAppContextExt as _, TestWindowExt as _},
        };
        use gpui_material_theme::{Appearance, MaterialTheme};

        struct Host {
            state: Entity<MenuBarState>,
            direction: Direction,
            activated: Rc<RefCell<Vec<SharedString>>>,
            changes: Rc<RefCell<Vec<Option<SharedString>>>>,
            scoped_seen: Rc<Cell<Option<Direction>>>,
        }

        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let activated_new = self.activated.clone();
                let activated_copy = self.activated.clone();
                let changes = self.changes.clone();
                let scoped_seen = self.scoped_seen.clone();
                let bar = MenuBar::new("main-menu")
                    .state(&self.state)
                    .accessible_label("Application menu")
                    .on_active_menu_change(move |active, window, cx| {
                        scoped_seen
                            .set(Some(current_material_theme_rc(window, cx).layout.direction));
                        changes.borrow_mut().push(active);
                    })
                    .menu(MenuBarMenu::new(
                        "file",
                        "File",
                        [
                            MenuItem::new("new-file", "New file").on_activate(move |_, _| {
                                activated_new.borrow_mut().push("new-file".into());
                            }),
                            MenuItem::new("open-file", "Open…"),
                        ],
                    ))
                    .menu(MenuBarMenu::new(
                        "edit",
                        "Edit",
                        [MenuItem::new("copy", "Copy").on_activate(move |_, _| {
                            activated_copy.borrow_mut().push("copy".into());
                        })],
                    ))
                    .menu(MenuBarMenu::new("disabled-menu", "Tools", []).disabled(true))
                    .menu(MenuBarMenu::new(
                        "help",
                        "Help",
                        [MenuItem::new("about", "About")],
                    ));

                ThemeScope::new(div().size_full().p_4().child(bar)).direction(self.direction)
            }
        }

        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
        });
        let activated = Rc::new(RefCell::new(Vec::new()));
        let changes = Rc::new(RefCell::new(Vec::new()));
        let scoped_seen = Rc::new(Cell::new(None));
        let (handle, view) = cx.open_material_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(800.), px(600.)),
                })),
                ..Default::default()
            },
            {
                let activated = activated.clone();
                let changes = changes.clone();
                let scoped_seen = scoped_seen.clone();
                move |_, cx| {
                    let state = cx.new(|_| MenuBarState::new());
                    cx.new(|_| Host {
                        state,
                        direction: Direction::Ltr,
                        activated,
                        changes,
                        scoped_seen,
                    })
                }
            },
        );
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        visual.simulate_accessibility_activation();
        let render = |visual: &mut VisualTestContext| {
            for _ in 0..2 {
                visual.update(|window, cx| {
                    window.activate_window();
                    window.render_frame(cx);
                });
                visual.run_until_parked();
            }
        };
        render(&mut visual);

        let bar_id = ElementId::from("main-menu");
        let file_id = ElementId::from((bar_id.clone(), SharedString::from("file")));
        let edit_id = ElementId::from((bar_id.clone(), SharedString::from("edit")));
        let help_id = ElementId::from((bar_id.clone(), SharedString::from("help")));

        // 1. Initial roles & closed state.
        visual.update(|window, _| {
            let bar = window.find(bar_id.clone());
            assert_eq!(bar.role(), Some(Role::MenuBar));
            assert_eq!(bar.label(), Some("Application menu"));

            let file = window.find(file_id.clone());
            assert_eq!(file.role(), Some(Role::MenuItem));
            assert_eq!(file.label(), Some("File"));
            assert_eq!(file.expanded(), Some(false));
        });

        // 2. Click File to open it.
        visual.update(|window, cx| window.click(file_id.clone(), cx));
        render(&mut visual);
        visual.update(|window, cx| {
            assert!(view.read(cx).state.read(cx).is_menu_open("file"));
            assert_eq!(window.find(file_id.clone()).expanded(), Some(true));
            assert!(window.try_find("new-file").is_some());
            assert_eq!(scoped_seen.get(), Some(Direction::Ltr));
        });

        // 3. Hover-scrubbing onto Edit immediately switches the open menu to Edit.
        let edit_center = visual.update(|window, _| window.find(edit_id.clone()).bounds().center());
        visual.simulate_mouse_move(edit_center, None, gpui::Modifiers::default());
        render(&mut visual);
        visual.update(|window, cx| {
            assert!(view.read(cx).state.read(cx).is_menu_open("edit"));
            assert_eq!(window.find(file_id.clone()).expanded(), Some(false));
            assert_eq!(window.find(edit_id.clone()).expanded(), Some(true));
            assert!(window.try_find("copy").is_some());
            assert!(window.try_find("new-file").is_none());
        });

        // 4. ArrowRight while Edit is open skips disabled Tools and opens Help.
        visual.simulate_keystrokes("right");
        render(&mut visual);
        visual.update(|window, cx| {
            assert!(view.read(cx).state.read(cx).is_menu_open("help"));
            assert!(window.try_find("about").is_some());
        });

        // 5. Escape closes Help and restores focus to Help trigger; ArrowLeft moves focus to Edit.
        visual.simulate_keystrokes("escape");
        render(&mut visual);
        visual.update(|window, cx| {
            assert!(!view.read(cx).state.read(cx).is_open());
            assert!(window.try_find("about").is_none());
            assert_eq!(window.find(help_id.clone()).expanded(), Some(false));
        });

        // 6. ArrowLeft moves roving focus from Help to Edit (skipping Tools), ArrowDown opens Edit.
        visual.simulate_keystrokes("left");
        render(&mut visual);
        visual.simulate_keystrokes("down");
        render(&mut visual);
        visual.update(|window, cx| {
            assert!(view.read(cx).state.read(cx).is_menu_open("edit"));
            assert!(window.try_find("copy").is_some());
        });

        // 7. RTL mirrors horizontal layout and ArrowLeft advances to Help (logical forward).
        visual.update(|_, cx| {
            view.update(cx, |host, cx| {
                host.direction = Direction::Rtl;
                cx.notify();
            });
        });
        render(&mut visual);
        visual.update(|window, _| {
            let file_x = window.find(file_id.clone()).bounds().left();
            let help_x = window.find(help_id.clone()).bounds().left();
            assert!(
                file_x > help_x,
                "RTL menu bar should place File ({file_x:?}) right of Help ({help_x:?})"
            );
        });
        visual.simulate_keystrokes("left");
        render(&mut visual);
        visual.update(|_, cx| {
            assert!(view.read(cx).state.read(cx).is_menu_open("help"));
            assert_eq!(scoped_seen.get(), Some(Direction::Rtl));
        });
    }
}
