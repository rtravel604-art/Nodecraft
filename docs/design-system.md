# Design system

This document describes the proposed design. Its production behaviours and accessibility requirements are acceptance criteria. Experimental implementation and verification are tracked in issue #9.

**Status:** Proposed. Tokens are defined in Rust (`nc_theme`); components in `nc_shell::widgets`. All values are original to Nodecraft.

## 1. Tokens

### Colour (dark / light)

| Token | Dark | Light | Use |
|---|---|---|---|
| `bg.app` | `#1B1D21` | `#EEF0F3` | Window background |
| `bg.panel` | `#23262B` | `#F8F9FA` | Panel body |
| `bg.raised` | `#2C3036` | `#FFFFFF` | Inputs, buttons |
| `bg.hover` | `#343941` | `#E4E8ED` | Hover |
| `bg.pressed` | `#3D434C` | `#D6DCE3` | Pressed |
| `bg.selected` | `#1A3F4F` | `#CDE8F2` | Selected rows/cells |
| `border` | `#3A3F47` | `#C5CBD3` | Separators |
| `border.strong` | `#808995` | `#6E7782` | Control outlines (≥3:1) |
| `text` | `#E7E9EC` | `#1C1F23` | Body text |
| `text.muted` | `#A9AFB8` | `#4D555F` | Secondary text (≥4.5:1) |
| `text.disabled` | `#6D747D` | `#8D949C` | Disabled (exempt, plus disabled role) |
| `accent` | `#3FB6C9` | `#0F7489` | Active tool bar, playhead, links |
| `accent.text` | `#0D1A1E` | `#FFFFFF` | Text on accent |
| `focus` | `#FFC94D` | `#B24E00` | Focus ring |
| `danger` | `#F07067` | `#B3261E` | Destructive |
| `canvas.paper` | `#FFFFFF` | `#FFFFFF` | Camera frame fill |
| `canvas.outside` | `#2A2D32` | `#C9CED5` | Outside camera |
| `timeline.exposure` | `#4C7FA8` | `#3D72A3` | Exposure block |
| `timeline.key` | `#E7E9EC` | `#1C1F23` | Exposure start marker |

A unit test computes WCAG contrast for every text/background and control/background pair and fails below 4.5:1 / 3:1.

### Typography

| Token | Size (logical px) | Weight | Use |
|---|---|---|---|
| `type.body` | 13 | Regular | Default |
| `type.small` | 11 | Regular | Ruler numbers, status |
| `type.label` | 12 | Medium | Field labels |
| `type.heading` | 14 | Semibold | Panel titles |
| `type.mono` | 12 | Regular | Numeric fields, diagnostics |

Fonts are loaded at runtime from the user's system (no font files ship until a font ADR is approved). Fallback chain per platform, any open-licensed sans serif; the UI must render correctly with any of them.

### Spacing and size

`space.1`=2, `space.2`=4, `space.3`=8, `space.4`=12, `space.5`=16, `space.6`=24. `radius.sm`=3, `radius.md`=5. `size.control`=24, `size.row.layer`=28, `size.tool`=36, `size.icon`=18, `size.splitter`=4 (hit 8), `size.focus_ring`=2.

## 2. Component states

Every interactive component defines: default, hover, pressed, selected/checked, disabled, focus-visible. Focus is always the `focus` ring, independent of the other states, so it remains visible on selected items.

## 3. Components

| Component | Notes | Accessibility |
|---|---|---|
| Button / icon button | Icon buttons always have a tooltip and accessible name | role button; name = label |
| Toggle button | Tools, visibility, lock | role toggle; pressed state |
| Slider + numeric | Slider paired with an editable numeric field; arrows step, Shift ×10 | role slider; value, min, max |
| Numeric input | Drag-to-scrub label, typed entry, units, validation message | role spinbutton |
| Dropdown | Opens popover list; type-ahead | role combobox |
| Checkbox | Box + label | role checkbox |
| Segmented control | 2–4 mutually exclusive options | radio group |
| Tabs | Panel tabs, close button revealed on hover and focus | tab list / tab |
| Menu / context menu | Mnemonics, shortcut hints, submenus | menu / menuitem |
| Tooltip | 500 ms delay; also shown on keyboard focus | description |
| Scrollbar | 8 px, expands on hover; keyboard via panel | scrollbar |
| Dialog | Modal, focus trapped inside, Esc cancels, default button | dialog |
| Splitter | Draggable and keyboard-movable | separator (focusable) |
| Docking controls | Drop-zone overlay with five targets | announced target |
| Swatch | Colour chip with hex in name (not colour alone) | button; name includes colour value |

## 4. Icons

Original icons drawn from code as vector paths on an 18 px grid, 1.5 px strokes, rounded joins. Designs (described, not traced):

- Select: arrow pointer with a small dashed square at its tail.
- Pencil: diagonal pencil with angled tip.
- Eraser: tilted rectangular block with a band.
- Paint: drop falling into an open container.
- Point Edit: curve with two square points and one handle line.
- Layer visible / hidden: open eye / eye with slash. Lock: padlock open/closed.

Each icon has a test rendering at 1×, 1.5× and 2× to check it stays legible.
