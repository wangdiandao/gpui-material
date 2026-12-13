use std::{cell::RefCell, rc::Rc};

use gpui::{App, ElementId, FocusHandle, Hsla, ParentElement, Styled, Window};
use gpui_base::Button;
use gpui_material_foundation::control_feedback::{
    FeedbackState, feedback_overlay, feedback_target, ripple_state,
};
use gpui_material_theme::{CornerShape, Direction};

mod bar;
mod fab_menu;

pub use bar::{
    Toolbar, ToolbarAction, ToolbarColor, ToolbarColors, ToolbarExitDirection, ToolbarFabPosition,
    ToolbarFling, ToolbarOrientation, ToolbarPlacement, ToolbarScrollBehavior, ToolbarScrollState,
};
pub use fab_menu::{
    FabMenu, FabMenuAlignment, FabMenuItem, FabMenuItemColors, FabMenuTriggerAppearance,
    FabMenuTriggerStyle,
};

type Invoke = Rc<dyn Fn(&mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
fn style_button(
    button: Button,
    id: &ElementId,
    focus: &FocusHandle,
    corners: CornerShape,
    direction: Direction,
    background: Hsla,
    foreground: Hsla,
    ring: Hsla,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Button, Rc<RefCell<FeedbackState>>) {
    let feedback = ripple_state(id, enabled, window, cx);
    let interaction = feedback.borrow().interaction(enabled, focus, window);
    let styled = button
        .relative()
        .bg(background)
        .text_color(foreground)
        .child(feedback_overlay(
            feedback.clone(),
            corners,
            direction,
            interaction,
            foreground,
            ring,
        ));
    let styled = if enabled {
        feedback_target(styled, feedback.clone(), true, Some(focus.clone()))
    } else {
        styled
    };
    (styled, feedback)
}
