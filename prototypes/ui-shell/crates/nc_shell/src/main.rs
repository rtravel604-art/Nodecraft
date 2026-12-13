//! Nodecraft native UI prototype (egui).
//!
//! PROTOTYPE ONLY. Demonstrates the proposed workspace, docking, tools,
//! tool properties, layers/timeline synchronisation and theming. It does not
//! open, edit or save real Nodecraft documents.

#![forbid(unsafe_code)]

mod a11y;
mod app;
mod canvas;
mod dock;
mod fonts;
mod icons;
mod layers;
mod style;
mod timeline;
mod tool_props;
mod toolbars;

use std::process::ExitCode;

use eframe::egui;

fn main() -> ExitCode {
    let options = match app::LaunchOptions::from_args(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("{msg}");
            eprintln!("{}", app::LaunchOptions::USAGE);
            return ExitCode::from(2);
        }
    };
    let fonts = match fonts::load_system_fonts() {
        Ok(f) => f,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(1);
        }
    };
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(options.window_title())
            .with_inner_size([options.size[0], options.size[1]])
            .with_min_inner_size([960.0, 600.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let result = eframe::run_native(
        "nodecraft-ui-prototype",
        native,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(app::ShellApp::new(&cc.egui_ctx, options)))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("The prototype window could not be started: {e}");
            ExitCode::from(1)
        }
    }
}
