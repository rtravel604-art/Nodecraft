//! Workspace manager: converts toolkit-free layouts to egui_dock state and
//! back, and keeps one dock state per workspace.

use egui_dock::{DockState, Node, NodeIndex};
use nc_ui_model::workspace::{Axis, Layout, PanelId, RATIO_MAX, RATIO_MIN, WorkspaceKind, restore};

/// Which workspace is showing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Builtin(WorkspaceKind),
    Custom(usize),
}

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
    pub fn save_current_as(&mut self, name: &str) -> Result<bool, ()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(());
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

    pub fn is_open(&mut self, panel: PanelId) -> bool {
        self.current_mut().is_some_and(|d| d.find_tab(&panel).is_some())
    }

    /// Opens a panel in the focused group, or closes it if already open.
    /// The workspace's required panels cannot be closed.
    pub fn toggle_panel(&mut self, panel: PanelId) {
        let required = self.current_kind().required().contains(&panel);
        if let Some(d) = self.current_mut() {
            match d.find_tab(&panel) {
                Some(path) if !required => {
                    d.remove_tab(path);
                }
                Some(path) => {
                    let _ = d.set_active_tab(path);
                }
                None => d.push_to_focused_leaf(panel),
            }
        }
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
        assert_eq!(m.save_current_as("Mine"), Ok(false));
        assert_eq!(m.current, Slot::Custom(0));
        let after = m.current_mut().and_then(|d| from_dock(d)).map(|l| l.panels());
        assert_eq!(before, after);
        assert!(before.is_some_and(|p| p.contains(&PanelId::History)));
        assert_eq!(m.save_current_as("  "), Err(()));
    }

    #[test]
    fn replacing_a_custom_workspace_uses_the_new_base_for_reset() {
        let mut manager = WorkspaceManager::new(WorkspaceKind::Drawing);
        assert_eq!(manager.save_current_as("Studio"), Ok(false));
        manager.current = Slot::Builtin(WorkspaceKind::Compositing);
        assert_eq!(manager.save_current_as("Studio"), Ok(false));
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
