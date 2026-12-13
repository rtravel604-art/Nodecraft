# ADR 0003: Native UI toolkit and dependency licences

Status: Proposed
Date: 2026-12-12
Review updated: 2026-12-13

## Context

R-009 needs a native Rust UI toolkit. The [framework evaluation](../ui-framework-evaluation.md) compares the candidates. The [Craft licence standard](https://github.com/storytold/craft-contrib/blob/main/standards/licences.md) lists the licences a Craft project may allow. AGENTS.md section 3 requires a merged ADR before an identifier is added to the root `deny.toml`. The root allow-list may be narrower than the Craft list but never wider. The experimental prototype (issue #9) uses eframe and egui 0.38.0 and egui_dock 0.23.0. This decision is tracked in issue #10.

## Proposed decision

1. **Toolkit.** Use egui with eframe 0.38.0 and egui_dock 0.23.0. The locked companion versions are egui-winit, egui_glow, epaint, emath and ecolor 0.38.0; winit 0.30.13; accesskit_winit 0.34.3; glutin 0.32.3; glow 0.17.0; arboard 3.7.0.
2. **Features.** eframe has `default-features = false` with `accesskit`, `clipboard`, `glow`, `wayland` and `x11` enabled. egui_dock has `default-features = false`.
   - AccessKit is required for accessibility.
   - The clipboard supports text editing.
   - Glow is the renderer.
   - The Linux features keep both windowing paths.
   - Bundled fonts, link opening, persistence and wgpu are not enabled.
   - Fonts installed on the user's system are found at runtime. No font file is added to the repository.
3. **Architecture boundaries.**
   - Toolkit and windowing crates are dependencies of the shell crate only. In the prototype, `nc_shell` depends on eframe and egui_dock. `nc_ui_model` and `nc_theme` have no dependencies (checked with `cargo tree`).
   - The prototype is a separate Cargo workspace under `prototypes/`. Production crates do not depend on it.
   - Workspace lints forbid `unsafe` in Nodecraft code. Dependencies' own `unsafe` is outside that rule.
   - Document editing goes through registered commands once R-002 and R-003 provide them. The prototype's demonstration model is not that engine.
4. **Root licence policy.**
   - Add `BSD-3-Clause`, `Zlib`, `BSL-1.0`, `ISC` and `Unicode-3.0` to the root allow-list.
   - Add `[[licenses.clarify]]` entries giving `(MIT OR Apache-2.0) AND BSD-3-Clause` for accesskit, accesskit_consumer, accesskit_atspi_common, accesskit_macos and accesskit_windows.
   - All five identifiers are on the Craft list.
   - Do not add `BSD-2-Clause`.
   - The prototype uses the root policy. No separate allow-list.
5. **Scope of approval.** Approving this ADR approves the toolkit for development and the root policy above. It does not approve distributing a binary: the items under "Matters outside cargo-deny" remain release blockers until separately decided.

## Evidence (2026-12-13, Linux x86_64, Rust 1.97.0)

### Archives

- `Cargo.lock` locks 371 registry packages.
- `cargo fetch --locked` downloaded all 371 archives from static.crates.io. Every archive's SHA-256 matched `Cargo.lock` (0 mismatches, 0 missing). This replaces the earlier report of 351 verified archives and 20 index-only records.
- The published duplicate 2.0.1 archive (`8e92f10a…`, matching `Cargo.lock`) declares `license = "MIT OR Apache-2.0"` and contains `LICENSE-MIT` and `LICENSE-APACHE`. It is a build-time procedural macro of egui_dock.

### Active graph

Normal and build edges were resolved with `cargo tree --locked -e normal,build --target <triple>` and the selected features. The prototype has no development dependencies.

| Target | Active packages | Linked into the binary | Build-time only |
|---|---|---|---|
| Windows x86_64 MSVC | 124 | 99 | 25 |
| Linux x86_64 GNU | 225 | 183 | 42 |
| macOS aarch64 and x86_64 (identical) | 134 | 112 | 22 |
| Union of the three | 276 | | |

Of the other 95 locked packages, 34 are not active on any target with the selected features. The remaining 61 are active only on targets not supported here (Android, iOS, WebAssembly, Redox, non-MSVC Windows). The lockfile therefore lists packages that no supported build compiles.

### Why each identifier is needed

The chains start at `nc_shell` and were taken from `cargo tree -i` on the stated target.

| Identifier | Packages and platforms | Dependency chain | Alternative |
|---|---|---|---|
| BSD-3-Clause | accesskit 0.25.2 and accesskit_consumer 0.39.3 (all three); accesskit_windows 0.35.3 (Windows); accesskit_macos 0.27.3 (macOS); accesskit_atspi_common 0.21.2 (Linux) | eframe (`accesskit`) → egui-winit → accesskit_winit → accesskit_windows / accesskit_macos / accesskit_unix → accesskit_consumer → accesskit; on Linux accesskit_unix → accesskit_atspi_common | None. These crates contain files derived from Chromium under BSD-3-Clause. The upstream repository's `LICENSE.chromium` states this, at the revision each archive records. The published metadata declares only `MIT OR Apache-2.0` and the archives omit the Chromium licence, hence the clarify entries. Without BSD-3-Clause, `cargo deny check licenses` with the clarify entries reports 3 errors on each target. |
| Zlib | foldhash 0.2.0 (all three); foldhash 0.1.5 (Linux) | foldhash 0.2.0: hashbrown 0.17.2 (used by accesskit_consumer, the platform AccessKit adapter and epaint → vello_cpu; also indexmap on Linux) and epaint → harfrust / skrifa → read-fonts. foldhash 0.1.5: eframe → egui-winit → arboard → wl-clipboard-rs → tree_magic_mini → petgraph → hashbrown 0.15.5 | None; sole licence. |
| BSL-1.0 | clipboard-win 5.5.0 and error-code 3.4.0 (Windows) | eframe (`clipboard`) → egui-winit → arboard → clipboard-win → error-code | None, other than giving up the text clipboard. BSL-1.0 does not require the notice in object-code-only copies. |
| ISC | libloading 0.8.9 (all three) | eframe → glutin (and glutin-winit) → libloading; on Linux also glutin → wayland-sys → dlib → libloading | None; sole licence. |
| Unicode-3.0 | yoke 0.8.4 and zerofrom 0.1.8 (all three; their derive crates are build-only); unicode-properties 0.1.5 (all three); unicode-ident 1.0.27 (linked on Linux, build-only elsewhere) | epaint → harfrust / skrifa / read-fonts → yoke → zerofrom; egui → epaint → unicode-properties; Linux: eframe → egui-winit → accesskit_winit → accesskit_unix → zbus (and atspi-common) → proc-macro2 / syn → unicode-ident | None. unicode-properties and unicode-ident declare `(MIT OR Apache-2.0) AND Unicode-3.0`, so the Unicode term always applies. |

The following identifiers are not needed. In each case an MIT or Apache-2.0 option is selected, or the package is not built:

| Package | Declared | Selection or reason |
|---|---|---|
| zerocopy 0.8.66 (all three), zerocopy-derive (macOS, build-only) | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT |
| moxcms 0.8.2, pxfm 0.2.1 (all three) | `BSD-3-Clause OR Apache-2.0` | Apache-2.0. BSD-3-Clause is added only for AccessKit. |
| self_cell 1.3.0 (all three) | `Apache-2.0 OR GPL-2.0-only` | Apache-2.0 |
| slotmap 1.1.1, num_enum 0.7.6 | `Zlib`; `BSD-3-Clause OR MIT OR Apache-2.0` | Active only on unsupported targets |
| zlib-rs 0.6.9 | `Zlib` | Not active on any target |

### cargo-deny results

These results were produced with cargo-deny 0.22.3, run with `--offline` on the unchanged prototype `Cargo.lock`, using `check licenses bans sources` for each target. The advisory database revision was `9af89d8` (2026-12-11).

| Policy | Windows x86_64 | Linux x86_64 | macOS aarch64 | macOS x86_64 |
|---|---|---|---|---|
| Current main (`MIT`, `Apache-2.0`) | exit 4; licenses FAILED, 10 rejected | exit 4; 9 rejected | exit 4; 8 rejected | exit 4; 8 rejected |
| First proposal plus the AccessKit clarify entries, without `BSD-3-Clause` | licenses FAILED, 3 rejected | FAILED, 3 rejected | FAILED, 3 rejected | not run |
| This proposal | exit 0; licenses ok | exit 0; licenses ok | exit 0; licenses ok | exit 0; licenses ok |

Further notes on these runs:
- Under the current policy the rejected packages are the `BSL-1.0`, `Zlib`, `ISC` and `Unicode-3.0` ones in the table above.
- The first proposal without the clarify entries passes. That is only because the AccessKit metadata omits BSD-3-Clause.
- Under this proposal, `bans` reports duplicate-version warnings: 3 on Windows, 11 on Linux and 7 on each macOS target. Linux and macOS also warn that `BSL-1.0` is not used on that target. `sources` passes.
- `check advisories` exits 0 with no findings.
- Results after approval have not been produced, because approving and merging this ADR is a maintainer decision.

## Matters outside cargo-deny

`cargo deny` checks each package's declared licence. It does not see material inside a package that carries other terms. A passing result therefore does not establish licence compliance. The following items were found by inspecting the archives. Each one blocks distributing a binary for the platforms shown until a maintainer or legal decision resolves it.

1. **Linux: Wayland protocol definitions under LGPL-2.1-or-later.**
   - wayland-protocols-plasma 0.3.12 bundles 30 protocol definitions: 17 `LGPL-2.1-or-later`, 10 `MIT-CMU`, 1 `BSD-3-Clause`, 1 `MIT` and 1 without a statement.
   - wayland-protocols-misc 0.3.12 bundles one `LGPL-2.1-or-later` definition.
   - Rust bindings are generated from these definitions at build time and linked in. AGENTS.md 2.5 prohibits linking LGPL source.
   - Chains: eframe → egui-winit → accesskit_winit, whose default features enable `winit/wayland`, → winit → wayland-protocols-plasma; and eframe (`clipboard`) → egui-winit → smithay-clipboard → smithay-client-toolkit 0.20 → wayland-protocols-misc.
   - Removing eframe's `wayland` feature does not remove either package (verified with a modified copy of the workspace). egui-winit enables accesskit_winit's default features, and its `clipboard` feature includes smithay-clipboard on Linux.
   - The same build also uses `MIT-CMU` and HPND-style protocol notices (wayland-protocols-wlr, wayland-protocols), which are not on the Craft list.
   - Options:
     - (a) Legal review of whether generating bindings from these definitions is linking LGPL source, and a maintainer decision under AGENTS.md 2.5.
     - (b) Treat Linux as a development platform only, with no Linux binary distributed, until (a) or (c).
     - (c) Upstream changes that make these protocols optional, for example egui-winit disabling accesskit_winit's default features. The text clipboard would also have to be given up or replaced on Linux.
2. **Windows and Linux: Khronos EGL registry.** glutin_egl_sys 0.7.1 generates EGL bindings from `egl.xml` in khronos_api 3.1.0. That file carries an MIT-style Khronos notice covering "the Materials" and requires the notice to be kept in copies or substantial portions. The prototype change retains the notice. It is not on the Craft list under any identifier. Whether it exactly matches SPDX `MIT-Khronos-old` is UNVERIFIED. The GL, GLX and WGL registries used are Apache-2.0, and the ANGLE registries are not used. A decision is needed. Using the wgpu renderer instead of Glow might avoid the EGL bindings on Windows; that is UNVERIFIED and would be a separate dependency change.
3. **macOS: Apple SDK derivation.** The licence document shared by the objc2 0.3 / 0.6 crates (objc2, objc2-encode, objc2-foundation, objc2-app-kit, objc2-core-foundation, objc2-core-graphics, block2 0.6, dispatch2) states two things. The crates are usually derived from Apple SDKs, and it is unclear whether the Xcode licence allows distributing such derived works. The objc2 0.2 / 0.5 generation, reached through accesskit_macos, makes no such statement but comes from the same project. Legal review is required.
4. **macOS: dispatch 0.2.0.** It declares `MIT`, but neither its archive nor the upstream revision it records contains a licence text. UNVERIFIED.

## Limitations

- Builds, tests, cargo-deny and the native smoke test ran on Linux x86_64 only. The Windows and macOS graphs were resolved with `cargo tree` and checked with cargo-deny, but no binary was built or run on either platform.
- No screen reader was used. The AccessKit tree was inspected through AT-SPI on Linux.
- The licence classification of protocol definitions uses their SPDX tags or, where none is present, their notice wording.
- Legal review has not taken place.

## Acceptance gates

1. A maintainer reviews and merges this ADR and the root `deny.toml` change before any dependent Rust change merges. Merging it does not resolve the items under "Matters outside cargo-deny".
2. After the merge, run `cargo deny check` with the merged root policy for Windows, Linux and macOS against the prototype lockfile. Record the results in the prototype PR.
3. Before any binary distribution, resolve each item under "Matters outside cargo-deny" for the platforms concerned and complete legal review (AGENTS.md 2.8). Each retained text must match its package, with notices and wording preserved.
4. Verify native startup, rendering, keyboard operation and the AccessKit tree on Windows, and with a screen reader, before relying on the toolkit for production work. Linux evidence does not establish Windows or macOS behaviour.
5. Track the prototype under issue #9. R-002, R-003, R-009 and F-001 remain open.
