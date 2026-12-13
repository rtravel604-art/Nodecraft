//! Workspace manager: converts toolkit-free layouts to egui_dock state and
//! back, and keeps one dock state per workspace.

use egui_dock::{DockState, Node, NodeIndex, SurfaceIndex, Translations, Tree};
use nc_ui_model::i18n::{Lang, Msg};
use nc_ui_model::workspace::{Axis, Layout, PanelId, RATIO_MAX, RATIO_MIN, WorkspaceKind, restore};

/// Which workspace is showing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Builtin(WorkspaceKind),
    Custom(usize),
}

/// Why a workspace could not be saved under a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    EmptyName,
    /// The name is a built-in workspace's name.
    ReservedName,
}

/// Where the keyboard "Move panel" command can put a panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockEdge {
    Left,
    Right,
    Top,
    Bottom,
    Floating,
}

impl DockEdge {
    pub const ALL: [DockEdge; 5] = [DockEdge::Left, DockEdge::Right, DockEdge::Top, DockEdge::Bottom, DockEdge::Floating];

    pub fn label(self) -> Msg {
        match self {
            DockEdge::Left => Msg::DockLeft,
            DockEdge::Right => Msg::DockRight,
            DockEdge::Top => Msg::DockTop,
            DockEdge::Bottom => Msg::DockBottom,
            DockEdge::Floating => Msg::DockFloating,
        }
    }
}

/// Share of the existing layout kept when a panel is moved to an edge.
const EDGE_KEEP: f32 = 0.75;

pub struct Custom {
    pub name: String,
    /// Stored text form; restored through the same validation as any file.
    pub stored: String,
    pub base: WorkspaceKind,
}

pub struct WorkspaceManager {
    pub current: Slot,
    builtin: Vec<(WorkspaceKind, DockState<PanelId>)>,
    custom_docks: Vec<DockState<PanelId>>,
    pub customs: Vec<Custom>,
}

fn first_tabs(layout: &Layout) -> Vec<PanelId> {
    match layout {
        Layout::Tabs(t) => t.clone(),
        Layout::Split { first, .. } => first_tabs(first),
    }
}

fn place(dock: &mut DockState<PanelId>, at: NodeIndex, layout: &Layout) {
    if let Layout::Split {
        axis,
        ratio,
        first,
        second,
    } = layout
    {
        let tabs = first_tabs(second);
        if tabs.is_empty() {
            return;
        }
        let ratio = if ratio.is_finite() {
            ratio.clamp(RATIO_MIN, RATIO_MAX)
        } else {
            0.5
        };
        let surface = dock.main_surface_mut();
        let [a, b] = match axis {
            Axis::Row => surface.split_right(at, ratio, tabs),
            Axis::Column => surface.split_below(at, ratio, tabs),
        };
        place(dock, a, first);
        place(dock, b, second);
    }
}

/// Each piece of egui_dock's own text, paired with the catalogue message that
/// words it: tab menu entries, group and floating-window buttons, their
/// tooltips, and the accessible names of buttons that show only an icon.
pub fn dock_text(tr: &mut Translations) -> [(&mut String, Msg); 20] {
    let Translations {
        tab_context_menu: menu,
        leaf,
        accessibility: a11y,
    } = tr;
    [
        (&mut menu.close_button, Msg::DockTabClose),
        (&mut menu.eject_button, Msg::DockTabFloat),
        (&mut menu.hide_tab_bar_button, Msg::DockTabHideStrip),
        (&mut menu.show_tab_bar_button, Msg::DockTabShowStrip),
        (&mut leaf.close_button_disabled_tooltip, Msg::DockGroupCloseBlocked),
        (&mut leaf.close_all_button, Msg::DockWindowClose),
        (&mut leaf.close_all_button_menu_hint, Msg::DockWindowCloseMenuHint),
        (&mut leaf.close_all_button_modifier_hint, Msg::DockWindowCloseShiftHint),
        (&mut leaf.close_all_button_modifier_menu_hint, Msg::DockWindowCloseShiftMenuHint),
        (&mut leaf.close_all_button_disabled_tooltip, Msg::DockWindowCloseBlocked),
        (&mut leaf.minimize_button, Msg::DockWindowCollapse),
        (&mut leaf.minimize_button_menu_hint, Msg::DockWindowCollapseMenuHint),
        (&mut leaf.minimize_button_modifier_hint, Msg::DockWindowCollapseShiftHint),
        (&mut leaf.minimize_button_modifier_menu_hint, Msg::DockWindowCollapseShiftMenuHint),
        (&mut a11y.close_button, Msg::DockTabClose),
        (&mut a11y.add_button, Msg::DockAddPanel),
        (&mut a11y.close_all_button, Msg::DockCloseGroup),
        (&mut a11y.collapse_button, Msg::DockCollapseGroup),
        (&mut a11y.expand_button, Msg::DockExpandGroup),
        (&mut a11y.expand_window_button, Msg::DockExpandWindow),
    ]
}

/// Gives a dock state the catalogue's wording for egui_dock's own text. Dock
/// states made by `to_dock` start with egui_dock's English, so the shell calls
/// this every frame; it only compares strings unless something changed.
pub fn localize(dock: &mut DockState<PanelId>, lang: Lang) {
    for (field, msg) in dock_text(&mut dock.translations) {
        let text = msg.text(lang);
        if field.as_str() != text {
            text.clone_into(field);
        }
    }
}

/// Builds dock state from a (repaired) layout.
pub fn to_dock(layout: &Layout) -> DockState<PanelId> {
    let mut dock = DockState::new(first_tabs(layout));
    place(&mut dock, NodeIndex::root(), layout);
    dock
}

/// Reads the main dock surface back into a layout. Floating windows are not
/// stored yet (documented limitation of the prototype).
pub fn from_dock(dock: &DockState<PanelId>) -> Option<Layout> {
    let nodes: Vec<&Node<PanelId>> = dock.main_surface().iter().collect();
    export(&nodes, 0)
}

fn export(nodes: &[&Node<PanelId>], i: usize) -> Option<Layout> {
    let node = nodes.get(i)?;
    let children = |axis: Axis, fraction: f32| {
        let a = export(nodes, 2 * i + 1);
        let b = export(nodes, 2 * i + 2);
        match (a, b) {
            (Some(a), Some(b)) => Some(Layout::split(axis, fraction, a, b)),
            (Some(x), None) | (None, Some(x)) => Some(x),
            (None, None) => None,
        }
    };
    match node {
        Node::Leaf(leaf) if !leaf.tabs.is_empty() => Some(Layout::Tabs(leaf.tabs.clone())),
        Node::Horizontal(s) => children(Axis::Row, s.fraction),
        Node::Vertical(s) => children(Axis::Column, s.fraction),
        _ => None,
    }
}

impl WorkspaceManager {
    pub fn new(start: WorkspaceKind) -> Self {
        Self {
            current: Slot::Builtin(start),
            builtin: WorkspaceKind::ALL.iter().map(|k| (*k, to_dock(&k.template()))).collect(),
            custom_docks: Vec::new(),
            customs: Vec::new(),
        }
    }

    pub fn current_mut(&mut self) -> Option<&mut DockState<PanelId>> {
        match self.current {
            Slot::Builtin(kind) => self.builtin.iter_mut().find(|(k, _)| *k == kind).map(|(_, d)| d),
            Slot::Custom(i) => self.custom_docks.get_mut(i),
        }
    }

    pub fn current_kind(&self) -> WorkspaceKind {
        match self.current {
            Slot::Builtin(k) => k,
            Slot::Custom(i) => self.customs.get(i).map(|c| c.base).unwrap_or(WorkspaceKind::Drawing),
        }
    }

    /// Resets the current workspace to its template (or saved custom form).
    /// Returns true if the stored form needed repair.
    pub fn reset_current(&mut self) -> bool {
        match self.current.clone() {
            Slot::Builtin(kind) => {
                if let Some((_, d)) = self.builtin.iter_mut().find(|(k, _)| *k == kind) {
                    *d = to_dock(&kind.template());
                }
                false
            }
            Slot::Custom(i) => {
                let Some(c) = self.customs.get(i) else { return false };
                let r = restore(&c.stored, c.base);
                if let Some(d) = self.custom_docks.get_mut(i) {
                    *d = to_dock(&r.layout);
                }
                r.repaired
            }
        }
    }

    /// Saves the current layout as a named custom workspace and switches to
    /// it. The layout goes through text and back, exactly as a file would.
    /// Saving under an existing custom name replaces it; `reserved` holds the
    /// built-in workspace names, which cannot be reused (compared without
    /// regard to case).
    pub fn save_current_as(&mut self, name: &str, reserved: &[&str]) -> Result<bool, SaveError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(SaveError::EmptyName);
        }
        let folded = name.to_lowercase();
        if reserved.iter().any(|r| r.trim().to_lowercase() == folded) {
            return Err(SaveError::ReservedName);
        }
        let base = self.current_kind();
        let layout = self.current_mut().and_then(|d| from_dock(d)).unwrap_or_else(|| base.template());
        let stored = layout.to_text();
        let r = restore(&stored, base);
        let dock = to_dock(&r.layout);
        if let Some(i) = self.customs.iter().position(|c| c.name == name) {
            if let (Some(c), Some(d)) = (self.customs.get_mut(i), self.custom_docks.get_mut(i)) {
                c.stored = stored;
                c.base = base;
                *d = dock;
            }
            self.current = Slot::Custom(i);
        } else {
            self.customs.push(Custom {
                name: name.to_owned(),
                stored,
                base,
            });
            self.custom_docks.push(dock);
            self.current = Slot::Custom(self.customs.len() - 1);
        }
        Ok(r.repaired)
    }

    /// Moves an open panel to an edge of the main dock area or into a
    /// floating window: the keyboard alternative to dragging its tab. Returns
    /// false, changing nothing, if the panel is not open or is the last panel
    /// in the main area.
    pub fn move_panel(&mut self, panel: PanelId, edge: DockEdge) -> bool {
        let Some(dock) = self.current_mut() else { return false };
        let Some(path) = dock.find_tab(&panel) else { return false };
        if path.surface == SurfaceIndex::main() && dock.main_surface().tabs().count() <= 1 {
            return false;
        }
        if dock.remove_tab(path).is_none() {
            return false;
        }
        let tabs = vec![panel];
        let root = NodeIndex::root();
        let tree = dock.main_surface_mut();
        match edge {
            DockEdge::Floating => {
                dock.add_window(tabs);
            }
            _ if tree.is_empty() => *tree = Tree::new(tabs),
            DockEdge::Left => {
                tree.split_left(root, EDGE_KEEP, tabs);
            }
            DockEdge::Right => {
                tree.split_right(root, EDGE_KEEP, tabs);
            }
            DockEdge::Top => {
                tree.split_above(root, EDGE_KEEP, tabs);
            }
            DockEdge::Bottom => {
                tree.split_below(root, EDGE_KEEP, tabs);
            }
        }
        if let Some(path) = dock.find_tab(&panel) {
            let _ = dock.set_active_tab(path);
        }
        true
    }

    /// Puts `panel` into the group that holds `onto` and makes it the active
    /// tab: the keyboard alternative to dropping a tab on another group's tab
    /// strip. Returns false, changing nothing, if either panel is not open,
    /// both are already in one group, or `panel` is the main area's last panel.
    pub fn stack_panel(&mut self, panel: PanelId, onto: PanelId) -> bool {
        let Some(dock) = self.current_mut() else { return false };
        let (Some(from), Some(to)) = (dock.find_tab(&panel), dock.find_tab(&onto)) else {
            return false;
        };
        if from.node_path() == to.node_path() {
            return false;
        }
        if from.surface == SurfaceIndex::main() && dock.main_surface().tabs().count() <= 1 {
            return false;
        }
        if dock.remove_tab(from).is_none() {
            return false;
        }
        // Removing a tab can collapse its group and renumber the tree.
        let Some(to) = dock.find_tab(&onto) else { return false };
        dock.set_focused_node_and_surface(to.node_path());
        dock.push_to_focused_leaf(panel);
        if let Some(path) = dock.find_tab(&panel) {
            let _ = dock.set_active_tab(path);
        }
        true
    }

    pub fn is_open(&mut self, panel: PanelId) -> bool {
        self.current_mut().is_some_and(|d| d.find_tab(&panel).is_some())
    }

    /// Opens a panel, or closes it if already open. The workspace's required
    /// panels cannot be closed. See [`open_panel`] for where a panel opens.
    pub fn toggle_panel(&mut self, panel: PanelId) {
        let required = self.current_kind().required();
        let is_required = required.contains(&panel);
        if let Some(d) = self.current_mut() {
            match d.find_tab(&panel) {
                Some(path) if !is_required => {
                    d.remove_tab(path);
                }
                Some(path) => {
                    let _ = d.set_active_tab(path);
                }
                None => open_panel(d, panel, required),
            }
        }
    }
}

/// Whether a group can take a newly opened panel as a tab. The toolbars are
/// only as thick as their buttons, and a required panel such as the canvas
/// would be hidden behind the new tab, so groups holding either are skipped.
fn hosts_new_panels(tabs: &[PanelId], required: &[PanelId]) -> bool {
    !tabs
        .iter()
        .any(|t| matches!(t, PanelId::MainToolbar | PanelId::Tools) || required.contains(t))
}

/// Opens `panel` as the active tab of the focused group when that group can
/// take it. Clicking anywhere in a group focuses it, so after choosing a tool
/// the focused group is usually the tool strip; the panel then opens in the
/// Tool Properties group, else in the first suitable group of the main area,
/// else in a new group at the right edge.
fn open_panel(dock: &mut DockState<PanelId>, panel: PanelId, required: &[PanelId]) {
    let suits = |dock: &DockState<PanelId>, path: egui_dock::NodePath| match &dock[path.surface][path.node] {
        Node::Leaf(leaf) => hosts_new_panels(&leaf.tabs, required),
        _ => false,
    };
    let focused = dock.focused_leaf().filter(|path| suits(dock, *path));
    let beside_properties = dock
        .find_tab(&PanelId::ToolProps)
        .map(|path| path.node_path())
        .filter(|path| suits(dock, *path));
    let first_main = dock
        .iter_leaves()
        .find(|(path, leaf)| path.surface == SurfaceIndex::main() && hosts_new_panels(&leaf.tabs, required))
        .map(|(path, _)| path);
    match focused.or(beside_properties).or(first_main) {
        Some(path) => {
            dock.set_focused_node_and_surface(path);
            dock.push_to_focused_leaf(panel);
        }
        None => {
            let tree = dock.main_surface_mut();
            if tree.is_empty() {
                *tree = Tree::new(vec![panel]);
            } else {
                tree.split_right(NodeIndex::root(), EDGE_KEEP, vec![panel]);
            }
        }
    }
    if let Some(path) = dock.find_tab(&panel) {
        let _ = dock.set_active_tab(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_survive_conversion_to_dock_and_back() {
        for kind in WorkspaceKind::ALL {
            let t = kind.template();
            let back = from_dock(&to_dock(&t));
            assert_eq!(back.map(|l| l.to_text()), Some(t.to_text()), "{kind:?}");
        }
    }

    #[test]
    fn saved_workspace_restores_the_same_layout() {
        let mut m = WorkspaceManager::new(WorkspaceKind::Drawing);
        m.toggle_panel(PanelId::History);
        let before = m.current_mut().and_then(|d| from_dock(d)).map(|l| l.panels());
        assert_eq!(m.save_current_as("Mine", &[]), Ok(false));
        assert_eq!(m.current, Slot::Custom(0));
        let after = m.current_mut().and_then(|d| from_dock(d)).map(|l| l.panels());
        assert_eq!(before, after);
        assert!(before.is_some_and(|p| p.contains(&PanelId::History)));
        assert_eq!(m.save_current_as("  ", &[]), Err(SaveError::EmptyName));
    }

    #[test]
    fn replacing_a_custom_workspace_uses_the_new_base_for_reset() {
        let mut manager = WorkspaceManager::new(WorkspaceKind::Drawing);
        assert_eq!(manager.save_current_as("Studio", &[]), Ok(false));
        manager.current = Slot::Builtin(WorkspaceKind::Compositing);
        assert_eq!(manager.save_current_as("Studio", &[]), Ok(false));
        assert_eq!(manager.current, Slot::Custom(0));
        assert_eq!(manager.current_kind(), WorkspaceKind::Compositing);

        let before = manager
            .current_mut()
            .and_then(|dock| from_dock(dock))
            .map(|layout| layout.to_text());
        manager.toggle_panel(PanelId::NodeGraph);
        assert!(manager.is_open(PanelId::NodeGraph), "required by the new base");
        manager.toggle_panel(PanelId::History);
        assert!(!manager.reset_current());
        let after = manager
            .current_mut()
            .and_then(|dock| from_dock(dock))
            .map(|layout| layout.to_text());
        assert_eq!(after, before);
    }

    #[test]
    fn builtin_workspace_names_cannot_be_reused() {
        let mut m = WorkspaceManager::new(WorkspaceKind::Drawing);
        assert_eq!(
            m.save_current_as(" drawing ", &["Drawing", "Animation"]),
            Err(SaveError::ReservedName)
        );
        assert!(m.customs.is_empty());
        assert_eq!(m.current, Slot::Builtin(WorkspaceKind::Drawing));
    }

    fn main_panels(m: &mut WorkspaceManager) -> Vec<PanelId> {
        let mut p = m.current_mut().and_then(|d| from_dock(d)).map(|l| l.panels()).unwrap_or_default();
        p.sort();
        p
    }

    #[test]
    fn keyboard_move_relocates_panels_without_losing_or_duplicating_them() {
        let mut m = WorkspaceManager::new(WorkspaceKind::Drawing);
        let all = main_panels(&mut m);
        assert!(m.move_panel(PanelId::Layers, DockEdge::Right));
        match m.current_mut().and_then(|d| from_dock(d)) {
            Some(Layout::Split {
                axis: Axis::Row, second, ..
            }) => assert_eq!(second.panels(), vec![PanelId::Layers]),
            other => panic!("Layers should sit at the right edge: {other:?}"),
        }
        assert_eq!(main_panels(&mut m), all);
        // Floating windows keep the panel open but outside the main area.
        assert!(m.move_panel(PanelId::ToolProps, DockEdge::Floating));
        assert!(m.is_open(PanelId::ToolProps));
        assert!(!main_panels(&mut m).contains(&PanelId::ToolProps));
        assert!(m.move_panel(PanelId::ToolProps, DockEdge::Bottom));
        assert_eq!(main_panels(&mut m), all);
        // A closed panel cannot be moved, and the last main panel stays put.
        assert!(!m.move_panel(PanelId::History, DockEdge::Left));
        if let Some(d) = m.current_mut() {
            *d = to_dock(&Layout::tabs(&[PanelId::Canvas]));
        }
        assert!(!m.move_panel(PanelId::Canvas, DockEdge::Floating));
        assert_eq!(main_panels(&mut m), vec![PanelId::Canvas]);
    }

    #[test]
    fn stacking_joins_groups_without_losing_or_duplicating_panels() {
        let mut m = WorkspaceManager::new(WorkspaceKind::Drawing);
        let all = main_panels(&mut m);
        assert!(m.stack_panel(PanelId::Layers, PanelId::Timeline));
        let d = m.current_mut().expect("workspace");
        let (layers, timeline) = (
            d.find_tab(&PanelId::Layers).expect("Layers"),
            d.find_tab(&PanelId::Timeline).expect("Timeline"),
        );
        assert_eq!(layers.node_path(), timeline.node_path());
        assert_eq!(
            d.leaf(layers.node_path()).ok().map(|l| l.active),
            Some(layers.tab),
            "the moved panel is shown"
        );
        assert_eq!(main_panels(&mut m), all);
        // Already together, a closed panel, or onto itself: nothing changes.
        let before = m.current_mut().and_then(|d| from_dock(d)).map(|l| l.to_text());
        assert!(!m.stack_panel(PanelId::Layers, PanelId::Timeline));
        assert!(!m.stack_panel(PanelId::History, PanelId::Canvas));
        assert!(!m.stack_panel(PanelId::Canvas, PanelId::Canvas));
        assert_eq!(m.current_mut().and_then(|d| from_dock(d)).map(|l| l.to_text()), before);
        // From a floating window back into the main area.
        assert!(m.move_panel(PanelId::ToolProps, DockEdge::Floating));
        assert!(m.stack_panel(PanelId::ToolProps, PanelId::Canvas));
        assert_eq!(main_panels(&mut m), all);
    }

    #[test]
    fn required_panel_cannot_be_closed() {
        let mut m = WorkspaceManager::new(WorkspaceKind::Drawing);
        m.toggle_panel(PanelId::Canvas);
        assert!(m.is_open(PanelId::Canvas));
        m.toggle_panel(PanelId::Layers);
        assert!(!m.is_open(PanelId::Layers));
        m.reset_current();
        assert!(m.is_open(PanelId::Layers));
    }
}
