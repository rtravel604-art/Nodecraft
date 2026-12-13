# Native Rust UI framework evaluation

**Status:** The maintainer chose egui + egui_dock for the prototype on 2026-12-12, and approved egui as the native UI toolkit and the root licence additions on 2026-12-13 ([decision](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7667688005)). The licence additions take effect when [ADR 0003](adr/0003-native-ui-toolkit.md) merges.
**Date:** 2026-12-12. Toolchain used for the checks: Rust 1.97.0 on Linux x86_64.
**Scope:** Roadmap items R-002 (workspace), R-009 (native shell, theme tokens, focus, translation) and F-001 (canvas, layers).

## 1. What the framework must satisfy

Taken from AGENTS.md §3–4, architecture.md §5 and the UI brief:

| # | Requirement | Source |
|---|---|---|
| A | Pure Rust, native windows, no web views or JS | AGENTS §4, brief §1 |
| B | Framework licence inside `MIT OR Apache-2.0`; transitive licences either allowed or approved by a merged ADR | AGENTS §3, deny.toml |
| C | Native accessibility tree (screen readers), keyboard access, visible focus | AGENTS §4, Craft accessibility standard |
| D | Docking, tabbed groups, splits, floating windows, multiple monitors, layout save/restore | brief §5 |
| E | Custom-drawn canvas with zoom, pan, rotation and pointer/pen input | brief §3 |
| F | High-DPI, theming through tokens, translatable text | AGENTS §4, brief §6 |
| G | UI stays in L4; engine reached only through registered commands | architecture §1, §5 |
| H | No `unsafe` in our crates; no git dependencies | AGENTS §3–4 |

## 2. Candidates

The versions and evaluation claims below come from the original 2026-12-12 review. The availability of framework alternatives and its historical test method remain unverified.

| Framework | Version | Licence | A | B | C (accessibility) | D (docking) | Maturity | Verdict |
|---|---|---|---|---|---|---|---|---|
| **egui + eframe + egui_dock** | 0.38.0 / 0.23.0 | egui: MIT OR Apache-2.0; egui_dock: MIT | Yes | Needs ADR for transitive licences (below) | AccessKit built in (`egui-winit` `accesskit` feature); some library controls are unnamed or English-only and need a shell workaround (ADR 0003, F13) | egui_dock: tabs, splits, drag-to-dock, floating windows; eframe multi-viewport gives real OS windows | Widely used for editors and tools | **Recommended** |
| iced | 0.14.0 | MIT | Yes | Needs ADR (similar list) | No AccessKit dependency anywhere in the 0.14 crates (checked `iced_*` Cargo manifests) | PaneGrid splits only; no tabbed/floating docking | Mature, Elm-style | Fails C today |
| Slint | current | GPL-3.0 / royalty-free / commercial | Yes | **Not allowed** by deny.toml or AGENTS §3 | Has accessibility | Limited | Mature | Excluded |
| gpui (Zed) | — | Apache-2.0 | Yes | Unverified | Upstream status unverified; accessibility appears in community forks only | Build ourselves | Tied to Zed releases | Not now |
| Xilem / Masonry, Vizia, Floem, Freya | various | MIT/Apache | Yes | Unverified | Masonry and Vizia use AccessKit | Build ourselves | Early / alpha; Freya needs a C++ Skia build | Watch |
| Own toolkit on winit + wgpu + AccessKit | — | MIT/Apache | Yes | Smallest set | We wire AccessKit ourselves | Build ourselves | Months of work before the first panel | Later option |

### Why egui

- The reviewed eframe release offers the AccessKit integration required to evaluate **C**. Accessibility of the prototype's controls remains subject to verification.
- egui_dock already covers most of **D**: tab groups, horizontal/vertical splits, drag-to-dock, closable and floating tabs, and a serialisable layout we can save, validate and restore.
- The immediate-mode model suits an editor whose state already lives in the engine: panels read state and emit commands, so no document logic is duplicated in widgets (**G**).
- The canvas is a custom-painted region with full pointer access, which gives us zoom, pan and rotation without fighting the toolkit (**E**).

### Risks and mitigations

- **Look and feel.** egui's default style is recognisable. We replace it with our own theme tokens and original icons drawn in code.
- **Accessibility depth.** AccessKit coverage in egui is good for standard widgets but custom widgets (timeline cells, canvas) need explicit roles, names and states. This is in our acceptance criteria.
- **Lock-in.** All egui code stays in the L4 shell crate. Panels talk to a toolkit-free view-model crate, so a later switch replaces only the shell.

## 3. Dependency and font policy

[ADR 0003](adr/0003-native-ui-toolkit.md) records the approved root policy, exact versions, alternatives, and representative paths from the actual prototype lockfile. The checks in the original evaluation used a separate configuration with default features. They are historical and do not establish the selected build's licence requirements.

The 2026-12-13 review of the selected build found material inside packages that cargo-deny does not check: Chromium-derived AccessKit code under BSD-3-Clause, Wayland protocol definitions under LGPL-2.1-or-later on Linux, a Khronos notice in the EGL registry on Windows and Linux, and an Apple SDK statement in the macOS bindings. The second review (also 2026-12-13) found that these items affect development builds as well as releases:
- AGENTS.md 2.5 forbids linking LGPL source.
- The Craft licence standard forbids using a licence that is not on its list.
- The Linux release binary contains data generated from the LGPL definitions.

ADR 0003 therefore requires a build configuration without Wayland protocol bindings or EGL bindings (its option D). Published egui 0.38.0 cannot produce that configuration without two small manifest changes. AccessKit is kept in every option considered.

Any toolkit that uses winit's Wayland backend reaches wayland-protocols-plasma: winit 0.30's `wayland` feature and winit 0.31's winit-wayland both depend on it. Whether each alternative above enables that backend was not checked.

The prototype uses an installed font at runtime. The build disables eframe defaults and does not enable bundled fonts.

## 4. Where the prototype would live

The brief asks to keep experimental code out of the production repository until reviewed. The prototype lives under `prototypes/ui-shell/` as a **separate Cargo workspace** (not a member of the future main workspace), labelled prototype-only in its README and in the running window. Nothing merges to `main` without maintainer review.

## Sources

- [eframe 0.38.0 feature flags](https://docs.rs/crate/eframe/0.38.0/features), feature list, reviewed 2026-12-13. The AccessKit integration is opt-in in a no-default-features build.
- [egui_dock 0.23.0 package documentation](https://docs.rs/crate/egui_dock/0.23.0), release and dependency list, reviewed 2026-12-13. The package provides docking for egui and uses egui 0.38.
- [egui 0.38.0 release notes](https://github.com/emilk/egui/releases/tag/0.38.0), release overview, consulted through the public release index on 2026-12-13. The release establishes the toolkit version under review.
- [iced 0.14.0 releases](https://github.com/iced-rs/iced/releases) and [AccessKit](https://github.com/AccessKit/accesskit) were cited by the original evaluation. The alternative-library comparison and its original research method remain unverified.
