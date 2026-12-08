use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    Anchor, AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, Pixels, RenderOnce, Role,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, WindowId,
    accesskit::Action, div,
};
use gpui_base::TestSupportExt as _;
use gpui_material_theme::Direction;

use crate::{current_material_strings, current_material_theme, scrim_color};

type ScrimClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// A backdrop that fills its positioned parent. Add it after background content
/// and before the foreground surface. The caller owns visibility and modal focus.
#[derive(IntoElement)]
pub struct Scrim {
    id: ElementId,
    color: Option<Hsla>,
    opacity: f32,
    accessibility_label: Option<SharedString>,
    on_click: Option<ScrimClick>,
}

impl Scrim {
    const DEFAULT_OPACITY: f32 = 0.32;

    /// Creates a decorative backdrop with the current window's Scrim color role.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: None,
            opacity: Self::DEFAULT_OPACITY,
            accessibility_label: None,
            on_click: None,
        }
    }

    /// Uses a custom tint. The tint's own alpha multiplies the scrim opacity.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets opacity in the range 0–1, clamping values outside it. NaN uses 0.32.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = if opacity.is_nan() {
            Self::DEFAULT_OPACITY
        } else {
            opacity.clamp(0., 1.)
        };
        self
    }

    /// Names the clickable scrim for assistive technology. Defaults to
    /// [`crate::MaterialStrings::dismiss_overlay`] (`"Dismiss overlay"`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Blocks pointer input behind the scrim and handles click or accessibility activation.
    /// Keep keyboard dismissal and focus management in the foreground surface.
    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for Scrim {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fill = self.color.map_or_else(
            || scrim_color(&current_material_theme(window, cx), self.opacity),
            |color| color.opacity(self.opacity),
        );
        let backdrop = div()
            .id(self.id)
            .test_support()
            .absolute()
            .inset_0()
            .bg(fill);
        match self.on_click {
            Some(on_click) => {
                let on_accessibility_click = on_click.clone();
                let label = self.accessibility_label.unwrap_or_else(|| {
                    SharedString::from(current_material_strings(window, cx).dismiss_overlay.clone())
                });
                backdrop
                    .occlude()
                    .role(Role::Button)
                    .aria_label(label)
                    // GPUI's default accessibility click targets the center,
                    // where the foreground surface may cover the scrim.
                    .on_a11y_action(Action::Click, move |_, window, cx| {
                        on_accessibility_click(window, cx);
                    })
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_click(window, cx);
                    })
            }
            None => backdrop,
        }
    }
}

/// Mirrors the horizontal part of an overlay anchor for logical direction.
/// Base retains placement, fit, focus scope and dismissal.
pub fn logical_anchor(anchor: Anchor, direction: Direction) -> Anchor {
    if direction == Direction::Ltr {
        return anchor;
    }
    match anchor {
        Anchor::TopLeft => Anchor::TopRight,
        Anchor::TopRight => Anchor::TopLeft,
        Anchor::BottomLeft => Anchor::BottomRight,
        Anchor::BottomRight => Anchor::BottomLeft,
        Anchor::LeftCenter => Anchor::RightCenter,
        Anchor::RightCenter => Anchor::LeftCenter,
        Anchor::TopCenter | Anchor::BottomCenter => anchor,
    }
}

/// Creates an inner vertical scroll viewport that keeps wheel input from
/// reaching scroll owners behind it. The caller gives it a bounded height.
pub fn isolated_scroll(id: impl Into<ElementId>, handle: &ScrollHandle) -> Stateful<Div> {
    div()
        .id(id)
        .min_h_0()
        .overflow_y_scroll()
        .occlude()
        .track_scroll(handle)
}

type SuppressionKey = (*const App, WindowId);
type SuppressionFinish = Box<dyn FnMut(bool, &mut Window, &mut App)>;

struct SuppressionEntry {
    key: SuppressionKey,
    suppressed: Rc<Cell<bool>>,
}

thread_local! {
    static TOOLTIP_SUPPRESSION_SCOPES: RefCell<Vec<SuppressionEntry>> =
        const { RefCell::new(Vec::new()) };
}

fn suppression_key(window: &Window, cx: &App) -> SuppressionKey {
    (cx, window.window_handle().window_id())
}

fn with_tooltip_suppression_scope<R>(
    suppressed: &Rc<Cell<bool>>,
    window: &mut Window,
    cx: &mut App,
    run: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    struct ScopeGuard;
    impl Drop for ScopeGuard {
        fn drop(&mut self) {
            TOOLTIP_SUPPRESSION_SCOPES.with_borrow_mut(|scopes| {
                scopes.pop();
            });
        }
    }
    TOOLTIP_SUPPRESSION_SCOPES.with_borrow_mut(|scopes| {
        scopes.push(SuppressionEntry {
            key: suppression_key(window, cx),
            suppressed: suppressed.clone(),
        });
    });
    let _guard = ScopeGuard;
    run(window, cx)
}

/// Marks all active ancestor [`TooltipSuppressionScope`]s in the current window
/// as suppressed for the current frame.
///
/// Call this while rendering an open descendant menu, dropdown, or popover so
/// transient ancestor tooltips are immediately dismissed and cannot overlap the
/// popup surface.
pub fn suppress_ancestor_tooltips(window: &Window, cx: &App) {
    let key = suppression_key(window, cx);
    TOOLTIP_SUPPRESSION_SCOPES.with_borrow(|scopes| {
        for entry in scopes {
            if entry.key == key {
                entry.suppressed.set(true);
            }
        }
    });
}

/// Tracks whether any descendant calls [`suppress_ancestor_tooltips`] while
/// laying out or prepainting its child subtree.
///
/// The element participates in layout using its child's layout directly.
pub struct TooltipSuppressionScope {
    child: AnyElement,
    suppressed: Rc<Cell<bool>>,
    on_finish: Option<SuppressionFinish>,
}

impl TooltipSuppressionScope {
    /// Wraps `child` in a suppression scope that records descendant suppression
    /// into `suppressed` on each frame.
    pub fn new(child: impl IntoElement, suppressed: Rc<Cell<bool>>) -> Self {
        Self {
            child: child.into_any_element(),
            suppressed,
            on_finish: None,
        }
    }

    /// Registers a callback invoked with the frame's suppression state right
    /// after `child` finishes layout, and again after prepaint if suppression
    /// newly triggers during prepaint.
    pub fn on_finish(
        mut self,
        callback: impl FnMut(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_finish = Some(Box::new(callback));
        self
    }
}

impl Element for TooltipSuppressionScope {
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
        self.suppressed.set(false);
        let layout = with_tooltip_suppression_scope(&self.suppressed, window, cx, |window, cx| {
            self.child.request_layout(window, cx)
        });
        if let Some(on_finish) = &mut self.on_finish {
            on_finish(self.suppressed.get(), window, cx);
        }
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
        let was_suppressed = self.suppressed.get();
        with_tooltip_suppression_scope(&self.suppressed, window, cx, |window, cx| {
            self.child.prepaint(window, cx);
        });
        if !was_suppressed
            && self.suppressed.get()
            && let Some(on_finish) = &mut self.on_finish
        {
            on_finish(true, window, cx);
        }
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
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_anchor_mirrors_horizontal_sides_in_rtl_only() {
        for anchor in [
            Anchor::TopLeft,
            Anchor::TopCenter,
            Anchor::TopRight,
            Anchor::BottomLeft,
            Anchor::BottomCenter,
            Anchor::BottomRight,
            Anchor::LeftCenter,
            Anchor::RightCenter,
        ] {
            assert_eq!(logical_anchor(anchor, Direction::Ltr), anchor);
        }
        assert_eq!(
            logical_anchor(Anchor::TopLeft, Direction::Rtl),
            Anchor::TopRight
        );
        assert_eq!(
            logical_anchor(Anchor::TopRight, Direction::Rtl),
            Anchor::TopLeft
        );
        assert_eq!(
            logical_anchor(Anchor::BottomLeft, Direction::Rtl),
            Anchor::BottomRight
        );
        assert_eq!(
            logical_anchor(Anchor::BottomRight, Direction::Rtl),
            Anchor::BottomLeft
        );
        assert_eq!(
            logical_anchor(Anchor::LeftCenter, Direction::Rtl),
            Anchor::RightCenter
        );
        assert_eq!(
            logical_anchor(Anchor::RightCenter, Direction::Rtl),
            Anchor::LeftCenter
        );
        assert_eq!(
            logical_anchor(Anchor::TopCenter, Direction::Rtl),
            Anchor::TopCenter
        );
        assert_eq!(
            logical_anchor(Anchor::BottomCenter, Direction::Rtl),
            Anchor::BottomCenter
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn tooltip_suppression_scope_marks_ancestors_without_affecting_siblings_and_catches_prepaint(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{AppContext, Context, ParentElement, Render, Style, WindowOptions};
        use gpui_material_theme::MaterialTheme;

        #[derive(IntoElement)]
        struct LayoutSuppressor {
            active: bool,
        }

        impl RenderOnce for LayoutSuppressor {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                if self.active {
                    suppress_ancestor_tooltips(window, cx);
                }
                div()
            }
        }

        struct PrepaintSuppressor {
            active: bool,
        }

        impl Element for PrepaintSuppressor {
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
                (window.request_layout(Style::default(), None, cx), ())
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
                if self.active {
                    suppress_ancestor_tooltips(window, cx);
                }
            }

            fn paint(
                &mut self,
                _: Option<&GlobalElementId>,
                _: Option<&InspectorElementId>,
                _: Bounds<Pixels>,
                _: &mut (),
                _: &mut (),
                _: &mut Window,
                _: &mut App,
            ) {
            }
        }

        struct ScopeHost {
            suppress_layout: bool,
            suppress_prepaint: bool,
            outer_flag: Rc<Cell<bool>>,
            inner_flag: Rc<Cell<bool>>,
            sibling_flag: Rc<Cell<bool>>,
            outer_finished: Rc<Cell<bool>>,
            inner_finished: Rc<Cell<bool>>,
            sibling_finished: Rc<Cell<bool>>,
        }

        impl Render for ScopeHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let outer_cb = self.outer_finished.clone();
                let inner_cb = self.inner_finished.clone();
                let sibling_cb = self.sibling_finished.clone();
                let inner = TooltipSuppressionScope::new(
                    div()
                        .child(LayoutSuppressor {
                            active: self.suppress_layout,
                        })
                        .child(PrepaintSuppressor {
                            active: self.suppress_prepaint,
                        }),
                    self.inner_flag.clone(),
                )
                .on_finish(move |suppressed, _, _| inner_cb.set(suppressed));
                let outer = TooltipSuppressionScope::new(inner, self.outer_flag.clone())
                    .on_finish(move |suppressed, _, _| outer_cb.set(suppressed));
                let sibling = TooltipSuppressionScope::new(div(), self.sibling_flag.clone())
                    .on_finish(move |suppressed, _, _| sibling_cb.set(suppressed));
                div().child(outer).child(sibling)
            }
        }

        let outer_flag = Rc::new(Cell::new(false));
        let inner_flag = Rc::new(Cell::new(false));
        let sibling_flag = Rc::new(Cell::new(false));
        let outer_finished = Rc::new(Cell::new(false));
        let inner_finished = Rc::new(Cell::new(false));
        let sibling_finished = Rc::new(Cell::new(false));

        use crate::test::TestAppContextExt as _;

        cx.update(|cx| crate::MaterialRoot::init(MaterialTheme::default(), cx));
        let outer_flag_init = outer_flag.clone();
        let inner_flag_init = inner_flag.clone();
        let sibling_flag_init = sibling_flag.clone();
        let outer_finished_init = outer_finished.clone();
        let inner_finished_init = inner_finished.clone();
        let sibling_finished_init = sibling_finished.clone();
        let (handle, view) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
            cx.new(|_| ScopeHost {
                suppress_layout: false,
                suppress_prepaint: false,
                outer_flag: outer_flag_init,
                inner_flag: inner_flag_init,
                sibling_flag: sibling_flag_init,
                outer_finished: outer_finished_init,
                inner_finished: inner_finished_init,
                sibling_finished: sibling_finished_init,
            })
        });

        let draw = |cx: &mut gpui::TestAppContext| {
            cx.update_window(handle.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .unwrap();
        };

        // Initially nothing suppressed.
        draw(cx);
        assert!(!outer_flag.get());
        assert!(!inner_flag.get());
        assert!(!sibling_flag.get());
        assert!(!outer_finished.get());
        assert!(!inner_finished.get());
        assert!(!sibling_finished.get());

        // Suppressing during layout marks both nested ancestors but never the sibling.
        cx.update(|cx| {
            view.update(cx, |host, cx| {
                host.suppress_layout = true;
                cx.notify();
            });
        });
        draw(cx);
        assert!(outer_flag.get());
        assert!(inner_flag.get());
        assert!(!sibling_flag.get());
        assert!(outer_finished.get());
        assert!(inner_finished.get());
        assert!(!sibling_finished.get());

        // Clearing layout suppression resets flags and invokes on_finish(false).
        cx.update(|cx| {
            view.update(cx, |host, cx| {
                host.suppress_layout = false;
                cx.notify();
            });
        });
        draw(cx);
        assert!(!outer_flag.get());
        assert!(!inner_flag.get());
        assert!(!sibling_flag.get());
        assert!(!outer_finished.get());
        assert!(!inner_finished.get());
        assert!(!sibling_finished.get());

        // Suppressing during prepaint marks both nested ancestors and notifies on_finish(true).
        cx.update(|cx| {
            view.update(cx, |host, cx| {
                host.suppress_prepaint = true;
                cx.notify();
            });
        });
        draw(cx);
        assert!(outer_flag.get());
        assert!(inner_flag.get());
        assert!(!sibling_flag.get());
        assert!(outer_finished.get());
        assert!(inner_finished.get());
        assert!(!sibling_finished.get());

        // Thread-local stack is cleanly empty after draw completes.
        assert!(TOOLTIP_SUPPRESSION_SCOPES.with_borrow(|scopes| scopes.is_empty()));
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn tooltip_suppression_scope_guard_pops_stack_on_panic(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext, Context, Render, WindowOptions};
        use gpui_material_theme::MaterialTheme;

        struct EmptyView;
        impl Render for EmptyView {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        use crate::test::TestAppContextExt as _;

        cx.update(|cx| crate::MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| EmptyView));

        let flag = Rc::new(Cell::new(false));
        cx.update_window(handle.into(), |_, window, cx| {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                with_tooltip_suppression_scope(&flag, window, cx, |window, cx| {
                    suppress_ancestor_tooltips(window, cx);
                    panic!("simulated layout panic");
                });
            }));
            assert!(result.is_err());
        })
        .unwrap();
        assert!(flag.get());
        assert!(TOOLTIP_SUPPRESSION_SCOPES.with_borrow(|scopes| scopes.is_empty()));
    }
}
