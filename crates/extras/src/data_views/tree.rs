mod colors;
mod render;
mod state;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, Pixels, SharedString, StyleRefinement, Styled,
    Window, px,
};
use gpui_material_components::{DisplayScrollbarFade, DisplayScrollbarStyle, IconName};
use gpui_material_theme::{CornerShape, Density};

pub use colors::TreeColors;
pub use state::{TreeEvent, TreeNode, TreeState};

const DEFAULT_ROW_HEIGHT: f32 = 40.0;
const MIN_ROW_HEIGHT: f32 = 32.0;
const DEFAULT_INDENT: f32 = 20.0;
pub(super) const DEFAULT_MAX_HEIGHT: f32 = 360.0;
pub(super) const CHEVRON_SLOT_SIZE: f32 = 20.0;
pub(super) const CONTAINER_PADDING_Y: f32 = 4.0;

pub(super) type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(super) type ActivateHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(super) type ToggleHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;
pub(super) type CustomRowRenderer = Rc<dyn Fn(&TreeRowInfo, &mut Window, &mut App) -> AnyElement>;

/// Snapshot passed to [`Tree::render_row`] for customizing visible node content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowInfo {
    /// Stable node identifier.
    pub id: SharedString,
    /// Display label.
    pub label: SharedString,
    /// Optional leading icon associated with the node.
    pub icon: Option<IconName>,
    /// Zero-based nesting depth (`0` for root nodes).
    pub depth: usize,
    /// Whether this node has child nodes.
    pub is_branch: bool,
    /// Whether this branch is currently expanded.
    pub is_expanded: bool,
    /// Whether this row is currently selected.
    pub is_selected: bool,
    /// Whether this row is disabled.
    pub is_disabled: bool,
}

pub(crate) fn tree_row_height(density: Density, override_height: Option<Pixels>) -> Pixels {
    override_height
        .unwrap_or_else(|| px(density.visual_size(DEFAULT_ROW_HEIGHT).max(MIN_ROW_HEIGHT)))
}

/// Material 3 Expressive virtualized hierarchical tree view over `gpui-base`'s `Tree`.
#[derive(IntoElement)]
pub struct Tree {
    pub(super) id: ElementId,
    pub(super) state: Entity<TreeState>,
    pub(super) row_height: Option<Pixels>,
    pub(super) indent: Pixels,
    pub(super) shape: Option<CornerShape>,
    pub(super) colors: TreeColors,
    pub(super) show_scrollbar: bool,
    pub(super) scrollbar_style: Option<DisplayScrollbarStyle>,
    pub(super) scrollbar_fade: Option<DisplayScrollbarFade>,
    pub(super) accessible_label: Option<SharedString>,
    pub(super) render_row: Option<CustomRowRenderer>,
    pub(super) on_select: Option<SelectHandler>,
    pub(super) on_activate: Option<ActivateHandler>,
    pub(super) on_toggle: Option<ToggleHandler>,
    pub(super) style: StyleRefinement,
}

impl Tree {
    /// Creates a Material 3 tree bound to the caller's retained [`Entity<TreeState>`].
    pub fn new(id: impl Into<ElementId>, state: &Entity<TreeState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            row_height: None,
            indent: px(DEFAULT_INDENT),
            shape: None,
            colors: TreeColors::default(),
            show_scrollbar: true,
            scrollbar_style: None,
            scrollbar_fade: None,
            accessible_label: None,
            render_row: None,
            on_select: None,
            on_activate: None,
            on_toggle: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the density-aware row height. Non-finite or non-positive values are ignored.
    pub fn row_height(mut self, height: Pixels) -> Self {
        if f32::from(height).is_finite() && height > px(0.) {
            self.row_height = Some(height);
        }
        self
    }

    /// Sets logical indentation per depth level (defaults to `20 px`).
    pub fn indent(mut self, indent: Pixels) -> Self {
        if f32::from(indent).is_finite() && indent >= px(0.) {
            self.indent = indent;
        }
        self
    }

    /// Sets the container corner shape (defaults to `CornerRole::Medium`).
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Applies per-instance Material color overrides.
    pub fn colors(mut self, colors: TreeColors) -> Self {
        self.colors = colors;
        self
    }

    /// Shows or hides the Material interactive [`gpui_material_components::Scrollbar`] overlay (defaults to `true`).
    pub fn show_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    /// Customizes the scrollbar dimensions and colors.
    pub fn scrollbar_style(mut self, style: DisplayScrollbarStyle) -> Self {
        self.scrollbar_style = Some(style);
        self
    }

    /// Customizes the scrollbar auto-hide fade behavior.
    pub fn scrollbar_fade(mut self, fade: DisplayScrollbarFade) -> Self {
        self.scrollbar_fade = Some(fade);
        self
    }

    /// Sets an accessible name for the tree container.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Supplies custom row content rendered inside each indented, state-layered Material row shell.
    pub fn render_row(
        mut self,
        renderer: impl Fn(&TreeRowInfo, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.render_row = Some(Rc::new(renderer));
        self
    }

    /// Invoked whenever an enabled node becomes selected via pointer click or keyboard navigation.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Invoked when an enabled node is activated via pointer click or `Enter`/`Space`.
    pub fn on_activate(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }

    /// Invoked when an enabled branch node expands (`true`) or collapses (`false`).
    pub fn on_toggle(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl Styled for Tree {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
