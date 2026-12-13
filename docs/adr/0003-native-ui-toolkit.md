# ADR 0003: Native UI toolkit and dependency licences

Status: Accepted for the toolkit, the root licence policy and route 2 for option D only (see item 6)
Date: 2026-12-12
Decision: 2026-12-13, [maintainer decision in issue #10](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7667688005)
Option D route: 2026-12-13, [maintainer decision in issue #10](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072) (G4)
Review updated: 2026-12-13 (second review; option D route, its evidence, a Windows 11 run and the Windows G3 checks recorded)

## Context

R-009 needs a native Rust UI toolkit. The [framework evaluation](../ui-framework-evaluation.md) compares the candidates. This decision is tracked in issue #10. The experimental prototype (issue #9) uses egui and eframe 0.38.0 and egui_dock 0.23.0; from `4b765ef` it builds eframe and egui-winit from vendored copies (route 2 for option D).

Three rules constrain the decision:

- **AGENTS.md section 2.5:** "Do not read, copy or link GPL, LGPL or AGPL source." This applies to every build, not only to distributed binaries.
- **AGENTS.md section 3:** an identifier is added to the root `deny.toml` only by a merged ADR. The root allow-list may be narrower than the Craft list, never wider.
- **[Craft licence standard](https://github.com/storytold/craft-contrib/blob/main/standards/licences.md)** (consulted 2026-12-13):
  - "A licence not on it MUST NOT be used until it is added here."
  - Identifiers are added by a Craft amendment (RFC-0000 section 1.2).
  - "A repository SHOULD NOT add an identifier."

The first review of this ADR said that unresolved third-party terms block only binary distribution. That was wrong. Under the three rules above, a package that compiles and links material under LGPL-2.1-or-later, or under an identifier missing from the Craft list, cannot be adopted for development builds either. A package manifest that declares `MIT` does not settle the terms of the files inside the package. This revision corrects the decision accordingly.

## Decision

The [maintainer decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7667688005) accepted item 1, with the desktop integration confined to the shell as in item 5, and the root licence policy in item 4. It chose no route for option D. A [second maintainer decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072) on the same day approved route 2 for option D (G4). G2, G3 and G6 to G10 and questions L1 to L5 remain as described under "Acceptance gates".

1. **Toolkit.** Keep egui 0.38.0 and egui_dock 0.23.0, integrated through eframe 0.38.0 with the Glow renderer. The locked companion versions are:
   - egui-winit, egui_glow, epaint, emath and ecolor 0.38.0;
   - winit 0.30.13 and accesskit_winit 0.34.3;
   - glutin 0.32.3, glow 0.17.0 and arboard 3.7.0.
2. **Required configuration.** Use only a build configuration that:
   - compiles no Wayland protocol bindings, so no wayland-protocols, wayland-protocols-plasma, wayland-protocols-misc or wayland-protocols-wlr;
   - compiles no EGL bindings (glutin_egl_sys);
   - keeps AccessKit on every platform.

   That means X11 with GLX on Linux, WGL on Windows and CGL on macOS. Native Wayland sessions would use XWayland (UNVERIFIED).

   **Published egui 0.38.0 cannot produce this configuration.** Two published manifests force it, and no feature selection in Nodecraft can override Cargo's additive features:
   - egui-winit depends on accesskit_winit with that crate's default features, which turn on `winit/wayland`;
   - eframe's Glow backend always turns on glutin's `egl` feature.

   Option D, through route 2, is the configuration the prototype uses from [PR #12](https://github.com/rtravel604-art/Nodecraft/pull/12) commit `4b765ef`; F14 records its evidence. F8 records the earlier experiment.
3. **Interim status.** Route 2 is approved and in place in [PR #12](https://github.com/rtravel604-art/Nodecraft/pull/12) from `4b765ef`:
   - option A, which the prototype used before `4b765ef`, remains not approvable and must not return;
   - the maintainer recorded the Windows part of G3 as passed on the checks in F16; question L5 stays open;
   - macOS has open legal questions but no confirmed prohibition.
4. **Root licence policy.** The earlier Option D review reported the same requirements. The maintainer explicitly approved these entries on 2026-12-13 ([decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7667688005)). They took effect when this ADR merged (PR #11, `82c578d`):
   - Add `BSD-3-Clause`, `Zlib`, `BSL-1.0`, `ISC` and `Unicode-3.0` to the root allow-list. All five are on the Craft list.
   - Add `[[licenses.clarify]]` entries giving `(MIT OR Apache-2.0) AND BSD-3-Clause` for accesskit, accesskit_consumer, accesskit_atspi_common, accesskit_macos and accesskit_windows.
   - Do not add `BSD-2-Clause`.
   - Do not create a separate allow-list for the prototype.
5. **Architecture boundaries.**
   - Toolkit and windowing crates are dependencies of the shell crate only. In the prototype, `nc_shell` depends on eframe and egui_dock, and `nc_ui_model` and `nc_theme` have no dependencies (checked with `cargo tree`).
   - The prototype is a separate Cargo workspace under `prototypes/`, and production crates do not depend on it.
   - Workspace lints forbid `unsafe` in Nodecraft code. Dependencies' own `unsafe` is outside that rule.
   - Document editing goes through registered commands once R-002 and R-006 provide them.
6. **Scope of approval.** The first approval covers the toolkit in item 1, the shell confinement in item 5 and the root policy in item 4 (G1). Item 2 remains the requirement for code that depends on the toolkit. The [second approval](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072) covers route 2 for option D (G4), on these conditions: the vendored copies keep their copyright notices and licence texts, `ATTRIBUTION.md` records their source and upstream revision, each changed file carries a change notice, and the copies are removed once an egui release makes the same manifest changes.

   Neither approval covers Wayland protocol bindings, EGL bindings, native Wayland support, any licence outside the Craft list, proposing the changes upstream (route 1), or a binary release (AGENTS.md section 2.8).

## Options

| Option | Linux | Windows | macOS | AccessKit | Assessment |
|---|---|---|---|---|---|
| A. Earlier prototype (before `4b765ef`): eframe with `accesskit`, `clipboard`, `glow`, `wayland`, `x11` | Links code generated from 17 LGPL-2.1-or-later definitions (finding F5). Also uses MIT-CMU and HPND-sell-variant material, and Khronos EGL material | Khronos EGL material | Findings F9 and F10 | Yes | Not approvable under AGENTS.md 2.5 and the Craft list |
| B. As A, without eframe `wayland` | Unchanged; accesskit_winit still turns on `winit/wayland` | Unchanged | Unchanged | Yes | Not a remedy (verified in the first review) |
| C. As A, without `accesskit` | Not pursued | | | No | Rejected: it removes accessibility (AGENTS.md section 4) |
| D. As A, without `wayland`, after two manifest changes: egui-winit does not use accesskit_winit's defaults and needs smithay-clipboard only for `wayland`; eframe needs `egl` only for `wayland` | No Wayland protocol crates, no glutin_egl_sys | No glutin_egl_sys | Unchanged | Yes (verified on Linux) | **Adopted for the prototype** through route 2 (approved 2026-12-13). Remove the patch when an egui release has the changes |
| E. wgpu renderer instead of Glow | Still has the AccessKit → Wayland chain | Might avoid EGL; not evaluated | | Yes | Not evaluated; does not solve Linux |
| F. Custom integration without eframe, creating the GL context directly | | | | Yes | Not recommended: glutin context creation and the glow loader require `unsafe` in Nodecraft code, which needs its own ADR |
| G. Accept the material through a Craft amendment and legal review | | | | Yes | Outside this repository's authority. LGPL also needs a maintainer decision under AGENTS.md 2.5 |

For option D, there are three routes, in order of preference:
1. Propose the two manifest changes upstream to egui. Draft diffs against the published 0.38.0 manifests exist, but contacting upstream needs maintainer approval (AGENTS.md section 7). Not approved; upstream has not been contacted.
2. Use a time-limited `[patch.crates-io]` with vendored, manifest-only copies of egui-winit and eframe. The copies must follow the vendored-code rules in AGENTS.md section 3: retained notices, `ATTRIBUTION.md` rows with source and commit, and changed-file notices. Remove the patch when upstream releases. **Approved on 2026-12-13 ([decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072)) and implemented in PR #12 from `4b765ef` (F14).**
3. Wait for an upstream release before merging the prototype. On 2026-12-13 no egui release after 0.38.0 existed on crates.io, and the egui-winit and eframe manifests on egui's `main` branch still had the lines that route 2 changes.

## Findings

### Sources

Each source below was consulted on 2026-12-13.
- **Crate data:** the locked crate archives from static.crates.io (`Cargo.lock` checksums) and crates.io version and dependency metadata (`https://crates.io/api/v1/crates/<name>`).
- **SPDX:** licence-list templates and texts from `https://github.com/spdx/license-list-data` (`template/` and `text/`; list release dated 2026-11-25), for `MIT`, `MIT-Khronos-old`, `MIT-CMU` and `HPND-sell-variant`.
- **Craft:** the licence standard linked in Context.
- **Upstream repositories:** the objc2 licence document and the AccessKit `LICENSE.chromium`, as retained under `licenses/prototype/` with their revisions.

### Established facts

Each fact was checked against the sources above or against the built binary.

- **F1. egui-winit depends on accesskit_winit's default features.** In the published manifests:
  - egui-winit 0.38.0 makes `accesskit_winit` optional with default features;
  - accesskit_winit 0.34.3's default features are `accesskit_unix`, `async-io`, `rwh_06`, `winit/x11` and `winit/wayland`;
  - egui-winit's `clipboard` feature includes `smithay-clipboard` on Linux and the BSDs, whatever the `wayland` feature says.
- **F2. Native Wayland in winit always brings in the KDE protocols.**
  - winit 0.30.13's `wayland` feature always includes `wayland-protocols-plasma` (`client`) and smithay-client-toolkit 0.19.
  - winit 0.31.0-beta.5, through winit-wayland, also depends on wayland-protocols-plasma without making it optional.
  - These are the newest stable releases: eframe, egui-winit and egui_glow 0.38.0; egui_dock 0.23.0; accesskit_winit 0.34.3; winit 0.30.13; wayland-protocols-plasma 0.3.12.
- **F3. Every bundled protocol is generated.** With `client` enabled, wayland-protocols-plasma 0.3.12 generates client code for all 30 of its protocol definitions, and wayland-protocols-misc 0.3.12 for all 4. Neither crate has per-protocol features.
- **F4. Licence headers.** These were read from licence headers only; protocol bodies were not read (AGENTS.md 2.5).

  | Crate | Definitions |
  |---|---|
  | wayland-protocols-plasma 0.3.12 | 17 `LGPL-2.1-or-later`, 10 `MIT-CMU`, 1 `BSD-3-Clause`, 1 `MIT`, 1 with no statement (`fullscreen-shell.xml`) |
  | wayland-protocols-misc 0.3.12 | 1 `LGPL-2.1-or-later` (`server-decoration.xml`), 3 MIT wording |
  | wayland-protocols-wlr 0.3.12 | 6 HPND-style wording, 4 MIT wording |
  | wayland-protocols 0.32.13 | 5 HPND-style wording, 49 MIT wording |

  The `wlr-data-control` notice matches the SPDX `HPND-sell-variant` template. None of the identifiers `LGPL-2.1-or-later`, `MIT-CMU` or `HPND-sell-variant` is on the Craft list.
- **F5. LGPL-derived data is linked, not just compiled.** In the release binary of option A (Linux x86_64):
  - symbols from 28 of the 30 plasma protocol modules are present, and wayland-protocols-misc contributes none;
  - the interface names of all 17 LGPL-2.1-or-later plasma protocols are present as strings.

  Data generated from those definitions is therefore linked into the executable.
- **F6. eframe always uses EGL.** eframe 0.38.0 enables glutin `egl` and `wgl` on every non-web target. glutin_egl_sys 0.7.1 generates EGL bindings from `egl.xml` in khronos_api 3.1.0.
- **F7. The `egl.xml` notice has no SPDX identifier.** It was compared with SPDX licence-list templates from the 2026-11-25 release, using a local implementation of the SPDX matching guidelines.
  - It does not match `MIT`, because of two wording differences: "this software and/or associated documentation files" and "the Materials are furnished".
  - It does not match `MIT-Khronos-old`, which requires a "MODIFICATIONS TO THIS FILE…" paragraph that `egl.xml` lacks.

  No SPDX identifier was found, so the notice would need a `LicenseRef`, which is not on the Craft list. The official SPDX matching tools were not run (UNVERIFIED).
- **F8. Earlier Option D scratch experiment.** The reported prototype used egui and eframe 0.38.0 with egui_dock 0.23.0. The eframe features were `accesskit`, `clipboard`, `glow` and `x11`, with `wayland` omitted. The scratch egui-winit 0.38.0 manifest disabled accesskit_winit defaults and gated smithay-clipboard on `wayland`. The scratch eframe manifest gated glutin's `egl` on `wayland`.

  The earlier review reported these target dependency graphs:

  | Target | Packages | Wayland, smithay, sctk or glutin_egl_sys |
  |---|---|---|
  | Linux | 193 | none |
  | Windows | 127 | no glutin_egl_sys |
  | macOS | unchanged | |

  Only Linux x86_64 had native evidence:
  - **Build and tests:** the release build and all 59 tests passed in the scratch copy.
  - **Native run (Xvfb, AT-SPI):**
    - the window opened at 1600×900 and rendered through GLX;
    - the AccessKit tree had 106 nodes;
    - keyboard, theme and Move panel actions worked;
    - the window closed with exit 0 and no stderr output.
  - **Binary contents:** the binary has no `org_kde`, `zwlr` or `wl_compositor` strings and no EGL, GL or Wayland libraries linked at load time.
  - **Licences still needed:** the same five extra identifiers. BSL-1.0 is used only on Windows.
- **F9. dispatch 0.2.0 has no licence text.**
  - It declares `license = "MIT"`.
  - No licence file was found in its archive, at its recorded upstream revision (`82d6c7a`) or on the upstream default branch; common file names return 404.
  - Its chain is accesskit_macos 0.27.3 (the newest release) → objc2-app-kit 0.2.2 (`NSAccessibility`) → objc2-foundation 0.2.2 → dispatch.
- **F10. The objc2 licence document states an uncertainty.** The document shared by the objc2 0.3 / 0.6 crates says they are "(usually automatically) derived from Apple SDKs" and that "it is unclear whether distributing derived works such as these crates are allowed". It also says that using the crates requires Xcode, whose licence the user has already accepted. This is upstream's own uncertainty, not a confirmed restriction. The objc2 0.2 / 0.5 generation makes no such statement.
- **F11. AccessKit contains Chromium-derived code.** accesskit, accesskit_consumer, accesskit_atspi_common, accesskit_macos and accesskit_windows contain files derived from Chromium under BSD-3-Clause, as the upstream `LICENSE.chromium` states at the revision each archive records. The published metadata declares only `MIT OR Apache-2.0`, and the archives omit that licence. Hence the clarify entries; without `BSD-3-Clause`, cargo-deny reports 3 errors on each target.
- **F12. khronos_api embeds every registry.** khronos_api 3.1.0 includes all of its registries (GL, EGL, WGL, GLX, ANGLE and WebGL) as constants. The earlier review classified these as build-script inputs for GLX and WGL. For Windows, the source of PR #12 at `6861f67` shows how: khronos_api is used only by gl_generator, a build dependency of glutin_wgl_sys, and `cargo tree -e normal` for x86_64-pc-windows-msvc does not list it. glutin_wgl_sys asks gl_generator for WGL bindings only, so gl_generator parses `wgl.xml`, which states Apache-2.0; no ANGLE extensions are requested and `egl.xml` is not read. An inspected Windows release executable of `6861f67` showed no EGL or Wayland identifiers and imported WGL from `OPENGL32.dll` (F16). L5 remains open.
- **F13. The toolkit leaves some controls unnamed or English-only.** In egui 0.38.0 and egui_dock 0.23.0:
  - egui_dock's dividers, its tab-strip scroll handle and scroll track, and egui's scroll bars have no accessible name;
  - egui names the eight floating-window resize handles and every colour button in English, with no setting to change them;
  - egui_dock's own text (tab menu, group and window buttons, tooltips) defaults to English but can be replaced through its public `Translations` settings;
  - the tab-strip scroll track takes keyboard focus but does nothing from the keyboard.

  The prototype (issue #9) takes egui_dock's text from the message catalogue and names the other controls with egui's documented output hook. It recognises them by their position in the dock and by egui 0.38.0's exact English strings, so the workaround must be checked again after any upgrade. The inert focus stop remains. Verified by automated tests and by inspecting the AT-SPI tree on Linux; no screen reader was used.
- **F14. Option D through route 2 (PR #12, `4b765ef`).** Checked on 2026-12-13 on Linux x86_64 with Rust 1.97.0 and 1.99.1.
  - **Vendored copies:** `prototypes/ui-shell/vendor/` holds eframe 0.38.0 and egui-winit 0.38.0, taken from the crates.io archives whose SHA-256 matched the lockfile. Only each `Cargo.toml` differs, with a change notice. Files not used in the build are left out: eframe's WebAssembly-only `src/web/` and each `Cargo.toml.orig`.
  - **Lockfile:** 30 registry packages were removed and none added: 14 Wayland and Smithay crates and 16 other crates needed only for Wayland support, such as calloop, wl-clipboard-rs and quick-xml. eframe and egui-winit now build from the vendored copies. The result is byte-identical to the F8 scratch lockfile and locks 341 packages. glutin_egl_sys stays in `Cargo.lock` only because glutin requires it on Android. A test fails if any Wayland or Smithay package returns.
  - **Graphs** (counted as in "Active graph" below): Windows 123 active (98 linked), Linux 189 (150 linked), macOS 134 (112 linked), 240 in the union. No Wayland, Smithay or glutin_egl_sys package is active on any of these targets.
  - **Build and tests (Linux):** formatting, `cargo check`, Clippy with warnings denied and the release build pass with no warnings; 72 tests pass.
  - **Other targets:** `cargo check` passes for x86_64-pc-windows-msvc, x86_64-apple-darwin and aarch64-apple-darwin, and Clippy for Windows and aarch64 macOS. These compile only; nothing was linked or run on Windows or macOS.
  - **Linux release binary:** no Wayland protocol interface names, no `smithay`, no EGL symbols or `libEGL`, and no LGPL or Khronos licence wording. GLX symbols are present.
  - **Native run (Linux, Xvfb, AT-SPI):** every step of the scripted smoke test passed, and the window closed with exit 0 and no stderr output. Only libGL and GLX were loaded. The AT-SPI tree was identical to the option A build at `591ee35`, apart from playback frame numbers.
  - **cargo-deny:** see "cargo-deny results".
  - **CI:** all nine jobs passed on `4b765ef` ([run](https://github.com/rtravel604-art/Nodecraft/actions/runs/49089135257)).
- **F15. Windows 11 run (reported by the maintainer, PR #12 at `6861f67`).** On 2026-12-13 the maintainer built `6861f67` as a release build for x86_64-pc-windows-msvc on Windows 11 and ran it by hand. Not independently reproduced.
  - **Reported working:** startup and rendering of the default workspace, with the prototype notice; tool switching, with Tool Properties following the tool; Pencil, Eraser, layers and timeline; keyboard operation; the AccessKit tree, inspected with an accessibility tree tool; the Narrator screen reader; closing with no error text.
  - **As documented:** Select, Paint and Point Edit do not edit the canvas.
  - **Not reported or not run:** `cargo test`, Clippy and the working-tree state; the binary word search and loaded-library check (G2, G3); which tree tool was used; NVDA; a written record of what Narrator said. F16 later covers the tests and the binary and loaded-library checks.
- **F16. Windows checks for G2 and G3 (PR #12 at `6861f67`, reported by the maintainer).** Run on the maintainer's Windows machine on 2026-12-13: Windows NT 10.0.26300.0, Rust 1.99.1, target x86_64-pc-windows-msvc, on a checkout that matched `6861f67`.
  - **Tests:** `cargo test --workspace --locked --target x86_64-pc-windows-msvc` exited 0: 72 passed, 0 failed, 0 ignored.
  - **Executable:** `dumpbin /imports` showed the WGL functions `wglCreateContext`, `wglMakeCurrent` and `wglGetProcAddress` imported from `OPENGL32.dll`. A string scan found no EGL or Wayland identifiers. SHA-256 `e276f879c101bfdb5c7b0da138bdf6673987274077050014c033f283de35b2af`.
  - **Running process:** `OPENGL32.dll` was loaded, and no EGL or Wayland library appeared in the sampled module list. This is one snapshot, not a trace of later loads.
  - **Accessibility:** with Layers floating over Tools, the Tools tab-strip names stayed in the Windows accessibility tree.
  - **Limits:** a release rebuild exited 101 because Windows denied access to the existing executable. The inspected file was therefore not rebuilt in that run, and no checksum links it to the F15 walkthrough. Redocking and Narrator were not repeated.

### Technical hypotheses (not verified)

- **H1.** The egui maintainers would accept the two manifest changes. They have not been contacted.
- **H2.** On Windows, a WGL-only glutin-winit configuration starts and renders. The maintainer's Windows 11 run of `6861f67` started and rendered (F15), and a later check found WGL imported from `OPENGL32.dll` with no EGL library loaded (F16).
- **H3.** On Wayland desktops, the X11 build runs and is accessible through XWayland. Not tested.
- **H4.** AccessKit behaves the same without the Wayland backend, because AT-SPI does not depend on the display protocol. Verified only on X11 under Xvfb.

### Legal and governance questions (not answered here)

- **L1.** Does compiling and linking Rust code generated from LGPL-2.1-or-later protocol definitions subject the executable to LGPL obligations? This ADR assumes neither that it does nor that it does not. Separately, is that "linking LGPL source" under AGENTS.md 2.5? That is a maintainer interpretation.
- **L2.** Should the `egl.xml` notice, MIT-CMU and HPND-sell-variant be added to the Craft list? That requires a Craft amendment.
- **L3.** Do the Xcode licence terms restrict distributing objc2-derived works (F10)?
- **L4.** Can dispatch 0.2.0 be used and redistributed on the strength of its `MIT` declaration alone, without a licence text (F9)?
- **L5.** Does the Craft standard's "every dependency" cover inputs compiled only into build-time tools and never shipped (F12)?

## Evidence for option A (the prototype configuration before `4b765ef`)

### Archives

- `Cargo.lock` locks 371 registry packages.
- `cargo fetch --locked` downloaded all 371 archives from static.crates.io. Every archive's SHA-256 matched `Cargo.lock` (0 mismatches, 0 missing).
- The published duplicate 2.0.1 archive (`8e92f10a…`, matching `Cargo.lock`) declares `license = "MIT OR Apache-2.0"` and contains `LICENSE-MIT` and `LICENSE-APACHE`. It is a build-time procedural macro of egui_dock.

### Active graph

These counts come from `cargo tree --locked -e normal,build --target <triple>` with the selected features. The prototype has no development dependencies.

| Target | Active packages | Linked into the binary | Build-time only |
|---|---|---|---|
| Windows x86_64 MSVC | 124 | 99 | 25 |
| Linux x86_64 GNU | 225 | 183 | 42 |
| macOS aarch64 and x86_64 (identical) | 134 | 112 | 22 |
| Union of the three | 276 | | |

Of the other 95 locked packages:
- 34 are not active on any target with the selected features;
- 61 are active only on targets not supported here.

### Why each added identifier is needed

The chains start at `nc_shell` and were taken from `cargo tree -i` on the stated target.

| Identifier | Packages and platforms | Dependency chain | Alternative |
|---|---|---|---|
| BSD-3-Clause | accesskit 0.25.2 and accesskit_consumer 0.39.3 (all three); accesskit_windows 0.35.3 (Windows); accesskit_macos 0.27.3 (macOS); accesskit_atspi_common 0.21.2 (Linux) | eframe (`accesskit`) → egui-winit → accesskit_winit → platform adapter → accesskit_consumer → accesskit; on Linux accesskit_unix → accesskit_atspi_common | None (F11) |
| Zlib | foldhash 0.2.0 (all three); foldhash 0.1.5 (Linux, option A only) | foldhash 0.2.0: hashbrown 0.17.2 (accesskit_consumer, the platform adapter, epaint → vello_cpu) and epaint → harfrust / skrifa → read-fonts. foldhash 0.1.5: egui-winit → arboard → wl-clipboard-rs → tree_magic_mini → petgraph → hashbrown 0.15.5 | None; sole licence |
| BSL-1.0 | clipboard-win 5.5.0 and error-code 3.4.0 (Windows) | eframe (`clipboard`) → egui-winit → arboard → clipboard-win → error-code | None, other than giving up the text clipboard |
| ISC | libloading 0.8.9 (all three) | eframe → glutin (and glutin-winit) → libloading | None; sole licence |
| Unicode-3.0 | yoke 0.8.4, zerofrom 0.1.8, unicode-properties 0.1.5 (all three); unicode-ident 1.0.27 (linked on Linux, build-only elsewhere) | epaint → harfrust / skrifa / read-fonts → yoke → zerofrom; epaint → unicode-properties; Linux: accesskit_unix → zbus → proc-macro2 / syn → unicode-ident | None; these declare `… AND Unicode-3.0` |

The following packages need no extra identifier, because an MIT or Apache-2.0 option is selected or the package is not built:

| Package | Declared | Selection or reason |
|---|---|---|
| zerocopy 0.8.66, zerocopy-derive | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT |
| moxcms 0.8.2, pxfm 0.2.1 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 |
| self_cell 1.3.0 | `Apache-2.0 OR GPL-2.0-only` | Apache-2.0 |
| slotmap 1.1.1, num_enum 0.7.6 | `Zlib`; `BSD-3-Clause OR MIT OR Apache-2.0` | Active only on unsupported targets |
| zlib-rs 0.6.9 | `Zlib` | Not active on any target |

### cargo-deny results

The earlier review used cargo-deny 0.22.3 with `--offline` and advisory database revision `9af89d8` (2026-12-11). Option A used `check licenses bans sources`. The Option D rows report licence checks only.

**Rerun (2026-12-13).** Option D was rebuilt through route 2 in PR #12 at `4b765ef` (F14) and checked with all four checks (`advisories bans licenses sources`) under the merged root policy, offline, with the same cargo-deny version and advisory database. The other rows are historical.

| Policy | Windows x86_64 | Linux x86_64 | macOS aarch64 | macOS x86_64 |
|---|---|---|---|---|
| Merged main (`82c578d`), option D through route 2 (`4b765ef`), all checks | exit 0 | exit 0 | exit 0 | exit 0 |
| Main before this ADR (`MIT`, `Apache-2.0`), option A | exit 4; 10 rejected | exit 4; 9 rejected | exit 4; 8 rejected | exit 4; 8 rejected |
| Main before this ADR, option D scratch build (licenses only) | exit 4; 10 rejected | exit 4; 8 rejected | exit 4; 8 rejected | not run |
| Proposed, without `BSD-3-Clause`, option A | 3 rejected | 3 rejected | 3 rejected | not run |
| Proposed, option A | exit 0 | exit 0 | exit 0 | exit 0 |
| Proposed, option D scratch build (licenses only) | exit 0 | exit 0 | exit 0 | not run |

A passing cargo-deny result does not establish compliance. cargo-deny checks declared package licences and does not see findings F4 to F12. `check advisories` exits 0 with no findings. Rows labelled Proposed were run before the 2026-12-13 approval. The approved `deny.toml` has not changed since commit `239a1e6`. The first row uses the merged policy; the whole graph also exits 0. Its only licence warnings report that BSL-1.0 is not encountered on Linux and macOS. CI repeated the check for all four targets with a current advisory database ([run](https://github.com/rtravel604-art/Nodecraft/actions/runs/49089135257)). PR #12 records these results (G5).

## Limitations

- **Platforms:** builds, tests and scripted runs were on Linux x86_64 only. The Windows and macOS graphs were resolved and checked with cargo-deny, and option D was type-checked for both (F14). The maintainer built and ran `6861f67` by hand on Windows 11 (F15), and ran the Windows tests and binary checks (F16). Nothing was built or run on macOS.
- **Accessibility:** no screen reader was used. The AccessKit tree was inspected through AT-SPI on Linux.
- **Licence classification:** protocol definitions were classified from their licence headers only. SPDX template matching used a local implementation of the matching guidelines.
- **Legal review:** none has taken place.

## Acceptance gates

Each gate must be met, or an authorised decision recorded, before the prototype or any production crate that depends on this toolkit merges.

1. **G1 – Approval (met):** the maintainer explicitly approved the root `deny.toml` additions and AccessKit clarifications on 2026-12-13 ([decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7667688005)). The policy took effect when this ADR merged (PR #11, `82c578d`).
2. **G2 – No LGPL-derived code:** no build configuration used by Nodecraft compiles or links code generated from LGPL-2.1-or-later material. Verify by:
   - the absence of wayland-protocols-plasma and wayland-protocols-misc in `cargo tree` for every supported target;
   - a binary string check.

   The alternative is a recorded maintainer decision under AGENTS.md 2.5, informed by legal review on L1. This ADR cannot make that decision.

   **Status (met on Linux and Windows):** for option D in PR #12 (`4b765ef`), neither package is in `cargo tree` for any supported target or in `Cargo.lock`, and the Linux release binary passed the string check (F14). On Windows, the string scan of the inspected release executable of `6861f67` was clean (F16). That executable was not tied to a fresh build; the maintainer accepted it together with G3.
3. **G3 – Craft list only (Linux and Windows passed; L5 open):** no compiled or linked material uses an identifier missing from the Craft list (MIT-CMU, HPND-sell-variant, a Khronos `LicenseRef`) unless the Craft standard is first amended. The maintainer recorded the Windows part as passed on 2026-12-13, in PR #12. The F12/L5 review below stays open.
   - **Linux x86_64:** done for the approved locked configuration: the graph and binary checks were repeated on `4b765ef` (F14). XWayland remains untested.
   - **Windows x86_64:** the 123-package graph of `4b765ef` has no `glutin_egl_sys`, and the code compiles for the target (F14). The maintainer built and ran `6861f67` on Windows 11 (F15). The native tests, the binary inspection and the loaded-library check passed (F16). **Passed by maintainer decision** on 2026-12-13, with the limit noted in F16: the inspected executable was not rebuilt in that run, and no checksum ties it to the F15 walkthrough.
   - **Both targets:** review generated material and build-time registry inputs (F12, L5). A clean graph or a successful runtime check alone cannot close the licence findings.
4. **G4 – Option D route (met):** a maintainer chooses one of the three routes for option D and records it in issue #10. The maintainer chose route 2 on 2026-12-13 ([decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072)); PR #12 implements it from `4b765ef`.
5. **G5 – Post-merge licence check (met):** run `cargo deny check` with the merged root policy for Windows, Linux and macOS against the prototype lockfile, and record the results in the prototype PR. Once R-003 CI exists, it runs this check. Recorded in PR #12 for `4b765ef`: exit 0 for all four targets, locally and in CI ([run](https://github.com/rtravel604-art/Nodecraft/actions/runs/49089135257)).
6. **G6 – macOS:** answer L3 and L4 before macOS is listed as supported, and in any case before distribution.
7. **G7 – Native verification (met on Windows 11, by maintainer report):** verify native startup, rendering, keyboard operation and the AccessKit tree on Windows, and test with a screen reader. Linux evidence does not establish Windows or macOS behaviour. F15 records the maintainer's run of `6861f67`: startup, rendering, keyboard operation, the AccessKit tree (inspected with a tree tool) and Narrator worked. No other screen reader was tried, and no written record of what Narrator said was kept.
8. **G8 – Release review:** complete legal review before any binary release (AGENTS.md 2.8).
9. **G9 – Tracking:** R-002, R-003, R-009 and F-001 stay open, and the prototype stays experimental (issue #9).
10. **G10 – Toolkit accessibility gaps (F13):** before production UI depends on this toolkit, either the gaps are fixed upstream or the workaround is kept, covered by tests and re-checked at every egui or egui_dock upgrade. The tab-strip focus stop needs an upstream fix, or a recorded decision to accept it. Contacting upstream needs maintainer approval.
