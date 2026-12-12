# Nodecraft

![Status: initial development](https://img.shields.io/badge/status-initial%20development-yellow)
![Licence: MIT OR Apache-2.0](https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue)

An independent, open-source 2D animation project in Rust, designed for local-first workflows, clean-room development and command-based automation.

**Development status: Initial development.** No functional application, verified platform support or production release is currently available.

## Goals

- Frame-by-frame and cut-out animation.
- Vector and bitmap drawing.
- Timeline and Xsheet workflows.
- Colour palettes, rigging, sound and rendering.
- Node-based effects and compositing.
- An original native Rust interface without web views.
- Shared commands for desktop and automation workflows.
- Accessibility, reliability, performance and local-first operation.

## Reference software

Nodecraft takes professional 2D animation workflows in Toon Boom Harmony as a behavioural reference. Toon Boom Harmony is a commercial product; Nodecraft is an independent project and is not affiliated with, sponsored by or endorsed by Toon Boom Animation. The reference name is used for identification only. No compatibility is currently claimed.

## Clean-room development

Nodecraft is independent and is not affiliated with or endorsed by any commercial animation product or vendor.

Development uses permitted public documentation, published specifications and independently authored behavioural specifications. When a proprietary reference application is operated, observation and implementation must take place in separate agent sessions. Implementers must not operate that application or inspect its installation.

Proprietary code, assets and protected expression must not be copied. Assets and fixtures must have documented provenance and comply with applicable licensing requirements.

## Privacy and security

Personal information, credentials, private observation captures, private session records and local verification reports must not be committed. Follow the [manual privacy checklist](docs/privacy.md) before each commit, push or publication. Sensitive findings and suspected vulnerabilities must be reported privately to the maintainer, not in public issues or pull requests.

## Development approach

- Establish governance and behavioural requirements before implementation.
- Maintain independent implementation and accurate provenance records.
- Use original or appropriately licensed assets and fixtures.
- Verify behaviour through meaningful tests and review.
- Record actual verification results and limitations without unsupported claims.
- Follow the repository's contributor and agent rules.

## Project status

All planned application features are initially unimplemented. Architecture, roadmap, feature tracking, source records and verification requirements will be maintained in the project documentation as it is established.

Build instructions and release information will be added when verified.

## Platform support

| Platform | Target | Verification |
|---|---|---|
| Windows | Planned | Not verified |
| macOS | Planned | Not verified |
| Linux | Planned | Not verified |
| FreeBSD | To be determined | Not verified |
| Web (WebAssembly) | To be determined | Not verified |

These are proposed targets, not current support claims. Platform support will be advertised only after applicable build and runtime verification and licensing review.

## Licence

Nodecraft is dual-licensed under the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option (`MIT OR Apache-2.0`). Third-party components retain their applicable licences.
