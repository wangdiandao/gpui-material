use std::{collections::HashSet, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Entity, Hsla, IntoElement, Pixels, SharedString, Window, px,
};
use gpui_material_theme::{CornerShape, LogicalEdges, non_negative_f32};

use crate::{DialogCloseReason, DialogProperties, DialogState};

use super::items::{NavigationItem, NavigationItems};

mod render;

/// Presentation mode for a standalone [`NavigationDrawer`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NavigationDrawerMode {
    /// Docked side drawer that participates in parent layout.
    #[default]
    Standard,
    /// Modal overlay drawer presented above a scrim with focus trapping.
    Modal,
}

/// Ordered entry inside a [`NavigationDrawer`] destination list.
pub enum NavigationDrawerEntry {
    /// A selectable navigation destination.
    Item(Box<NavigationItem>),
    /// A non-interactive section heading label.
    Header(SharedString),
    /// A horizontal divider separating destination groups.
    Divider,
}

impl NavigationDrawerEntry {
    /// Creates a destination item entry.
    pub fn item(item: NavigationItem) -> Self {
        Self::Item(Box::new(item))
    }
}

impl From<NavigationItem> for NavigationDrawerEntry {
    fn from(item: NavigationItem) -> Self {
        Self::Item(Box::new(item))
    }
}

/// Convenience section grouping an optional heading with a list of [`NavigationItem`]s.
pub struct NavigationDrawerSection {
    /// Optional section heading displayed above the items.
    pub header: Option<SharedString>,
    /// Ordered navigation items belonging to this section.
    pub items: Vec<NavigationItem>,
}

impl NavigationDrawerSection {
    /// Creates a drawer section containing the given navigation items and no heading.
    pub fn new(items: impl IntoIterator<Item = NavigationItem>) -> Self {
        Self {
            header: None,
            items: items.into_iter().collect(),
        }
    }

    /// Sets the section heading label.
    pub fn header(mut self, title: impl Into<SharedString>) -> Self {
        self.header = Some(title.into());
        self
    }
}

/// Per-instance pigment overrides for [`NavigationDrawer`]. Omitted fields use the window theme.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NavigationDrawerColors {
    /// Background color override for the drawer surface.
    pub container: Option<Hsla>,
    /// Default foreground color override for drawer content.
    pub content: Option<Hsla>,
    /// Foreground color override for section headings and the drawer headline.
    pub header: Option<Hsla>,
    /// Color override for horizontal dividers.
    pub divider: Option<Hsla>,
    /// Fill color override for the selected destination pill indicator.
    pub active_indicator: Option<Hsla>,
    /// Foreground color override for the selected destination icon and label.
    pub active_content: Option<Hsla>,
    /// Foreground color override for unselected destination icons and labels.
    pub inactive_content: Option<Hsla>,
    /// Color override for the modal backdrop scrim.
    pub scrim: Option<Hsla>,
    /// Opacity override for the modal backdrop scrim.
    pub scrim_opacity: Option<f32>,
}

pub(super) type DismissRequest = Rc<dyn Fn(DialogCloseReason, &mut Window, &mut App) -> bool>;
pub(super) type Closed = Rc<dyn Fn(DialogCloseReason, &mut Window, &mut App)>;

/// Full-width Material 3 Navigation Drawer (360 dp default width) with Standard (docked) and
/// Modal (side-sheet) presentations, sections, dividers, and 56 dp pill destination indicators.
#[derive(IntoElement)]
pub struct NavigationDrawer {
    pub(super) id: ElementId,
    pub(super) items: NavigationItems,
    pub(super) entries: Vec<NavigationDrawerEntry>,
    pub(super) dividers_before: HashSet<SharedString>,
    pub(super) mode: NavigationDrawerMode,
    pub(super) open: bool,
    pub(super) width: Pixels,
    pub(super) headline: Option<SharedString>,
    pub(super) header: Option<AnyElement>,
    pub(super) footer: Option<AnyElement>,
    pub(super) shape: Option<CornerShape>,
    pub(super) colors: NavigationDrawerColors,
    pub(super) modal_state: Option<Entity<DialogState>>,
    pub(super) modal_properties: DialogProperties,
    pub(super) viewport_insets: LogicalEdges,
    pub(super) on_dismiss_request: Option<DismissRequest>,
    pub(super) on_closed: Option<Closed>,
}

impl NavigationDrawer {
    /// Default Material 3 navigation drawer width (360 dp).
    pub const DEFAULT_WIDTH: Pixels = px(360.);

    /// Creates a standard navigation drawer with the given element ID and controlled [`NavigationItems`].
    pub fn new(id: impl Into<ElementId>, items: NavigationItems) -> Self {
        Self {
            id: id.into(),
            items,
            entries: Vec::new(),
            dividers_before: HashSet::new(),
            mode: NavigationDrawerMode::default(),
            open: true,
            width: Self::DEFAULT_WIDTH,
            headline: None,
            header: None,
            footer: None,
            shape: None,
            colors: NavigationDrawerColors::default(),
            modal_state: None,
            modal_properties: DialogProperties::default(),
            viewport_insets: LogicalEdges::ZERO,
            on_dismiss_request: None,
            on_closed: None,
        }
    }

    /// Appends ordered destination, header, or divider entries to the drawer list.
    pub fn entries(mut self, entries: impl IntoIterator<Item = NavigationDrawerEntry>) -> Self {
        self.entries.extend(entries);
        self
    }

    /// Appends a section heading followed by its navigation items.
    pub fn section(
        mut self,
        header: impl Into<SharedString>,
        items: impl IntoIterator<Item = NavigationItem>,
    ) -> Self {
        self.entries
            .push(NavigationDrawerEntry::Header(header.into()));
        self.entries
            .extend(items.into_iter().map(NavigationDrawerEntry::item));
        self
    }

    /// Appends a [`NavigationDrawerSection`] with an optional header and its items.
    pub fn push_section(mut self, section: NavigationDrawerSection) -> Self {
        if let Some(header) = section.header {
            self.entries.push(NavigationDrawerEntry::Header(header));
        }
        self.entries
            .extend(section.items.into_iter().map(NavigationDrawerEntry::item));
        self
    }

    /// Appends a horizontal divider entry to the ordered entries list.
    pub fn divider(mut self) -> Self {
        self.entries.push(NavigationDrawerEntry::Divider);
        self
    }

    /// Inserts a horizontal divider immediately before the destination with matching `item_id`.
    pub fn divider_before(mut self, item_id: impl Into<SharedString>) -> Self {
        self.dividers_before.insert(item_id.into());
        self
    }

    /// Chooses Standard (docked, default) or Modal (side-sheet overlay) mode.
    pub fn mode(mut self, mode: NavigationDrawerMode) -> Self {
        self.mode = mode;
        self
    }

    /// Controls whether a [`NavigationDrawerMode::Standard`] drawer is open (expanded, default `true`)
    /// or collapsed to zero width with a smooth spatial width transition.
    ///
    /// Ignored in [`NavigationDrawerMode::Modal`], which uses [`Self::modal_state`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the drawer width in logical pixels (defaults to 360 dp, clamped to viewport).
    pub fn width(mut self, width: Pixels) -> Self {
        let value = f32::from(width);
        if value.is_finite() && value > 0. {
            self.width = width.max(px(200.));
        }
        self
    }

    /// Sets the drawer title displayed in Standard mode and used as the modal sheet's accessible name.
    pub fn headline(mut self, headline: impl Into<SharedString>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    /// Supplies custom header content above the destination list.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Supplies custom footer content anchored beneath the scrolling destination list.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Overrides the container corner shape.
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Overrides container, content, header, divider, indicator, and modal scrim colors independently.
    pub fn colors(mut self, colors: NavigationDrawerColors) -> Self {
        self.colors = colors;
        self
    }

    /// Attaches a caller-owned `DialogState` for `NavigationDrawerMode::Modal`.
    pub fn modal_state(mut self, state: &Entity<DialogState>) -> Self {
        self.modal_state = Some(state.clone());
        self
    }

    /// Configures Escape and outside-click dismissal rules in Modal mode.
    pub fn modal_properties(mut self, properties: DialogProperties) -> Self {
        self.modal_properties = properties;
        self
    }

    /// Restricts a [`NavigationDrawerMode::Modal`] drawer's scrim, focus-trapped host, and
    /// surface placement to the viewport region inset by `insets`.
    pub fn viewport_insets(mut self, insets: LogicalEdges) -> Self {
        self.viewport_insets = insets.sanitize();
        self
    }

    /// Sets the top viewport inset for a [`NavigationDrawerMode::Modal`] drawer while preserving
    /// any other edges configured via [`Self::viewport_insets`].
    pub fn scrim_top_inset(mut self, inset: Pixels) -> Self {
        self.viewport_insets.top = non_negative_f32(f32::from(inset));
        self
    }

    /// Intercepts user-initiated modal dismissal requests; return `false` to veto closing.
    pub fn on_dismiss_request(
        mut self,
        callback: impl Fn(DialogCloseReason, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_dismiss_request = Some(Rc::new(callback));
        self
    }

    /// Invoked once when an accepted modal dismissal closes the drawer.
    pub fn on_closed(
        mut self,
        callback: impl Fn(DialogCloseReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_closed = Some(Rc::new(callback));
        self
    }
}
