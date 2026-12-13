use std::collections::HashMap;

use gpui::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, ScrollStrategy, SharedString,
    Subscription, UniformListScrollHandle, Window,
};
use gpui_base::{TreeEvent as BaseTreeEvent, TreeItem as BaseTreeItem, TreeState as BaseTreeState};
use gpui_material_components::IconName;

/// A Material-owned hierarchical node for [`super::Tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    expanded: bool,
    disabled: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    /// Creates a tree node with a stable unique `id` and display `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            expanded: false,
            disabled: false,
            children: Vec::new(),
        }
    }

    /// Sets an optional leading Material Symbol icon for this node.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets whether this branch node starts expanded.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Disables selection, activation, and expansion changes for this node when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Appends a single child node.
    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children.extend(children);
        self
    }

    /// Returns the node's stable identifier.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Returns the node's display label.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Returns the node's optional leading icon.
    pub fn icon_name(&self) -> Option<IconName> {
        self.icon
    }

    /// Returns `true` when the node has one or more children.
    pub fn is_branch(&self) -> bool {
        !self.children.is_empty()
    }

    /// Returns `true` when the node is currently expanded.
    pub fn is_expanded(&self) -> bool {
        self.expanded
    }

    /// Returns `true` when the node is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Returns the node's direct children.
    pub fn child_nodes(&self) -> &[TreeNode] {
        &self.children
    }

    fn to_base_item(&self) -> BaseTreeItem {
        let mut item = BaseTreeItem::new(self.id.clone(), self.label.clone())
            .expanded(self.expanded)
            .disabled(self.disabled);
        if !self.children.is_empty() {
            item = item.children(self.children.iter().map(Self::to_base_item));
        }
        item
    }

    fn collect_icons(&self, out: &mut HashMap<SharedString, IconName>) {
        if let Some(icon) = self.icon {
            out.insert(self.id.clone(), icon);
        }
        for child in &self.children {
            child.collect_icons(out);
        }
    }

    fn set_expanded_by_id(&mut self, target_id: &str, expanded: bool) -> Option<bool> {
        if self.id.as_ref() == target_id {
            if self.children.is_empty() || self.disabled || self.expanded == expanded {
                return Some(false);
            }
            self.expanded = expanded;
            return Some(true);
        }
        for child in &mut self.children {
            if let Some(changed) = child.set_expanded_by_id(target_id, expanded) {
                return Some(changed);
            }
        }
        None
    }

    fn is_expanded_by_id(&self, target_id: &str) -> Option<bool> {
        if self.id.as_ref() == target_id {
            return Some(self.expanded);
        }
        for child in &self.children {
            if let Some(expanded) = child.is_expanded_by_id(target_id) {
                return Some(expanded);
            }
        }
        None
    }

    fn expand_ancestors(&mut self, target_id: &str, expanded_ids: &mut Vec<SharedString>) -> bool {
        if self.id.as_ref() == target_id {
            return true;
        }
        for child in &mut self.children {
            if child.expand_ancestors(target_id, expanded_ids) {
                if !self.expanded {
                    self.expanded = true;
                    expanded_ids.push(self.id.clone());
                }
                return true;
            }
        }
        false
    }

    fn set_all_expanded(&mut self, expanded: bool) {
        if !self.children.is_empty() && !self.disabled {
            self.expanded = expanded;
        }
        for child in &mut self.children {
            child.set_all_expanded(expanded);
        }
    }

    fn find_enabled_by_id(&self, target_id: &str) -> Option<bool> {
        if self.id.as_ref() == target_id {
            return Some(!self.disabled);
        }
        for child in &self.children {
            if let Some(enabled) = child.find_enabled_by_id(target_id) {
                return Some(enabled);
            }
        }
        None
    }

    fn flatten_visible(&self, depth: usize, out: &mut Vec<FlatNode>) {
        out.push(FlatNode {
            id: self.id.clone(),
            depth,
            is_branch: !self.children.is_empty(),
            is_expanded: self.expanded,
            is_disabled: self.disabled,
        });
        if self.expanded {
            for child in &self.children {
                child.flatten_visible(depth + 1, out);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FlatNode {
    pub(super) id: SharedString,
    pub(super) depth: usize,
    pub(super) is_branch: bool,
    pub(super) is_expanded: bool,
    pub(super) is_disabled: bool,
}

/// Events emitted by [`TreeState`] when expansion, selection, or activation changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEvent {
    /// A branch node expanded.
    Expanded(SharedString),
    /// A branch node collapsed.
    Collapsed(SharedString),
    /// A node became the active selection.
    Selected(SharedString),
    /// A node was activated via pointer click or keyboard (`Enter`/`Space`).
    Activated(SharedString),
}

/// Retained state entity for a Material [`super::Tree`].
///
/// Wraps `gpui-base`'s virtualized tree state while exposing Material-owned nodes,
/// events, and WAI-ARIA keyboard helpers that honor local `ThemeScope` direction
/// and skip disabled nodes.
pub struct TreeState {
    pub(super) base: Entity<BaseTreeState>,
    pub(super) container_focus: FocusHandle,
    nodes: Vec<TreeNode>,
    pub(super) visible: Vec<FlatNode>,
    pub(super) icons: HashMap<SharedString, IconName>,
    _base_subscription: Subscription,
}

impl EventEmitter<TreeEvent> for TreeState {}

impl TreeState {
    /// Creates an empty [`TreeState`].
    pub fn new(cx: &mut Context<Self>) -> Self {
        let base = cx.new(|cx| BaseTreeState::new(cx));
        let container_focus = cx.focus_handle();
        let subscription = cx.subscribe(&base, |this, _, event: &BaseTreeEvent, cx| match event {
            BaseTreeEvent::Expanded(id) => {
                for node in &mut this.nodes {
                    if node.set_expanded_by_id(id.as_ref(), true).is_some() {
                        break;
                    }
                }
                this.rebuild_visible();
                cx.emit(TreeEvent::Expanded(id.clone()));
                cx.notify();
            }
            BaseTreeEvent::Collapsed(id) => {
                for node in &mut this.nodes {
                    if node.set_expanded_by_id(id.as_ref(), false).is_some() {
                        break;
                    }
                }
                this.rebuild_visible();
                cx.emit(TreeEvent::Collapsed(id.clone()));
                cx.notify();
            }
        });
        Self {
            base,
            container_focus,
            nodes: Vec::new(),
            visible: Vec::new(),
            icons: HashMap::new(),
            _base_subscription: subscription,
        }
    }

    /// Populates the initial tree items during construction.
    pub fn items(mut self, items: impl Into<Vec<TreeNode>>, cx: &mut Context<Self>) -> Self {
        self.set_items(items, cx);
        self
    }

    /// Replaces the tree model, clearing the previous selection.
    pub fn set_items(&mut self, items: impl Into<Vec<TreeNode>>, cx: &mut Context<Self>) {
        self.nodes = items.into();
        self.rebuild_icons();
        self.rebuild_visible();
        let base_items: Vec<BaseTreeItem> = self.nodes.iter().map(TreeNode::to_base_item).collect();
        self.base.update(cx, |base, cx| {
            base.set_items(base_items, cx);
        });
        cx.notify();
    }

    /// Returns the root [`TreeNode`] slice.
    pub fn nodes(&self) -> &[TreeNode] {
        &self.nodes
    }

    /// Returns the number of currently visible flattened rows.
    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }

    /// Returns the currently selected visible row index, if any.
    pub fn selected_index(&self, cx: &App) -> Option<usize> {
        self.base.read(cx).selected_index()
    }

    /// Returns the ID of the currently selected node, if any.
    pub fn selected_id(&self, cx: &App) -> Option<SharedString> {
        self.base
            .read(cx)
            .selected_item()
            .map(|item| item.id.clone())
    }

    /// Returns whether the node with `id` is currently expanded.
    pub fn is_expanded(&self, id: &str) -> bool {
        self.nodes
            .iter()
            .find_map(|node| node.is_expanded_by_id(id))
            .unwrap_or(false)
    }

    /// Selects the node with `id` (expanding hidden ancestors if needed) or clears selection when `None`.
    ///
    /// Disabled nodes cannot be selected.
    pub fn select(&mut self, id: Option<&str>, cx: &mut Context<Self>) {
        let Some(target_id) = id else {
            self.base
                .update(cx, |base, cx| base.set_selected_index(None, cx));
            cx.notify();
            return;
        };
        let enabled = self
            .nodes
            .iter()
            .find_map(|node| node.find_enabled_by_id(target_id))
            .unwrap_or(false);
        if !enabled {
            return;
        }
        let mut expanded_ids = Vec::new();
        for node in &mut self.nodes {
            if node.expand_ancestors(target_id, &mut expanded_ids) {
                break;
            }
        }
        if !expanded_ids.is_empty() {
            self.rebuild_visible();
            self.sync_base_preserving_selection(Some(target_id), cx);
            for expanded in expanded_ids.into_iter().rev() {
                cx.emit(TreeEvent::Expanded(expanded));
            }
        } else {
            let target_ix = self.visible.iter().position(|n| n.id.as_ref() == target_id);
            self.base.update(cx, |base, cx| {
                base.set_selected_index(target_ix, cx);
                if let Some(ix) = target_ix {
                    base.scroll_to_item(ix, ScrollStrategy::Nearest);
                }
            });
        }
        cx.emit(TreeEvent::Selected(SharedString::from(
            target_id.to_owned(),
        )));
        cx.notify();
    }

    /// Expands or collapses the branch node with `id`, returning `true` when state changed.
    pub fn set_expanded(&mut self, id: &str, expanded: bool, cx: &mut Context<Self>) -> bool {
        let mut changed = false;
        for node in &mut self.nodes {
            if let Some(did_change) = node.set_expanded_by_id(id, expanded) {
                changed = did_change;
                break;
            }
        }
        if !changed {
            return false;
        }
        let prev_selected = self.selected_id(cx);
        self.rebuild_visible();
        self.sync_base_preserving_selection(prev_selected.as_deref(), cx);
        let shared = SharedString::from(id.to_owned());
        cx.emit(if expanded {
            TreeEvent::Expanded(shared)
        } else {
            TreeEvent::Collapsed(shared)
        });
        cx.notify();
        true
    }

    /// Toggles the expansion state of the branch node with `id`, returning the new expanded state
    /// if the node is an enabled branch.
    pub fn toggle_expanded(&mut self, id: &str, cx: &mut Context<Self>) -> Option<bool> {
        let next = !self.is_expanded(id);
        self.set_expanded(id, next, cx).then_some(next)
    }

    /// Expands all enabled branch nodes.
    pub fn expand_all(&mut self, cx: &mut Context<Self>) {
        let prev_selected = self.selected_id(cx);
        for node in &mut self.nodes {
            node.set_all_expanded(true);
        }
        self.rebuild_visible();
        self.sync_base_preserving_selection(prev_selected.as_deref(), cx);
        cx.notify();
    }

    /// Collapses all enabled branch nodes.
    pub fn collapse_all(&mut self, cx: &mut Context<Self>) {
        let prev_selected = self.selected_id(cx);
        for node in &mut self.nodes {
            node.set_all_expanded(false);
        }
        self.rebuild_visible();
        self.sync_base_preserving_selection(prev_selected.as_deref(), cx);
        cx.notify();
    }

    /// Expands ancestors of `id` and scrolls it into view.
    pub fn reveal(&mut self, id: &str, strategy: ScrollStrategy, cx: &mut Context<Self>) {
        let mut expanded_ids = Vec::new();
        for node in &mut self.nodes {
            if node.expand_ancestors(id, &mut expanded_ids) {
                break;
            }
        }
        if !expanded_ids.is_empty() {
            let prev_selected = self.selected_id(cx);
            self.rebuild_visible();
            self.sync_base_preserving_selection(prev_selected.as_deref(), cx);
            for expanded in expanded_ids.into_iter().rev() {
                cx.emit(TreeEvent::Expanded(expanded));
            }
        }
        if let Some(ix) = self.visible.iter().position(|n| n.id.as_ref() == id) {
            self.base.update(cx, |base, _| {
                base.scroll_to_item(ix, strategy);
            });
        }
        cx.notify();
    }

    /// Returns a clone of the underlying list scroll handle (compatible with `DisplayScrollbar`).
    pub fn scroll_handle(&self, cx: &App) -> UniformListScrollHandle {
        self.base.read(cx).scroll_handle().clone()
    }

    /// Focuses the tree for keyboard navigation.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.base.update(cx, |base, cx| {
            base.focus(window, cx);
        });
    }

    /// Returns `true` when this tree currently owns keyboard focus.
    pub fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.container_focus.contains_focused(window, cx)
    }

    fn rebuild_icons(&mut self) {
        self.icons.clear();
        for node in &self.nodes {
            node.collect_icons(&mut self.icons);
        }
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        for node in &self.nodes {
            node.flatten_visible(0, &mut self.visible);
        }
    }

    fn sync_base_preserving_selection(
        &mut self,
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let base_items: Vec<BaseTreeItem> = self.nodes.iter().map(TreeNode::to_base_item).collect();
        let selected_ix =
            selected_id.and_then(|id| self.visible.iter().position(|n| n.id.as_ref() == id));
        self.base.update(cx, |base, cx| {
            base.set_items(base_items, cx);
            base.set_selected_index(selected_ix, cx);
            if let Some(ix) = selected_ix {
                base.scroll_to_item(ix, ScrollStrategy::Nearest);
            }
        });
    }

    pub(super) fn step_selection(
        &mut self,
        forward: bool,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        let current = self.selected_index(cx);
        let next_ix = next_enabled_index(&self.visible, current, forward)?;
        let id = self.visible[next_ix].id.clone();
        self.base.update(cx, |base, cx| {
            base.set_selected_index(Some(next_ix), cx);
            base.scroll_to_item(
                next_ix,
                if forward {
                    ScrollStrategy::Bottom
                } else {
                    ScrollStrategy::Top
                },
            );
        });
        cx.emit(TreeEvent::Selected(id.clone()));
        cx.notify();
        Some(id)
    }

    pub(super) fn jump_selection(
        &mut self,
        first: bool,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        let next_ix = edge_enabled_index(&self.visible, first)?;
        let id = self.visible[next_ix].id.clone();
        self.base.update(cx, |base, cx| {
            base.set_selected_index(Some(next_ix), cx);
            base.scroll_to_item(
                next_ix,
                if first {
                    ScrollStrategy::Top
                } else {
                    ScrollStrategy::Bottom
                },
            );
        });
        cx.emit(TreeEvent::Selected(id.clone()));
        cx.notify();
        Some(id)
    }

    pub(super) fn handle_expand_key(
        &mut self,
        cx: &mut Context<Self>,
    ) -> (Option<SharedString>, Option<(SharedString, bool)>) {
        let Some(ix) = self.selected_index(cx) else {
            return (self.jump_selection(true, cx), None);
        };
        let Some(node) = self.visible.get(ix).cloned() else {
            return (None, None);
        };
        if node.is_disabled {
            return (None, None);
        }
        if node.is_branch && !node.is_expanded {
            if self.set_expanded(node.id.as_ref(), true, cx) {
                return (None, Some((node.id, true)));
            }
        } else if node.is_branch && node.is_expanded {
            // Move focus to the first enabled descendant.
            if let Some(child_ix) = first_enabled_child_index(&self.visible, ix) {
                let id = self.visible[child_ix].id.clone();
                self.base.update(cx, |base, cx| {
                    base.set_selected_index(Some(child_ix), cx);
                    base.scroll_to_item(child_ix, ScrollStrategy::Nearest);
                });
                cx.emit(TreeEvent::Selected(id.clone()));
                cx.notify();
                return (Some(id), None);
            }
        }
        (None, None)
    }

    pub(super) fn handle_collapse_key(
        &mut self,
        cx: &mut Context<Self>,
    ) -> (Option<SharedString>, Option<(SharedString, bool)>) {
        let Some(ix) = self.selected_index(cx) else {
            return (None, None);
        };
        let Some(node) = self.visible.get(ix).cloned() else {
            return (None, None);
        };
        if node.is_disabled {
            return (None, None);
        }
        if node.is_branch && node.is_expanded {
            if self.set_expanded(node.id.as_ref(), false, cx) {
                return (None, Some((node.id, false)));
            }
        } else if let Some(parent_ix) = nearest_enabled_ancestor_index(&self.visible, ix) {
            let id = self.visible[parent_ix].id.clone();
            self.base.update(cx, |base, cx| {
                base.set_selected_index(Some(parent_ix), cx);
                base.scroll_to_item(parent_ix, ScrollStrategy::Nearest);
            });
            cx.emit(TreeEvent::Selected(id.clone()));
            cx.notify();
            return (Some(id), None);
        }
        (None, None)
    }

    pub(super) fn handle_row_click(
        &mut self,
        id: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (bool, Option<bool>) {
        let Some(ix) = self.visible.iter().position(|n| &n.id == id) else {
            return (false, None);
        };
        let node = self.visible[ix].clone();
        if node.is_disabled {
            return (false, None);
        }
        let toggled = if node.is_branch {
            let next_expanded = !node.is_expanded;
            for root in &mut self.nodes {
                if root
                    .set_expanded_by_id(id.as_ref(), next_expanded)
                    .is_some()
                {
                    break;
                }
            }
            self.rebuild_visible();
            self.sync_base_preserving_selection(Some(id.as_ref()), cx);
            cx.emit(if next_expanded {
                TreeEvent::Expanded(id.clone())
            } else {
                TreeEvent::Collapsed(id.clone())
            });
            Some(next_expanded)
        } else {
            self.base.update(cx, |base, cx| {
                base.set_selected_index(Some(ix), cx);
            });
            None
        };
        self.focus(window, cx);
        cx.emit(TreeEvent::Selected(id.clone()));
        cx.emit(TreeEvent::Activated(id.clone()));
        cx.notify();
        (true, toggled)
    }

    pub(super) fn handle_activate_key(
        &mut self,
        cx: &mut Context<Self>,
    ) -> (Option<SharedString>, Option<(SharedString, bool)>) {
        let Some(ix) = self.selected_index(cx) else {
            return (None, None);
        };
        let Some(node) = self.visible.get(ix).cloned() else {
            return (None, None);
        };
        if node.is_disabled {
            return (None, None);
        }
        let toggled = if node.is_branch {
            self.toggle_expanded(node.id.as_ref(), cx)
                .map(|expanded| (node.id.clone(), expanded))
        } else {
            None
        };
        cx.emit(TreeEvent::Activated(node.id.clone()));
        (Some(node.id), toggled)
    }
}

pub(super) fn next_enabled_index(
    visible: &[FlatNode],
    current: Option<usize>,
    forward: bool,
) -> Option<usize> {
    let len = visible.len();
    if len == 0 {
        return None;
    }
    let start = match current {
        Some(ix) if ix < len => ix,
        _ => return edge_enabled_index(visible, forward),
    };
    for offset in 1..=len {
        let candidate = if forward {
            (start + offset) % len
        } else {
            (start + len - offset) % len
        };
        if !visible[candidate].is_disabled {
            return Some(candidate);
        }
    }
    None
}

pub(super) fn edge_enabled_index(visible: &[FlatNode], first: bool) -> Option<usize> {
    if first {
        visible.iter().position(|n| !n.is_disabled)
    } else {
        visible.iter().rposition(|n| !n.is_disabled)
    }
}

pub(super) fn first_enabled_child_index(visible: &[FlatNode], parent_ix: usize) -> Option<usize> {
    let parent_depth = visible.get(parent_ix)?.depth;
    for (ix, node) in visible.iter().enumerate().skip(parent_ix + 1) {
        if node.depth <= parent_depth {
            break;
        }
        if !node.is_disabled {
            return Some(ix);
        }
    }
    None
}

pub(super) fn nearest_enabled_ancestor_index(
    visible: &[FlatNode],
    child_ix: usize,
) -> Option<usize> {
    let mut target_depth = visible.get(child_ix)?.depth;
    if target_depth == 0 {
        return None;
    }
    for ix in (0..child_ix).rev() {
        let node = &visible[ix];
        if node.depth < target_depth {
            if !node.is_disabled {
                return Some(ix);
            }
            target_depth = node.depth;
            if target_depth == 0 {
                break;
            }
        }
    }
    None
}
