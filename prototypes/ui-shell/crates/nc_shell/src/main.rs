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
mod paint;
mod point_edit;
mod select;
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

#[cfg(test)]
mod build_policy_tests {
    /// ADR 0003 option D (gates G2 and G3): no target may build Wayland
    /// protocol bindings or the Smithay toolkit. Cargo.lock lists every package
    /// any target can build, so this catches a feature or dependency update that
    /// brings them back. EGL bindings cannot be checked here: glutin needs them
    /// on Android, so they stay in Cargo.lock; `cargo tree -i glutin_egl_sys`
    /// for each supported target shows they are not built (see README.md).
    #[test]
    fn the_lockfile_has_no_wayland_bindings() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock");
        let lock = std::fs::read_to_string(path).expect("the workspace lockfile is readable");
        let names: Vec<&str> = lock
            .lines()
            .filter_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'))
            .collect();
        assert!(names.contains(&"eframe"), "not a Cargo.lock for this workspace");
        let banned: Vec<&str> = names
            .into_iter()
            .filter(|n| n.starts_with("wayland-") || n.starts_with("smithay-"))
            .collect();
        assert!(banned.is_empty(), "Cargo.lock lists {banned:?}");
    }
}
