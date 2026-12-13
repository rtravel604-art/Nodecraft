# Feature naming

Nodecraft uses independently chosen, descriptive names for its own features. Feature descriptions, interface text, tooltips, help and behavioural specifications are written in our own words. Permitted public documentation may inform our understanding of functionality, but proprietary wording must not be copied or superficially rephrased.

Common descriptive and technical terms may be used in accordance with [AGENTS.md](../AGENTS.md) and its pinned naming standard. Accurate references to external products, file formats and interoperability, together with required attribution and non-affiliation notices, remain intact.

## Naming decisions

Record new or changed names as dated entries, including the chosen name, reason, relevant sources, checks performed, findings and decision, in accordance with AGENTS.md. Mark unperformed checks as unverified. Unclear names should not ship without a documented decision. Naming checks do not constitute legal trademark clearance.

### 2026-12-12: Point Edit (tool label)

- **Chosen name:** "Point Edit" for the tool that edits curve points and handles. Internal ID `tool.contour_edit`; "contour" kept as a hidden search alias.
- **Reason:** the working name in the UI brief may match a distinctive feature name in the reference product. "Point Edit" describes the behaviour in our own words.
- **Checks:** vendor trademark lists, USPTO, EUIPO/TMview and WIPO searches and three common-use examples were **not performed** (unverified). The name is used only in the UI prototype and must not ship before these checks are recorded.

### 2026-12-12: other prototype labels

The prototype also uses Select, Pencil, Eraser, Paint, Tool properties, Layers, Timeline, Exposure sheet, Drawing library, Node graph and the workspace names Drawing, Animation, Rigging, Compositing and Audio. These are treated as ordinary descriptive words; the checks above were **not performed** for them either (unverified).

### 2026-12-13 review for the experimental shell

Public documentation reviewed or consulted through indexed excerpts on 2026-12-13:

- [Toon Boom Harmony 25 Premium, Legal Notices](https://docs.toonboom.com/help/harmony-25/premium/about/legal.html), Trademarks. The vendor lists Toon Boom, Harmony and its logo as marks. These are reference names only.
- [Toon Boom Harmony 25 Essentials, About Drawing Tools](https://docs.toonboom.com/help/harmony-25/essentials/drawing/about-drawing-tool.html), tool table (indexed excerpt). The vendor uses Pencil and Contour Editor as tool labels. The prototype continues to use Point Edit for its own proposed behaviour.
- [OpenToonz 1.7.1, Working in Xsheet/Timeline](https://opentoonz.readthedocs.io/en/latest/working_in_xsheet.html), introduction. Uses Timeline, layers and exposure sheet descriptively for timing drawings.
- [Krita 5.3, Animation Timeline Docker](https://docs.krita.org/en/reference_manual/dockers/animation_timeline.html), Overview. Uses animation, timeline and layers to describe its own controls.
- [Blender 5.3, Timeline](https://docs.blender.org/manual/en/latest/editors/timeline.html), introduction (indexed excerpt). Uses timeline descriptively for frame navigation and animation playback.

| Labels reviewed | Evidence and decision |
|---|---|
| Timeline, Layers | Existing Craft guidance gives Layers as an example of ordinary descriptive usage. Timeline has three independent public manual examples. Retain the working labels. |
| Select, Pencil, Eraser, Paint, Tool Properties | These describe the intended tools and panel. The evidence above gives partial vendor and descriptive-use coverage. Keep the working labels for the experimental shell pending the remaining checks. |
| Drawing, Animation, Rigging, Compositing, Audio | These describe workflow areas. The independent-use and registry records are incomplete. Keep the working labels for the experimental shell. |
| Exposure Sheet, Node Graph, Render Preview | Exposure sheet has independent descriptive evidence in OpenToonz. Other descriptive-use checks are incomplete. Keep the working labels for the experimental shell. |
| Point Edit | Use independent concrete wording for point editing with existing internal ID `tool.contour_edit`. Same-use and registry evidence remain incomplete. Keep prototype-only pending review. |

USPTO, EUIPO/TMview and WIPO result checks remain unverified. The [USPTO search](https://tmsearch.uspto.gov/), [EUIPO search entry point](https://www.euipo.europa.eu/en/search-ip) and [WIPO Global Brand Database](https://branddb.wipo.int/) did not provide usable result records through this review. No registry clearance or shipping decision is recorded.
