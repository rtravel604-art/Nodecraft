# Feature naming

Nodecraft uses independently chosen, descriptive names for its own features. Feature descriptions, interface text, tooltips, help and behavioural specifications are written in our own words. Permitted public documentation may inform our understanding of functionality, but proprietary wording must not be copied or superficially rephrased.

Common descriptive and technical terms may be used in accordance with [AGENTS.md](../AGENTS.md) and its pinned naming standard. Accurate references to external products, file formats and interoperability, together with required attribution and non-affiliation notices, remain intact.

## Naming decisions

Record new or changed names as dated entries, including the chosen name, reason, relevant sources, checks performed, findings and decision, in accordance with AGENTS.md. Mark unperformed checks as unverified. Unclear names should not ship without a documented decision. Naming checks do not constitute legal trademark clearance.

### 2026-12-15 · Prototype Paint (issue #18)

The prototype retains Paint, Lasso, Rectangle, Polygonal Lasso, Gap Tolerance, and the four existing level names. Paint Mode shows Paint, Repaint and Paint Unpainted. Internal Both, Recolour and Empty values remain stable.

The [Harmony 25 legal notices](https://docs.toonboom.com/help/harmony-25/premium/about/legal.html) and [drawing tool table](https://docs.toonboom.com/help/harmony-25/advanced/drawing/about-drawing-tool.html) were consulted through public excerpts on 2026-12-15. Repaint and Paint Unpainted also appear in the table. [Adobe](https://helpx.adobe.com/photoshop/desktop/make-selections/freehand-selections/draw-straight-edged-segments-of-a-selection-border.html), [Photopea](https://www.photopea.com/learn/creating-selections) and [GIMP](https://docs.gimp.org/3.0/fi/gimp-tool-free-select.html) document polygon selection. [Clip Studio Paint](https://help.clip-studio.com/en-us/manual_en/330_selection/Selection_area.htm) and Photopea document lasso and rectangle selection. [Krita](https://docs.krita.org/en/reference_manual/tools/fill.html) documents gap closure with different wording.

Same-use evidence for the exact paint and tolerance labels remains incomplete. USPTO, EUIPO/TMview and WIPO result checks remain unverified. The registry entry pages did not provide usable results at Gate A. These are descriptive experimental labels pending the remaining checks.

### 2026-12-19 · Prototype Point Edit (issue #17)

The prototype keeps Point Edit, Lasso, Rectangle, Point selection, Single, Add to selection, Curve type, Smooth, Corner, Handle editing, Linked, Independent and Smoothing. New labels: Smooth strokes, Add points, Apply curve type, Delete points, Show points, Selected points, Previous point, Next point, and the field names Point, Incoming handle and Outgoing handle with X and Y. New hints and status text were written for this change. The labels describe the actions in ordinary words and contain no product, company or feature brand. Internal IDs are the `Msg` variants and the `drawing.edit_paths` command name.

Common-use evidence, from web search results on 2026-12-19 (search excerpts; pages not opened in full):

| Label | Evidence |
|---|---|
| Add points, Delete points | [Reallusion Cartoon Animator manual, Editing Path](https://manual.reallusion.com/Cartoon-Animator/Content/Resources/5.2/08-Animation/Path-Animation/Adding-Deleting-Anchor_Points.htm) has an Add Points button and deletes selected points. [Pixelmator Pro, Edit vector paths](https://support.apple.com/guide/pixelmator-pro/pix96f612bcc/mac) adds a point by double-clicking a segment and deletes selected points. [Microsoft Expression Design, Add or remove a point on a path](https://learn.microsoft.com/en-us/previous-versions/visualstudio/design-tools/expression-studio-2/cc294955(v=expression.10)) describes adding and removing points. |
| Smooth strokes | [Autodesk Maya 2017, Simplify stroke path curves](https://help.autodesk.com/cloudhelp/2017/ENU/Maya/files/GUID-D9ABBC0B-8FDD-48DE-A968-D175F72DA26F.htm) describes removing excess points from painted strokes to smooth them. [Adobe Illustrator, Simplify paths](https://helpx.adobe.com/illustrator/using/simplify_paths.html) and [Adjust path smoothness](https://helpx.adobe.com/illustrator/desktop/draw-shapes-and-paths/modify-paths/adjust-path-smoothness.html) use smooth and simplify descriptively. The exact phrase was not found. |
| Apply curve type | [Microsoft Expression Design, About corners versus curves](https://msdn.microsoft.com/en-us/library/cc294502.aspx), [Adobe Illustrator, Convert anchor points on a path](https://helpx.adobe.com/illustrator/desktop/draw-shapes-and-paths/modify-paths/convert-anchor-points-on-a-path.html) and [Corel Painter, Adjusting curvature](https://product.corel.com/help/Painter/540111155/Corel-Painter-en/Corel-Painter-Adjusting-curvature.html) describe converting points between smooth and corner. The exact phrase was not found. |
| Show points, Previous point, Next point, Selected points, Incoming handle, Outgoing handle | No same-use examples were collected. These are plain descriptions of the control. |

Vendor check: the [Harmony 25 Premium legal notices](https://docs.toonboom.com/help/harmony-25/premium/about/legal.html), Trademarks (publication date 2026-03-26, read 2026-12-19), list Toon Boom as a registered trademark and Harmony and the Toon Boom logo as trademarks. No new label uses them.

Registry checks: USPTO, EUIPO/TMview and WIPO were **not performed** (unverified). On 2026-12-19 the [USPTO search](https://tmsearch.uspto.gov/) loaded behind a browser bot-protection challenge, the [WIPO Global Brand Database](https://branddb.wipo.int/) served a captcha, and [TMview](https://www.tmdn.org/tmview/) served only a script shell. Each needs a person to search in a browser.

Decision: keep the labels for the experimental shell. Evidence is incomplete for the phrases noted above. This is not trademark clearance.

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

### 2026-12-13: keyboard panel moving and new status messages (issue #9)

- **Chosen labels:** "Move panel" (Window menu submenu) with the destinations "To the left edge", "To the right edge", "To the top edge", "To the bottom edge" and "To a floating window". The existing canvas overlay labels ("Zoom in", "Zoom out", "Rotate" and their tooltips) keep their wording and now go through the message catalogue. New status sentences cover moved or unmovable panels and empty or reserved workspace names. Internal identifiers are the `DockEdge` values and `Msg` variants. They are not user-facing.
- **Reason:** the keyboard alternative to dragging dock tabs that [workspace design](workspace-design.md) calls for. The labels describe the action in ordinary words and contain no product, company or feature brand.
- **Common-use evidence**, from search-result excerpts on 2026-12-13 (pages not opened in full):
  - [Visual Studio Code, Custom Layout](https://code.visualstudio.com/docs/configure/custom-layout): "Move Panel Left" and "Move Panel Right" commands for repositioning a panel.
  - [Teledyne CARIS HPD 6.5 Command Reference, Move Panel](https://docs.teledynecaris.com/docs/6.5/caris%20hpd/CARIS%20HPD/M.066.18.html): a "Move Panel" command.
  - [Adobe Photoshop help, move panels](https://helpx.adobe.com/ca/photoshop/desktop/get-started/learn-the-basics/move-panels.html): moving panels in a workspace.
  - [Dockview, Move panels](https://dockview.dev/docs/core/panels/move): moving a panel to the left, right, top or bottom of a group.
- **Vendor check:** the vendor's legal notices recorded above list Toon Boom, Harmony and its logo as marks. None of the new labels uses them.
- **Registry checks:** USPTO, EUIPO/TMview and WIPO searches were **not performed**. This environment's network policy refused connections to those registries (unverified).
- **Decision:** keep the labels for the experimental shell. This is not trademark clearance.

### 2026-12-13 — Select in the experimental shell, issue #16

The review revision retains these feature names and uses the existing input-error message to describe finite coordinate and rotation inputs. Outstanding name and registry checks still apply.

Keep the existing Select, Lasso, Rectangle, Position X/Y (px), Rotation (°), Scale X/Y (%) and Lock ratio labels. Their accessible names use the same text and units. Selected strokes reports a count. Individual checkbox names combine the layer name with Stroke and its drawing index. The error message describes valid input ranges.

Flip Horizontal and Flip Vertical describe actions. Descriptive uses reviewed on 2026-12-13 include [Microsoft Word, Flip an object](https://support.microsoft.com/en-us/word/rotate-or-flip-a-text-box-shape-wordart-or-picture-in-word), [Adobe Photoshop, Transform options](https://helpx.adobe.com/uk/photoshop/desktop/crop-resize-transform/transform-manipulate-reshape/transformation-options-in-adobe-photoshop.html) and the adverb variants in [LibreOffice Help, Flip](https://help.libreoffice.org/latest/en-GB/text/shared/01/05240000.html). Used as naming evidence only.

No overlap with marks in the vendor notices previously recorded above. A fresh vendor page check was unavailable. [USPTO](https://tmsearch.uspto.gov/), [TMview](https://www.tmdn.org/tmview/) and [WIPO](https://branddb.wipo.int/) did not expose searchable records through the review tool. Registry searches including variants, full vendor symbol checks and independent examples for the count and stroke labels remain unverified. Keep these working labels for prototype review only. No trademark clearance or release decision.

### 2026-12-13 - Polygonal Lasso

The maintainer approved **Lasso** for the freehand gesture and **Polygonal Lasso** for the point-by-point gesture. **Rectangle** keeps its existing name. Descriptive uses of Polygonal Lasso for straight-sided selections were checked on 2026-12-13 in [Adobe's selection documentation](https://helpx.adobe.com/photoshop/using/tool-techniques/polygonal-lasso-tool.html), [Photopea's selection guide](https://www.photopea.com/learn/creating-selections), and [Pixlr's toolbar guide](https://pixlr.com/blog/support/the-pixlr-editor-toolbar-explained/). The label does not appear in the trademark list in [Toon Boom's Harmony 24 Premium legal notices](https://docs.toonboom.com/help/harmony-24/premium/about/legal.html). Full vendor symbol checks and USPTO, EUIPO/TMview and WIPO checks for this label and its variants remain unverified.
