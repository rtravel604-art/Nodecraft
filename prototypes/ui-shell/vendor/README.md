# Vendored egui crates (temporary)

PROTOTYPE ONLY. These are copies of two crates.io packages with changed manifests. They let the prototype build without Wayland protocol bindings or EGL bindings while keeping AccessKit. This is option D, route 2, in [ADR 0003](../../../docs/adr/0003-native-ui-toolkit.md). The maintainer approved this route on 2026-12-13 ([decision on issue #10](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072), gate G4), on these conditions: the copies keep their copyright notices and licence texts, `ATTRIBUTION.md` records their source and upstream revision, each changed file carries a change notice, and the copies are removed once an egui release makes the same changes. The approval does not cover native Wayland support.

## What is here

| Directory | Package | crates.io archive SHA-256 | Upstream revision |
|---|---|---|---|
| `egui-winit-0.38.0` | [egui-winit 0.38.0](https://crates.io/crates/egui-winit/0.38.0) | `716ad746afba4b2d6ce5983692f33289f0b2d262fcf9a6ba08f10a420c0aa8bf` | [emilk/egui `21a8dcf42b84`](https://github.com/emilk/egui/tree/21a8dcf42b84f2e8cbdcfd8b2b414488535d0d67/crates/egui-winit) |
| `eframe-0.38.0` | [eframe 0.38.0](https://crates.io/crates/eframe/0.38.0) | `3b97e2e4b2c3b6322927d71869d13046eccaf0e7c8dd6f41da503a4d5aca5278` | [emilk/egui `21a8dcf42b84`](https://github.com/emilk/egui/tree/21a8dcf42b84f2e8cbdcfd8b2b414488535d0d67/crates/eframe) |

Each archive matched the checksum in the prototype's `Cargo.lock` before the patch. The upstream revision is the one recorded in each archive's `.cargo_vcs_info.json`.

Licence: `MIT OR Apache-2.0` (MIT selected). Copyright (c) 2018-2021 Emil Ernerfeldt. The archives contain no licence files, so the texts from the upstream revision are kept here as [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE), unchanged. They are also in [`licenses/prototype/texts`](../../../licenses/prototype/TEXTS.md).

## What changed

Only the two `Cargo.toml` files. Each has a change notice at the top. No Rust source was changed.

| Crate | Change | Effect |
|---|---|---|
| egui-winit | `accesskit_winit` is used without its default features, keeping `accesskit_unix`, `async-io` and `rwh_06` | accesskit_winit no longer turns on winit's `wayland` feature |
| egui-winit | `smithay-clipboard` moves from the `clipboard` feature to the `wayland` feature | The X11 clipboard (arboard) stays; the Wayland clipboard is built only with `wayland` |
| eframe | glutin and glutin-winit no longer enable `egl` unconditionally; `glutin-winit?/egl` moves under `wayland` | Windows uses WGL and Linux uses GLX; no EGL bindings are built |

The prototype workspace also turns off eframe's `wayland` feature and points Cargo at these copies with `[patch.crates-io]` in [`../Cargo.toml`](../Cargo.toml).

Two kinds of file are left out, neither of which is used to build the prototype:
- eframe's `src/web/`, which is compiled only for WebAssembly (`#[cfg(target_arch = "wasm32")]`). It contained a developer's local file path in a code comment and a test string.
- Each `Cargo.toml.orig`, the upstream manifest before crates.io normalised it. The repository ignores `*.orig` files. The same manifests are at the upstream revision linked above.

Every other file is byte-identical to the archive, including eframe's default window icon, `eframe-0.38.0/data/icon.png` (a 512 x 512 PNG with no text or EXIF metadata), which eframe compiles in.

## Effect on the prototype

- **Linux:** X11 only. On a Wayland desktop the prototype runs through XWayland. Desktops without XWayland cannot start it. Native Wayland support is a later decision (ADR 0003, L1 and L2).
- **Windows and macOS:** no change in behaviour. Windows no longer builds EGL bindings.
- **Accessibility:** unchanged; AccessKit is still built on every platform.

A test in `nc_shell` (`the_lockfile_has_no_wayland_bindings`) fails if any Wayland or Smithay package returns to `Cargo.lock`. EGL bindings stay in `Cargo.lock` because glutin requires them on Android, so they are checked per target instead:

```sh
cargo tree --locked -i glutin_egl_sys --target x86_64-pc-windows-msvc
cargo tree --locked -i glutin_egl_sys --target x86_64-unknown-linux-gnu
```

Both should print nothing.

## Checking the copies

Download each archive from `https://static.crates.io/crates/<name>/<name>-0.38.0.crate`, check its SHA-256 against the table above, unpack it, and compare it with the directory here. The only differences should be `Cargo.toml` and the omitted files above.

## Removal

Delete this directory and the `[patch.crates-io]` section when an egui release makes the same manifest changes, then restore eframe's `wayland` feature only if native Wayland support has been approved.
