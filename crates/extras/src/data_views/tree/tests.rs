use super::state::{
    FlatNode, first_enabled_child_index, nearest_enabled_ancestor_index, next_enabled_index,
};
use super::*;

fn sample_flat() -> Vec<FlatNode> {
    vec![
        FlatNode {
            id: "root".into(),
            depth: 0,
            is_branch: true,
            is_expanded: true,
            is_disabled: false,
        },
        FlatNode {
            id: "disabled-child".into(),
            depth: 1,
            is_branch: false,
            is_expanded: false,
            is_disabled: true,
        },
        FlatNode {
            id: "child".into(),
            depth: 1,
            is_branch: false,
            is_expanded: false,
            is_disabled: false,
        },
        FlatNode {
            id: "sibling".into(),
            depth: 0,
            is_branch: false,
            is_expanded: false,
            is_disabled: false,
        },
    ]
}

#[test]
fn navigation_skips_disabled_nodes_and_resolves_parent_and_child() {
    let flat = sample_flat();
    assert_eq!(next_enabled_index(&flat, Some(0), true), Some(2));
    assert_eq!(next_enabled_index(&flat, Some(2), false), Some(0));
    assert_eq!(next_enabled_index(&flat, Some(3), true), Some(0));
    assert_eq!(first_enabled_child_index(&flat, 0), Some(2));
    assert_eq!(nearest_enabled_ancestor_index(&flat, 2), Some(0));
    assert_eq!(nearest_enabled_ancestor_index(&flat, 3), None);
}

#[test]
fn density_scales_tree_row_height() {
    let compact = tree_row_height(Density::Compact, None);
    let standard = tree_row_height(Density::Standard, None);
    let comfortable = tree_row_height(Density::Comfortable, None);
    assert!(compact < standard);
    assert!(standard < comfortable);
    assert_eq!(tree_row_height(Density::Compact, Some(px(48.))), px(48.));
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn tree_container_exposes_region_role_and_accessible_label(cx: &mut gpui::TestAppContext) {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement, Render, Role, Styled, WindowOptions,
        div, size,
    };
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
    use gpui_material_theme::{Appearance, MaterialTheme};

    struct Fixture {
        labeled: Entity<TreeState>,
        default_labeled: Entity<TreeState>,
    }

    impl Render for Fixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .size_full()
                .child(Tree::new("files-tree", &self.labeled).accessible_label("Files"))
                .child(Tree::new("default-tree", &self.default_labeled))
        }
    }

    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
        cx.set_reduce_motion(true);
    });
    let (handle, _) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        let sample = || {
            vec![
                TreeNode::new("src", "src")
                    .expanded(true)
                    .child(TreeNode::new("lib", "lib.rs")),
            ]
        };
        let labeled = cx.new(|cx| TreeState::new(cx).items(sample(), cx));
        let default_labeled = cx.new(|cx| TreeState::new(cx).items(sample(), cx));
        cx.new(|_| Fixture {
            labeled,
            default_labeled,
        })
    });
    cx.simulate_window_resize(handle.into(), size(px(500.), px(500.)));

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let files = window.find("files-tree");
        assert_eq!(files.role(), Some(Role::Region));
        assert_eq!(files.label(), Some("Files"));

        let default_tree = window.find("default-tree");
        assert_eq!(default_tree.role(), Some(Role::Region));
        assert_eq!(default_tree.label(), Some("Navigation"));
    })
    .unwrap();
}
