# Native Rust UI framework evaluation

**Status:** The maintainer chose egui + egui_dock for the prototype on 2026-12-12. Licence additions remain proposed in [ADR 0003](adr/0003-native-ui-toolkit.md) until it is merged.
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

Versions are the latest resolved by `cargo add` on 2026-12-12.

| Framework | Version | Licence | A | B | C (accessibility) | D (docking) | Maturity | Verdict |
|---|---|---|---|---|---|---|---|---|
| **egui + eframe + egui_dock** | 0.38.0 / 0.23.0 | egui: MIT OR Apache-2.0; egui_dock: MIT | Yes | Needs ADR for transitive licences (below) | AccessKit built in (`egui-winit` `accesskit` feature) | egui_dock: tabs, splits, drag-to-dock, floating windows; eframe multi-viewport gives real OS windows | Widely used for editors and tools | **Recommended** |
| iced | 0.14.0 | MIT | Yes | Needs ADR (similar list) | No AccessKit dependency anywhere in the 0.14 crates (checked `iced_*` Cargo manifests) | PaneGrid splits only; no tabbed/floating docking | Mature, Elm-style | Fails C today |
| Slint | current | GPL-3.0 / royalty-free / commercial | Yes | **Not allowed** by deny.toml or AGENTS §3 | Has accessibility | Limited | Mature | Excluded |
| gpui (Zed) | — | Apache-2.0 | Yes | Unverified | Upstream status unverified; accessibility appears in community forks only | Build ourselves | Tied to Zed releases | Not now |
| Xilem / Masonry, Vizia, Floem, Freya | various | MIT/Apache | Yes | Unverified | Masonry and Vizia use AccessKit | Build ourselves | Early / alpha; Freya needs a C++ Skia build | Watch |
| Own toolkit on winit + wgpu + AccessKit | — | MIT/Apache | Yes | Smallest set | We wire AccessKit ourselves | Build ourselves | Months of work before the first panel | Later option |

### Why egui

- It is the only mature option that meets **C** today with a native accessibility tree, which AGENTS §4 makes binding.
- egui_dock already covers most of **D**: tab groups, horizontal/vertical splits, drag-to-dock, closable and floating tabs, and a serialisable layout we can save, validate and restore.
- The immediate-mode model suits an editor whose state already lives in the engine: panels read state and emit commands, so no document logic is duplicated in widgets (**G**).
- The canvas is a custom-painted region with full pointer access, which gives us zoom, pan and rotation without fighting the toolkit (**E**).

### Risks and mitigations

- **Look and feel.** egui's default style is recognisable. We replace it with our own theme tokens and original icons drawn in code.
- **Accessibility depth.** AccessKit coverage in egui is good for standard widgets but custom widgets (timeline cells, canvas) need explicit roles, names and states. This is in our acceptance criteria.
- **Lock-in.** All egui code stays in the L4 shell crate. Panels talk to a toolkit-free view-model crate, so a later switch replaces only the shell.

## 3. Licence check (evidence)

`cargo metadata` on a throwaway crate with `eframe` + `egui_dock` (default features) resolved 431 packages. Licences outside `MIT`, `Apache-2.0` or an `OR` of them:

| Licence | Packages | Pulled in by |
|---|---|---|
| Unicode-3.0 | 18 (`icu_*`, `litemap`, …) | `webbrowser` → `url` → `idna`; removable by turning off eframe's link-opening feature |
| Zlib | `foldhash`, `slotmap`, `zlib-rs` | hashing, storage, PNG |
| BSL-1.0 | `clipboard-win`, `error-code` | Windows clipboard |
| BSD-3-Clause | `tiny-skia`, `tiny-skia-path` | software rasteriser |
| BSD-2-Clause | `arrayref` | |
| ISC | `libloading` | dynamic GL/Vulkan loading |
| Unlicense/MIT | `walkdir`, `same-file` | already satisfiable as MIT |
| `Apache-2.0 AND MIT` | `dpi` | both already allowed |

iced 0.14 produces nearly the same list (plus CC0-1.0, minus Unicode-3.0), so this cost is not specific to egui.

**Fonts.** egui's default build embeds Ubuntu-Light (Ubuntu Font Licence), Hack, Noto Emoji (OFL-1.1) and an icon font. AGENTS §3 needs an ADR before font files are added. Proposal: disable egui's `default_fonts` and load a user-installed font at runtime (allowed by AGENTS §3), so no font ships until a font ADR is approved.

**[ADR 0003](adr/0003-native-ui-toolkit.md)** (proposed): add `Zlib`, `BSL-1.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC` and, only if needed, `Unicode-3.0` to `deny.toml`; record each in ATTRIBUTION.md with licence texts.

## 4. Where the prototype would live

The brief asks to keep experimental code out of the production repository until reviewed. The prototype lives under `prototypes/ui-shell/` as a **separate Cargo workspace** (not a member of the future main workspace), labelled prototype-only in its README and in the running window. Nothing merges to `main` without maintainer review.

## Sources

- egui releases and changelog: https://github.com/emilk/egui/releases (accessed 2026-12-12)
- eframe 0.36.1 docs page: https://docs.rs/crate/eframe/latest (version superseded by 0.38.0 from crates.io on 2026-12-12)
- egui_dock: https://docs.rs/crate/egui_dock/latest
- iced releases: https://github.com/iced-rs/iced/releases (0.14.0 notes; AccessKit absence verified against the published 0.14 crate manifests)
- Rust GUI comparison, 2026-08-25: https://www.pistack.xyz/posts/2026-08-25-rust-gui-frameworks-egui-iced-slint-comparison/ (Slint licence terms; egui AccessKit maturity)
- Are we GUI Yet: https://areweguiyet.com/
- AccessKit: https://github.com/AccessKit/accesskit
