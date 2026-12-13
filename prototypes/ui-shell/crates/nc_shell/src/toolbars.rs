//! Dockable toolbars: the main toolbar and the tool strip.
//!
//! Both are ordinary dock panels, so they can be dragged to any edge, tabbed,
//! floated or closed and reopened from Window ▸ Panels. Each picks a
//! horizontal or vertical arrangement from the shape of the space it is given.

use eframe::egui::{self, RichText, Ui};
use nc_theme::ThemeKind;
use nc_ui_model::i18n::Msg;
use nc_ui_model::tools::{TOOLS, ToolId};

use crate::app::{Intent, PanelCtx};
use crate::icons::{ButtonState, Icon, icon_button};
use crate::style::c;

/// True when the panel is taller than it is wide (docked at a side).
fn is_vertical(ui: &Ui) -> bool {
    ui.available_height() > ui.available_width()
}

fn arranged(ui: &mut Ui, vertical: bool, add: impl FnOnce(&mut Ui)) {
    if vertical {
        ui.vertical_centered(add);
    } else {
        ui.horizontal_wrapped(add);
    }
}

fn tool_icon(id: ToolId) -> Icon {
    match id {
        ToolId::Select => Icon::Select,
        ToolId::Pencil => Icon::Pencil,
        ToolId::Eraser => Icon::Eraser,
        ToolId::Paint => Icon::Paint,
        ToolId::ContourEdit => Icon::PointEdit,
    }
}

pub fn tool_strip(ui: &mut Ui, ctx: &mut PanelCtx<'_>) {
    let theme = *ctx.theme;
    let vertical = is_vertical(ui);
    ui.add_space(theme.sizes.space_2);
    arranged(ui, vertical, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(theme.sizes.space_1, theme.sizes.space_1);
        for d in TOOLS {
            let label = d.label.text(ctx.lang);
            let tip = format!("{label} ({})\n{}", d.shortcut, d.help.text(ctx.lang));
            let on = ctx.tools.active == d.id;
            let state = ButtonState {
                toggled: Some(on),
                enabled: true,
            };
            if icon_button(ui, &theme, tool_icon(d.id), label, &tip, theme.sizes.tool, state).clicked() {
                ctx.intents.push(Intent::SetTool(d.id));
            }
        }
    });
}

pub fn main_toolbar(ui: &mut Ui, ctx: &mut PanelCtx<'_>) {
    let theme = *ctx.theme;
    let lang = ctx.lang;
    let t = |m: Msg| m.text(lang);
    let size = theme.sizes.control + 6.0;
    let vertical = is_vertical(ui);
    let disabled = ButtonState {
        toggled: None,
        enabled: false,
    };
    arranged(ui, vertical, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(theme.sizes.space_2, theme.sizes.space_2);
        for (icon, m) in [(Icon::New, Msg::New), (Icon::Open, Msg::Open), (Icon::Save, Msg::Save)] {
            let tip = format!("{} — {}", t(m), t(Msg::NotInPrototype));
            icon_button(ui, &theme, icon, t(m), &tip, size, disabled);
        }
        ui.separator();
        let undo_state = ButtonState {
            toggled: None,
            enabled: ctx.scene.can_undo(),
        };
        if icon_button(
            ui,
            &theme,
            Icon::Undo,
            t(Msg::Undo),
            &format!("{} (Ctrl+Z)", t(Msg::Undo)),
            size,
            undo_state,
        )
        .clicked()
        {
            ctx.intents.push(Intent::Undo);
        }
        let redo_state = ButtonState {
            toggled: None,
            enabled: ctx.scene.can_redo(),
        };
        if icon_button(
            ui,
            &theme,
            Icon::Redo,
            t(Msg::Redo),
            &format!("{} (Ctrl+Shift+Z)", t(Msg::Redo)),
            size,
            redo_state,
        )
        .clicked()
        {
            ctx.intents.push(Intent::Redo);
        }
        ui.separator();
        if !vertical {
            ui.label(t(Msg::Workspace));
        }
        let current = ctx
            .workspace_list
            .iter()
            .find(|(slot, _)| *slot == ctx.current_workspace)
            .map(|(_, n)| n.clone())
            .unwrap_or_default();
        egui::ComboBox::from_id_salt("workspace_selector")
            .selected_text(current)
            .width(if vertical { ui.available_width().max(60.0) } else { 150.0 })
            .show_ui(ui, |ui| {
                for (slot, name) in &ctx.workspace_list {
                    if ui.selectable_label(*slot == ctx.current_workspace, name.as_str()).clicked() {
                        ctx.intents.push(Intent::SwitchWorkspace(slot.clone()));
                        // egui closes the list on pointer clicks only.
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text(t(Msg::Workspace));
        ui.separator();
        let (icon, next) = match theme.kind {
            ThemeKind::Dark => (Icon::Sun, Msg::ThemeLight),
            ThemeKind::Light => (Icon::Moon, Msg::ThemeDark),
        };
        let label = format!("{}: {}", t(Msg::Theme), t(next));
        if icon_button(
            ui,
            &theme,
            icon,
            &label,
            &label,
            size,
            ButtonState {
                toggled: None,
                enabled: true,
            },
        )
        .clicked()
        {
            ctx.intents.push(Intent::ToggleTheme);
        }
        let badge = egui::Label::new(
            RichText::new(t(Msg::PrototypeBadge))
                .color(c(theme.colors.prototype_badge))
                .strong(),
        )
        .sense(egui::Sense::hover());
        ui.add(badge).on_hover_text(t(Msg::PrototypeNotice));
    });
}
