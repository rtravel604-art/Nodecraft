//! Accessible names for controls the toolkit draws without one, and catalogue
//! wording in place of the toolkit's built-in English names.
//!
//! egui_dock 0.23 draws its dividers and tab-strip scroll bars without a name,
//! egui 0.38 does the same for scroll bars, and egui names the resize handles
//! of floating windows and the colour button in English only. Neither library
//! has a setting for these, so a plugin edits the accessibility tree after the
//! frame is built and before it reaches the platform (egui's documented use of
//! `Plugin::output_hook`). Library nodes are recognised by their position in
//! the dock geometry the shell records each frame, and by the exact English
//! strings of egui 0.38.0; check both again when upgrading either library.

use eframe::egui::{self, Rect, accesskit};
use egui_dock::{DockState, Node, NodeIndex};
use nc_ui_model::i18n::{Lang, Msg};
use nc_ui_model::workspace::PanelId;

/// egui 0.38.0's English names for floating-window resize handles.
const EGUI_RESIZE_NAMES: [(&str, Msg); 8] = [
    ("Resize window left edge", Msg::A11yResizeLeft),
    ("Resize window right edge", Msg::A11yResizeRight),
    ("Resize window top edge", Msg::A11yResizeTop),
    ("Resize window bottom edge", Msg::A11yResizeBottom),
    ("Resize window top-left corner", Msg::A11yResizeTopLeft),
    ("Resize window top-right corner", Msg::A11yResizeTopRight),
    ("Resize window bottom-left corner", Msg::A11yResizeBottomLeft),
    ("Resize window bottom-right corner", Msg::A11yResizeBottomRight),
];

/// egui 0.38.0's English name for every colour button. The shell always
/// labels colour buttons with their visible label instead.
const EGUI_COLOUR_NAME: &str = "Color";

/// Every English accessible name or tooltip the toolkit can show in this
/// shell, for tests that check none of them reaches the user.
#[cfg(test)]
pub fn toolkit_english() -> Vec<String> {
    let mut all: Vec<String> = EGUI_RESIZE_NAMES.iter().map(|(en, _)| (*en).to_owned()).collect();
    all.push(EGUI_COLOUR_NAME.to_owned());
    let mut english = egui_dock::Translations::english();
    all.extend(crate::dock::dock_text(&mut english).into_iter().map(|(text, _)| text.clone()));
    all
}

#[derive(Clone)]
struct Divider {
    rect: Rect,
    /// Names the sides: left and right, or above and below.
    wording: Msg,
    first: Vec<String>,
    second: Vec<String>,
}

#[derive(Clone)]
struct Group {
    rect: Rect,
    /// The panel area below the tab strip.
    body: Rect,
    panel: String,
}

/// Dock geometry from the last frame, in the order the dock draws it, so later
/// entries (floating windows) are on top.
#[derive(Clone, Default)]
pub struct DockRegions {
    lang: Lang,
    dividers: Vec<Divider>,
    groups: Vec<Group>,
}

fn regions_id() -> egui::Id {
    egui::Id::unique("nc_dock_regions")
}

fn subtree_groups(nodes: &[&Node<PanelId>], root: NodeIndex, lang: Lang) -> Vec<(Rect, String)> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(index) = stack.pop() {
        match nodes.get(index.0) {
            Some(Node::Leaf(leaf)) => {
                if let Some(tab) = leaf.tabs.get(leaf.active.0) {
                    out.push((leaf.rect, tab.title().text(lang).to_owned()));
                }
            }
            Some(Node::Horizontal(_) | Node::Vertical(_)) => {
                // Right first so the left (or upper) side is listed first.
                stack.push(index.right());
                stack.push(index.left());
            }
            Some(Node::Empty) | None => {}
        }
    }
    out
}

/// The groups on one side of a divider that touch it; all of them if the
/// geometry gives no match (for example while a group is collapsed).
fn touching(groups: Vec<(Rect, String)>, edge: impl Fn(&Rect) -> f32, at: f32, tolerance: f32) -> Vec<String> {
    let near: Vec<String> = groups
        .iter()
        .filter(|(r, _)| (edge(r) - at).abs() <= tolerance)
        .map(|(_, name)| name.clone())
        .collect();
    if near.is_empty() {
        groups.into_iter().map(|(_, name)| name).collect()
    } else {
        near
    }
}

impl DockRegions {
    /// Measures the dock as drawn this frame. `reach` is how far a divider's
    /// interactive area extends either side of its centre line.
    pub fn measure(dock: &DockState<PanelId>, lang: Lang, reach: f32) -> Self {
        let mut out = Self { lang, ..Self::default() };
        let tolerance = reach + 2.0;
        for (_, surface) in dock.iter_surfaces_indexed() {
            let Some(tree) = surface.node_tree() else { continue };
            let nodes: Vec<&Node<PanelId>> = tree.iter().collect();
            for (i, node) in nodes.iter().enumerate() {
                let index = NodeIndex(i);
                match node {
                    Node::Leaf(leaf) => {
                        if let Some(tab) = leaf.tabs.get(leaf.active.0) {
                            out.groups.push(Group {
                                rect: leaf.rect,
                                body: leaf.viewport,
                                panel: tab.title().text(lang).to_owned(),
                            });
                        }
                    }
                    Node::Horizontal(split) => {
                        let x = split.rect.min.x + split.rect.width() * split.fraction;
                        out.dividers.push(Divider {
                            rect: Rect::from_x_y_ranges(x - tolerance..=x + tolerance, split.rect.y_range()),
                            wording: Msg::A11yDividerLeftRight,
                            first: touching(subtree_groups(&nodes, index.left(), lang), |r| r.max.x, x, tolerance),
                            second: touching(subtree_groups(&nodes, index.right(), lang), |r| r.min.x, x, tolerance),
                        });
                    }
                    Node::Vertical(split) => {
                        let y = split.rect.min.y + split.rect.height() * split.fraction;
                        out.dividers.push(Divider {
                            rect: Rect::from_x_y_ranges(split.rect.x_range(), y - tolerance..=y + tolerance),
                            wording: Msg::A11yDividerAboveBelow,
                            first: touching(subtree_groups(&nodes, index.left(), lang), |r| r.max.y, y, tolerance),
                            second: touching(subtree_groups(&nodes, index.right(), lang), |r| r.min.y, y, tolerance),
                        });
                    }
                    Node::Empty => {}
                }
            }
        }
        out
    }

    /// Stores the measurement for this frame's accessibility output.
    pub fn store(self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(regions_id(), self));
    }

    fn group_at(&self, p: egui::Pos2) -> Option<&Group> {
        self.groups.iter().rev().find(|g| g.rect.contains(p))
    }

    /// The catalogue name for a library node that has none, if it is one of
    /// the dock's dividers, scroll bars or tab-strip areas.
    fn name_for(&self, node: &accesskit::Node) -> Option<String> {
        let b = node.bounds()?;
        let centre = egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
        let lang = self.lang;
        match node.role() {
            accesskit::Role::Splitter => {
                let d = self.dividers.iter().rev().find(|d| d.rect.contains(centre))?;
                let join = Msg::A11yListJoin.text(lang);
                Some(
                    d.wording
                        .text_with(lang, &[("first", &d.first.join(join)), ("second", &d.second.join(join))]),
                )
            }
            accesskit::Role::ScrollBar => {
                let g = self.group_at(centre)?;
                let msg = if centre.y < g.body.min.y {
                    Msg::A11yScrollTabs
                } else {
                    Msg::A11yScroll
                };
                Some(msg.text_with(lang, &[("panel", &g.panel)]))
            }
            accesskit::Role::Unknown if node.supports_action(accesskit::Action::Focus) => {
                let g = self.group_at(centre).filter(|g| centre.y < g.body.min.y)?;
                Some(Msg::A11yTabStrip.text_with(lang, &[("panel", &g.panel)]))
            }
            _ => None,
        }
    }
}

/// Applies the names described in the module documentation.
pub struct ToolkitNames;

impl egui::Plugin for ToolkitNames {
    fn debug_name(&self) -> &'static str {
        "nc_toolkit_names"
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        let Some(update) = output.platform_output.accesskit_update.as_mut() else {
            return;
        };
        let regions = ctx.data(|d| d.get_temp::<DockRegions>(regions_id())).unwrap_or_default();
        for (_, node) in &mut update.nodes {
            if node.is_hidden() {
                continue;
            }
            let label = node.label().unwrap_or_default().trim().to_owned();
            if let Some((_, msg)) = EGUI_RESIZE_NAMES.iter().find(|(en, _)| *en == label) {
                node.set_label(msg.text(regions.lang));
            } else if label == EGUI_COLOUR_NAME && !node.labelled_by().is_empty() {
                // Let the visible label that the shell links to name it.
                node.clear_label();
            } else if label.is_empty()
                && node.labelled_by().is_empty()
                && let Some(name) = regions.name_for(node)
            {
                node.set_label(name);
            }
        }
    }
}
