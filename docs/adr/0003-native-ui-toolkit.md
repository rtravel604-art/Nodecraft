# ADR 0003: Native UI toolkit and dependency licences

Status: Proposed
Date: 2026-12-12

## Context

R-009 needs a native Rust UI toolkit. AGENTS.md §4 requires keyboard access, visible focus and native accessibility (role, name, state); §3 limits dependency licences to `deny.toml`, which allows only `MIT` and `Apache-2.0`, and requires a merged ADR to add an identifier. The comparison of candidates is in [ui-framework-evaluation.md](../ui-framework-evaluation.md). The maintainer chose egui with egui_dock for the prototype on 2026-12-12.

## Decision (proposed)

1. Use `eframe`/`egui` 0.38 and `egui_dock` 0.23 in the L4 shell crate only. No other crate may depend on a UI toolkit or windowing crate.
2. Build eframe with `default-features = false` and features `accesskit`, `clipboard`, `glow`, `wayland`, `x11`. This excludes egui's bundled fonts (`default_fonts`), link opening (`links`) and the system font provider.
3. Ship no font files. The shell loads a user-installed font at runtime (AGENTS.md §3). A separate font ADR is needed before any font is bundled.
4. Add these licence identifiers to `deny.toml`, each only because the listed dependencies need it:

| Identifier | Needed by (prototype lockfile, 2026-12-12) |
|---|---|
| Zlib | `foldhash`, `slotmap` |
| BSL-1.0 | `clipboard-win`, `error-code` (Windows clipboard) |
| BSD-2-Clause | `zerocopy` via OR expressions only; listed for completeness |
| BSD-3-Clause | `moxcms`, `pxfm`, `num_enum` via OR expressions; listed for completeness |
| ISC | `libloading` (dynamic GL loading) |
| Unicode-3.0 | `yoke`, `zerofrom`, `unicode-ident`, `unicode-properties` |

Before merging, re-check whether the OR-expression entries can be dropped, and record every component, licence text and NOTICE in ATTRIBUTION.md as AGENTS.md §3 requires.

## Consequences

- The production workspace (R-002) can adopt the same stack once this ADR is merged. Until then the prototype keeps its own `deny.toml` under `prototypes/ui-shell/`.
- Accessibility of custom widgets (canvas, timeline grid, layer rows) is our responsibility; the prototype has automated checks on the AccessKit tree for tools, layer rows and the canvas. Native screen-reader testing is still outstanding.
- If egui stops meeting the accessibility or licence requirements, only the shell crate needs replacing, because panels talk to toolkit-free view-models.

## Verification so far

`cargo deny check` passes for the prototype workspace with the proposed list (cargo-deny 0.22.3, 2026-12-12, Linux x86_64). It has not been run against the root policy because the production workspace does not exist yet.
