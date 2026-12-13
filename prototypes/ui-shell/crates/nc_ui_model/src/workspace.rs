//! Panel registry, workspace templates, layout persistence and recovery.
//!
//! Layouts are described by a toolkit-free [`Layout`] tree so the stored
//! format never depends on the docking library. The shell converts between
//! this tree and its docking state.

use crate::i18n::Msg;

/// Every registered panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PanelId {
    MainToolbar,
    Tools,
    Canvas,
    ToolProps,
    Layers,
    Timeline,
    Camera,
    ExposureSheet,
    Palette,
    DrawingLibrary,
    AssetLibrary,
    NodeGraph,
    ObjectProps,
    Rig,
    Curves,
    Audio,
    History,
    Navigator,
    RenderPreview,
    Diagnostics,
}

impl PanelId {
    pub const ALL: [PanelId; 20] = [
        PanelId::MainToolbar,
        PanelId::Tools,
        PanelId::Canvas,
        PanelId::ToolProps,
        PanelId::Layers,
        PanelId::Timeline,
        PanelId::Camera,
        PanelId::ExposureSheet,
        PanelId::Palette,
        PanelId::DrawingLibrary,
        PanelId::AssetLibrary,
        PanelId::NodeGraph,
        PanelId::ObjectProps,
        PanelId::Rig,
        PanelId::Curves,
        PanelId::Audio,
        PanelId::History,
        PanelId::Navigator,
        PanelId::RenderPreview,
        PanelId::Diagnostics,
    ];

    /// Stable key used in stored layouts.
    pub fn key(self) -> &'static str {
        match self {
            PanelId::MainToolbar => "main_toolbar",
            PanelId::Tools => "tools",
            PanelId::Canvas => "canvas",
            PanelId::ToolProps => "tool_props",
            PanelId::Layers => "layers",
            PanelId::Timeline => "timeline",
            PanelId::Camera => "camera",
            PanelId::ExposureSheet => "exposure_sheet",
            PanelId::Palette => "palette",
            PanelId::DrawingLibrary => "drawing_library",
            PanelId::AssetLibrary => "asset_library",
            PanelId::NodeGraph => "node_graph",
            PanelId::ObjectProps => "object_props",
            PanelId::Rig => "rig",
            PanelId::Curves => "curves",
            PanelId::Audio => "audio",
            PanelId::History => "history",
            PanelId::Navigator => "navigator",
            PanelId::RenderPreview => "render_preview",
            PanelId::Diagnostics => "diagnostics",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub fn title(self) -> Msg {
        match self {
            PanelId::MainToolbar => Msg::PanelMainToolbar,
            PanelId::Tools => Msg::PanelTools,
            PanelId::Canvas => Msg::PanelCanvas,
            PanelId::ToolProps => Msg::PanelToolProps,
            PanelId::Layers => Msg::PanelLayers,
            PanelId::Timeline => Msg::PanelTimeline,
            PanelId::Camera => Msg::PanelCamera,
            PanelId::ExposureSheet => Msg::PanelExposureSheet,
            PanelId::Palette => Msg::PanelPalette,
            PanelId::DrawingLibrary => Msg::PanelDrawingLibrary,
            PanelId::AssetLibrary => Msg::PanelAssetLibrary,
            PanelId::NodeGraph => Msg::PanelNodeGraph,
            PanelId::ObjectProps => Msg::PanelObjectProps,
            PanelId::Rig => Msg::PanelRig,
            PanelId::Curves => Msg::PanelCurves,
            PanelId::Audio => Msg::PanelAudio,
            PanelId::History => Msg::PanelHistory,
            PanelId::Navigator => Msg::PanelNavigator,
            PanelId::RenderPreview => Msg::PanelRenderPreview,
            PanelId::Diagnostics => Msg::PanelDiagnostics,
        }
    }

    /// Whether the prototype has a working view for this panel.
    pub fn available_in_prototype(self) -> bool {
        matches!(
            self,
            PanelId::MainToolbar | PanelId::Tools | PanelId::Canvas | PanelId::ToolProps | PanelId::Layers | PanelId::Timeline
        )
    }
}

/// Split direction: `Row` places children side by side, `Column` stacks them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Row,
    Column,
}

/// A dock layout tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Layout {
    /// A tab group. Never empty once repaired.
    Tabs(Vec<PanelId>),
    /// Two children; `ratio` is the share of the first child.
    Split {
        axis: Axis,
        ratio: f32,
        first: Box<Layout>,
        second: Box<Layout>,
    },
}

impl Layout {
    pub fn tabs(panels: &[PanelId]) -> Self {
        Layout::Tabs(panels.to_vec())
    }

    pub fn split(axis: Axis, ratio: f32, first: Layout, second: Layout) -> Self {
        Layout::Split {
            axis,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    /// All panels in reading order.
    pub fn panels(&self) -> Vec<PanelId> {
        let mut out = Vec::new();
        self.collect(&mut out);
        out
    }

    fn collect(&self, out: &mut Vec<PanelId>) {
        match self {
            Layout::Tabs(t) => out.extend(t.iter().copied()),
            Layout::Split { first, second, .. } => {
                first.collect(out);
                second.collect(out);
            }
        }
    }

    /// Serialises to the stored text form, e.g.
    /// `(row 0.75 (tabs canvas) (tabs tool_props))`.
    pub fn to_text(&self) -> String {
        match self {
            Layout::Tabs(t) => {
                let keys: Vec<&str> = t.iter().map(|p| p.key()).collect();
                format!("(tabs {})", keys.join(" "))
            }
            Layout::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let a = match axis {
                    Axis::Row => "row",
                    Axis::Column => "column",
                };
                format!("({a} {ratio:.3} {} {})", first.to_text(), second.to_text())
            }
        }
    }
}

/// Default share of the main toolbar (height) and tool strip (width).
pub const TOOLBAR_SHARE: f32 = 0.075;
pub const TOOL_STRIP_SHARE: f32 = 0.032;

/// Built-in workspaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkspaceKind {
    Drawing,
    Animation,
    Rigging,
    Compositing,
    Audio,
}

impl WorkspaceKind {
    pub const ALL: [WorkspaceKind; 5] = [
        WorkspaceKind::Drawing,
        WorkspaceKind::Animation,
        WorkspaceKind::Rigging,
        WorkspaceKind::Compositing,
        WorkspaceKind::Audio,
    ];

    pub fn title(self) -> Msg {
        match self {
            WorkspaceKind::Drawing => Msg::WsDrawing,
            WorkspaceKind::Animation => Msg::WsAnimation,
            WorkspaceKind::Rigging => Msg::WsRigging,
            WorkspaceKind::Compositing => Msg::WsCompositing,
            WorkspaceKind::Audio => Msg::WsAudio,
        }
    }

    /// Panels that must always be present; recovery re-inserts them.
    pub fn required(self) -> &'static [PanelId] {
        match self {
            WorkspaceKind::Compositing => &[PanelId::NodeGraph],
            _ => &[PanelId::Canvas],
        }
    }

    /// The template layout. The main toolbar and the tool strip are dockable
    /// panels like any other; only the menu bar and status bar are fixed.
    pub fn template(self) -> Layout {
        Layout::split(
            Axis::Column,
            TOOLBAR_SHARE,
            Layout::tabs(&[PanelId::MainToolbar]),
            Layout::split(Axis::Row, TOOL_STRIP_SHARE, Layout::tabs(&[PanelId::Tools]), self.work_area()),
        )
    }

    /// The panels below the toolbar and right of the tool strip.
    fn work_area(self) -> Layout {
        use Axis::*;
        use PanelId::*;
        let bottom = Layout::split(Row, 0.22, Layout::tabs(&[Layers]), Layout::tabs(&[Timeline]));
        match self {
            WorkspaceKind::Drawing => Layout::split(
                Column,
                0.68,
                Layout::split(Row, 0.78, Layout::tabs(&[Canvas]), Layout::tabs(&[ToolProps])),
                bottom,
            ),
            WorkspaceKind::Animation => Layout::split(
                Column,
                0.6,
                Layout::split(
                    Row,
                    0.72,
                    Layout::tabs(&[Canvas, Camera]),
                    Layout::tabs(&[ExposureSheet, ToolProps]),
                ),
                bottom,
            ),
            WorkspaceKind::Rigging => Layout::split(
                Column,
                0.64,
                Layout::split(
                    Row,
                    0.62,
                    Layout::tabs(&[Canvas]),
                    Layout::split(
                        Column,
                        0.5,
                        Layout::tabs(&[Rig, NodeGraph]),
                        Layout::tabs(&[ObjectProps, ToolProps]),
                    ),
                ),
                bottom,
            ),
            WorkspaceKind::Compositing => Layout::split(
                Column,
                0.7,
                Layout::split(
                    Row,
                    0.6,
                    Layout::tabs(&[NodeGraph]),
                    Layout::split(Column, 0.55, Layout::tabs(&[RenderPreview]), Layout::tabs(&[ObjectProps])),
                ),
                Layout::tabs(&[Timeline]),
            ),
            WorkspaceKind::Audio => Layout::split(
                Column,
                0.55,
                Layout::split(Row, 0.7, Layout::tabs(&[Canvas]), Layout::tabs(&[ExposureSheet])),
                Layout::split(Column, 0.5, Layout::tabs(&[Audio]), bottom),
            ),
        }
    }
}

/// Why a stored layout could not be read at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Syntax,
    TooDeep,
    TooLong,
}

/// Limits that bound work on hostile or corrupted input.
pub const MAX_TEXT_LEN: usize = 16 * 1024;
pub const MAX_DEPTH: usize = 16;

/// Parses the stored text form. Unknown panel keys are kept out of the tree
/// (reported via `dropped`) rather than failing the whole layout.
pub fn parse_layout(text: &str) -> Result<(Layout, usize), ParseError> {
    if text.len() > MAX_TEXT_LEN {
        return Err(ParseError::TooLong);
    }
    let tokens = tokenize(text);
    let mut pos = 0;
    let mut dropped = 0;
    let layout = parse_node(&tokens, &mut pos, 0, &mut dropped)?;
    if pos != tokens.len() {
        return Err(ParseError::Syntax);
    }
    Ok((layout, dropped))
}

fn tokenize(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, ch) in text.char_indices() {
        let is_paren = ch == '(' || ch == ')';
        if is_paren || ch.is_whitespace() {
            if let Some(s) = start.take()
                && let Some(t) = text.get(s..i)
            {
                out.push(t);
            }
            if is_paren && let Some(t) = text.get(i..i + 1) {
                out.push(t);
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(s) = start
        && let Some(t) = text.get(s..)
    {
        out.push(t);
    }
    out
}

fn next<'a>(tokens: &[&'a str], pos: &mut usize) -> Result<&'a str, ParseError> {
    let t = tokens.get(*pos).copied().ok_or(ParseError::Syntax)?;
    *pos += 1;
    Ok(t)
}

fn parse_node(tokens: &[&str], pos: &mut usize, depth: usize, dropped: &mut usize) -> Result<Layout, ParseError> {
    if depth > MAX_DEPTH {
        return Err(ParseError::TooDeep);
    }
    if next(tokens, pos)? != "(" {
        return Err(ParseError::Syntax);
    }
    let head = next(tokens, pos)?;
    let node = match head {
        "tabs" => {
            let mut panels = Vec::new();
            loop {
                match tokens.get(*pos).copied() {
                    Some(")") => break,
                    Some("(") | None => return Err(ParseError::Syntax),
                    Some(key) => {
                        *pos += 1;
                        match PanelId::from_key(key) {
                            Some(p) => panels.push(p),
                            None => *dropped += 1,
                        }
                    }
                }
            }
            Layout::Tabs(panels)
        }
        "row" | "column" => {
            let axis = if head == "row" { Axis::Row } else { Axis::Column };
            let ratio: f32 = next(tokens, pos)?.parse().map_err(|_| ParseError::Syntax)?;
            let first = parse_node(tokens, pos, depth + 1, dropped)?;
            let second = parse_node(tokens, pos, depth + 1, dropped)?;
            Layout::Split {
                axis,
                ratio,
                first: Box::new(first),
                second: Box::new(second),
            }
        }
        _ => return Err(ParseError::Syntax),
    };
    if next(tokens, pos)? != ")" {
        return Err(ParseError::Syntax);
    }
    Ok(node)
}

/// Minimum and maximum split share.
pub const RATIO_MIN: f32 = 0.02;
pub const RATIO_MAX: f32 = 0.95;

/// Repairs a layout so it is always usable:
/// ratios are clamped (non-finite becomes 0.5), duplicate panels are removed,
/// empty tab groups collapse, and required panels are re-inserted.
/// Returns `None` only when nothing usable remains (caller uses the template).
pub fn repair(layout: Layout, required: &[PanelId]) -> (Option<Layout>, bool) {
    let mut seen = Vec::new();
    let mut changed = false;
    let mut out = repair_node(layout, &mut seen, &mut changed);
    for &p in required {
        if !seen.contains(&p) {
            changed = true;
            out = Some(match out {
                None => Layout::Tabs(vec![p]),
                Some(l) => insert_first(l, p),
            });
            seen.push(p);
        }
    }
    (out, changed)
}

fn insert_first(layout: Layout, p: PanelId) -> Layout {
    match layout {
        Layout::Tabs(mut t) => {
            t.insert(0, p);
            Layout::Tabs(t)
        }
        Layout::Split {
            axis,
            ratio,
            first,
            second,
        } => Layout::Split {
            axis,
            ratio,
            first: Box::new(insert_first(*first, p)),
            second,
        },
    }
}

fn repair_node(layout: Layout, seen: &mut Vec<PanelId>, changed: &mut bool) -> Option<Layout> {
    match layout {
        Layout::Tabs(t) => {
            let before = t.len();
            let mut kept = Vec::new();
            for p in t {
                if !seen.contains(&p) {
                    seen.push(p);
                    kept.push(p);
                }
            }
            if kept.len() != before {
                *changed = true;
            }
            if kept.is_empty() {
                *changed = true;
                None
            } else {
                Some(Layout::Tabs(kept))
            }
        }
        Layout::Split {
            axis,
            ratio,
            first,
            second,
        } => {
            let fixed = if ratio.is_finite() {
                ratio.clamp(RATIO_MIN, RATIO_MAX)
            } else {
                0.5
            };
            if fixed != ratio {
                *changed = true;
            }
            let a = repair_node(*first, seen, changed);
            let b = repair_node(*second, seen, changed);
            match (a, b) {
                (Some(a), Some(b)) => Some(Layout::Split {
                    axis,
                    ratio: fixed,
                    first: Box::new(a),
                    second: Box::new(b),
                }),
                (Some(only), None) | (None, Some(only)) => {
                    *changed = true;
                    Some(only)
                }
                (None, None) => None,
            }
        }
    }
}

/// Outcome of restoring a stored layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Restored {
    pub layout: Layout,
    /// True when the stored layout was changed or replaced; the UI tells the user.
    pub repaired: bool,
}

/// Restores a stored layout for a workspace, never failing: unreadable input
/// falls back to the workspace template.
pub fn restore(text: &str, kind: WorkspaceKind) -> Restored {
    match parse_layout(text) {
        Ok((layout, dropped)) => {
            let (fixed, changed) = repair(layout, kind.required());
            match fixed {
                Some(layout) => Restored {
                    layout,
                    repaired: changed || dropped > 0,
                },
                None => Restored {
                    layout: kind.template(),
                    repaired: true,
                },
            }
        }
        Err(_) => Restored {
            layout: kind.template(),
            repaired: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_round_trip_through_text_unchanged() {
        for kind in WorkspaceKind::ALL {
            let t = kind.template();
            let r = restore(&t.to_text(), kind);
            assert!(!r.repaired, "{kind:?} template needed repair");
            assert_eq!(r.layout.panels(), t.panels());
        }
    }

    #[test]
    fn templates_contain_required_panels_once() {
        for kind in WorkspaceKind::ALL {
            let panels = kind.template().panels();
            for p in kind.required() {
                assert!(panels.contains(p));
            }
            let mut sorted = panels.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(sorted.len(), panels.len(), "{kind:?} has duplicates");
        }
    }

    #[test]
    fn drawing_workspace_keeps_layers_beside_timeline() {
        // Layers and timeline must be adjacent, layers first, so their rows line up.
        let panels = WorkspaceKind::Drawing.template().panels();
        let l = panels.iter().position(|p| *p == PanelId::Layers);
        let t = panels.iter().position(|p| *p == PanelId::Timeline);
        assert!(matches!((l, t), (Some(l), Some(t)) if t == l + 1));
    }

    #[test]
    fn toolbars_are_dockable_panels_in_every_template() {
        for kind in WorkspaceKind::ALL {
            let panels = kind.template().panels();
            assert!(
                panels.contains(&PanelId::MainToolbar) && panels.contains(&PanelId::Tools),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn damaged_layouts_are_repaired_not_rejected() {
        let text = "(row 7.5 (tabs canvas canvas unknown_panel) (column NaN (tabs) (tabs layers)))";
        let r = restore(text, WorkspaceKind::Drawing);
        assert!(r.repaired);
        assert_eq!(r.layout.panels(), vec![PanelId::Canvas, PanelId::Layers]);
        assert!(matches!(r.layout, Layout::Split { ratio, .. } if ratio <= RATIO_MAX));
    }

    #[test]
    fn missing_required_panel_is_reinserted() {
        let r = restore("(tabs layers timeline)", WorkspaceKind::Drawing);
        assert!(r.repaired);
        assert_eq!(r.layout.panels().first(), Some(&PanelId::Canvas));
    }

    #[test]
    fn hostile_text_falls_back_to_template() {
        let deep = format!("{}(tabs canvas){}", "(row 0.5 ".repeat(100), ")".repeat(100));
        let huge = "(tabs canvas)".repeat(5_000);
        let cases = [
            "",
            "(",
            ")",
            "(tabs",
            "(row x (tabs canvas) (tabs layers))",
            "(grid 0.5)",
            "((()))",
            "(tabs canvas) trailing",
            deep.as_str(),
            huge.as_str(),
            "(tabs \u{FEFF}🙂)",
        ];
        for c in cases {
            let r = restore(c, WorkspaceKind::Drawing);
            assert!(r.layout.panels().contains(&PanelId::Canvas), "case {c:.20}");
        }
    }
}
