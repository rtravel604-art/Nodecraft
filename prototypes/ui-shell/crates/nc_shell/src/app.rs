//! Application shell: fixed regions, menus, shortcuts, intents and the dock host.

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, RichText, Ui};
use egui_dock::{DockArea, TabViewer};
use nc_theme::{Theme, ThemeKind};
use nc_ui_model::i18n::{Lang, Msg};
use nc_ui_model::scene::{DrawingId, LayerId, PrototypeScene, SceneCommand, SceneError, Stroke};
use nc_ui_model::timeline::{RowsView, Transport};
use nc_ui_model::tools::{ToolId, ToolState, tool_for_shortcut};
use nc_ui_model::workspace::{PanelId, WorkspaceKind};

use crate::canvas::CanvasView;
use crate::dock::{Slot, WorkspaceManager};
use crate::style::{self, c};

/// Requests from panels. Document changes are always `Scene` commands.
#[derive(Clone, Debug)]
pub enum Intent {
    Scene(SceneCommand),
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
            PanelId::ToolProps => crate::tool_props::ui(ui, &mut self.ctx),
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
        // The canvas is required in every workspace that shows it.
        *tab != PanelId::Canvas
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
    layer_counter: u32,
    applied_theme: Option<ThemeKind>,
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
            layer_counter: 3,
            applied_theme: None,
        };
        app.apply_theme(ctx);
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

    fn report(&mut self, result: Result<nc_ui_model::scene::Outcome, SceneError>, ok: Msg) {
        self.status = match result {
            Ok(_) => ok,
            Err(SceneError::LastLayer) => Msg::StatusCannotDeleteLast,
            Err(SceneError::EmptyName) => Msg::StatusEmptyName,
            Err(SceneError::LayerLocked) => Msg::StatusLayerLocked,
            Err(SceneError::InvalidStroke) => Msg::StatusInvalidStroke,
            Err(_) => self.status,
        };
    }

    fn handle(&mut self, intent: Intent) {
        let prev_index = self.active_index();
        match intent {
            Intent::Scene(cmd) => {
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
        }
        self.rows.reconcile(&self.scene, prev_index);
        self.transport.reconcile_selection(&self.scene);
    }

    fn shortcuts(&mut self, ctx: &egui::Context, intents: &mut Vec<Intent>) {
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
        // Single-key shortcuts only when no text field has focus.
        if ctx.text_edit_focused() {
            return;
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
        ctx.input_mut(|i| {
            // Space toggles playback on release, and only if it was not held
            // as the canvas pan modifier. The press is consumed so it does not
            // also activate a focused button.
            let _ = i.consume_key(Modifiers::NONE, Key::Space);
            let released = i
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { key: Key::Space, pressed: false, modifiers, .. } if modifiers.is_none()));
            if released && !self.canvas.take_space_pan() {
                self.transport.toggle_play();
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
                if ui
                    .add_enabled(self.scene.can_undo(), egui::Button::new(t(Msg::Undo)).shortcut_text("Ctrl+Z"))
                    .clicked()
                {
                    intents.push(Intent::Undo);
                }
                if ui
                    .add_enabled(self.scene.can_redo(), egui::Button::new(t(Msg::Redo)).shortcut_text("Ctrl+Shift+Z"))
                    .clicked()
                {
                    intents.push(Intent::Redo);
                }
            });
            ui.menu_button(t(Msg::MenuView), |ui| {
                if ui.button(t(Msg::ResetView)).clicked() {
                    self.canvas.reset();
                }
                if ui.button(t(Msg::FitCamera)).clicked() {
                    self.canvas.request_fit();
                }
                ui.separator();
                let label = match self.theme.kind {
                    ThemeKind::Dark => t(Msg::ThemeLight),
                    ThemeKind::Light => t(Msg::ThemeDark),
                };
                if ui.button(format!("{}: {label}", t(Msg::Theme))).clicked() {
                    self.theme = Theme::new(self.theme.kind.toggled());
                }
            });
            ui.menu_button(t(Msg::MenuLayer), |ui| {
                if ui
                    .add(egui::Button::new(t(Msg::NewVectorLayer)).shortcut_text("Ctrl+Shift+N"))
                    .clicked()
                {
                    intents.push(Intent::NewLayer);
                }
                if ui.button(t(Msg::DuplicateLayer)).clicked() {
                    intents.push(Intent::DuplicateActive);
                }
                if ui.add(egui::Button::new(t(Msg::RenameLayer)).shortcut_text("F2")).clicked()
                    && let Some(id) = self.rows.active
                {
                    intents.push(Intent::StartRename(id));
                }
                if ui.button(t(Msg::MoveLayerUp)).clicked() {
                    intents.push(Intent::MoveActive(-1));
                }
                if ui.button(t(Msg::MoveLayerDown)).clicked() {
                    intents.push(Intent::MoveActive(1));
                }
                ui.separator();
                if ui
                    .add_enabled(self.scene.layers().len() > 1, egui::Button::new(t(Msg::DeleteLayer)))
                    .clicked()
                {
                    intents.push(Intent::DeleteActive);
                }
            });
            ui.menu_button(t(Msg::MenuWindow), |ui| {
                ui.label(RichText::new(t(Msg::Workspace)).small());
                self.workspace_choices(ui);
                ui.separator();
                if ui.button(t(Msg::SaveWorkspaceAs)).clicked() {
                    self.save_dialog = Some(String::new());
                }
                if ui.button(t(Msg::ResetWorkspace)).clicked() && self.workspaces.reset_current() {
                    self.status = Msg::StatusLayoutRepaired;
                }
                ui.separator();
                ui.menu_button(t(Msg::Panels), |ui| {
                    for p in PanelId::ALL {
                        let mut open = self.workspaces.is_open(p);
                        if ui.checkbox(&mut open, p.title().text(lang)).changed() {
                            self.workspaces.toggle_panel(p);
                        }
                    }
                });
            });
            ui.menu_button(t(Msg::MenuHelp), |ui| {
                if ui.button(t(Msg::About)).clicked() {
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
            }
        }
        let mut chosen = None;
        for (i, custom) in self.workspaces.customs.iter().enumerate() {
            let on = self.workspaces.current == Slot::Custom(i);
            if ui.selectable_label(on, custom.name.as_str()).clicked() {
                chosen = Some(i);
            }
        }
        if let Some(i) = chosen {
            self.workspaces.current = Slot::Custom(i);
        }
    }

    fn status_bar(&self, ui: &mut Ui) {
        let col = &self.theme.colors;
        ui.horizontal(|ui| {
            let status = self.t(self.status);
            ui.label(status);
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
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(self.t(Msg::PrototypeNotice)).small().color(c(col.text_muted)));
            });
        });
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
                match self.workspaces.save_current_as(&name) {
                    Ok(repaired) => {
                        self.status = if repaired {
                            Msg::StatusLayoutRepaired
                        } else {
                            Msg::StatusWorkspaceSaved
                        };
                        close = true;
                    }
                    Err(()) => self.status = Msg::StatusEmptyName,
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

        let workspace_list = self.workspace_list();
        let current_workspace = self.workspaces.current.clone();
        let mut viewer = Viewer {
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
                workspace_list,
                current_workspace,
            },
        };
        egui::CentralPanel::no_frame().show(ui, |ui| {
            if let Some(dock) = self.workspaces.current_mut() {
                DockArea::new(dock)
                    .id(egui::Id::unique("nc_dock"))
                    .style(dock_style)
                    .show_leaf_close_all_buttons(false)
                    .show_leaf_collapse_buttons(true)
                    .show_inside(ui, &mut viewer);
            }
        });

        self.dialogs(&ctx);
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
                let a = i as f32 / 32.0 * std::f32::consts::TAU;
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
                    let a = i as f32 / 36.0 * std::f32::consts::TAU;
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

    #[test]
    fn launch_options_reject_unknown_values() {
        let bad = [vec!["--theme", "neon"], vec!["--size", "big"], vec!["--frame"], vec!["--wat"]];
        for args in bad {
            assert!(LaunchOptions::from_args(args.into_iter().map(String::from)).is_err());
        }
    }
}
