//! Application shell: fixed regions, menus, shortcuts, intents and the dock host.

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, RichText, Ui};
use egui_dock::{DockArea, TabViewer};
use nc_theme::{Theme, ThemeKind};
use nc_ui_model::i18n::{Lang, Msg};
use nc_ui_model::scene::{DrawingId, LayerId, Outcome, PrototypeScene, SceneCommand, SceneError, Stroke};
use nc_ui_model::timeline::{RowsView, Transport};
use nc_ui_model::tools::{ToolId, ToolState, tool_for_shortcut};
use nc_ui_model::workspace::{PanelId, WorkspaceKind};

use crate::canvas::CanvasView;
use crate::dock::{DockEdge, SaveError, Slot, WorkspaceManager};
use crate::style::{self, c};

/// Requests from panels. Document changes are always `Scene` commands.
#[derive(Clone, Debug)]
pub enum Intent {
    Scene(SceneCommand),
    Pick(usize, std::collections::BTreeSet<nc_ui_model::selection::Target>),
    Undo,
    Redo,
    NewLayer,
    DuplicateActive,
    DeleteActive,
    MoveActive(i32),
    StartRename(LayerId),
    CommitRename(LayerId, String),
    SetTool(ToolId),
    Status(Msg),
    SwitchWorkspace(Slot),
    ToggleTheme,
    MovePanel(PanelId, DockEdge),
    /// Put the first panel into the group holding the second.
    StackPanel(PanelId, PanelId),
}
impl Intent {
    fn interrupts_select_drag(&self) -> bool {
        !matches!(
            self,
            Self::Pick(..) | Self::Status(_) | Self::Scene(SceneCommand::TransformSelection { .. })
        )
    }
}

/// Command-line options (used for demos and screenshots).
#[derive(Clone, Debug)]
pub struct LaunchOptions {
    pub workspace: WorkspaceKind,
    pub theme: ThemeKind,
    pub tool: ToolId,
    pub frame: usize,
    pub size: [f32; 2],
}

impl LaunchOptions {
    pub const USAGE: &'static str = "usage: nodecraft-ui-prototype [--workspace drawing|animation|rigging|compositing|audio] [--theme dark|light] [--tool select|pencil|eraser|paint|point-edit] [--frame N] [--size WxH]";

    pub fn from_args(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Self {
            workspace: WorkspaceKind::Drawing,
            theme: ThemeKind::Dark,
            tool: ToolId::Pencil,
            frame: 0,
            size: [1600.0, 900.0],
        };
        let mut args = args.peekable();
        while let Some(flag) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("missing value for {flag}"));
            match flag.as_str() {
                "--workspace" => {
                    o.workspace = match value()?.as_str() {
                        "drawing" => WorkspaceKind::Drawing,
                        "animation" => WorkspaceKind::Animation,
                        "rigging" => WorkspaceKind::Rigging,
                        "compositing" => WorkspaceKind::Compositing,
                        "audio" => WorkspaceKind::Audio,
                        v => return Err(format!("unknown workspace: {v}")),
                    }
                }
                "--theme" => {
                    o.theme = match value()?.as_str() {
                        "dark" => ThemeKind::Dark,
                        "light" => ThemeKind::Light,
                        v => return Err(format!("unknown theme: {v}")),
                    }
                }
                "--tool" => {
                    o.tool = match value()?.as_str() {
                        "select" => ToolId::Select,
                        "pencil" => ToolId::Pencil,
                        "eraser" => ToolId::Eraser,
                        "paint" => ToolId::Paint,
                        "point-edit" => ToolId::ContourEdit,
                        v => return Err(format!("unknown tool: {v}")),
                    }
                }
                "--frame" => {
                    let n: usize = value()?.parse().map_err(|_| "frame must be a number".to_owned())?;
                    o.frame = n.saturating_sub(1);
                }
                "--size" => {
                    let v = value()?;
                    let (w, h) = v.split_once('x').ok_or("size must look like 1600x900")?;
                    let w: f32 = w.parse().map_err(|_| "bad width")?;
                    let h: f32 = h.parse().map_err(|_| "bad height")?;
                    o.size = [w.clamp(960.0, 7680.0), h.clamp(600.0, 4320.0)];
                }
                other => return Err(format!("unknown option: {other}")),
            }
        }
        Ok(o)
    }

    pub fn window_title(&self) -> String {
        format!("{} — {}", Msg::AppTitle.text(Lang::En), Msg::PrototypeBadge.text(Lang::En))
    }
}

/// Everything a panel may read, plus the view state it may change directly.
pub struct PanelCtx<'a> {
    pub lang: Lang,
    pub theme: &'a Theme,
    pub scene: &'a PrototypeScene,
    pub tools: &'a mut ToolState,
    pub rows: &'a mut RowsView,
    pub transport: &'a mut Transport,
    pub canvas: &'a mut CanvasView,
    pub renaming: &'a mut Option<(LayerId, String)>,
    pub intents: &'a mut Vec<Intent>,
    /// Widgets on which Space plays/pauses (and pans the canvas) while focused.
    pub space_surfaces: &'a mut Vec<egui::Id>,
    /// Workspaces for the selector, and the one showing.
    pub workspace_list: Vec<(Slot, String)>,
    pub current_workspace: Slot,
}

impl PanelCtx<'_> {
    pub fn t(&self, m: Msg) -> &'static str {
        m.text(self.lang)
    }
}

struct Viewer<'a> {
    ctx: PanelCtx<'a>,
    /// Panels the current workspace requires; their tabs cannot be closed.
    required: &'static [PanelId],
}

impl TabViewer for Viewer<'_> {
    type Tab = PanelId;

    fn title(&mut self, tab: &mut PanelId) -> egui::WidgetText {
        tab.title().text(self.ctx.lang).into()
    }

    fn id(&mut self, tab: &mut PanelId) -> egui::Id {
        egui::Id::unique(("nc_panel", tab.key()))
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut PanelId) {
        match tab {
            PanelId::MainToolbar => crate::toolbars::main_toolbar(ui, &mut self.ctx),
            PanelId::Tools => crate::toolbars::tool_strip(ui, &mut self.ctx),
            PanelId::Canvas => crate::canvas::ui(ui, &mut self.ctx),
            PanelId::ToolProps => {
                crate::tool_props::ui(ui, &mut self.ctx);
                if self.ctx.tools.active == ToolId::Select {
                    crate::select::stroke_list(ui, &mut self.ctx);
                }
                if self.ctx.tools.active == ToolId::ContourEdit {
                    crate::point_edit::properties(ui, &mut self.ctx);
                }
            }
            PanelId::Layers => crate::layers::ui(ui, &mut self.ctx),
            PanelId::Timeline => crate::timeline::ui(ui, &mut self.ctx),
            other => {
                ui.add_space(self.ctx.theme.sizes.space_5);
                ui.vertical_centered(|ui| {
                    ui.heading(other.title().text(self.ctx.lang));
                    ui.label(RichText::new(self.ctx.t(Msg::PanelNotAvailable)).color(c(self.ctx.theme.colors.text_muted)));
                });
            }
        }
    }

    fn is_closeable(&self, tab: &PanelId) -> bool {
        !self.required.contains(tab)
    }

    fn scroll_bars(&self, tab: &PanelId) -> [bool; 2] {
        match tab {
            PanelId::ToolProps => [false, true],
            _ => [false, false],
        }
    }
}

pub struct ShellApp {
    lang: Lang,
    theme: Theme,
    scene: PrototypeScene,
    tools: ToolState,
    rows: RowsView,
    transport: Transport,
    canvas: CanvasView,
    workspaces: WorkspaceManager,
    renaming: Option<(LayerId, String)>,
    save_dialog: Option<String>,
    about_open: bool,
    status: Msg,
    paint_counts: Outcome,
    layer_counter: u32,
    applied_theme: Option<ThemeKind>,
    /// Space surfaces registered by the panels in the previous frame.
    space_surfaces: Vec<egui::Id>,
}

impl ShellApp {
    pub fn new(ctx: &egui::Context, options: LaunchOptions) -> Self {
        let theme = Theme::new(options.theme);
        let (scene, active) = demo_scene();
        let mut rows = RowsView::new(theme.sizes.row_layer);
        rows.active = active;
        let mut transport = Transport::default();
        transport.go_to(options.frame, scene.frame_count());
        let mut tools = ToolState::default();
        tools.activate(options.tool);
        let mut app = Self {
            lang: Lang::En,
            theme,
            scene,
            tools,
            rows,
            transport,
            canvas: CanvasView::default(),
            workspaces: WorkspaceManager::new(options.workspace),
            renaming: None,
            save_dialog: None,
            about_open: false,
            status: Msg::StatusReady,
            paint_counts: Outcome::default(),
            layer_counter: 3,
            applied_theme: None,
            space_surfaces: Vec::new(),
        };
        app.apply_theme(ctx);
        ctx.add_plugin(crate::a11y::ToolkitNames);
        app
    }

    fn t(&self, m: Msg) -> &'static str {
        m.text(self.lang)
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.applied_theme != Some(self.theme.kind) {
            style::apply(ctx, &self.theme);
            self.applied_theme = Some(self.theme.kind);
        }
    }

    fn active_index(&self) -> Option<usize> {
        self.rows.active.and_then(|id| self.scene.index_of(id))
    }

    fn report(&mut self, result: Result<Outcome, SceneError>, ok: Msg) {
        self.status = match result {
            Ok(out) if out.painted + out.repainted > 0 => {
                self.paint_counts = out;
                if out.painted > 0 { Msg::PaintFilled } else { Msg::PaintRepainted }
            }
            Ok(out) if out.cleared_fills > 0 => Msg::PaintCleared,
            Ok(_) => ok,
            Err(SceneError::LastLayer) => Msg::StatusCannotDeleteLast,
            Err(SceneError::EmptyName) => Msg::StatusEmptyName,
            Err(SceneError::LayerLocked) => Msg::StatusLayerLocked,
            Err(SceneError::InvalidStroke) => Msg::StatusInvalidStroke,
            Err(SceneError::PaintBatchUnchanged(out)) => {
                self.paint_counts = out;
                Msg::PaintBatchUnchanged
            }
            Err(SceneError::Paint(error)) => match error {
                nc_ui_model::paint::PaintError::InvalidGeometry => Msg::PaintInvalidGeometry,
                nc_ui_model::paint::PaintError::Complexity => Msg::PaintComplexity,
                nc_ui_model::paint::PaintError::Exterior => Msg::PaintExterior,
                nc_ui_model::paint::PaintError::OpenBoundary => Msg::PaintOpen,
                nc_ui_model::paint::PaintError::ExcessiveGap => Msg::PaintWideGap,
                nc_ui_model::paint::PaintError::GapBeyondMaximum => Msg::PaintGapBeyondMaximum,
                nc_ui_model::paint::PaintError::BlockedGap => Msg::PaintBlockedGap,
                nc_ui_model::paint::PaintError::AmbiguousGap => Msg::PaintAmbiguousGap,
                nc_ui_model::paint::PaintError::OnBoundary => Msg::PaintOnBoundary,
                nc_ui_model::paint::PaintError::NoEnclosedRegion => Msg::PaintNoRegion,
                nc_ui_model::paint::PaintError::AlreadyPainted => Msg::PaintAlreadyPainted,
                nc_ui_model::paint::PaintError::Unpainted => Msg::PaintUnpaintedRegion,
                nc_ui_model::paint::PaintError::SameColour => Msg::PaintSameColour,
                nc_ui_model::paint::PaintError::Hidden => Msg::StatusLayerHidden,
                nc_ui_model::paint::PaintError::MissingDrawing => Msg::PaintMissingDrawing,
            },
            Err(_) => self.status,
        };
    }

    fn handle(&mut self, intent: Intent) {
        let prev_index = self.active_index();
        if intent.interrupts_select_drag() {
            self.canvas.gesture = None;
            if !matches!(&intent, Intent::Scene(SceneCommand::Paint(_))) && self.canvas.paint.cancel() {
                self.status = Msg::PaintCancelled;
            }
        }
        match intent {
            Intent::Pick(frame, targets) => {
                if self.tools.active == ToolId::Select && frame == self.transport.frame {
                    self.scene.select(frame, targets);
                    self.status = Msg::StatusReady;
                }
            }
            Intent::Scene(cmd) => {
                if let SceneCommand::Paint(command) = &cmd
                    && (self.tools.active != ToolId::Paint
                        || self.transport.playing
                        || self.transport.frame != command.frame
                        || self.rows.active != Some(command.layer))
                {
                    self.status = Msg::PaintCancelled;
                    return;
                }
                if let SceneCommand::TransformSelection { frame, .. } = &cmd
                    && (*frame != self.transport.frame || self.tools.active != ToolId::Select || self.transport.playing)
                {
                    return;
                }
                if let SceneCommand::EditPaths { frame, .. } = &cmd
                    && (*frame != self.transport.frame || self.tools.active != ToolId::ContourEdit || self.transport.playing)
                {
                    return;
                }

                let r = self.scene.apply(cmd);
                self.report(r, Msg::StatusReady);
            }
            Intent::Undo => {
                self.status = if self.scene.undo() {
                    Msg::StatusReady
                } else {
                    Msg::StatusNothingToUndo
                }
            }
            Intent::Redo => {
                self.status = if self.scene.redo() {
                    Msg::StatusReady
                } else {
                    Msg::StatusNothingToRedo
                }
            }
            Intent::NewLayer => {
                self.layer_counter += 1;
                let name = format!("{} {}", self.t(Msg::LayerDefaultName), self.layer_counter);
                let r = self.scene.apply(SceneCommand::CreateVectorLayer {
                    name,
                    above: self.rows.active,
                });
                if let Ok(out) = &r
                    && let Some(id) = out.created
                {
                    self.rows.active = Some(id);
                }
                self.report(r, Msg::StatusLayerCreated);
            }
            Intent::DuplicateActive => {
                if let Some(layer) = self.rows.active.and_then(|id| self.scene.layer(id)) {
                    let copy_name = format!("{} {}", self.t(Msg::LayerCopyPrefix), layer.name);
                    let r = self.scene.apply(SceneCommand::DuplicateLayer { id: layer.id, copy_name });
                    if let Ok(out) = &r
                        && let Some(id) = out.created
                    {
                        self.rows.active = Some(id);
                    }
                    self.report(r, Msg::StatusLayerCreated);
                }
            }
            Intent::DeleteActive => {
                if let Some(id) = self.rows.active {
                    let r = self.scene.apply(SceneCommand::DeleteLayer(id));
                    self.report(r, Msg::StatusLayerDeleted);
                }
            }
            Intent::MoveActive(d) => {
                if let Some(id) = self.rows.active {
                    let r = self.scene.apply(SceneCommand::MoveLayer(id, d));
                    self.report(r, Msg::StatusReady);
                }
            }
            Intent::StartRename(id) => {
                if let Some(l) = self.scene.layer(id) {
                    self.renaming = Some((id, l.name.clone()));
                }
            }
            Intent::CommitRename(id, name) => {
                self.renaming = None;
                let r = self.scene.apply(SceneCommand::RenameLayer(id, name));
                if !matches!(r, Err(SceneError::NothingToChange)) {
                    self.report(r, Msg::StatusReady);
                }
            }
            Intent::SetTool(id) => self.tools.activate(id),
            Intent::Status(m) => self.status = m,
            Intent::SwitchWorkspace(slot) => self.workspaces.current = slot,
            Intent::ToggleTheme => self.theme = Theme::new(self.theme.kind.toggled()),
            Intent::MovePanel(panel, edge) => {
                self.status = if self.workspaces.move_panel(panel, edge) {
                    Msg::StatusPanelMoved
                } else {
                    Msg::StatusPanelNotMoved
                };
            }
            Intent::StackPanel(panel, onto) => {
                self.status = if self.workspaces.stack_panel(panel, onto) {
                    Msg::StatusPanelStacked
                } else {
                    Msg::StatusPanelNotMoved
                };
            }
        }
        self.reconcile_select();
        self.rows.reconcile(&self.scene, prev_index);
        self.transport.reconcile_selection(&self.scene);
    }

    fn reconcile_select(&mut self) {
        if self.tools.active != ToolId::ContourEdit || self.transport.playing {
            if !self.canvas.points.is_empty() {
                self.canvas.points.clear();
            }
        } else {
            self.canvas.points.reconcile(&self.scene, self.transport.frame);
        }
        if self.tools.active != ToolId::Select
            || self.transport.playing
            || self.scene.selection().is_some_and(|s| s.frame != self.transport.frame)
        {
            self.canvas.gesture = None;
            if self.scene.selection().is_some() {
                self.scene.select(self.transport.frame, Default::default());
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context, intents: &mut Vec<Intent>) {
        // A focused text field keeps every key, including its own undo and
        // redo (Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y). These shortcuts are read before
        // any panel or dialog is drawn, so taking them here would undo the
        // scene, or switch workspace behind a dialog, while the user types.
        if ctx.text_edit_focused() {
            self.canvas.end_space_hold();
            return;
        }
        let cmd = Modifiers::COMMAND;
        let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
        if pressed(cmd | Modifiers::SHIFT, Key::Z) || pressed(cmd, Key::Y) {
            intents.push(Intent::Redo);
        }
        if pressed(cmd, Key::Z) {
            intents.push(Intent::Undo);
        }
        if pressed(cmd | Modifiers::SHIFT, Key::N) {
            intents.push(Intent::NewLayer);
        }
        for (i, kind) in WorkspaceKind::ALL.iter().enumerate() {
            let key = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5].get(i).copied();
            if let Some(key) = key
                && pressed(cmd | Modifiers::ALT, key)
            {
                self.workspaces.current = Slot::Builtin(*kind);
            }
        }
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            if let egui::Event::Text(text) = e {
                for ch in text.chars() {
                    if let Some(tool) = tool_for_shortcut(ch) {
                        intents.push(Intent::SetTool(tool));
                    }
                }
            }
        }
        let frames = self.scene.frame_count();
        // Space belongs to playback only when nothing is focused or the canvas
        // or timeline grid is; a focused button, checkbox or menu keeps Space
        // for its own activation.
        let focused = ctx.memory(|m| m.focused());
        let space_for_playback = focused.is_none_or(|id| self.space_surfaces.contains(&id));
        ctx.input_mut(|i| {
            if !space_for_playback || !i.focused {
                self.canvas.end_space_hold();
            }
            for event in &i.events {
                match event {
                    egui::Event::WindowFocused(false) => {
                        self.canvas.end_space_hold();
                    }
                    egui::Event::Key {
                        key: Key::Space,
                        pressed,
                        repeat: false,
                        modifiers,
                        ..
                    } => {
                        if *pressed {
                            // Windows owns Alt+Space and may take the release
                            // during system-menu sizing without changing focus.
                            self.canvas.space_held = space_for_playback && i.focused && modifiers.is_none();
                        } else if self.canvas.end_space_hold() && space_for_playback && i.focused && modifiers.is_none() {
                            self.transport.toggle_play();
                        }
                    }
                    _ => {}
                }
            }
            if space_for_playback {
                // The canvas and grid share Space with playback.
                let _ = i.consume_key(Modifiers::NONE, Key::Space);
            }
            if i.consume_key(Modifiers::NONE, Key::Comma) {
                self.transport.step(-1, frames);
            }
            if i.consume_key(Modifiers::NONE, Key::Period) {
                self.transport.step(1, frames);
            }
            if i.consume_key(Modifiers::NONE, Key::Home) {
                self.transport.go_to(0, frames);
            }
            if i.consume_key(Modifiers::NONE, Key::End) {
                self.transport.go_to(frames, frames);
            }
            if i.consume_key(Modifiers::NONE, Key::F2)
                && let Some(id) = self.rows.active
            {
                intents.push(Intent::StartRename(id));
            }
        });
    }

    /// Shows a menu command and reports whether it was chosen. A chosen command
    /// closes the whole menu: egui closes menus on pointer clicks only, so a
    /// command chosen with the keyboard or an assistive technology would
    /// otherwise leave the menu open.
    fn command(ui: &mut Ui, enabled: bool, button: egui::Button<'_>) -> bool {
        let chosen = ui.add_enabled(enabled, button).clicked();
        if chosen {
            ui.close();
        }
        chosen
    }

    fn menu_bar(&mut self, ui: &mut Ui, intents: &mut Vec<Intent>) {
        let lang = self.lang;
        let t = |m: Msg| m.text(lang);
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t(Msg::MenuFile), |ui| {
                for m in [Msg::New, Msg::Open, Msg::Save] {
                    ui.add_enabled(false, egui::Button::new(t(m)))
                        .on_disabled_hover_text(t(Msg::NotInPrototype));
                }
            });
            ui.menu_button(t(Msg::MenuEdit), |ui| {
                if Self::command(ui, self.scene.can_undo(), egui::Button::new(t(Msg::Undo)).shortcut_text("Ctrl+Z")) {
                    intents.push(Intent::Undo);
                }
                if Self::command(
                    ui,
                    self.scene.can_redo(),
                    egui::Button::new(t(Msg::Redo)).shortcut_text("Ctrl+Shift+Z"),
                ) {
                    intents.push(Intent::Redo);
                }
            });
            ui.menu_button(t(Msg::MenuView), |ui| {
                if Self::command(ui, true, egui::Button::new(t(Msg::ResetView))) {
                    self.canvas.reset();
                }
                if Self::command(ui, true, egui::Button::new(t(Msg::FitCamera))) {
                    self.canvas.request_fit();
                }
                ui.separator();
                let label = match self.theme.kind {
                    ThemeKind::Dark => t(Msg::ThemeLight),
                    ThemeKind::Light => t(Msg::ThemeDark),
                };
                if Self::command(ui, true, egui::Button::new(format!("{}: {label}", t(Msg::Theme)))) {
                    self.theme = Theme::new(self.theme.kind.toggled());
                }
            });
            ui.menu_button(t(Msg::MenuLayer), |ui| {
                if Self::command(ui, true, egui::Button::new(t(Msg::NewVectorLayer)).shortcut_text("Ctrl+Shift+N")) {
                    intents.push(Intent::NewLayer);
                }
                if Self::command(ui, true, egui::Button::new(t(Msg::DuplicateLayer))) {
                    intents.push(Intent::DuplicateActive);
                }
                if Self::command(ui, true, egui::Button::new(t(Msg::RenameLayer)).shortcut_text("F2"))
                    && let Some(id) = self.rows.active
                {
                    intents.push(Intent::StartRename(id));
                }
                if Self::command(ui, true, egui::Button::new(t(Msg::MoveLayerUp))) {
                    intents.push(Intent::MoveActive(-1));
                }
                if Self::command(ui, true, egui::Button::new(t(Msg::MoveLayerDown))) {
                    intents.push(Intent::MoveActive(1));
                }
                ui.separator();
                if Self::command(ui, self.scene.layers().len() > 1, egui::Button::new(t(Msg::DeleteLayer))) {
                    intents.push(Intent::DeleteActive);
                }
            });
            ui.menu_button(t(Msg::MenuWindow), |ui| {
                ui.label(RichText::new(t(Msg::Workspace)).small());
                self.workspace_choices(ui);
                ui.separator();
                if Self::command(ui, true, egui::Button::new(t(Msg::SaveWorkspaceAs))) {
                    self.save_dialog = Some(String::new());
                }
                if Self::command(ui, true, egui::Button::new(t(Msg::ResetWorkspace))) && self.workspaces.reset_current() {
                    self.status = Msg::StatusLayoutRepaired;
                }
                ui.separator();
                ui.menu_button(t(Msg::Panels), |ui| {
                    for p in PanelId::ALL {
                        let mut open = self.workspaces.is_open(p);
                        if ui.checkbox(&mut open, p.title().text(lang)).changed() {
                            self.workspaces.toggle_panel(p);
                            ui.close();
                        }
                    }
                });
                // Keyboard alternative to dragging tabs between dock positions
                // and onto other groups' tab strips.
                let open: Vec<PanelId> = PanelId::ALL.into_iter().filter(|p| self.workspaces.is_open(*p)).collect();
                ui.menu_button(t(Msg::MovePanel), |ui| {
                    for &p in &open {
                        ui.menu_button(p.title().text(lang), |ui| {
                            for edge in DockEdge::ALL {
                                if Self::command(ui, true, egui::Button::new(t(edge.label()))) {
                                    intents.push(Intent::MovePanel(p, edge));
                                }
                            }
                            ui.separator();
                            ui.menu_button(t(Msg::StackPanel), |ui| {
                                for &onto in open.iter().filter(|o| **o != p) {
                                    if Self::command(ui, true, egui::Button::new(onto.title().text(lang))) {
                                        intents.push(Intent::StackPanel(p, onto));
                                    }
                                }
                            });
                        });
                    }
                });
            });
            ui.menu_button(t(Msg::MenuHelp), |ui| {
                if Self::command(ui, true, egui::Button::new(t(Msg::About))) {
                    self.about_open = true;
                }
            });
        });
    }

    fn workspace_list(&self) -> Vec<(Slot, String)> {
        let mut list: Vec<(Slot, String)> = WorkspaceKind::ALL
            .iter()
            .map(|k| (Slot::Builtin(*k), k.title().text(self.lang).to_owned()))
            .collect();
        list.extend(
            self.workspaces
                .customs
                .iter()
                .enumerate()
                .map(|(i, c)| (Slot::Custom(i), c.name.clone())),
        );
        list
    }

    fn workspace_choices(&mut self, ui: &mut Ui) {
        for kind in WorkspaceKind::ALL {
            let on = self.workspaces.current == Slot::Builtin(kind);
            if ui.selectable_label(on, kind.title().text(self.lang)).clicked() {
                self.workspaces.current = Slot::Builtin(kind);
                ui.close();
            }
        }
        let mut chosen = None;
        for (i, custom) in self.workspaces.customs.iter().enumerate() {
            let on = self.workspaces.current == Slot::Custom(i);
            if ui.selectable_label(on, custom.name.as_str()).clicked() {
                chosen = Some(i);
                ui.close();
            }
        }
        if let Some(i) = chosen {
            self.workspaces.current = Slot::Custom(i);
        }
    }

    fn status_bar(&self, ui: &mut Ui) {
        let col = &self.theme.colors;
        ui.horizontal_wrapped(|ui| {
            let feedback = ui.label(self.status_text());
            ui.ctx()
                .accesskit_node_builder(feedback.id, |node| node.set_live(egui::accesskit::Live::Polite));
            ui.separator();
            ui.label(format!(
                "{} {} / {}",
                self.t(Msg::StatusFrame),
                self.transport.frame + 1,
                self.scene.frame_count()
            ));
            ui.separator();
            ui.label(format!("{} {:.0}%", self.t(Msg::StatusZoom), self.canvas.zoom * 100.0));
            ui.separator();
            let [w, h] = self.scene.camera_size;
            ui.label(format!("{} {w} × {h}", self.t(Msg::StatusCanvas)));
            if let Some(l) = self.rows.active.and_then(|id| self.scene.layer(id)) {
                ui.separator();
                ui.label(RichText::new(format!("{}: {}", self.t(Msg::PanelLayers), l.name)).color(c(col.text_muted)));
            }
            let notice = egui::WidgetText::from(RichText::new(self.t(Msg::PrototypeNotice)).small().color(c(col.text_muted)));
            let notice = notice.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Small);
            // The full notice remains in About when the status strip has
            // insufficient room. Give the live feedback the available width.
            if notice.size().x <= ui.available_rect_before_wrap().width() {
                ui.label(notice);
            }
        });
    }

    fn status_text(&self) -> String {
        if !matches!(self.status, Msg::PaintFilled | Msg::PaintRepainted | Msg::PaintBatchUnchanged) {
            return self.t(self.status).to_owned();
        }
        let counts = self.paint_counts;
        let mut parts = [
            (counts.painted, Msg::PaintFilledOne, Msg::PaintFilled),
            (counts.repainted, Msg::PaintRepaintedOne, Msg::PaintRepainted),
            (counts.unchanged, Msg::PaintUnchangedOne, Msg::PaintUnchanged),
            (counts.mode_skipped, Msg::PaintModeSkippedOne, Msg::PaintModeSkipped),
            (counts.painted_with_gaps, Msg::PaintGapAssistedOne, Msg::PaintGapAssisted),
        ]
        .into_iter()
        .filter(|(count, _, _)| *count > 0)
        .map(|(count, one, many)| {
            let msg = if count == 1 { one } else { many };
            msg.text_with(self.lang, &[("count", &count.to_string())])
        })
        .collect::<Vec<_>>();
        if self.status == Msg::PaintBatchUnchanged {
            parts.insert(0, self.t(self.status).to_owned());
        }
        parts.join(" · ")
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let t = |m: Msg| m.text(lang);
        if let Some(name) = self.save_dialog.as_mut() {
            let mut close = false;
            let mut save = false;
            egui::Modal::new(egui::Id::unique("save_workspace")).show(ctx, |ui| {
                ui.heading(t(Msg::SaveWorkspaceAs));
                ui.label(t(Msg::WorkspaceName));
                let r = ui.text_edit_singleline(name);
                r.request_focus();
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    save = true;
                }
                ui.horizontal(|ui| {
                    if ui.button(t(Msg::Confirm)).clicked() {
                        save = true;
                    }
                    if ui.button(t(Msg::Cancel)).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        close = true;
                    }
                });
            });
            if save {
                let name = name.clone();
                let builtin: Vec<&str> = WorkspaceKind::ALL.iter().map(|k| k.title().text(lang)).collect();
                match self.workspaces.save_current_as(&name, &builtin) {
                    Ok(repaired) => {
                        self.status = if repaired {
                            Msg::StatusLayoutRepaired
                        } else {
                            Msg::StatusWorkspaceSaved
                        };
                        close = true;
                    }
                    Err(SaveError::EmptyName) => self.status = Msg::StatusWorkspaceNameEmpty,
                    Err(SaveError::ReservedName) => self.status = Msg::StatusWorkspaceNameReserved,
                }
            }
            if close {
                self.save_dialog = None;
            }
        }
        if self.about_open {
            let resp = egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
                ui.heading(t(Msg::About));
                ui.label(t(Msg::PrototypeNotice));
                ui.button(t(Msg::Cancel)).clicked()
            });
            if resp.inner || resp.should_close() {
                self.about_open = false;
            }
        }
    }

    /// Draws one frame. Public so tests can drive it without a window.
    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.apply_theme(&ctx);
        let dt = ctx.input(|i| f64::from(i.stable_dt));
        if self.transport.tick(dt, self.scene.frame_count()) || self.transport.playing {
            ctx.request_repaint();
        }
        let mut intents = Vec::new();
        self.shortcuts(&ctx, &mut intents);
        self.reconcile_select();
        if !ctx.input(|i| i.focused) || !intents.is_empty() {
            self.canvas.gesture = None;
        }
        if self.tools.active == ToolId::Select
            && !self.about_open
            && self.save_dialog.is_none()
            && self.renaming.is_none()
            && !ctx.text_edit_focused()
            && ctx.input(|i| i.key_pressed(Key::Escape))
            && self.canvas.gesture.take().is_none()
        {
            self.scene.select(self.transport.frame, Default::default());
        }
        if self.tools.active == ToolId::ContourEdit
            && !self.about_open
            && self.save_dialog.is_none()
            && self.renaming.is_none()
            && !ctx.text_edit_focused()
            && ctx.input(|i| i.key_pressed(Key::Escape))
            && !self.canvas.points.cancel_drag()
        {
            self.canvas.points.clear();
        }

        let col = self.theme.colors;
        let bar = egui::Frame::new().fill(c(col.bg_app)).inner_margin(egui::Margin::symmetric(6, 3));
        egui::Panel::top("nc_menu")
            .frame(bar)
            .show(ui, |ui| self.menu_bar(ui, &mut intents));
        egui::Panel::bottom("nc_status").frame(bar).show(ui, |ui| self.status_bar(ui));
        let mut dock_style = egui_dock::Style::from_egui(ui.style().as_ref());
        dock_style.tab_bar.bg_fill = c(col.bg_app);
        dock_style.tab.active.bg_fill = c(col.bg_panel);
        dock_style.tab.focused.bg_fill = c(col.bg_panel);
        dock_style.tab.active.text_color = c(col.text);
        dock_style.tab.focused.text_color = c(col.text);
        dock_style.tab.inactive.text_color = c(col.text_muted);
        dock_style.tab.hovered.text_color = c(col.text);
        dock_style.separator.color_idle = c(col.border);
        dock_style.separator.color_hovered = c(col.accent);
        dock_style.separator.color_dragged = c(col.accent);
        dock_style.main_surface_border_stroke = egui::Stroke::NONE;
        // Allow slim leaves so docked toolbars can be as thin as their buttons.
        dock_style.separator.extra = 40.0;
        dock_style.separator.extra_interact_width = 4.0;
        dock_style.overlay.selection_color = c(col.accent).gamma_multiply(0.35);

        // How far a divider's interactive area reaches either side of its line.
        let divider_reach = (dock_style.separator.width + dock_style.separator.extra_interact_width) / 2.0;
        let lang = self.lang;

        let workspace_list = self.workspace_list();
        let current_workspace = self.workspaces.current.clone();
        let required = self.workspaces.current_kind().required();
        self.space_surfaces.clear();
        let mut viewer = Viewer {
            required,
            ctx: PanelCtx {
                lang: self.lang,
                theme: &self.theme,
                scene: &self.scene,
                tools: &mut self.tools,
                rows: &mut self.rows,
                transport: &mut self.transport,
                canvas: &mut self.canvas,
                renaming: &mut self.renaming,
                intents: &mut intents,
                space_surfaces: &mut self.space_surfaces,
                workspace_list,
                current_workspace,
            },
        };
        egui::CentralPanel::no_frame().show(ui, |ui| {
            if let Some(dock) = self.workspaces.current_mut() {
                crate::dock::localize(dock, lang);
                DockArea::new(dock)
                    .id(egui::Id::unique("nc_dock"))
                    .style(dock_style)
                    .show_leaf_close_all_buttons(false)
                    .show_leaf_collapse_buttons(true)
                    .show_inside(ui, &mut viewer);
                crate::a11y::DockRegions::measure(dock, lang, divider_reach).store(ui.ctx());
            }
        });
        self.rows.end_frame();

        self.dialogs(&ctx);
        if intents.iter().any(Intent::interrupts_select_drag) {
            self.canvas.gesture = None;
            intents.retain(|intent| !matches!(intent, Intent::Pick(..) | Intent::Scene(SceneCommand::TransformSelection { .. })));
        }
        for intent in intents {
            self.handle(intent);
        }
        style::paint_focus_ring(&ctx, &self.theme);
    }
}

impl eframe::App for ShellApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

/// Original synthetic demonstration scene, generated in code.
fn demo_scene() -> (PrototypeScene, Option<LayerId>) {
    let mut scene = PrototypeScene::empty(48);
    let mut ids = Vec::new();
    for name in ["Background", "Ball", "Ground line"] {
        let r = scene.apply(SceneCommand::CreateVectorLayer {
            name: name.to_owned(),
            above: None,
        });
        ids.push(r.ok().and_then(|o| o.created));
    }
    // Creation inserts at the top, so the order is Ground line, Ball, Background.
    let ink = [0x22, 0x26, 0x2E, 0xFF];
    if let Some(Some(bg)) = ids.first() {
        let hills: Vec<[f32; 2]> = (0..=40)
            .map(|i| {
                let x = -900.0 + 45.0 * i as f32;
                [x, 170.0 - 50.0 * (x / 260.0).sin() - 20.0 * (x / 90.0).cos()]
            })
            .collect();
        let sun: Vec<[f32; 2]> = (0..=32)
            .map(|i| {
                let a = if i == 32 { 0.0 } else { i as f32 / 32.0 * std::f32::consts::TAU };
                [620.0 + 70.0 * a.cos(), -300.0 + 70.0 * a.sin()]
            })
            .collect();
        scene.demo_expose(
            *bg,
            0..48,
            DrawingId(1),
            vec![
                Stroke {
                    points: hills,
                    width: 3.0,
                    rgba: [0x5A, 0x7D, 0x4E, 0xFF],
                },
                Stroke {
                    points: sun,
                    width: 4.0,
                    rgba: [0xE0, 0x9A, 0x2B, 0xFF],
                },
            ],
        );
    }
    if let Some(Some(ball)) = ids.get(1) {
        // A bouncing ball: one drawing per 4-frame exposure.
        for k in 0..12u32 {
            let t = k as f32 / 12.0;
            let x = -700.0 + 1400.0 * t;
            let y = 250.0 - 420.0 * (t * std::f32::consts::PI * 2.0).sin().abs();
            let squash = if y > 230.0 { 0.75 } else { 1.0 };
            let pts: Vec<[f32; 2]> = (0..=36)
                .map(|i| {
                    let a = if i == 36 { 0.0 } else { i as f32 / 36.0 * std::f32::consts::TAU };
                    [x + 60.0 / squash * a.cos(), y - 60.0 + 60.0 * squash * a.sin()]
                })
                .collect();
            let start = (k as usize) * 4;
            scene.demo_expose(
                *ball,
                start..start + 4,
                DrawingId(k + 1),
                vec![Stroke {
                    points: pts,
                    width: 5.0,
                    rgba: ink,
                }],
            );
        }
    }
    if let Some(Some(ground)) = ids.get(2) {
        scene.demo_expose(
            *ground,
            0..30,
            DrawingId(1),
            vec![Stroke {
                points: vec![[-900.0, 252.0], [900.0, 252.0]],
                width: 2.0,
                rgba: ink,
            }],
        );
    }
    scene.clear_history();
    let active = ids.get(1).copied().flatten();
    (scene, active)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nc_ui_model::tools::TOOLS;

    fn ctx_with_fonts() -> egui::Context {
        let ctx = egui::Context::default();
        match crate::fonts::load_system_fonts() {
            Ok(f) => ctx.set_fonts(f),
            Err(e) => panic!("test needs an installed font: {e}"),
        }
        ctx
    }

    fn input() -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0))),
            ..Default::default()
        }
    }

    fn frame(ctx: &egui::Context, app: &mut ShellApp, raw: egui::RawInput) -> egui::FullOutput {
        let mut full = ctx.run_ui(raw, |ui| app.draw(ui));
        full.textures_delta.clear();
        full
    }

    fn options() -> LaunchOptions {
        LaunchOptions::from_args(std::iter::empty()).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Runs a few frames and returns the accessibility nodes as (role, label, toggled).
    fn a11y_nodes(app: &mut ShellApp, ctx: &egui::Context) -> Vec<(egui::Role, String, Option<bool>)> {
        ctx.enable_accesskit();
        let mut out = Vec::new();
        for _ in 0..3 {
            let full = frame(ctx, app, input());
            if let Some(update) = full.platform_output.accesskit_update {
                out = update
                    .nodes
                    .iter()
                    .map(|(_, n)| {
                        let toggled = n.toggled().map(|t| t == egui::accesskit::Toggled::True);
                        let selected = n.is_selected();
                        (n.role(), n.label().unwrap_or_default().to_owned(), toggled.or(selected))
                    })
                    .collect();
            }
        }
        out
    }

    #[test]
    fn every_tool_is_an_accessible_toggle_with_state() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let nodes = a11y_nodes(&mut app, &ctx);
        for d in TOOLS {
            let label = d.label.text(Lang::En);
            let node = nodes.iter().find(|(r, l, _)| *r == egui::Role::Button && l == label);
            assert!(node.is_some(), "no accessible toggle named {label}; nodes: {nodes:?}");
            let expected = d.id == ToolId::Pencil;
            assert_eq!(node.and_then(|n| n.2), Some(expected), "{label} pressed state");
        }
    }

    #[test]
    fn layer_rows_and_toggles_have_accessible_names() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let nodes = a11y_nodes(&mut app, &ctx);
        for name in ["Background", "Ball", "Ground line"] {
            assert!(nodes.iter().any(|(_, l, _)| l.starts_with(name)), "no row for {name}");
        }
        assert!(nodes.iter().any(|(r, l, _)| *r == egui::Role::Button && l.starts_with("Visible")));
        assert!(
            nodes
                .iter()
                .any(|(r, l, _)| *r == egui::Role::Canvas && l.starts_with("Drawing canvas"))
        );
    }

    #[test]
    fn tool_shortcut_switches_tool_and_properties() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let _ = frame(&ctx, &mut app, input());
        let mut i = input();
        i.events.push(egui::Event::Text("e".into()));
        let _ = frame(&ctx, &mut app, i);
        assert_eq!(app.tools.active, ToolId::Eraser);
    }

    #[test]
    fn creating_and_deleting_layers_keeps_active_row_valid() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let n = app.scene.layers().len();
        app.handle(Intent::NewLayer);
        assert_eq!(app.scene.layers().len(), n + 1);
        let created = app.rows.active;
        assert!(
            created.is_some_and(|id| app.scene.index_of(id) == Some(1)),
            "new layer sits above the previously active one"
        );
        app.handle(Intent::DeleteActive);
        assert_eq!(app.scene.layers().len(), n);
        assert!(app.rows.active.is_some_and(|id| app.scene.layer(id).is_some()));
        app.handle(Intent::Undo);
        assert_eq!(app.scene.layers().len(), n + 1);
    }

    #[test]
    fn timeline_grid_exposes_the_active_layer_and_range() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let Some(layer) = app.scene.layers().first() else {
            panic!("missing demo layer")
        };
        let layer_name = layer.name.clone();
        app.rows.active = Some(layer.id);
        app.transport.select_cell(layer.id, 1, false);
        app.transport.select_cell(layer.id, 3, true);
        app.transport.go_to(3, app.scene.frame_count());
        let expected = format!("Timeline, {layer_name}, Frame 4, selected frames 2–4");
        assert!(
            a11y_nodes(&mut app, &ctx)
                .iter()
                .any(|(role, name, _)| *role == egui::Role::Grid && name == &expected)
        );
    }

    fn key(k: Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key: k,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn space_tap_toggles_playback_but_space_drag_pan_does_not() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let _ = frame(&ctx, &mut app, input());
        // Tap: press and release with no panning in between.
        for pressed in [true, false] {
            let mut i = input();
            i.events.push(key(Key::Space, pressed));
            let _ = frame(&ctx, &mut app, i);
        }
        assert!(app.transport.playing, "a Space tap starts playback");
        app.transport.toggle_play();
        // Hold Space, pan the canvas, release.
        let mut i = input();
        i.events.push(key(Key::Space, true));
        let _ = frame(&ctx, &mut app, i);
        app.canvas.note_space_pan();
        let mut i = input();
        i.events.push(key(Key::Space, false));
        let _ = frame(&ctx, &mut app, i);
        assert!(!app.transport.playing, "panning with Space must not toggle playback");
    }

    /// Scrolls the shared rows to the end with many layers in a custom layout
    /// and returns the settled shared offset.
    fn settled_scroll(layout: &nc_ui_model::workspace::Layout) -> f32 {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        for _ in 0..40 {
            app.handle(Intent::NewLayer);
        }
        if let Some(dock) = app.workspaces.current_mut() {
            *dock = crate::dock::to_dock(layout);
        }
        app.rows.scroll_y = 1.0e6;
        for _ in 0..4 {
            let _ = frame(&ctx, &mut app, input());
        }
        app.rows.scroll_y
    }

    #[test]
    fn a_taller_layers_panel_does_not_limit_timeline_scrolling() {
        use nc_ui_model::workspace::{Axis, Layout};
        // The timeline gets the same short area in both layouts; in the second
        // the layers panel below it is much taller, so its own scroll range is
        // smaller than the timeline's.
        let timeline_only = Layout::split(
            Axis::Column,
            0.3,
            Layout::tabs(&[PanelId::Timeline]),
            Layout::tabs(&[PanelId::Canvas]),
        );
        let with_layers = Layout::split(
            Axis::Column,
            0.3,
            Layout::tabs(&[PanelId::Timeline]),
            Layout::tabs(&[PanelId::Layers]),
        );
        let alone = settled_scroll(&timeline_only);
        let shared = settled_scroll(&with_layers);
        assert!(alone > 0.0, "40 layers must overflow the short timeline");
        assert!(
            (shared - alone).abs() < 1.0,
            "the timeline must still reach its last row: shared {shared}, timeline alone {alone}"
        );
    }

    /// (role, name) of every accessibility node in a frame's output; for
    /// text labels the name is their value.
    fn frame_nodes(full: &egui::FullOutput) -> Vec<(egui::Role, String)> {
        full.platform_output
            .accesskit_update
            .as_ref()
            .map(|u| {
                u.nodes
                    .iter()
                    .map(|(_, n)| (n.role(), n.label().or(n.value()).unwrap_or_default().to_owned()))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn focused_label(full: &egui::FullOutput) -> Option<String> {
        let update = full.platform_output.accesskit_update.as_ref()?;
        let (_, node) = update.nodes.iter().find(|(id, _)| *id == update.focus)?;
        Some(accessible_name(update, node)).filter(|name| !name.is_empty())
    }

    /// The name an assistive technology announces for a node: its own label,
    /// otherwise the text of the nodes it is labelled by.
    fn accessible_name(update: &egui::accesskit::TreeUpdate, node: &egui::accesskit::Node) -> String {
        if let Some(label) = node.label().filter(|l| !l.trim().is_empty()) {
            return label.to_owned();
        }
        node.labelled_by()
            .iter()
            .filter_map(|id| update.nodes.iter().find(|(n, _)| n == id))
            .map(|(_, n)| n.label().or(n.value()).unwrap_or_default().trim().to_owned())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Presses Tab until the widget named `label` has keyboard focus and
    /// returns the frame output in which it is focused.
    fn tab_to(app: &mut ShellApp, ctx: &egui::Context, label: &str) -> egui::FullOutput {
        ctx.enable_accesskit();
        for _ in 0..400 {
            let mut i = input();
            i.events.push(key(Key::Tab, true));
            i.events.push(key(Key::Tab, false));
            let _ = frame(ctx, app, i);
            let full = frame(ctx, app, input());
            if focused_label(&full).as_deref() == Some(label) {
                return full;
            }
        }
        panic!("Tab never reached {label}");
    }

    #[test]
    fn space_activates_a_focused_button_instead_of_toggling_playback() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let _ = tab_to(&mut app, &ctx, Msg::Loop.text(Lang::En));
        let looping = app.transport.looping;
        for pressed in [true, false] {
            let mut i = input();
            i.events.push(key(Key::Space, pressed));
            let _ = frame(&ctx, &mut app, i);
        }
        assert_eq!(app.transport.looping, !looping, "Space activates the focused toggle");
        assert!(!app.transport.playing, "Space on a focused control must not start playback");
    }

    #[test]
    fn keyboard_focus_shows_the_tooltip() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let Some(eraser) = TOOLS.iter().find(|d| d.id == ToolId::Eraser) else {
            panic!("missing eraser tool")
        };
        let label = eraser.label.text(Lang::En);
        let tip = format!("{label} ({})\n{}", eraser.shortcut, eraser.help.text(Lang::En));
        let full = tab_to(&mut app, &ctx, label);
        let full = if frame_nodes(&full).iter().any(|(_, l)| *l == tip) {
            full
        } else {
            frame(&ctx, &mut app, input())
        };
        assert!(
            frame_nodes(&full).iter().any(|(_, l)| *l == tip),
            "the tooltip of a keyboard-focused tool must be shown"
        );
    }

    #[test]
    fn required_panel_tabs_offer_no_close_button() {
        for kind in [WorkspaceKind::Drawing, WorkspaceKind::Compositing] {
            let ctx = ctx_with_fonts();
            let mut o = options();
            o.workspace = kind;
            let mut app = ShellApp::new(&ctx, o);
            let close = a11y_nodes(&mut app, &ctx)
                .iter()
                .filter(|(r, l, _)| *r == egui::Role::Button && l == Msg::DockTabClose.text(Lang::En))
                .count();
            let tabs = kind.template().panels().len();
            assert_eq!(close, tabs - kind.required().len(), "{kind:?}");
        }
    }

    /// Screen rectangle of the canvas, from the accessibility tree.
    fn canvas_rect(app: &mut ShellApp, ctx: &egui::Context) -> egui::Rect {
        ctx.enable_accesskit();
        for _ in 0..3 {
            let full = frame(ctx, app, input());
            if let Some(update) = &full.platform_output.accesskit_update
                && let Some(b) = update
                    .nodes
                    .iter()
                    .find(|(_, n)| n.role() == egui::Role::Canvas)
                    .and_then(|(_, n)| n.bounds())
            {
                return egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
            }
        }
        panic!("no canvas node");
    }

    /// A primary-button drag straight down through `from` and `to`.
    fn drag(ctx: &egui::Context, app: &mut ShellApp, from: egui::Pos2, to: egui::Pos2) {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut events = vec![vec![egui::Event::PointerMoved(from)], vec![button(from, true)]];
        let steps = 100;
        for k in 1..=steps {
            events.push(vec![egui::Event::PointerMoved(from.lerp(to, k as f32 / steps as f32))]);
        }
        events.push(vec![button(to, false)]);
        for e in events {
            let mut i = input();
            i.events = e;
            let _ = frame(ctx, app, i);
        }
    }

    #[test]
    fn pencil_preview_and_committed_stroke_combine_both_opacity_settings() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Pencil);
        app.tools.settings.pencil.colour.0 = [125, 80, 195, 160];
        app.tools.settings.pencil.opacity_pct = 25.0;

        let rect = canvas_rect(&mut app, &ctx);
        let from = rect.center();
        let to = from + egui::vec2(32.0, 25.0);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut press = input();
        press.events = vec![egui::Event::PointerMoved(from), button(from, true)];
        let _ = frame(&ctx, &mut app, press);
        let mut motion = input();
        motion.events.push(egui::Event::PointerMoved(from.lerp(to, 0.5)));
        let _ = frame(&ctx, &mut app, motion);
        let mut motion = input();
        motion.events.push(egui::Event::PointerMoved(to));
        let preview = frame(&ctx, &mut app, motion);

        let mut release = input();
        release.events.push(button(to, false));
        let _ = frame(&ctx, &mut app, release);
        let stroke = app
            .rows
            .active
            .and_then(|id| app.scene.layer(id))
            .and_then(|layer| layer.drawing_at(0).and_then(|id| layer.drawings.get(&id)))
            .and_then(|strokes| strokes.last());
        let expected = [125, 80, 195, 40];
        assert_eq!(stroke.map(|stroke| stroke.rgba), Some(expected));

        let color = egui::Color32::from_rgba_unmultiplied(125, 80, 195, 40);
        assert!(
            preview.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Path(path)
                if !path.closed && matches!(path.stroke.color, egui::epaint::ColorMode::Solid(c) if c == color))
            }),
            "the stroke preview must use the same effective color as the committed stroke"
        );
    }

    #[test]
    fn eraser_leaves_hidden_layers_untouched() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let Some(ground) = app.scene.layers().iter().find(|l| l.name == "Ground line").map(|l| l.id) else {
            panic!("missing demo layer")
        };
        let strokes = |app: &ShellApp| {
            app.scene
                .layer(ground)
                .and_then(|l| l.drawing_at(0).and_then(|d| l.drawings.get(&d)))
                .map_or(0, Vec::len)
        };
        app.rows.active = Some(ground);
        app.tools.activate(ToolId::Eraser);
        app.handle(Intent::Scene(SceneCommand::SetVisible(ground, false)));
        let before = strokes(&app);
        assert!(before > 0);
        // The ground line crosses the canvas centre line below the centre.
        let r = canvas_rect(&mut app, &ctx);
        let (from, to) = (
            r.center() - egui::vec2(0.0, r.height() * 0.3),
            r.center() + egui::vec2(0.0, r.height() * 0.45),
        );
        drag(&ctx, &mut app, from, to);
        assert_eq!(strokes(&app), before, "a hidden layer must not be erased");
        assert_eq!(app.status, Msg::StatusLayerHidden);
        // Control: the same gesture erases once the layer is shown again.
        app.handle(Intent::Scene(SceneCommand::SetVisible(ground, true)));
        drag(&ctx, &mut app, from, to);
        assert!(strokes(&app) < before, "the gesture must reach the stroke");
    }

    #[test]
    fn selection_drag_history_and_reselection_under_rotated_view() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let center = canvas_rect(&mut app, &ctx).center();
        app.canvas.rotation = 0.22;
        app.canvas.pan = egui::vec2(15., -10.);
        app.canvas.zoom = 0.32;
        app.tools.activate(ToolId::Select);
        app.tools.settings.select.mode = nc_ui_model::tools::SelectionMode::Rectangle;
        let sun = app.canvas.to_screen(center, [620., -300.]);
        let edge = app.canvas.to_screen(center, [690., -300.]);
        click(&ctx, &mut app, edge);
        let pose = |app: &ShellApp| app.scene.selection().expect("sun selected").pose;
        assert_eq!(pose(&app).center, [620., -300.]);
        assert!(!app.scene.can_undo());
        let delta = egui::vec2(-45., 30.);
        drag(&ctx, &mut app, sun, sun + delta);
        let moved = pose(&app);
        assert!(app.canvas.to_screen(center, moved.center).distance(sun + delta) < 0.1);
        app.handle(Intent::Undo);
        assert!(!app.scene.can_undo());
        assert_eq!(pose(&app).center, [620., -300.]);
        app.handle(Intent::Redo);
        assert_eq!(pose(&app), moved);
        let mut rotated = moved;
        rotated.degrees = 90.;
        rotated.percent = [140., 110.];
        app.handle(Intent::Scene(app.scene.transform_selection(rotated).expect("selection")));
        press(&ctx, &mut app, Key::Escape);
        assert!(app.scene.selection().is_none());
        let p = app.canvas.to_screen(center, rotated.map([70., 0.]));
        click(&ctx, &mut app, p);
        assert_eq!(pose(&app).degrees, 0.);
        assert_eq!(pose(&app).percent, [100.; 2]);
        click(&ctx, &mut app, center);
        assert!(app.scene.selection().is_none());
    }

    #[test]
    fn escape_dismisses_about_before_clearing_the_selection() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Select);
        let center = canvas_rect(&mut app, &ctx).center();
        let edge = app.canvas.to_screen(center, [690., -300.]);
        click(&ctx, &mut app, edge);
        let mut pose = app.scene.selection().expect("stroke selected").pose;
        pose.degrees = 35.;
        app.handle(Intent::Scene(app.scene.transform_selection(pose).expect("transform")));
        let selection = app.scene.selection().cloned().expect("transformed selection");

        app.about_open = true;
        frame(&ctx, &mut app, input());
        press(&ctx, &mut app, Key::Escape);
        assert!(!app.about_open);
        assert_eq!(app.scene.selection(), Some(&selection));

        press(&ctx, &mut app, Key::Escape);
        assert!(app.scene.selection().is_none());
    }

    #[test]
    fn rectangle_selects_on_release_and_escape_cancels_preview() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let center = canvas_rect(&mut app, &ctx).center();
        app.tools.activate(ToolId::Select);
        app.tools.settings.select.mode = nc_ui_model::tools::SelectionMode::Rectangle;
        let p = app.canvas.to_screen(center, [620., -300.]);
        let pad = egui::Vec2::splat(app.canvas.zoom * 90.);
        drag(&ctx, &mut app, p - pad, p + pad);
        let before = app.scene.selection().expect("rectangle includes sun").clone();
        let mut send = |events| {
            let _ = frame(&ctx, &mut app, egui::RawInput { events, ..input() });
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        send(vec![egui::Event::PointerMoved(p), button(p, true)]);
        send(vec![egui::Event::PointerMoved(center)]);
        send(vec![key(Key::Escape, true)]);
        send(vec![button(center, false)]);
        assert_eq!(app.scene.selection(), Some(&before));
        assert!(!app.scene.can_undo());
    }

    #[test]
    fn select_preview_cancels_across_native_input_and_editing_context_changes() {
        for case in ["focus", "capture", "resize", "workspace", "tool", "frame", "eligibility"] {
            let ctx = ctx_with_fonts();
            let mut app = ShellApp::new(&ctx, options());
            let center = canvas_rect(&mut app, &ctx).center();
            app.tools.activate(ToolId::Select);
            app.tools.settings.select.mode = nc_ui_model::tools::SelectionMode::Rectangle;
            let at = app.canvas.to_screen(center, [690., -300.]);
            click(&ctx, &mut app, at);
            let pivot = app.canvas.to_screen(center, [620., -300.]);
            let moved = pivot + egui::vec2(30., 24.);
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Modifiers::NONE,
            };
            let current = |app: &mut ShellApp, events| frame(&ctx, app, egui::RawInput { events, ..input() });
            let _ = current(&mut app, vec![egui::Event::PointerMoved(pivot), button(pivot, true)]);
            let _ = current(&mut app, vec![egui::Event::PointerMoved(moved)]);
            assert!(
                app.canvas.gesture.as_ref().and_then(crate::select::Gesture::preview).is_some(),
                "{case}"
            );
            let mut raw = input();
            match case {
                "focus" => raw.focused = false,
                "capture" => raw.events.push(egui::Event::PointerGone),
                "resize" => raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1040., 740.))),
                "workspace" => {
                    let slot = app
                        .workspace_list()
                        .into_iter()
                        .map(|(slot, _)| slot)
                        .find(|slot| *slot != app.workspaces.current)
                        .expect("other workspace");
                    let before = app.scene.selection().cloned();
                    app.handle(Intent::SwitchWorkspace(slot));
                    assert_eq!(app.scene.selection(), before.as_ref());
                }
                "tool" => app.handle(Intent::SetTool(ToolId::Pencil)),
                "frame" => app.transport.frame += 1,
                "eligibility" => {
                    let layer = app.scene.selection().expect("group").targets().next().expect("target").0;
                    app.handle(Intent::Scene(SceneCommand::SetLocked(layer, true)));
                    assert!(app.scene.selection().is_none());
                }
                _ => unreachable!(),
            }
            let after_context_change = app.scene.layers().to_vec();
            let history = app.scene.can_undo();
            let _ = frame(&ctx, &mut app, raw);
            assert!(app.canvas.gesture.is_none(), "{case}");
            let _ = current(&mut app, vec![button(moved, false)]);
            assert_eq!(app.scene.layers(), after_context_change, "{case}");
            assert_eq!(app.scene.can_undo(), history, "{case}");
        }
    }

    #[test]
    fn select_fields_expose_editability_and_accept_keyboard_commits() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Select);
        app.tools.settings.select.mode = nc_ui_model::tools::SelectionMode::Rectangle;
        let center = canvas_rect(&mut app, &ctx).center();
        let fields = |app: &mut ShellApp| {
            let tree = frame(&ctx, app, input()).platform_output.accesskit_update.expect("tree");
            tree.nodes
                .iter()
                .filter(|(_, n)| n.role() == egui::Role::TextInput)
                .map(|(_, n)| (accessible_name(&tree, n), n.is_disabled(), n.bounds().expect("bounds")))
                .collect::<Vec<_>>()
        };
        assert!(fields(&mut app).iter().all(|(_, disabled, _)| *disabled));
        let p = app.canvas.to_screen(center, [690., -300.]);
        click(&ctx, &mut app, p);
        for (name, value) in [
            ("Position X", "40"),
            ("Position Y", "80"),
            ("Rotation", "45"),
            ("Scale X", "125"),
            ("Scale Y", "150"),
            ("Scale Y", "NaN"),
        ] {
            let (_, disabled, b) = fields(&mut app)
                .into_iter()
                .find(|(label, _, _)| label.starts_with(name))
                .expect("named field");
            assert!(!disabled);
            click(&ctx, &mut app, egui::pos2(b.x0.midpoint(b.x1) as f32, b.y0.midpoint(b.y1) as f32));
            assert!(ctx.text_edit_focused());
            let mut select = key(Key::A, true);
            if let egui::Event::Key { modifiers, .. } = &mut select {
                *modifiers = Modifiers::COMMAND;
            }
            let _ = frame(
                &ctx,
                &mut app,
                egui::RawInput {
                    events: vec![select, egui::Event::Text(value.into())],
                    ..input()
                },
            );
            if name == "Scale X" {
                press(&ctx, &mut app, Key::Tab);
                let tree = frame(&ctx, &mut app, input()).platform_output.accesskit_update.expect("tree");
                let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).expect("focused field");
                assert!(accessible_name(&tree, &focused.1).starts_with("Scale Y"));
                assert_eq!(
                    focused.1.value(),
                    Some(value),
                    "locked scale must follow X even on the frame Y gains focus"
                );
            } else {
                press(&ctx, &mut app, Key::Enter);
            }
        }
        let pose = app.scene.selection().expect("selected").pose;
        assert_eq!(pose.center, [40., 80.]);
        assert_eq!(pose.degrees, 45.);
        assert_eq!(pose.percent, [150.; 2]);
        assert_eq!(app.status, Msg::InvalidTransform);
        app.handle(Intent::Undo);
        assert_eq!(app.scene.selection().expect("selected").pose.percent, [125.; 2]);
    }

    #[test]
    fn select_paints_only_the_hovered_or_dragged_resize_handle() {
        use egui::{CursorIcon, Event, Pos2, Shape, Vec2, vec2};
        use nc_ui_model::tools::SelectionMode;

        for (mode, zoom, angle) in [
            (SelectionMode::Lasso, 0.38, 0.0),
            (SelectionMode::PolygonalLasso, 0.05, 0.53),
            (SelectionMode::Rectangle, 0.78, -0.81),
        ] {
            let ctx = ctx_with_fonts();
            let mut app = ShellApp::new(&ctx, options());
            app.tools.activate(ToolId::Select);
            let rect = canvas_rect(&mut app, &ctx);
            let center = rect.center();
            let edge = app.canvas.to_screen(center, [690., -300.]);
            click(&ctx, &mut app, edge);
            let pose = app.scene.selection().expect("selected stroke").pose;
            let radius = app.theme.sizes.space_3;
            let paper = crate::style::c(app.theme.colors.bg_panel);
            let ink = crate::style::c(app.theme.colors.text);
            let (low, high) = app.scene.selection().expect("selected stroke").ink_bounds(pose, 1. / zoom);
            let low = Vec2::from(low);
            let high = Vec2::from(high);
            let half = ((high - low) * (zoom * 0.5)).max(Vec2::splat(2.5 * radius));
            let rotate = egui::emath::Rot2::from_angle(angle);
            app.tools.settings.select.mode = mode;
            app.canvas.zoom = zoom;
            app.canvas.rotation = angle;
            app.canvas.pan = -(rotate * (Vec2::from(pose.center) * zoom));
            let box_center = center + rotate * ((low + high) * (0.5 * zoom));

            let send = |app: &mut ShellApp, events| {
                let output = frame(&ctx, app, egui::RawInput { events, ..input() });
                let handles = output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        Shape::Rect(mark)
                            if mark.fill == paper
                                && mark.stroke.color == ink
                                && (mark.rect.size() - Vec2::splat(radius * 1.4)).length() < 0.01 =>
                        {
                            Some(mark.rect.center())
                        }
                        _ => None,
                    })
                    .collect::<Vec<Pos2>>();
                (handles, output.platform_output.cursor_icon)
            };
            let hover = |app: &mut ShellApp, p| send(app, vec![Event::PointerMoved(p)]);
            assert!(hover(&mut app, rect.min + vec2(20., 50.)).0.is_empty());
            assert_eq!(hover(&mut app, box_center), (vec![], CursorIcon::Move));
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                let offset = rotate * vec2(x * half.x, y * half.y);
                let handle = box_center + offset;
                let outward = (rotate * vec2(x, y)).normalized();
                for distance in [0.8, 0.9, 1.1, 1.2, 0.9] {
                    let (marks, cursor) = hover(&mut app, handle + outward * (radius * distance));
                    if distance < 1. {
                        assert_eq!(marks.len(), 1, "{mode:?} handle {x},{y} at {distance}");
                        assert!(marks.iter().all(|mark| mark.distance(handle) < 0.01));
                        assert!(matches!(
                            cursor,
                            CursorIcon::ResizeHorizontal | CursorIcon::ResizeVertical | CursorIcon::ResizeNwSe | CursorIcon::ResizeNeSw
                        ));
                    } else {
                        assert!(marks.is_empty(), "{mode:?} handle {x},{y} at {distance}");
                    }
                }
                if x != 0. && y != 0. {
                    assert_eq!(
                        hover(&mut app, handle + rotate * (vec2(x, y) * (2. * radius))),
                        (vec![], CursorIcon::None)
                    );
                }
            }
            let start = box_center + rotate * vec2(half.x, 0.);
            let button = |pos, pressed| Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Modifiers::NONE,
            };
            send(&mut app, vec![Event::PointerMoved(start), button(start, true)]);
            for p in [start + rotate * vec2(24., 0.), box_center, rect.max + vec2(20., 0.)] {
                assert_eq!(hover(&mut app, p).0.len(), 1, "{mode:?} during resize");
                assert!(!app.scene.can_undo());
            }
            assert!(send(&mut app, vec![Event::PointerGone]).0.is_empty());
            assert!(app.canvas.gesture.is_none());
            assert_eq!(app.scene.selection().expect("selection survives cancel").pose, pose);
            assert!(!app.scene.can_undo());
        }
    }

    #[test]
    fn polygonal_lasso_closes_only_on_a_click_near_the_start_and_selection_has_no_history() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Select);
        app.tools.settings.select.mode = nc_ui_model::tools::SelectionMode::PolygonalLasso;
        let center = canvas_rect(&mut app, &ctx).center();
        let p = app.canvas.to_screen(center, [620., -300.]);
        let ball = app.canvas.to_screen(center, [-620., 190.]);
        let button = |pos, pressed, modifiers| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers,
        };
        let send = |app: &mut ShellApp, events, modifiers| {
            let _ = frame(
                &ctx,
                app,
                egui::RawInput {
                    events: std::iter::once(egui::Event::ModifiersChanged(modifiers)).chain(events).collect(),
                    ..input()
                },
            );
        };
        let pad = egui::Vec2::splat(app.canvas.zoom * 100.);
        let start = p - egui::vec2(0., 2. * pad.y);
        assert!(app.canvas.gesture.is_none(), "activating Lasso must not start a box");
        let next = p + egui::vec2(2. * pad.x, 1.3 * pad.y);
        click(&ctx, &mut app, start);
        click(&ctx, &mut app, next);
        click(&ctx, &mut app, start);
        assert!(app.scene.selection().is_none(), "two points enclose no artwork");
        assert!(app.canvas.gesture.is_none());

        for q in [start, next, p + egui::vec2(-2. * pad.x, 1.3 * pad.y)] {
            click(&ctx, &mut app, q);
            assert!(app.canvas.gesture.is_some());
            assert!(app.scene.selection().is_none());
        }
        send(&mut app, vec![egui::Event::PointerMoved(start)], Modifiers::NONE);
        assert!(app.scene.selection().is_none(), "hovering the start must not close the path");
        click(&ctx, &mut app, start + egui::vec2(2., 1.));
        assert_eq!(app.scene.selection().expect("lasso").targets().count(), 1);
        assert!(app.canvas.gesture.is_none());
        let before = app.scene.selection().cloned();
        click(&ctx, &mut app, start);
        press(&ctx, &mut app, Key::Escape);
        assert_eq!(app.scene.selection(), before.as_ref());
        assert!(app.canvas.gesture.is_none());
        app.tools.settings.select.mode = nc_ui_model::tools::SelectionMode::Rectangle;
        for (mods, n) in [(Modifiers::SHIFT, 2), (Modifiers::CTRL, 1)] {
            send(&mut app, vec![egui::Event::PointerMoved(ball), button(ball, true, mods)], mods);
            send(&mut app, vec![button(ball, false, mods)], mods);
            assert_eq!(app.scene.selection().expect("modified pick").targets().count(), n);
        }
        send(&mut app, vec![], Modifiers::NONE);
        assert!(!app.scene.can_undo());
        let _ = tab_to(&mut app, &ctx, Msg::FlipHorizontal.text(Lang::En));
        press(&ctx, &mut app, Key::Space);
        assert_eq!(app.scene.selection().expect("flip").pose.flipped, [true, false]);
        let _ = tab_to(&mut app, &ctx, Msg::FlipVertical.text(Lang::En));
        press(&ctx, &mut app, Key::Space);
        assert_eq!(app.scene.selection().expect("flip").pose.flipped, [true, true]);
    }

    #[test]
    fn freehand_lasso_traces_a_region_and_selects_only_on_release() {
        use nc_ui_model::tools::SelectionMode;

        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Select);
        assert_eq!(app.tools.settings.select.mode, SelectionMode::Lasso);
        let center = canvas_rect(&mut app, &ctx).center();
        let sun = app.canvas.to_screen(center, [620., -300.]);
        let edge = app.canvas.to_screen(center, [690., -300.]);
        click(&ctx, &mut app, edge);
        let picked = app.scene.selection().expect("single click picks a stroke").clone();
        press(&ctx, &mut app, Key::Escape);
        assert!(app.scene.selection().is_none());

        let r = app.canvas.zoom * 100.;
        let points = [
            sun + egui::vec2(0., -2. * r),
            sun + egui::vec2(2. * r, 1.3 * r),
            sun + egui::vec2(-2. * r, 1.3 * r),
        ];
        let [first, _, last] = points;
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        let send = |app: &mut ShellApp, events| {
            frame(&ctx, app, egui::RawInput { events, ..input() });
        };
        send(&mut app, vec![egui::Event::PointerMoved(first), button(first, true)]);
        for p in points.into_iter().skip(1) {
            send(&mut app, vec![egui::Event::PointerMoved(p)]);
            assert!(app.scene.selection().is_none());
        }
        send(&mut app, vec![button(last, false)]);
        let traced = app.scene.selection().expect("freehand release selects the enclosed stroke");
        assert!(traced.targets().eq(picked.targets()));
        assert_eq!(traced.pose, picked.pose);
        assert!(app.canvas.gesture.is_none());
        assert!(!app.scene.can_undo());
    }

    #[test]
    fn switching_selection_modes_cancels_the_outline_and_preserves_selection() {
        use nc_ui_model::tools::SelectionMode;

        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Select);
        let center = canvas_rect(&mut app, &ctx).center();
        let edge = app.canvas.to_screen(center, [690., -300.]);
        click(&ctx, &mut app, edge);
        let selection = app.scene.selection().expect("sun selected").clone();
        for (label, expected) in [
            (Msg::PolygonalLasso, SelectionMode::PolygonalLasso),
            (Msg::Rectangle, SelectionMode::Rectangle),
            (Msg::Lasso, SelectionMode::Lasso),
        ] {
            let _ = tab_to(&mut app, &ctx, label.text(Lang::En));
            press(&ctx, &mut app, Key::Space);
            assert_eq!(app.tools.settings.select.mode, expected);
            assert_eq!(app.scene.selection(), Some(&selection));
            assert!(app.canvas.gesture.is_none());
            if expected == SelectionMode::PolygonalLasso {
                click(&ctx, &mut app, center);
                assert!(app.canvas.gesture.is_some());
            }
        }
        assert!(!app.scene.can_undo());
    }

    fn press(ctx: &egui::Context, app: &mut ShellApp, k: Key) {
        let mut i = input();
        i.events.push(key(k, true));
        i.events.push(key(k, false));
        let _ = frame(ctx, app, i);
        let _ = frame(ctx, app, input());
    }

    #[test]
    fn every_control_has_an_accessible_name() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        for d in TOOLS {
            app.tools.active = d.id;
            let _ = frame(&ctx, &mut app, input());
            let full = frame(&ctx, &mut app, input());
            let Some(update) = full.platform_output.accesskit_update.as_ref() else {
                panic!("no accessibility tree");
            };
            // Library-drawn dividers, scroll bars and drag areas count as controls
            // too, whether or not they take keyboard focus.
            let unnamed: Vec<String> = update
                .nodes
                .iter()
                .filter(|(_, n)| n.role() != egui::Role::Label && !n.is_hidden())
                .filter(|(_, n)| {
                    n.supports_action(egui::accesskit::Action::Focus)
                        || n.is_disabled()
                        || matches!(n.role(), egui::Role::Splitter | egui::Role::ScrollBar)
                })
                .filter(|(_, n)| accessible_name(update, n).is_empty())
                .map(|(_, n)| {
                    format!(
                        "{:?} {:?} {:?}",
                        n.role(),
                        n.value(),
                        n.bounds().map(|b| [b.x0 as i32, b.y0 as i32, b.x1 as i32, b.y1 as i32])
                    )
                })
                .collect();
            assert!(unnamed.is_empty(), "{:?}: controls without a name: {unnamed:?}", d.id);
        }
    }

    #[test]
    fn menu_commands_chosen_from_the_keyboard_close_the_menu() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let shown = |full: &egui::FullOutput, label: &str| frame_nodes(full).iter().any(|(_, n)| n == label);
        let fit = Msg::FitCamera.text(Lang::En);
        let _ = tab_to(&mut app, &ctx, Msg::MenuView.text(Lang::En));
        press(&ctx, &mut app, Key::Enter);
        assert!(shown(&tab_to(&mut app, &ctx, fit), fit));
        press(&ctx, &mut app, Key::Enter);
        let full = frame(&ctx, &mut app, input());
        assert!(!shown(&full, fit), "choosing a command must close its menu");

        // Three menus deep: the whole cascade closes.
        for label in [Msg::MenuWindow, Msg::MovePanel, Msg::PanelLayers, Msg::DockRight] {
            let _ = tab_to(&mut app, &ctx, label.text(Lang::En));
            press(&ctx, &mut app, Key::Enter);
        }
        assert_eq!(app.status, Msg::StatusPanelMoved);
        let full = frame(&ctx, &mut app, input());
        for label in [Msg::MovePanel, Msg::DockRight] {
            assert!(!shown(&full, label.text(Lang::En)), "{label:?} is still shown");
        }
    }

    #[test]
    fn a_list_choice_made_from_the_keyboard_closes_the_list() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.active = ToolId::Paint;
        // The list is reached by the name of its visible label.
        let _ = tab_to(&mut app, &ctx, Msg::PaintMode.text(Lang::En));
        press(&ctx, &mut app, Key::Enter);
        let _ = tab_to(&mut app, &ctx, Msg::PaintRecolour.text(Lang::En));
        press(&ctx, &mut app, Key::Enter);
        assert_eq!(app.tools.settings.paint.mode, nc_ui_model::tools::FillMode::Recolour);
        let full = frame(&ctx, &mut app, input());
        let open_lists = frame_nodes(&full).iter().filter(|(role, _)| *role == egui::Role::ListBox).count();
        assert_eq!(open_lists, 0, "choosing an option must close the list");
    }

    #[test]
    fn paint_keyboard_entry_uses_the_new_canvas_when_the_window_resizes() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        let before = canvas_rect(&mut app, &ctx);
        app.canvas.paint.focus_requested = true;
        let mut resized = input();
        resized.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1250., 840.)));
        let _ = frame(&ctx, &mut app, resized.clone());
        let full = frame(&ctx, &mut app, resized);
        let target = app.canvas.paint.keyboard.unwrap();
        assert_ne!(target, before.center());
        assert!(focused_label(&full).is_some_and(|name| name.starts_with("Drawing canvas")));
        assert!(!app.scene.can_undo());
    }

    #[test]
    fn a_system_menu_space_without_key_up_cannot_block_paint_after_resize() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        let before = canvas_rect(&mut app, &ctx);
        let mut system_menu = input();
        let mut space = key(Key::Space, true);
        if let egui::Event::Key { modifiers, .. } = &mut space {
            *modifiers = Modifiers::ALT;
        }
        system_menu.events = vec![egui::Event::ModifiersChanged(Modifiers::ALT), space];
        let _ = frame(&ctx, &mut app, system_menu);

        let resized = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1250., 840.))),
            ..input()
        };
        let mut returned = resized();
        returned.events.push(egui::Event::ModifiersChanged(Modifiers::NONE));
        let _ = frame(&ctx, &mut app, returned);
        assert!(ctx.input(|i| i.key_down(Key::Space)), "exercise the stale toolkit key state");
        app.canvas.paint.focus_requested = true;
        let full = frame(&ctx, &mut app, resized());
        let target = app.canvas.paint.keyboard.expect("keyboard targeting must still start");
        assert_ne!(target, before.center());
        assert!(focused_label(&full).is_some_and(|name| name.starts_with("Drawing canvas")));
        assert!(!app.scene.can_undo());
        assert!(!app.transport.playing);

        let mut arrow = resized();
        arrow.events = vec![key(Key::ArrowRight, true), key(Key::ArrowRight, false)];
        let _ = frame(&ctx, &mut app, arrow);
        assert!(app.canvas.paint.keyboard.is_some_and(|new| new.x > target.x && new.y == target.y));
        let mut escape = resized();
        escape.events = vec![key(Key::Escape, true), key(Key::Escape, false)];
        let _ = frame(&ctx, &mut app, escape);
        assert!(app.canvas.paint.keyboard.is_none());
        assert!(!app.scene.can_undo());
    }

    #[test]
    fn paint_canvas_click_and_keyboard_target_apply_under_the_rotated_view() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        let layer = app.rows.active.unwrap();
        app.scene.demo_expose(
            layer,
            0..1,
            DrawingId(21),
            vec![Stroke {
                points: vec![[-35., -35.], [35., -35.], [35., 35.], [-35., 35.], [-35., -35.]],
                width: 2.0,
                rgba: [0, 0, 0, 255],
            }],
        );
        let rect = canvas_rect(&mut app, &ctx);
        app.canvas.rotation = 0.63;
        let point = app.canvas.to_screen(rect.center(), [8., -12.]);
        click(&ctx, &mut app, point);
        assert_eq!(app.scene.layer(layer).unwrap().fills(DrawingId(21)).len(), 1);
        assert!(app.scene.undo());
        let _ = tab_to(&mut app, &ctx, Msg::PaintKeyboardTarget.text(Lang::En));
        press(&ctx, &mut app, Key::Enter);
        let _ = frame(&ctx, &mut app, input());
        assert!(app.canvas.paint.keyboard.is_some());
        press(&ctx, &mut app, Key::Enter);
        assert_eq!(app.scene.layer(layer).unwrap().fills(DrawingId(21)).len(), 1);
    }

    #[test]
    fn paint_rectangle_drag_encloses_the_same_face_in_all_directions() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.selection = nc_ui_model::tools::SelectionMode::Rectangle;
        let layer = app.rows.active.unwrap();
        app.scene.demo_expose(
            layer,
            0..1,
            DrawingId(22),
            vec![Stroke {
                points: vec![[-30., -30.], [30., -30.], [30., 30.], [-30., 30.], [-30., -30.]],
                width: 2.0,
                rgba: [0, 0, 0, 255],
            }],
        );
        let center = canvas_rect(&mut app, &ctx).center();
        for delta in [
            egui::vec2(25., 25.),
            egui::vec2(25., -25.),
            egui::vec2(-25., 25.),
            egui::vec2(-25., -25.),
        ] {
            drag(&ctx, &mut app, center + delta, center - delta);
            assert_eq!(app.scene.layer(layer).unwrap().fills(DrawingId(22)).len(), 1);
            assert!(app.scene.undo());
        }
    }

    #[test]
    fn polygon_paint_does_not_apply_until_closure_and_escape_abandons_vertices() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.selection = nc_ui_model::tools::SelectionMode::PolygonalLasso;
        let layer = app.rows.active.unwrap();
        app.scene.demo_expose(
            layer,
            0..1,
            DrawingId(23),
            vec![Stroke {
                points: vec![[-20., -20.], [20., -20.], [20., 20.], [-20., 20.], [-20., -20.]],
                width: 2.0,
                rgba: [0, 0, 0, 255],
            }],
        );
        let center = canvas_rect(&mut app, &ctx).center();
        let vertices = [
            egui::vec2(-32., -32.),
            egui::vec2(32., -32.),
            egui::vec2(32., 32.),
            egui::vec2(-32., 32.),
        ];
        app.scene.clear_history();
        for v in vertices {
            click(&ctx, &mut app, center + v);
        }
        assert!(!app.scene.can_undo());
        press(&ctx, &mut app, Key::Escape);
        assert!(!app.canvas.paint.can_finish());
        assert!(!app.scene.can_undo());
        for v in vertices {
            click(&ctx, &mut app, center + v);
        }
        assert!(app.canvas.paint.can_finish());
        click(&ctx, &mut app, center + vertices[0]);
        assert_eq!(app.scene.layer(layer).unwrap().fills(DrawingId(23)).len(), 1);
    }

    #[test]
    fn polygon_enter_shortcuts_use_press_modifiers_after_same_frame_release() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.selection = nc_ui_model::tools::SelectionMode::PolygonalLasso;
        let layer = app.rows.active.unwrap();
        let drawing = DrawingId(31);
        app.scene.demo_expose(
            layer,
            0..1,
            drawing,
            vec![Stroke {
                points: vec![[-20., -20.], [20., -20.], [20., 20.], [-20., 20.], [-20., -20.]],
                width: 2.0,
                rgba: [0, 0, 0, 255],
            }],
        );
        let center = canvas_rect(&mut app, &ctx).center();
        app.canvas.paint.focus_requested = true;
        let _ = frame(&ctx, &mut app, input());

        let chord = |modifiers| {
            let mut press = key(Key::Enter, true);
            if let egui::Event::Key { modifiers: at_press, .. } = &mut press {
                *at_press = modifiers;
            }
            let mut raw = input();
            raw.events = vec![
                egui::Event::ModifiersChanged(modifiers),
                press,
                key(Key::Enter, false),
                egui::Event::ModifiersChanged(Modifiers::NONE),
            ];
            raw
        };
        let _ = frame(&ctx, &mut app, chord(Modifiers::SHIFT));
        assert_eq!(
            app.scene.layer(layer).unwrap().fills(drawing).len(),
            1,
            "Shift+Enter must fill directly"
        );
        assert!(!app.canvas.paint.has_polygon());
        assert!(app.scene.undo());

        for offset in [
            egui::vec2(-32., -32.),
            egui::vec2(32., -32.),
            egui::vec2(32., 32.),
            egui::vec2(-32., 32.),
        ] {
            click(&ctx, &mut app, center + offset);
        }
        assert!(app.canvas.paint.can_finish());
        let _ = frame(&ctx, &mut app, chord(Modifiers::COMMAND));
        assert_eq!(
            app.scene.layer(layer).unwrap().fills(drawing).len(),
            1,
            "Ctrl+Enter must finish the polygon"
        );
        assert!(!app.canvas.paint.has_polygon());
    }

    #[test]
    fn polygon_finish_survives_pointer_departure_and_commits_once() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.selection = nc_ui_model::tools::SelectionMode::PolygonalLasso;
        let layer = app.rows.active.unwrap();
        let drawing = DrawingId(30);
        app.scene.demo_expose(
            layer,
            0..1,
            drawing,
            vec![Stroke {
                points: vec![[-10., -10.], [10., -10.], [10., 10.], [-10., 10.], [-10., -10.]],
                width: 2.0,
                rgba: [0, 0, 0, 255],
            }],
        );
        let center = canvas_rect(&mut app, &ctx).center();
        app.scene.clear_history();
        for offset in [egui::vec2(-45., -35.), egui::vec2(45., -35.), egui::vec2(0., 55.)] {
            click(&ctx, &mut app, center + offset);
        }
        assert!(app.canvas.paint.can_finish());
        let mut departure = input();
        departure.events.push(egui::Event::PointerGone);
        let _ = frame(&ctx, &mut app, departure);
        let full = frame(&ctx, &mut app, input());
        let tree = full.platform_output.accesskit_update.unwrap();
        let bounds = tree
            .nodes
            .iter()
            .find_map(|(_, node)| {
                (accessible_name(&tree, node) == Msg::PaintFinishPolygon.text(Lang::En))
                    .then(|| node.bounds())
                    .flatten()
            })
            .unwrap();
        click(
            &ctx,
            &mut app,
            egui::pos2(bounds.x0.midpoint(bounds.x1) as f32, bounds.y0.midpoint(bounds.y1) as f32),
        );
        let _ = frame(&ctx, &mut app, input());
        assert_eq!(app.scene.layer(layer).unwrap().fills(drawing).len(), 1);
        assert!(app.scene.undo());
        assert!(!app.scene.can_undo());
        assert!(app.scene.layer(layer).unwrap().fills(drawing).is_empty());
        assert!(app.scene.redo());
        assert_eq!(app.scene.layer(layer).unwrap().fills(drawing).len(), 1);
    }

    #[test]
    fn incomplete_and_crossed_polygons_report_invalid_without_history() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.selection = nc_ui_model::tools::SelectionMode::PolygonalLasso;
        let center = canvas_rect(&mut app, &ctx).center();
        app.scene.clear_history();
        for points in [
            vec![egui::vec2(-45., -35.), egui::vec2(45., -35.)],
            vec![
                egui::vec2(-45., -35.),
                egui::vec2(45., 25.),
                egui::vec2(-35., 30.),
                egui::vec2(42., -39.),
            ],
        ] {
            for &offset in &points {
                click(&ctx, &mut app, center + offset);
            }
            click(&ctx, &mut app, center + points[0]);
            assert_eq!(app.status, Msg::PaintInvalidGeometry);
            assert!(!app.scene.can_undo());
            press(&ctx, &mut app, Key::Escape);
            assert!(!app.canvas.paint.has_polygon());
            assert!(!app.scene.can_undo());
        }
    }

    #[test]
    fn paint_polygon_hint_wraps_within_default_and_narrow_tool_properties() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.selection = nc_ui_model::tools::SelectionMode::PolygonalLasso;
        let hint = Msg::PaintPolygonHint.text(Lang::En);
        for width in [1600., 960.] {
            let snapshot = || egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 750.))),
                ..input()
            };
            let _ = frame(&ctx, &mut app, snapshot());
            let full = frame(&ctx, &mut app, snapshot());
            let (shape, clip) = full
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(shape) if shape.galley.text() == hint => Some((shape, clipped.clip_rect)),
                    _ => None,
                })
                .unwrap();
            assert!(shape.galley.rows.len() > 1, "the hint needs multiple rows at width {width}");
            assert!(
                shape.pos.x + shape.galley.size().x <= clip.right() + 1.,
                "the hint must fit its clip rect"
            );
        }
    }

    #[test]
    fn long_paint_status_and_prototype_notice_fit_without_overlapping() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        app.report(
            Ok(Outcome {
                painted: 1,
                repainted: 30,
                unchanged: 120,
                mode_skipped: 105,
                ..Outcome::default()
            }),
            Msg::StatusReady,
        );
        let status = app.status_text();
        assert_eq!(
            status,
            "1 region filled · 30 regions repainted · 120 regions unchanged · 105 regions skipped by mode"
        );
        for width in [1800., 1280., 960., 640., 480.] {
            let raw = || egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.))),
                ..input()
            };
            let _ = frame(&ctx, &mut app, raw());
            let full = frame(&ctx, &mut app, raw());
            let mut text_rects = Vec::new();
            for clipped in &full.shapes {
                if let egui::Shape::Text(shape) = &clipped.shape
                    && [status.as_str(), app.t(Msg::PrototypeNotice)].contains(&shape.galley.text())
                {
                    let bounds = egui::Rect::from_min_size(shape.pos, shape.galley.size());
                    assert!(
                        clipped.clip_rect.expand(1.).contains_rect(bounds),
                        "{width}: {bounds:?} outside {:?}",
                        clipped.clip_rect
                    );
                    text_rects.push(bounds);
                }
            }
            assert!(!text_rects.is_empty(), "{width}: status is missing");
            if width == 1800. {
                assert_eq!(text_rects.len(), 2, "the notice fits a wide status strip");
            }
            if let [status, notice] = text_rects.as_slice() {
                assert!(!status.intersects(*notice), "{width}: status overlaps notice");
            }
            let update = full.platform_output.accesskit_update.as_ref().unwrap();
            assert!(
                update
                    .nodes
                    .iter()
                    .any(|(_, n)| n.label().or(n.value()) == Some(&status) && n.live() == Some(egui::accesskit::Live::Polite))
            );
        }
    }

    #[test]
    fn batched_freehand_samples_keep_a_concave_cutout_and_report_gap_assistance() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        app.tools.settings.paint.gap = nc_ui_model::tools::GapTolerance::Small;
        let layer = app.rows.active.unwrap();
        let drawing = DrawingId(32);
        let outline = |points| Stroke {
            points,
            width: 2.,
            rgba: [0, 0, 0, 255],
        };
        app.scene.demo_expose(
            layer,
            0..1,
            drawing,
            vec![
                outline(vec![[-68., -10.], [-50., -10.], [-50., 10.], [-70., 10.], [-70., -10.]]),
                outline(vec![[30., -10.], [50., -10.], [50., 10.], [30., 10.], [30., -10.]]),
            ],
        );
        let center = canvas_rect(&mut app, &ctx).center();
        app.canvas.paint.focus_requested = true;
        let _ = frame(&ctx, &mut app, input());
        assert!(app.canvas.paint.keyboard.is_some());
        let path = [
            [-90., -50.],
            [70., -50.],
            [70., -25.],
            [0., -25.],
            [0., 25.],
            [70., 25.],
            [70., 50.],
            [-90., 50.],
        ]
        .map(|point| app.canvas.to_screen(center, point));
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut first = input();
        first.events = vec![egui::Event::PointerMoved(path[0]), button(path[0], true)];
        let _ = frame(&ctx, &mut app, first);
        let mut drag = input();
        drag.events = path[1..4].iter().copied().map(egui::Event::PointerMoved).collect();
        let preview = frame(&ctx, &mut app, drag);
        assert!(app.canvas.paint.keyboard.is_none(), "a pointer drag takes over keyboard targeting");
        assert!(
            preview
                .shapes
                .iter()
                .any(|clipped| { matches!(&clipped.shape, egui::Shape::Path(trace) if !trace.closed && trace.points == path[..4]) }),
            "the preview must follow the traced vertices"
        );
        assert!(
            !preview.shapes.iter().any(|clipped| {
                matches!(&clipped.shape, egui::Shape::LineSegment { points: [start, end], .. }
                    if *start == path[3] || *end == path[3])
            }),
            "the pointer end must not have a closing line during the drag"
        );
        assert!(!app.scene.can_undo());
        let mut release = input();
        release.events = path[4..].iter().copied().map(egui::Event::PointerMoved).collect();
        release.events.push(button(path[7], false));
        let _ = frame(&ctx, &mut app, release);
        let fills = app.scene.layer(layer).unwrap().fills(drawing);
        assert_eq!(fills.len(), 1, "the closed face inside the lasso's cutout must remain empty");
        assert_eq!(fills[0].face.gap_bridges().len(), 1, "the open face should be bridged");
        assert!(app.status_text().contains("Used gap tolerance in 1 region"));
        assert!(app.scene.undo());
        assert!(app.scene.layer(layer).unwrap().fills(drawing).is_empty());
    }

    #[test]
    fn freehand_paint_commits_on_release_and_renders_one_alpha_mesh_under_the_outline() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::Paint);
        let rgba = [190, 60, 15, 120];
        app.tools.settings.paint.colour.0 = rgba;
        let layer = app.rows.active.unwrap();
        let drawing = DrawingId(24);
        app.scene.demo_expose(
            layer,
            0..1,
            drawing,
            vec![Stroke {
                points: vec![[-20., -20.], [20., -20.], [20., 20.], [-20., 20.], [-20., -20.]],
                width: 2.0,
                rgba: [0, 0, 0, 255],
            }],
        );
        let canvas = canvas_rect(&mut app, &ctx);
        let center = canvas.center();
        let start = center + egui::vec2(-37., -37.);
        let button = |p, pressed| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut event = input();
        event.events = vec![egui::Event::PointerMoved(start), button(start, true)];
        let _ = frame(&ctx, &mut app, event);
        let positions = [egui::vec2(37., -37.), egui::vec2(37., 37.), egui::vec2(-37., 37.)];
        for p in positions {
            let mut event = input();
            event.events = vec![egui::Event::PointerMoved(center + p)];
            let _ = frame(&ctx, &mut app, event);
        }
        assert!(app.scene.layer(layer).unwrap().fills(drawing).is_empty());
        let mut release = input();
        release.events = vec![button(center + positions[2], false)];
        let _ = frame(&ctx, &mut app, release);
        let rendered = frame(&ctx, &mut app, input());
        let fill = egui::Color32::from_rgba_unmultiplied(190, 60, 15, 120);
        let shapes: Vec<_> = rendered
            .shapes
            .iter()
            .filter(|s| s.clip_rect.intersects(canvas))
            .map(|s| &s.shape)
            .collect();
        let meshes: Vec<_> = shapes
            .iter()
            .enumerate()
            .filter(
                |(_, s)| matches!(s, egui::Shape::Mesh(mesh) if !mesh.vertices.is_empty() && mesh.vertices.iter().all(|v| v.color == fill)),
            )
            .collect();
        assert_eq!(meshes.len(), 1);
        assert!(
            shapes
                .iter()
                .skip(meshes[0].0 + 1)
                .any(|s| matches!(s, egui::Shape::Path(path) if path.points.len() == 5))
        );
        assert_eq!(app.scene.layer(layer).unwrap().fills(drawing)[0].rgba, rgba);
    }

    /// Regression: the eraser panel offered "Partial" erasing, but the canvas
    /// still removed whole strokes. The panel may only show the erasing the
    /// canvas performs, so the mode is displayed rather than offered.
    #[test]
    fn the_eraser_panel_offers_no_mode_the_canvas_does_not_perform() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.active = ToolId::Eraser;
        let _ = frame(&ctx, &mut app, input());
        let full = frame(&ctx, &mut app, input());
        let Some(update) = full.platform_output.accesskit_update.as_ref() else {
            panic!("no accessibility tree");
        };
        let label = Msg::EraseMode.text(Lang::En);
        let Some((label_id, _)) = update.nodes.iter().find(|(_, n)| n.label().or(n.value()) == Some(label)) else {
            panic!("{label} is not shown");
        };
        let row: Vec<_> = update.nodes.iter().filter(|(_, n)| n.labelled_by().contains(label_id)).collect();
        let [(_, mode)] = row.as_slice() else {
            panic!("expected one value for {label}, found {}", row.len());
        };
        assert_ne!(
            mode.role(),
            egui::Role::ComboBox,
            "the eraser must not offer modes the canvas does not perform"
        );
        assert_eq!(mode.label().or(mode.value()), Some(Msg::EraseWholeStroke.text(Lang::En)));
    }

    #[test]
    fn panels_can_be_moved_with_the_keyboard_alone() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        for label in [
            Msg::MenuWindow.text(Lang::En),
            Msg::MovePanel.text(Lang::En),
            Msg::PanelLayers.text(Lang::En),
            Msg::DockRight.text(Lang::En),
        ] {
            let _ = tab_to(&mut app, &ctx, label);
            press(&ctx, &mut app, Key::Enter);
        }
        assert_eq!(app.status, Msg::StatusPanelMoved);
        match app.workspaces.current_mut().and_then(|d| crate::dock::from_dock(d)) {
            Some(nc_ui_model::workspace::Layout::Split { second, .. }) => {
                assert_eq!(second.panels(), vec![PanelId::Layers]);
            }
            other => panic!("Layers should be at the right edge: {other:?}"),
        }
    }

    #[test]
    fn panels_can_be_grouped_with_the_keyboard_alone() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        for label in [
            Msg::MenuWindow.text(Lang::En),
            Msg::MovePanel.text(Lang::En),
            Msg::PanelLayers.text(Lang::En),
            Msg::StackPanel.text(Lang::En),
            Msg::PanelTimeline.text(Lang::En),
        ] {
            let _ = tab_to(&mut app, &ctx, label);
            press(&ctx, &mut app, Key::Enter);
        }
        assert_eq!(app.status, Msg::StatusPanelStacked);
        let d = app.workspaces.current_mut().expect("workspace");
        let layers = d.find_tab(&PanelId::Layers).map(|p| p.node_path());
        assert!(layers.is_some());
        assert_eq!(layers, d.find_tab(&PanelId::Timeline).map(|p| p.node_path()));
    }

    #[test]
    fn toolkit_controls_use_catalogue_wording() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        // Pencil properties include a colour button; a floating window adds
        // resize handles and window buttons.
        app.tools.activate(ToolId::Pencil);
        app.handle(Intent::MovePanel(PanelId::Layers, DockEdge::Floating));
        let english = crate::a11y::toolkit_english();
        let mut names = Vec::new();
        for _ in 0..3 {
            let full = frame(&ctx, &mut app, input());
            if let Some(update) = &full.platform_output.accesskit_update {
                names = update.nodes.iter().map(|(_, n)| (n.role(), accessible_name(update, n))).collect();
            }
        }
        let english_left: Vec<_> = names.iter().filter(|(_, n)| english.contains(n)).collect();
        assert!(english_left.is_empty(), "toolkit English still shown: {english_left:?}");
        for expected in [Msg::A11yResizeRight, Msg::DockTabClose] {
            let text = expected.text(Lang::En);
            assert!(names.iter().any(|(_, n)| n == text), "missing {text:?}");
        }
        assert!(names.iter().any(|(r, n)| *r == egui::Role::ColorWell && !n.is_empty()));
    }

    #[test]
    fn dividers_name_the_panels_on_each_side() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let splitters: Vec<String> = a11y_nodes(&mut app, &ctx)
            .into_iter()
            .filter(|(r, _, _)| *r == egui::Role::Splitter)
            .map(|(_, l, _)| l)
            .collect();
        let title = |p: PanelId| p.title().text(Lang::En);
        let join = Msg::A11yListJoin.text(Lang::En);
        let expected = [
            (
                Msg::A11yDividerLeftRight,
                title(PanelId::Canvas).to_owned(),
                title(PanelId::ToolProps).to_owned(),
            ),
            (
                Msg::A11yDividerLeftRight,
                title(PanelId::Layers).to_owned(),
                title(PanelId::Timeline).to_owned(),
            ),
            (
                Msg::A11yDividerAboveBelow,
                [title(PanelId::Canvas), title(PanelId::ToolProps)].join(join),
                [title(PanelId::Layers), title(PanelId::Timeline)].join(join),
            ),
        ];
        for (wording, first, second) in expected {
            let name = wording.text_with(Lang::En, &[("first", &first), ("second", &second)]);
            assert!(splitters.contains(&name), "missing {name:?} in {splitters:?}");
        }
    }

    /// The whole area of the dock group showing `panel`, and its panel body.
    fn group_rects(app: &mut ShellApp, panel: PanelId) -> Option<(egui::Rect, egui::Rect)> {
        let dock = app.workspaces.current_mut()?;
        let path = dock.find_tab(&panel)?;
        match &dock[path.surface][path.node] {
            egui_dock::Node::Leaf(leaf) => Some((leaf.rect, leaf.viewport)),
            _ => None,
        }
    }

    /// Floats Layers and places its window over the docked Tools group's tab
    /// strip, as in the native run that found the defect. Returns the strip,
    /// the floating window's panel body and the resulting accessibility tree.
    fn layers_floating_over_tools_strip(ctx: &egui::Context, app: &mut ShellApp) -> (egui::Rect, egui::Rect, egui::accesskit::TreeUpdate) {
        ctx.enable_accesskit();
        app.handle(Intent::MovePanel(PanelId::Layers, DockEdge::Floating));
        let _ = frame(ctx, app, input());
        let (tools, tools_body) = group_rects(app, PanelId::Tools).expect("Tools is docked");
        let strip = egui::Rect::from_min_max(tools.min, egui::pos2(tools.max.x, tools_body.min.y));
        let dock = app.workspaces.current_mut().expect("a workspace is open");
        let surface = dock.find_tab(&PanelId::Layers).map(|p| p.surface);
        let window = surface.filter(|s| !s.is_main()).and_then(|s| dock.get_window_state_mut(s));
        window
            .expect("Layers is in a floating window")
            .set_position(egui::pos2(strip.min.x, strip.min.y - 40.0));
        let mut update = None;
        for _ in 0..3 {
            let full = frame(ctx, app, input());
            update = full.platform_output.accesskit_update.or(update);
        }
        let (_, layers_body) = group_rects(app, PanelId::Layers).expect("Layers is open");
        (strip, layers_body, update.expect("an accessibility tree"))
    }

    /// The one node of the docked Tools tab strip that `is_kind` selects,
    /// after checking that the floating window covers it.
    fn tools_strip_node(
        update: &egui::accesskit::TreeUpdate,
        strip: egui::Rect,
        layers_body: egui::Rect,
        is_kind: impl Fn(&egui::accesskit::Node) -> bool,
    ) -> &egui::accesskit::Node {
        let centre = |b: egui::accesskit::Rect| egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
        let found: Vec<&egui::accesskit::Node> = update
            .nodes
            .iter()
            .map(|(_, n)| n)
            .filter(|n| !n.is_hidden() && is_kind(n))
            .filter(|n| n.bounds().is_some_and(|b| strip.contains(centre(b))))
            .collect();
        assert_eq!(found.len(), 1, "expected one such node in the Tools tab strip");
        let node = found[0];
        let at = node.bounds().map(centre).expect("bounds");
        assert!(layers_body.contains(at), "the floating window must cover the node at {at:?}");
        node
    }

    #[test]
    fn a_floating_window_over_a_tab_strip_keeps_the_strip_name() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let (strip, layers_body, update) = layers_floating_over_tools_strip(&ctx, &mut app);
        let track = tools_strip_node(&update, strip, layers_body, |n| {
            n.role() == egui::Role::Unknown && n.supports_action(egui::accesskit::Action::Focus)
        });
        let tools = PanelId::Tools.title().text(Lang::En);
        let expected = Msg::A11yTabStrip.text_with(Lang::En, &[("panel", tools)]);
        assert_eq!(accessible_name(&update, track), expected);
    }

    #[test]
    fn a_floating_window_over_a_tab_strip_keeps_the_scroll_bar_name() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let (strip, layers_body, update) = layers_floating_over_tools_strip(&ctx, &mut app);
        let bar = tools_strip_node(&update, strip, layers_body, |n| n.role() == egui::Role::ScrollBar);
        let tools = PanelId::Tools.title().text(Lang::En);
        let expected = Msg::A11yScrollTabs.text_with(Lang::En, &[("panel", tools)]);
        assert_eq!(accessible_name(&update, bar), expected);
    }

    /// Bounds of the first accessibility node with this role and name.
    fn node_rect(full: &egui::FullOutput, role: egui::Role, name: &str) -> Option<egui::Rect> {
        let update = full.platform_output.accesskit_update.as_ref()?;
        let (_, node) = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == role && accessible_name(update, n) == name)?;
        let b = node.bounds()?;
        Some(egui::Rect::from_min_max(
            egui::pos2(b.x0 as f32, b.y0 as f32),
            egui::pos2(b.x1 as f32, b.y1 as f32),
        ))
    }

    /// A primary-button click at `at`.
    fn click(ctx: &egui::Context, app: &mut ShellApp, at: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for events in [vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)], vec![]] {
            let mut i = input();
            i.events = events;
            let _ = frame(ctx, app, i);
        }
    }

    /// The panels in the group that holds `panel`.
    fn group_of(app: &mut ShellApp, panel: PanelId) -> Vec<PanelId> {
        let Some(dock) = app.workspaces.current_mut() else {
            return Vec::new();
        };
        let Some(path) = dock.find_tab(&panel) else { return Vec::new() };
        match &dock[path.surface][path.node] {
            egui_dock::Node::Leaf(leaf) => leaf.tabs.clone(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn a_panel_opened_after_choosing_a_tool_does_not_cover_the_tools() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        let _ = frame(&ctx, &mut app, input());
        let full = frame(&ctx, &mut app, input());
        let eraser = Msg::ToolEraser.text(Lang::En);
        let Some(button) = node_rect(&full, egui::Role::Button, eraser) else {
            panic!("no {eraser} button");
        };
        click(&ctx, &mut app, button.center());
        assert_eq!(app.tools.active, ToolId::Eraser, "the click reached the tool strip");
        // Clicking a tool makes the tool strip the dock's focused group.
        let tools_group = app
            .workspaces
            .current_mut()
            .and_then(|d| Some((d.find_tab(&PanelId::Tools)?.node_path(), d.focused_leaf()?)));
        assert!(tools_group.is_some_and(|(tools, focused)| tools == focused));

        app.workspaces.toggle_panel(PanelId::History);
        assert!(app.workspaces.is_open(PanelId::History));
        let host = group_of(&mut app, PanelId::History);
        for kept_clear in [PanelId::MainToolbar, PanelId::Tools, PanelId::Canvas] {
            assert!(
                !host.contains(&kept_clear),
                "History was opened in the group of {kept_clear:?}: {host:?}"
            );
        }
        let full = frame(&ctx, &mut app, input());
        assert!(
            node_rect(&full, egui::Role::Button, eraser).is_some(),
            "the tool buttons stay visible"
        );
    }

    #[test]
    fn shift_scroll_rotates_the_canvas_in_five_degree_steps() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let centre = canvas_rect(&mut app, &ctx).center();
        let mut i = input();
        i.events.push(egui::Event::PointerMoved(centre));
        let _ = frame(&ctx, &mut app, i);
        let zoom = app.canvas.zoom;
        let wheel = |delta: egui::Vec2| egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::SHIFT,
        };
        // One wheel notch with Shift held, then let egui's smoothing finish.
        for n in 0..60 {
            let mut i = input();
            if n == 0 {
                i.events.push(egui::Event::ModifiersChanged(Modifiers::SHIFT));
                i.events.push(wheel(egui::vec2(0.0, 1.0)));
            }
            let _ = frame(&ctx, &mut app, i);
        }
        let turned = app.canvas.rotation.to_degrees();
        assert!(
            (turned.abs() - 5.0).abs() < 0.05,
            "one Shift+wheel notch turned the view by {turned}°"
        );
        assert_eq!(app.canvas.zoom, zoom, "Shift+wheel rotates instead of zooming");
    }

    fn ctrl(k: Key) -> egui::RawInput {
        let mut i = input();
        i.events.push(egui::Event::ModifiersChanged(Modifiers::COMMAND));
        for pressed in [true, false] {
            i.events.push(egui::Event::Key {
                key: k,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            });
        }
        i.events.push(egui::Event::ModifiersChanged(Modifiers::NONE));
        i
    }

    #[test]
    fn ctrl_z_in_a_text_field_edits_the_text_not_the_scene() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        let _ = frame(&ctx, &mut app, input());
        app.handle(Intent::NewLayer);
        let layers = app.scene.layers().len();
        let Some(id) = app.rows.active else { panic!("no active layer") };
        app.handle(Intent::StartRename(id));
        for _ in 0..2 {
            let _ = frame(&ctx, &mut app, input());
        }
        assert!(ctx.text_edit_focused(), "the rename field has focus");
        let mut i = input();
        i.events.push(egui::Event::Text("x".into()));
        let _ = frame(&ctx, &mut app, i);
        let _ = frame(&ctx, &mut app, ctrl(Key::Z));
        let _ = frame(&ctx, &mut app, input());
        assert_eq!(app.scene.layers().len(), layers, "Ctrl+Z while typing must not undo the new layer");
        assert!(app.renaming.as_ref().is_some_and(|(r, _)| *r == id), "the rename stays open");
        // Control: with no text field focused, Ctrl+Z undoes the scene.
        press(&ctx, &mut app, Key::Escape);
        assert!(app.renaming.is_none() && !ctx.text_edit_focused());
        let _ = frame(&ctx, &mut app, ctrl(Key::Z));
        assert_eq!(app.scene.layers().len(), layers - 1, "Ctrl+Z undoes the new layer");
    }

    #[test]
    fn pen_pressure_is_not_offered_while_the_canvas_ignores_it() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        let name = Msg::PenPressure.text(Lang::En);
        for tool in [ToolId::Pencil, ToolId::Eraser] {
            app.tools.activate(tool);
            let _ = frame(&ctx, &mut app, input());
            let full = frame(&ctx, &mut app, input());
            let Some(update) = full.platform_output.accesskit_update.as_ref() else {
                panic!("no accessibility tree");
            };
            let Some((_, node)) = update
                .nodes
                .iter()
                .find(|(_, n)| n.role() == egui::Role::CheckBox && accessible_name(update, n) == name)
            else {
                panic!("{tool:?}: {name} is not shown");
            };
            assert!(node.is_disabled(), "{tool:?}: {name} must not be offered");
            assert_ne!(
                node.toggled(),
                Some(egui::accesskit::Toggled::True),
                "{tool:?}: {name} must not claim to be on"
            );
        }
    }

    fn ground_line(app: &ShellApp) -> nc_ui_model::selection::Target {
        nc_ui_model::selection::eligible(&app.scene, app.transport.frame)
            .find(|(_, s)| s.points == [[-900.0, 252.0], [900.0, 252.0]])
            .map(|(k, _)| k)
            .expect("ground line")
    }

    fn stroke_of(app: &ShellApp, target: nc_ui_model::selection::Target) -> nc_ui_model::scene::StoredStroke {
        app.scene
            .layer(target.0)
            .and_then(|l| l.drawings.get(&target.1)?.iter().find(|s| s.id == target.2))
            .cloned()
            .expect("stroke")
    }

    fn undo_depth(app: &mut ShellApp) -> usize {
        let mut n = 0;
        while app.scene.undo() {
            n += 1;
        }
        for _ in 0..n {
            app.scene.redo();
        }
        n
    }

    fn double_click(ctx: &egui::Context, app: &mut ShellApp, at: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![button(true)],
            vec![button(false)],
            vec![button(true)],
            vec![button(false)],
            vec![],
        ] {
            let mut i = input();
            i.events = events;
            let _ = frame(ctx, app, i);
        }
    }

    /// Centres the view on a scene point, keeping zoom and rotation.
    fn look_at(app: &mut ShellApp, p: [f32; 2]) {
        app.canvas.pan = egui::Vec2::ZERO;
        let origin = app.canvas.to_screen(egui::Pos2::ZERO, [0.0, 0.0]);
        app.canvas.pan = origin - app.canvas.to_screen(egui::Pos2::ZERO, p);
    }

    #[test]
    fn point_edit_bends_adds_moves_and_deletes_points_one_undo_step_at_a_time() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::ContourEdit);
        let center = canvas_rect(&mut app, &ctx).center();
        look_at(&mut app, [0.0, 252.0]);
        let ground = ground_line(&app);
        let mid = app.canvas.to_screen(center, [0.0, 252.0]);
        assert_eq!(mid, center);

        click(&ctx, &mut app, mid);
        assert!(app.canvas.points.shown().contains(&ground), "a click shows the line's points");
        assert!(!app.scene.can_undo(), "showing points is not an edit");

        drag(&ctx, &mut app, mid, mid + egui::vec2(0.0, -40.0));
        let bent = stroke_of(&app, ground);
        let path = bent.path.clone().expect("edited path");
        assert_eq!(path.nodes.len(), 2, "bending adds no anchors");
        assert_eq!(path.nodes[0].anchor, [-900.0, 252.0]);
        assert_eq!(path.nodes[1].anchor, [900.0, 252.0]);
        let grabbed = app.canvas.to_scene(center, mid + egui::vec2(0.0, -40.0));
        let reach = bent
            .points
            .iter()
            .map(|p| (p[0] - grabbed[0]).hypot(p[1] - grabbed[1]))
            .fold(f32::INFINITY, f32::min);
        assert!(reach * app.canvas.zoom < 3.0, "the line follows the pointer, {reach}");
        assert_eq!(undo_depth(&mut app), 1);
        app.handle(Intent::Undo);
        assert_eq!(stroke_of(&app, ground).points.len(), 2);

        double_click(&ctx, &mut app, mid);
        let added = stroke_of(&app, ground).path.expect("path");
        assert_eq!(added.nodes.len(), 3);
        assert!((added.nodes[1].anchor[0]).abs() < 2.0 / app.canvas.zoom);
        assert_eq!(app.canvas.points.selected().iter().copied().collect::<Vec<_>>(), [(ground, 1)]);

        drag(&ctx, &mut app, mid, mid + egui::vec2(0.0, 60.0));
        let moved = stroke_of(&app, ground).path.expect("path");
        assert!((moved.nodes[1].anchor[1] - (252.0 + 60.0 / app.canvas.zoom)).abs() < 1.0);
        assert_eq!(moved.nodes[0].anchor, [-900.0, 252.0]);

        press(&ctx, &mut app, Key::Delete);
        let deleted = stroke_of(&app, ground);
        assert_eq!(deleted.points, [[-900.0, 252.0], [900.0, 252.0]]);
        assert_eq!(app.canvas.points.selected_count(), 0);
        assert_eq!(undo_depth(&mut app), 3, "add, move and delete are separate steps");

        press(&ctx, &mut app, Key::Escape);
        assert!(app.canvas.points.shown().is_empty());
        app.handle(Intent::SetTool(ToolId::Pencil));
        app.handle(Intent::Undo);
        assert_eq!(stroke_of(&app, ground).path.expect("path").nodes.len(), 3);
    }

    #[test]
    fn point_edit_rectangle_keys_and_locked_layers() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::ContourEdit);
        app.tools.settings.point_edit.mode = nc_ui_model::tools::SelectionMode::Rectangle;
        let center = canvas_rect(&mut app, &ctx).center();
        app.canvas.rotation = 0.4;
        look_at(&mut app, [-900.0, 252.0]);
        let ground = ground_line(&app);
        let to = |app: &ShellApp, p| app.canvas.to_screen(center, p);
        let (a, b) = (to(&app, [-960.0, 215.0]), to(&app, [-860.0, 290.0]));
        // In a rotated view the box is drawn on screen, not in scene axes.
        let (a, b) = (a.min(b), a.max(b));
        drag(&ctx, &mut app, a, b);
        assert_eq!(app.canvas.points.selected().iter().copied().collect::<Vec<_>>(), [(ground, 0)]);
        assert!(!app.scene.can_undo());

        let mut all = key(Key::A, true);
        if let egui::Event::Key { modifiers, .. } = &mut all {
            *modifiers = Modifiers::COMMAND;
        }
        let mut i = input();
        i.events = vec![egui::Event::ModifiersChanged(Modifiers::COMMAND), all];
        let _ = frame(&ctx, &mut app, i);
        let mut i = input();
        i.events = vec![egui::Event::ModifiersChanged(Modifiers::NONE)];
        let _ = frame(&ctx, &mut app, i);
        assert_eq!(app.canvas.points.selected_count(), 2);
        let pan = app.canvas.pan;
        press(&ctx, &mut app, Key::ArrowRight);
        assert_eq!(app.canvas.pan, pan, "arrows move points instead of panning");
        let nudged = stroke_of(&app, ground).stroke.points;
        let (s, c) = (-0.4f32).sin_cos();
        for (p, q) in nudged.iter().zip([[-900.0, 252.0], [900.0, 252.0]]) {
            assert!((p[0] - q[0] - c).abs() < 1e-3 && (p[1] - q[1] - s).abs() < 1e-3, "{p:?}");
        }

        app.handle(Intent::Scene(SceneCommand::SetLocked(ground.0, true)));
        let _ = frame(&ctx, &mut app, input());
        assert_eq!(app.canvas.points.selected_count(), 0, "locked points are dropped");
        let before = stroke_of(&app, ground);
        let on_line = to(&app, nudged[0]) + (to(&app, nudged[1]) - to(&app, nudged[0])) * 0.02;
        click(&ctx, &mut app, on_line);
        drag(&ctx, &mut app, on_line, on_line + egui::vec2(0.0, 30.0));
        press(&ctx, &mut app, Key::Delete);
        assert_eq!(stroke_of(&app, ground), before);
        assert!(!app.canvas.points.shown().contains(&ground));
    }

    #[test]
    fn point_edit_lasso_then_smooth_strokes_simplifies_in_one_step() {
        let ctx = ctx_with_fonts();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::ContourEdit);
        let center = canvas_rect(&mut app, &ctx).center();
        look_at(&mut app, [620.0, -300.0]);
        let sun = nc_ui_model::selection::eligible(&app.scene, 0)
            .find(|(_, s)| s.points.len() == 33)
            .map(|(k, _)| k)
            .expect("sun");
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let ring: Vec<_> = (0..=48)
            .map(|i| {
                let a = i as f32 / 48.0 * std::f32::consts::TAU;
                app.canvas.to_screen(center, [620.0 + 110.0 * a.cos(), -300.0 + 110.0 * a.sin()])
            })
            .collect();
        let mut steps = vec![vec![egui::Event::PointerMoved(ring[0])], vec![button(ring[0], true)]];
        steps.extend(ring.iter().map(|&p| vec![egui::Event::PointerMoved(p)]));
        steps.push(vec![button(ring[0], false)]);
        for events in steps {
            let mut i = input();
            i.events = events;
            let _ = frame(&ctx, &mut app, i);
        }
        assert_eq!(app.canvas.points.selected_count(), 32, "every sun point, and nothing else");

        let tree = frame(&ctx, &mut app, input()).platform_output.accesskit_update.expect("tree");
        let b = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == egui::Role::Button && accessible_name(&tree, n) == "Smooth strokes")
            .and_then(|(_, n)| n.bounds())
            .expect("Smooth strokes button");
        click(&ctx, &mut app, egui::pos2(b.x0.midpoint(b.x1) as f32, b.y0.midpoint(b.y1) as f32));
        let smooth = stroke_of(&app, sun).path.expect("smoothed");
        assert!(smooth.closed);
        assert!((3..32).contains(&smooth.nodes.len()), "{} anchors", smooth.nodes.len());
        assert!(smooth.nodes.iter().all(|n| n.handle_in != n.anchor));
        assert_eq!(undo_depth(&mut app), 1);
        app.handle(Intent::Undo);
        assert_eq!(stroke_of(&app, sun).points.len(), 33);
    }

    /// Screen centre of the first accessible node with `role` whose name starts with `name`.
    fn control(ctx: &egui::Context, app: &mut ShellApp, role: egui::Role, name: &str) -> egui::Pos2 {
        let tree = frame(ctx, app, input()).platform_output.accesskit_update.expect("tree");
        let b = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == role && accessible_name(&tree, n).starts_with(name))
            .and_then(|(_, n)| n.bounds())
            .unwrap_or_else(|| panic!("no {role:?} named {name}"));
        egui::pos2(b.x0.midpoint(b.x1) as f32, b.y0.midpoint(b.y1) as f32)
    }

    fn type_into(ctx: &egui::Context, app: &mut ShellApp, name: &str, text: &str) {
        // Reach the field from the keyboard, as a keyboard user would.
        let _ = tab_to(app, ctx, name);
        assert!(ctx.text_edit_focused(), "{name} takes focus");
        let mut all = key(Key::A, true);
        if let egui::Event::Key { modifiers, .. } = &mut all {
            *modifiers = Modifiers::COMMAND;
        }
        let mut i = input();
        i.events = vec![all, egui::Event::Text(text.into())];
        let _ = frame(ctx, app, i);
        press(ctx, app, Key::Enter);
    }

    #[test]
    fn point_edit_steps_through_points_and_edits_them_from_fields() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::ContourEdit);
        let center = canvas_rect(&mut app, &ctx).center();
        look_at(&mut app, [0.0, 252.0]);
        let ground = ground_line(&app);
        let mid = app.canvas.to_screen(center, [0.0, 252.0]);
        click(&ctx, &mut app, mid);
        let selected = |app: &ShellApp| app.canvas.points.selected().iter().copied().collect::<Vec<_>>();

        let next = control(&ctx, &mut app, egui::Role::Button, "Next point");
        click(&ctx, &mut app, next);
        assert_eq!(selected(&app), [(ground, 0)]);
        let previous = control(&ctx, &mut app, egui::Role::Button, "Previous point");
        click(&ctx, &mut app, previous);
        assert_eq!(selected(&app), [(ground, 1)], "stepping wraps around the line");
        assert!(!app.scene.can_undo());

        type_into(&ctx, &mut app, "Point Y (px)", "300");
        let node = |app: &ShellApp| stroke_of(app, ground).path.expect("path").nodes[1];
        assert_eq!(node(&app).anchor, [900.0, 300.0]);
        assert_eq!(undo_depth(&mut app), 1);

        type_into(&ctx, &mut app, "Outgoing handle X (px)", "abc");
        assert_eq!(app.status, Msg::PointEditInvalidValue);
        assert_eq!(undo_depth(&mut app), 1, "an invalid number changes nothing");

        type_into(&ctx, &mut app, "Incoming handle X (px)", "850");
        assert_eq!(node(&app).handle_in, [850.0, 300.0]);
        assert_eq!(node(&app).handle_out, [900.0, 300.0], "a missing opposite handle stays missing");
        assert_eq!(undo_depth(&mut app), 2);
        assert_eq!(selected(&app), [(ground, 1)]);
    }

    /// Role, accessible name, disabled, value and live setting.
    type A11yNode = (egui::Role, String, bool, Option<String>, Option<egui::accesskit::Live>);

    #[test]
    fn point_edit_controls_expose_names_states_values_and_announcements() {
        let ctx = ctx_with_fonts();
        ctx.enable_accesskit();
        let mut app = ShellApp::new(&ctx, options());
        app.tools.activate(ToolId::ContourEdit);
        let center = canvas_rect(&mut app, &ctx).center();
        look_at(&mut app, [0.0, 252.0]);
        let buttons = [
            "Smooth strokes",
            "Add points",
            "Apply curve type",
            "Delete points",
            "Previous point",
            "Next point",
        ];
        let fields = [
            "Point X (px)",
            "Point Y (px)",
            "Incoming handle X (px)",
            "Incoming handle Y (px)",
            "Outgoing handle X (px)",
            "Outgoing handle Y (px)",
        ];
        // (role, name, disabled, value, live)
        let tree = |app: &mut ShellApp| {
            let update = frame(&ctx, app, input()).platform_output.accesskit_update.expect("tree");
            update
                .nodes
                .iter()
                .map(|(_, n)| {
                    (
                        n.role(),
                        accessible_name(&update, n),
                        n.is_disabled(),
                        n.value().map(str::to_owned),
                        n.live(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let find = |nodes: &[A11yNode], role, name: &str| {
            nodes
                .iter()
                .find(|n| n.0 == role && n.1 == name)
                .cloned()
                .unwrap_or_else(|| panic!("no {role:?} named {name}"))
        };

        let idle = tree(&mut app);
        for name in buttons {
            assert!(find(&idle, egui::Role::Button, name).2, "{name} is offered with nothing shown");
        }
        for name in fields {
            assert!(find(&idle, egui::Role::TextInput, name).2, "{name} is editable with no point");
        }
        for name in ["Lasso", "Rectangle"] {
            assert!(
                idle.iter().any(|n| n.1 == name || n.3.as_deref() == Some(name)),
                "{name} mode is announced"
            );
        }
        // Labels carry their text as the node value.
        let summary = idle
            .iter()
            .find(|n| n.0 == egui::Role::Label && n.3.as_deref() == Some("Selected points 0"))
            .expect("summary");
        assert_eq!(summary.4, Some(egui::accesskit::Live::Polite), "selection changes are announced");

        let mid = app.canvas.to_screen(center, [0.0, 252.0]);
        click(&ctx, &mut app, mid);
        let next = control(&ctx, &mut app, egui::Role::Button, "Next point");
        click(&ctx, &mut app, next);
        let one = tree(&mut app);
        for name in [
            "Smooth strokes",
            "Apply curve type",
            "Delete points",
            "Previous point",
            "Next point",
        ] {
            assert!(!find(&one, egui::Role::Button, name).2, "{name} is available for one point");
        }
        assert!(find(&one, egui::Role::Button, "Add points").2, "Add points needs two neighbours");
        assert_eq!(find(&one, egui::Role::TextInput, "Point X (px)").3.as_deref(), Some("-900"));
        assert_eq!(find(&one, egui::Role::TextInput, "Point Y (px)").3.as_deref(), Some("252"));
        assert!(fields.iter().all(|name| !find(&one, egui::Role::TextInput, name).2));
        assert!(one.iter().any(|n| n.3.as_deref() == Some("Selected points 1")));
        assert!(
            one.iter().any(|n| n.0 == egui::Role::Canvas && n.1.ends_with("Selected points 1")),
            "the canvas name carries the point count"
        );
        assert!(one.iter().any(|n| n.0 == egui::Role::CheckBox && n.1 == "Ground line · Stroke 1"));
    }

    #[test]
    fn launch_options_reject_unknown_values() {
        let bad = [vec!["--theme", "neon"], vec!["--size", "big"], vec!["--frame"], vec!["--wat"]];
        for args in bad {
            assert!(LaunchOptions::from_args(args.into_iter().map(String::from)).is_err());
        }
    }
}
