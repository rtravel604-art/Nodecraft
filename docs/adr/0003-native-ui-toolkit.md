# ADR 0003: Native UI toolkit and dependency licences

Status: Proposed
Date: 2026-12-12
Review updated: 2026-12-13

## Context

R-009 needs a native Rust UI toolkit. Review the [framework evaluation](../ui-framework-evaluation.md) and [Craft licence standard](https://github.com/storytold/craft-contrib/blob/main/standards/licences.md). AGENTS.md §3 requires an approved and merged ADR before adding licences to the root policy. The experimental workspace uses eframe and egui 0.38.0 and egui_dock 0.23.0.

## Proposed decision

- Confine UI toolkit and windowing dependencies to the shell. Keep the experimental Cargo workspace separate from the production roadmap.
- Keep eframe defaults disabled. Enable AccessKit, clipboard, Glow, Wayland and X11. Clipboard supports text editing. Glow is the selected renderer. The Linux features preserve both windowing paths. Bundled fonts, link opening, persistence and wgpu are outside this configuration. Use fonts installed by the user at runtime.
- Add `Zlib`, `BSL-1.0`, `ISC` and `Unicode-3.0` to the root allowlist. Use the root policy for the implementation workspace.

### Lockfile and licence evidence

The chains below begin at `nc_shell` via `eframe 0.38.0`. They come from the reviewed `Cargo.lock` and published manifests. Lockfile membership includes optional and target-specific paths. Cross-target Cargo resolution and cargo-deny still need to confirm the active graph.

| Identifier | Locked components and licence expressions | Representative dependency chains and decision |
|---|---|---|
| Zlib | [foldhash 0.1.5](https://crates.io/crates/foldhash/0.1.5), [foldhash 0.2.0](https://crates.io/crates/foldhash/0.2.0), [slotmap 1.1.1](https://crates.io/crates/slotmap/1.1.1), [zlib-rs 0.6.9](https://crates.io/crates/zlib-rs/0.6.9), all `Zlib` | Wayland clipboard → arboard → wl-clipboard-rs → tree_magic_mini → petgraph → hashbrown → foldhash 0.1.5. The reviewed lock also contains egui-wgpu → wgpu → hashbrown → foldhash 0.2.0 and glow → slotmap (WebAssembly). The PNG path is image → png → flate2 → zlib-rs. Propose for native dependencies. |
| BSL-1.0 | [clipboard-win 5.5.0](https://crates.io/crates/clipboard-win/5.5.0), [error-code 3.4.0](https://crates.io/crates/error-code/3.4.0), both `BSL-1.0` | egui-winit → arboard → clipboard-win → error-code on Windows. Propose to retain text clipboard behaviour. |
| BSD-2-Clause | [zerocopy 0.8.66](https://crates.io/crates/zerocopy/0.8.66), `BSD-2-Clause OR Apache-2.0 OR MIT` | ahash → zerocopy. An existing MIT or Apache-2.0 option satisfies the expression. The reviewed lock does not contain arrayref. Omit this addition. |
| BSD-3-Clause | [moxcms 0.8.2](https://github.com/awxkee/moxcms/blob/0.8.2/Cargo.toml) and [pxfm 0.2.1](https://github.com/awxkee/pxfm/blob/0.2.1/Cargo.toml), both `BSD-3-Clause OR Apache-2.0`. [num_enum 0.7.6](https://crates.io/crates/num_enum/0.7.6), `BSD-3-Clause OR MIT OR Apache-2.0`. | image → moxcms → pxfm. winit → android-activity → num_enum is an Android lockfile path. Apache-2.0 satisfies these expressions. The reviewed lock does not contain tiny-skia or tiny-skia-path. Omit this addition. |
| ISC | [libloading 0.8.9](https://crates.io/crates/libloading/0.8.9), `ISC` | glutin's EGL feature → libloading. Propose for native GL loading. |
| Unicode-3.0 | [yoke 0.8.4](https://crates.io/crates/yoke/0.8.4) and [zerofrom 0.1.8](https://crates.io/crates/zerofrom/0.1.8), both `Unicode-3.0`. [unicode-ident 1.0.27](https://crates.io/crates/unicode-ident/1.0.27) and [unicode-properties 0.1.5](https://crates.io/crates/unicode-properties/0.1.5), both `(MIT OR Apache-2.0) AND Unicode-3.0`. | egui → epaint → harfrust → yoke → zerofrom. egui → epaint → unicode-properties. A lockfile path to unicode-ident runs through wasm-bindgen-shared. Propose for the native text stack. The MIT or Apache-2.0 alternatives do not satisfy the Unicode clause. |

All four proposed additions are on the Craft list. Review actual licences, copyright notices and source access for the resolved implementation before approving the dependency change. Include the reviewed texts and notice record with that implementation.

## Acceptance gates

1. Review and merge this decision and root policy separately before merging dependent Rust changes.
2. Run locked dependency checks with the root policy for the supported native targets and review any additional active licence terms. Remove the old prototype allowlist.
3. Verify AccessKit output, keyboard navigation and native Windows startup. Linux and macOS coverage require separate evidence.
4. Track the experimental implementation under issue #9. Production items R-002, R-003, R-009 and F-001 remain open.

## Review evidence for issue #10, 2026-12-13

The standalone model and theme have no toolkit dependencies. The shell uses egui through eframe. Both direct toolkit dependencies disable defaults. Retaining clipboard supports text editing. Removing it would require retesting clipboard behaviour and checking whether Windows and Wayland dependencies remain reachable. The prior default-feature comparison cannot establish which packages ship.

Of 371 registry versions, 351 archives matched the lockfile locally. Twenty have matching registry index records only. Reconcile target-specific, build and development edges with Cargo metadata before deciding which additions are necessary. The proposed BSD omissions depend on choosing the documented alternatives for all active packages. Check any remaining OR expressions containing copyleft options against the Craft standard before approval.

The earlier Windows model and theme runs passed 29 and 2 tests respectively. Native compilation and cargo-deny stopped during resolution. Keyboard docking, focus tooltips, unequal panel heights, platform font startup, AccessKit and native screen-reader behaviour remain open. The standalone prototype cannot establish production readiness.

Before redistribution, verify every selected licence against the exact package, preserve copyright and licence wording, and retain applicable upstream notices. Review issue #9 after the decision merges and repeat the checks against the resulting main revision.
