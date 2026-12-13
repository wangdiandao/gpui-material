use std::{cell::RefCell, ops::Deref, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window, WindowId,
};
use gpui_base::Theme;
use gpui_material_theme::{Density, Direction, MaterialStrings, MaterialTheme};

use crate::{
    root::{
        cached_window_base_theme, project_base_theme_with_motion, window_override_handle,
        window_theme_handle,
    },
    strings::app_strings_handle,
    typography::font_cache_revision,
};

type ScopeKey = (*const App, WindowId);

struct ScopeEntry {
    key: ScopeKey,
    material: Option<Rc<MaterialTheme>>,
    projected: RefCell<Option<((u64, bool), Theme)>>,
    strings: Option<Rc<MaterialStrings>>,
}

struct DerivedThemeCacheEntry {
    parent_ptr: *const MaterialTheme,
    direction: Option<Direction>,
    density: Option<Density>,
    parent: Rc<MaterialTheme>,
    derived: Rc<MaterialTheme>,
}

const MAX_DERIVED_CACHE_ENTRIES: usize = 16;

thread_local! {
    static SCOPES: RefCell<Vec<ScopeEntry>> = const { RefCell::new(Vec::new()) };
    static DERIVED_THEMES: RefCell<Vec<DerivedThemeCacheEntry>> = const { RefCell::new(Vec::new()) };
}

fn scope_key(window: &Window, cx: &App) -> ScopeKey {
    (cx, window.window_handle().window_id())
}

fn scoped_theme(window: &Window, cx: &App) -> Option<Rc<MaterialTheme>> {
    let key = scope_key(window, cx);
    SCOPES.with_borrow(|scopes| {
        scopes
            .iter()
            .rev()
            .find_map(|entry| {
                (entry.key == key)
                    .then_some(entry.material.as_ref())
                    .flatten()
            })
            .cloned()
    })
}

fn scoped_strings(window: &Window, cx: &App) -> Option<Rc<MaterialStrings>> {
    let key = scope_key(window, cx);
    SCOPES.with_borrow(|scopes| {
        scopes
            .iter()
            .rev()
            .find_map(|entry| {
                (entry.key == key)
                    .then_some(entry.strings.as_ref())
                    .flatten()
            })
            .cloned()
    })
}

fn derive_scoped_theme(
    base: Rc<MaterialTheme>,
    direction: Option<Direction>,
    density: Option<Density>,
) -> Rc<MaterialTheme> {
    let needs_dir = direction.is_some_and(|dir| base.layout.direction != dir);
    let needs_density = density.is_some_and(|d| base.layout.density != d);
    if !needs_dir && !needs_density {
        return base;
    }
    let parent_ptr = Rc::as_ptr(&base);
    if let Some(cached) = DERIVED_THEMES.with_borrow(|cache| {
        cache
            .iter()
            .find(|entry| {
                entry.parent_ptr == parent_ptr
                    && entry.direction == direction
                    && entry.density == density
                    && Rc::ptr_eq(&entry.parent, &base)
            })
            .map(|entry| entry.derived.clone())
    }) {
        return cached;
    }
    let mut derived = (*base).clone();
    if let Some(direction) = direction {
        derived.layout.direction = direction;
    }
    if let Some(density) = density {
        derived.layout.density = density;
    }
    let derived = Rc::new(derived);
    DERIVED_THEMES.with_borrow_mut(|cache| {
        if cache.len() >= MAX_DERIVED_CACHE_ENTRIES {
            cache.remove(0);
        }
        cache.push(DerivedThemeCacheEntry {
            parent_ptr,
            direction,
            density,
            parent: base,
            derived: derived.clone(),
        });
    });
    derived
}

/// Resolves the closest Material scope, then the window and application defaults,
/// returning a shared [`Rc<MaterialTheme>`] in `O(1)` without cloning the theme.
pub fn current_material_theme_rc(window: &Window, cx: &App) -> Rc<MaterialTheme> {
    scoped_theme(window, cx).unwrap_or_else(|| window_theme_handle(window, cx).clone())
}

/// Resolves the closest Material scope, then the window and application defaults.
pub fn current_material_theme(
    window: &Window,
    cx: &App,
) -> impl Deref<Target = MaterialTheme> + use<> {
    current_material_theme_rc(window, cx)
}

/// Resolves the closest [`ThemeScope`] strings override, falling back to the
/// application-wide [`MaterialStrings`] global.
pub fn current_material_strings(
    window: &Window,
    cx: &App,
) -> impl Deref<Target = MaterialStrings> + use<> {
    scoped_strings(window, cx).unwrap_or_else(|| app_strings_handle(cx))
}

/// Projects the active local Material scope (or window/application theme) into
/// a `gpui_base::Theme` without mutating `gpui_base::Theme::global`.
///
/// Reuses cached projections for the application global, window overrides, and active
/// [`ThemeScope`] entries so repeated lookups do not re-project on every frame.
pub fn current_base_theme(window: &Window, cx: &App) -> Theme {
    let key = scope_key(window, cx);
    let cache_key = (
        font_cache_revision(cx),
        window.is_visible() && !cx.reduce_motion(),
    );
    let scoped = SCOPES.with_borrow(|scopes| {
        scopes.iter().rev().find_map(|entry| {
            if entry.key != key {
                return None;
            }
            let material = entry.material.as_ref()?;
            if let Some((cached_key, cached_theme)) = entry.projected.borrow().as_ref()
                && *cached_key == cache_key
            {
                return Some(cached_theme.clone());
            }
            let projected = project_base_theme_with_motion(material, cx, cache_key.1);
            *entry.projected.borrow_mut() = Some((cache_key, projected.clone()));
            Some(projected)
        })
    });
    scoped.unwrap_or_else(|| cached_window_base_theme(window, cx))
}

fn with_scope<R>(
    theme: Option<&Rc<MaterialTheme>>,
    strings: Option<&Rc<MaterialStrings>>,
    window: &mut Window,
    cx: &mut App,
    draw: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    if theme.is_none() && strings.is_none() {
        return draw(window, cx);
    }
    struct ScopeGuard;
    impl Drop for ScopeGuard {
        fn drop(&mut self) {
            SCOPES.with_borrow_mut(|scopes| scopes.pop());
        }
    }
    SCOPES.with_borrow_mut(|scopes| {
        scopes.push(ScopeEntry {
            key: scope_key(window, cx),
            material: theme.cloned(),
            projected: RefCell::new(None),
            strings: strings.cloned(),
        });
    });
    let _guard = ScopeGuard;
    draw(window, cx)
}

/// Applies a Material theme, direction, density, or [`MaterialStrings`] table to
/// a child and its Material overlays.
///
/// The element participates in layout using its child's layout directly.
pub struct ThemeScope {
    child: AnyElement,
    theme: Option<Rc<MaterialTheme>>,
    direction: Option<Direction>,
    density: Option<Density>,
    strings: Option<Rc<MaterialStrings>>,
}

impl ThemeScope {
    /// Wraps `child` in a theme scope that inherits the surrounding theme and strings until overridden.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
            theme: None,
            direction: None,
            density: None,
            strings: None,
        }
    }

    /// Replaces the entire [`MaterialTheme`] for this subtree.
    pub fn theme(mut self, mut theme: MaterialTheme) -> Self {
        if let Some(direction) = self.direction {
            theme.layout.direction = direction;
        }
        if let Some(density) = self.density {
            theme.layout.density = density;
        }
        self.theme = Some(Rc::new(theme));
        self
    }

    /// Overrides the layout [`Direction`] for this subtree.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = Some(direction);
        if let Some(theme) = &mut self.theme
            && theme.layout.direction != direction
        {
            Rc::make_mut(theme).layout.direction = direction;
        }
        self
    }

    /// Overrides the visual [`Density`] for this subtree.
    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        if let Some(theme) = &mut self.theme
            && theme.layout.density != density
        {
            Rc::make_mut(theme).layout.density = density;
        }
        self
    }

    /// Overrides the built-in [`MaterialStrings`] table for this subtree and its
    /// deferred Material overlays without mutating the application global.
    pub fn strings(mut self, strings: MaterialStrings) -> Self {
        self.strings = Some(Rc::new(strings));
        self
    }

    /// Carries the current subtree scope across a deferred draw. Wrap the
    /// content passed to the positioning or overlay host.
    pub fn inherit(child: impl IntoElement, window: &Window, cx: &App) -> AnyElement {
        let theme = scoped_theme(window, cx);
        let strings = scoped_strings(window, cx);
        if theme.is_some() || strings.is_some() {
            Self {
                child: child.into_any_element(),
                theme,
                direction: None,
                density: None,
                strings,
            }
            .into_any_element()
        } else {
            child.into_any_element()
        }
    }

    /// Runs an action in its originating Material scope (subtree or window
    /// override). Use this when an action creates a separate native window from
    /// a scoped trigger.
    pub fn bind_action<F: Fn(&mut Window, &mut App) + 'static>(
        action: F,
        window: &Window,
        cx: &App,
    ) -> impl Fn(&mut Window, &mut App) + use<F> {
        Self::bind_cb(action, window, cx)
    }

    /// Captures the active Material scope (subtree or window override) and wraps
    /// a callback `Fn(&mut Window, &mut App) -> R` so it executes inside that scope.
    pub fn bind_cb<R, F: Fn(&mut Window, &mut App) -> R + 'static>(
        handler: F,
        window: &Window,
        cx: &App,
    ) -> impl Fn(&mut Window, &mut App) -> R + use<R, F> {
        let theme =
            scoped_theme(window, cx).or_else(|| window_override_handle(window, cx).cloned());
        let strings = scoped_strings(window, cx);
        move |window, cx| with_scope(theme.as_ref(), strings.as_ref(), window, cx, &handler)
    }

    /// Captures the active Material scope (subtree or window override) and wraps
    /// a single-argument callback `Fn(T, &mut Window, &mut App) -> R` (such as
    /// value-change or selection callbacks) so it executes inside that scope.
    pub fn bind_arg<T, R, F: Fn(T, &mut Window, &mut App) -> R + 'static>(
        handler: F,
        window: &Window,
        cx: &App,
    ) -> impl Fn(T, &mut Window, &mut App) -> R + use<T, R, F> {
        let theme =
            scoped_theme(window, cx).or_else(|| window_override_handle(window, cx).cloned());
        let strings = scoped_strings(window, cx);
        move |arg, window, cx| {
            with_scope(
                theme.as_ref(),
                strings.as_ref(),
                window,
                cx,
                |window, cx| handler(arg, window, cx),
            )
        }
    }

    /// Captures the active Material scope (subtree or window override) and wraps
    /// a borrowed-event callback `Fn(&E, &mut Window, &mut App) -> R` (such as
    /// GPUI's `on_click`, `on_key_down`, or `on_a11y_action` handlers) so it
    /// executes inside that scope.
    pub fn bind_event<E: ?Sized, R, F: Fn(&E, &mut Window, &mut App) -> R + 'static>(
        handler: F,
        window: &Window,
        cx: &App,
    ) -> impl Fn(&E, &mut Window, &mut App) -> R + use<E, R, F> {
        let theme =
            scoped_theme(window, cx).or_else(|| window_override_handle(window, cx).cloned());
        let strings = scoped_strings(window, cx);
        move |event, window, cx| {
            with_scope(
                theme.as_ref(),
                strings.as_ref(),
                window,
                cx,
                |window, cx| handler(event, window, cx),
            )
        }
    }
}

impl Element for ThemeScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        if self.theme.is_none() && (self.direction.is_some() || self.density.is_some()) {
            let base =
                scoped_theme(window, cx).unwrap_or_else(|| window_theme_handle(window, cx).clone());
            self.theme = Some(derive_scoped_theme(base, self.direction, self.density));
        }
        let layout = with_scope(
            self.theme.as_ref(),
            self.strings.as_ref(),
            window,
            cx,
            |window, cx| self.child.request_layout(window, cx),
        );
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        with_scope(
            self.theme.as_ref(),
            self.strings.as_ref(),
            window,
            cx,
            |window, cx| {
                self.child.prepaint(window, cx);
            },
        );
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        with_scope(
            self.theme.as_ref(),
            self.strings.as_ref(),
            window,
            cx,
            |window, cx| {
                self.child.paint(window, cx);
            },
        );
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use std::cell::Cell;

    use gpui::{
        AppContext, Bounds, Context, ParentElement, Render, Styled, WindowBounds, WindowOptions,
        div, point, px, size,
    };
    use gpui_material_theme::{Appearance, ColorRole, Density, Direction, MaterialStrings};

    use super::*;
    use crate::{
        MaterialRoot, Surface,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };

    struct EmptyView;
    impl Render for EmptyView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    #[gpui::test]
    fn current_material_theme_rc_reuses_rc_and_bind_helpers_preserve_scope(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx));
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| EmptyView));

        cx.update_window(handle.into(), |_, window, cx| {
            // App-level Rc clone is O(1) pointer-equal.
            let app_a = current_material_theme_rc(window, cx);
            let app_b = current_material_theme_rc(window, cx);
            assert!(Rc::ptr_eq(&app_a, &app_b));
            assert_eq!(app_a.layout.direction, Direction::Ltr);

            let mut scoped = MaterialTheme::baseline(Appearance::Dark);
            scoped.layout.direction = Direction::Rtl;
            scoped.layout.density = Density::Compact;
            let scoped_rc = Rc::new(scoped);

            let custom_strings = MaterialStrings {
                dismiss_overlay: "Fermer".into(),
                ..Default::default()
            };
            let strings_rc = Rc::new(custom_strings);

            let (bound_cb, bound_arg, bound_event) = with_scope(
                Some(&scoped_rc),
                Some(&strings_rc),
                window,
                cx,
                |window, cx| {
                    let active = current_material_theme_rc(window, cx);
                    assert!(Rc::ptr_eq(&active, &scoped_rc));

                    let cb = ThemeScope::bind_cb(
                        |window, cx| {
                            (
                                current_material_theme_rc(window, cx).layout.direction,
                                current_material_strings(window, cx).dismiss_overlay.clone(),
                            )
                        },
                        window,
                        cx,
                    );
                    let arg = ThemeScope::bind_arg(
                        |value: usize, window, cx| {
                            (value, current_material_theme_rc(window, cx).layout.density)
                        },
                        window,
                        cx,
                    );
                    let event = ThemeScope::bind_event(
                        |label: &str, window, cx| {
                            (
                                label.to_owned(),
                                current_material_theme_rc(window, cx).colors.appearance(),
                            )
                        },
                        window,
                        cx,
                    );
                    (cb, arg, event)
                },
            );

            // Outside the scope, the window is back to the default Light/LTR theme.
            assert_eq!(
                current_material_theme_rc(window, cx).layout.direction,
                Direction::Ltr
            );

            // Invoking bound helpers restores the captured subtree scope and strings.
            assert_eq!(bound_cb(window, cx), (Direction::Rtl, "Fermer".into()));
            assert_eq!(bound_arg(42, window, cx), (42, Density::Compact));
            assert_eq!(
                bound_event("click", window, cx),
                ("click".to_owned(), Appearance::Dark)
            );
        })
        .unwrap();
    }

    #[gpui::test]
    fn clickable_surface_preserves_theme_scope_inside_on_activate(cx: &mut gpui::TestAppContext) {
        struct ScopedSurfaceHost {
            observed_direction: Rc<Cell<Option<Direction>>>,
            observed_dismiss: Rc<RefCell<Option<String>>>,
        }

        impl Render for ScopedSurfaceHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let dir_out = self.observed_direction.clone();
                let str_out = self.observed_dismiss.clone();
                let strings = MaterialStrings {
                    dismiss_overlay: "Scoped Dismiss".into(),
                    ..Default::default()
                };
                div().size_full().child(
                    ThemeScope::new(
                        Surface::clickable("scoped-btn", "Scoped button", ColorRole::Primary)
                            .size(px(100.))
                            .on_activate(move |window, cx| {
                                dir_out.set(Some(
                                    current_material_theme_rc(window, cx).layout.direction,
                                ));
                                *str_out.borrow_mut() = Some(
                                    current_material_strings(window, cx)
                                        .dismiss_overlay
                                        .to_string(),
                                );
                            }),
                    )
                    .direction(Direction::Rtl)
                    .strings(strings),
                )
            }
        }

        cx.update(|cx| MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx));
        let observed_direction = Rc::new(Cell::new(None));
        let observed_dismiss = Rc::new(RefCell::new(None));
        let host_dir = observed_direction.clone();
        let host_str = observed_dismiss.clone();
        let (handle, _) = cx.open_material_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(200.), px(200.)),
                ))),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| ScopedSurfaceHost {
                    observed_direction: host_dir,
                    observed_dismiss: host_str,
                })
            },
        );

        cx.update_window(handle.into(), |_, window, _| {
            window.activate_window();
        })
        .unwrap();
        cx.run_until_parked();

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click_at("scoped-btn", point(px(50.), px(50.)), cx);
        })
        .unwrap();

        assert_eq!(observed_direction.get(), Some(Direction::Rtl));
        assert_eq!(observed_dismiss.borrow().as_deref(), Some("Scoped Dismiss"));
    }
}
