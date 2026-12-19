//! Tool registry and per-tool settings.

use crate::i18n::Msg;

/// The five drawing tools, in tool-strip order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ToolId {
    #[default]
    Select,
    Pencil,
    Eraser,
    Paint,
    /// Visible label "Point Edit"; internal ID keeps the brief's working name.
    ContourEdit,
}

/// Static description of a tool.
#[derive(Clone, Copy, Debug)]
pub struct ToolDescriptor {
    pub id: ToolId,
    /// Stable internal identifier (preference keys, command IDs).
    pub key: &'static str,
    pub label: Msg,
    pub help: Msg,
    /// Default single-key shortcut (remappable later).
    pub shortcut: char,
}

/// Registered tools in display order.
pub const TOOLS: [ToolDescriptor; 5] = [
    ToolDescriptor {
        id: ToolId::Select,
        key: "tool.select",
        label: Msg::ToolSelect,
        help: Msg::ToolSelectHelp,
        shortcut: 'V',
    },
    ToolDescriptor {
        id: ToolId::Pencil,
        key: "tool.pencil",
        label: Msg::ToolPencil,
        help: Msg::ToolPencilHelp,
        shortcut: 'P',
    },
    ToolDescriptor {
        id: ToolId::Eraser,
        key: "tool.eraser",
        label: Msg::ToolEraser,
        help: Msg::ToolEraserHelp,
        shortcut: 'E',
    },
    ToolDescriptor {
        id: ToolId::Paint,
        key: "tool.paint",
        label: Msg::ToolPaint,
        help: Msg::ToolPaintHelp,
        shortcut: 'K',
    },
    ToolDescriptor {
        id: ToolId::ContourEdit,
        key: "tool.contour_edit",
        label: Msg::ToolPointEdit,
        help: Msg::ToolPointEditHelp,
        shortcut: 'A',
    },
];

/// Looks a tool up by its shortcut key (case-insensitive).
pub fn tool_for_shortcut(key: char) -> Option<ToolId> {
    let key = key.to_ascii_uppercase();
    TOOLS.iter().find(|t| t.shortcut == key).map(|t| t.id)
}

pub fn descriptor(id: ToolId) -> ToolDescriptor {
    match id {
        ToolId::Select => TOOLS[0],
        ToolId::Pencil => TOOLS[1],
        ToolId::Eraser => TOOLS[2],
        ToolId::Paint => TOOLS[3],
        ToolId::ContourEdit => TOOLS[4],
    }
}

/// An RGBA colour used by tool settings (straight alpha, 0–255).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub [u8; 4]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SelectionMode {
    #[default]
    Lasso,
    PolygonalLasso,
    Rectangle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectSettings {
    pub mode: SelectionMode,
    pub lock_ratio: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PencilSettings {
    pub size: f32,
    pub colour: Rgba,
    pub opacity_pct: f32,
    pub smoothing: f32,
    pub pressure: bool,
}

/// How the eraser removes artwork. The canvas performs whole-stroke erasing
/// only; other modes are added together with their canvas behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EraseMode {
    #[default]
    WholeStroke,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EraserSettings {
    pub size: f32,
    pub mode: EraseMode,
    pub pressure: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FillMode {
    Empty,
    Recolour,
    #[default]
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GapTolerance {
    #[default]
    None,
    Small,
    Medium,
    Large,
}

impl GapTolerance {
    pub fn scene_limit(self) -> f64 {
        match self {
            Self::None => 0.0,
            Self::Small => 12.0,
            Self::Medium => 18.0,
            Self::Large => 24.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaintSettings {
    pub colour: Rgba,
    pub selection: SelectionMode,
    pub mode: FillMode,
    pub gap: GapTolerance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PointSelection {
    #[default]
    Single,
    Add,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CurveType {
    #[default]
    Smooth,
    Corner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HandleMode {
    #[default]
    Linked,
    Independent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PointEditSettings {
    /// Lasso or Rectangle; Point Edit has no polygonal outline.
    pub mode: SelectionMode,
    pub selection: PointSelection,
    /// The kind of point that Add points creates and Apply curve type sets.
    pub curve: CurveType,
    pub handles: HandleMode,
    /// How strongly Smooth strokes simplifies, from 0 to 100.
    pub smoothing: f32,
}

impl Default for PointEditSettings {
    fn default() -> Self {
        Self {
            mode: SelectionMode::Lasso,
            selection: PointSelection::default(),
            curve: CurveType::default(),
            handles: HandleMode::default(),
            smoothing: 50.0,
        }
    }
}

/// Every tool's settings, held independently so switching tools never
/// resets another tool.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSettings {
    pub select: SelectSettings,
    pub pencil: PencilSettings,
    pub eraser: EraserSettings,
    pub paint: PaintSettings,
    pub point_edit: PointEditSettings,
}

impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            select: SelectSettings {
                mode: SelectionMode::Lasso,
                lock_ratio: true,
            },
            pencil: PencilSettings {
                size: 4.0,
                colour: Rgba([0x22, 0x26, 0x2E, 0xFF]),
                opacity_pct: 100.0,
                smoothing: 30.0,
                // Off until tablet input exists: the canvas ignores pressure.
                pressure: false,
            },
            eraser: EraserSettings {
                size: 16.0,
                mode: EraseMode::WholeStroke,
                pressure: false,
            },
            paint: PaintSettings {
                colour: Rgba([0xF2, 0xB1, 0x4C, 0xFF]),
                selection: SelectionMode::Lasso,
                mode: FillMode::Both,
                gap: GapTolerance::None,
            },
            point_edit: PointEditSettings::default(),
        }
    }
}

/// Active tool plus all settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolState {
    pub active: ToolId,
    pub settings: ToolSettings,
}

impl ToolState {
    pub fn activate(&mut self, id: ToolId) {
        self.active = id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_unique_and_resolve_to_their_tool() {
        for t in TOOLS {
            assert_eq!(tool_for_shortcut(t.shortcut), Some(t.id));
            assert_eq!(tool_for_shortcut(t.shortcut.to_ascii_lowercase()), Some(t.id));
            assert_eq!(descriptor(t.id).key, t.key);
        }
    }

    #[test]
    fn switching_tools_keeps_each_tools_settings() {
        let mut state = ToolState::default();
        state.activate(ToolId::Pencil);
        state.settings.pencil.size = 12.5;
        state.activate(ToolId::Eraser);
        state.settings.eraser.size = 64.0;
        state.activate(ToolId::Paint);
        state.activate(ToolId::Pencil);
        assert_eq!(state.settings.pencil.size, 12.5);
        assert_eq!(state.settings.eraser.size, 64.0);
    }
}
