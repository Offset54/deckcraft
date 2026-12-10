# SlideCraft user guide

<p align="center">
  <img src="../assets/app-icon/hicolor/256x256/apps/io.github.offset54.slidecraft.png" width="96" height="96" alt="SlideCraft's provisional mark: two stacked slides with a title bar and a rising chart on an indigo tile">
  <br><em>Provisional mark, awaiting the owner's approval; it may change before the first release.</em>
</p>

SlideCraft is a native presentation app. It aims to make a good-looking deck easy to get: themes
are a real design system, layouts reflow, typography is professional by default, and presenting
works the way PowerPoint users expect. It opens and saves PowerPoint `.pptx` files, and everything
you can do with the mouse an AI agent can do through the same commands.

This guide is for people making decks. Agents and scripts: see [`mcp.md`](mcp.md),
[`control-protocol.md`](control-protocol.md) and `deckcraft-cli --help`. Every key is listed in
[`shortcuts.md`](shortcuts.md).

SlideCraft is based on [DeckCraft](https://github.com/storytold/deckcraft) by the ArtCraft team and
is not made, endorsed or supported by them. The program files keep DeckCraft's names
(`deckcraft`, `deckcraft-cli`).

## Contents

1. [The window](#1-the-window)
2. [Making a deck](#2-making-a-deck)
3. [Themes, variables and modes](#3-themes-variables-and-modes)
4. [Text and typography](#4-text-and-typography)
5. [Shapes, frames and auto layout](#5-shapes-frames-and-auto-layout)
6. [Components and styles](#6-components-and-styles)
7. [Transitions, animation and Smart Animate](#7-transitions-animation-and-smart-animate)
8. [Presenting](#8-presenting)
9. [Comments](#9-comments)
10. [Files: saving, opening, exporting, importing](#10-files)
11. [Plugins and the picture generator](#11-plugins-and-the-picture-generator)
12. [Working with AI agents](#12-working-with-ai-agents)
13. [Keyboard and accessibility](#13-keyboard-and-accessibility)
14. [Preferences and where things are kept](#14-preferences-and-where-things-are-kept)

## 1. The window

- **The ribbon** across the top holds the tabs: File, Home, Insert, Draw, Design, Transitions,
  Animations, Slide Show, Record, Review and View. Tabs for what is selected (Shape Format, Picture
  Format, Table Design and Layout, Chart Design, the diagram tab, Playback) appear beside them.
  The **Quick Access Toolbar** in the title bar keeps the commands you add to it (right-click any
  ribbon control).
- **The thumbnails** on the left show every slide; drag them to reorder, and group them into
  sections.
- **The slide** in the middle is where you edit. Notes go under it (View ▸ Notes).
- **Task panes** open on the right: Format, Animation, Selection, Comments, Designer, Background,
  and SlideCraft's **Variables** and **Assets** panes (View tab).
- **The status bar** shows the slide number, the language and the zoom.

**Views.** Normal is the single-slide view. **Grid view** (View ▸ Grid View, **Ctrl+Alt+B**, ⌘⌥B
on macOS) shows every slide as a zoomable board where you reorder, group into sections and select
many slides at once; the same key goes back. Outline, Notes Page and Reading view are on the View
tab too.

**The command palette** (**Ctrl+Shift+P**, ⌘⇧P) finds any command by name and runs it.

**Dark mode** is View ▸ Dark Mode. It changes the interface only, not your slides.

## 2. Making a deck

1. **File ▸ New** starts a blank deck. You can also start from the sample deck.
2. **Pick a theme** on the Design tab. Each built-in theme has a Light and a Dark mode.
3. **Add slides** with Home ▸ New Slide. Its menu lists the theme's layouts and the **layout
   library**: 34 ready-made layouts (Title, Section, Agenda, Two Columns, Three Up, Four Up, Three
   Stats, Big Number, Quote, Image Left and Right, Full-Bleed Image, Gallery, Comparison,
   Timeline, Process, Team, Logo Wall, Pricing, Key Facts, Chart and Takeaways, Statement,
   Questions, Closing, Contact, Checklist, Before and After, Dashboard and more). They are built
   from the theme's variables, so they restyle when the theme or mode changes, and their
   placeholders say what goes where.
4. **Fill the placeholders**: click one and type, or drop a picture on a picture placeholder.
5. **Tidy up** (**Ctrl+Alt+T**) lines a messy selection up in reading order in an even grid.

Undo and redo (**Ctrl+Z**, **Ctrl+Y** / ⌘⇧Z) cover every change. SlideCraft saves a recovery copy
as you work; after a crash it offers to restore it.

## 3. Themes, variables and modes

A SlideCraft theme is a set of **variables**: colours, numbers (spacing, corner radius, type
sizes), strings (fonts) and true/false values, grouped in **collections**, each with **modes**
such as Light and Dark, or Calm and Bold.

- **Switch a mode** in the Variables pane (View ▸ Variables). Every slide restyles at once. A
  single slide can use another mode than the deck.
- **Bind a property to a variable**: a fill, an outline, a font, a font size, a corner radius, a
  gap or padding, a size, visibility. Change the variable and everything bound to it changes.
- **Aliases** let one variable point at another (a "Primary" colour that is "Brand Blue").
- **Your own collections**: add, rename or delete collections and modes with the "⋯" beside them.

When you save as `.pptx`, the theme's colours and fonts become PowerPoint's theme colours and
fonts; the variables themselves are kept in the file for SlideCraft to read back.

## 4. Text and typography

Text is set with a **paragraph composer**: it chooses line breaks for the whole paragraph, so
spacing is even, as in book typesetting. Its settings are under Home ▸ Line Spacing ▸ Typography:

- **Paragraph Composer** (on for body text; short labels use simple line breaking).
- **Hyphenate** (dictionary hyphenation; off for titles by default).
- **Optical Margins** (punctuation hangs into the margin so edges look straight).
- **Snap to Baseline Grid**, with the grid itself under Design ▸ Baseline Grid, per slide, layout
  or master.

**Text styles** (Home ▸ Text Styles): Title, Subtitle, Heading, Body, Caption, Quote and Big
Number for paragraphs; Strong, Emphasis and Accent for words. They follow the theme's variables.
New Style from Selection makes your own; Update Style to Match Selection changes one everywhere.

**Threaded text**: Shape Format ▸ Link Text Boxes continues text that doesn't fit into the next
box. **Text wrap**: Shape Format ▸ Arrange ▸ Wrap makes text flow around a shape.

**Tables**: Table Design and Layout tabs; Layout ▸ Column sets each column's alignment, including
alignment on the decimal point, and the header row's style.

**Auto-fit** shrinks text that would overflow its box. Right-to-left text, OpenType features and
input methods for every script are supported.

## 5. Shapes, frames and auto layout

- **Select** with a click; Shift adds. **Smart guides** show alignment and equal spacing while you
  drag; hold **Alt** to measure distances. The arrow keys nudge.
- **Inside a group** without ungrouping: double-click, or press **Enter** to select its members;
  **Shift+Enter** or **Escape** goes back up.
- **Frames** (Format pane ▸ Size ▸ Frame & Layout ▸ Frame Selection) are groups with their own box: fill, outline, effects, corner
  radius and optional clipping. **Constraints** say how members follow when the frame resizes.
- **Auto layout** (Format pane ▸ Size ▸ Frame & Layout) flows a frame's members in a row, a
  column, a wrapping row or a grid with fixed, hug-content or fractional (`fr`) tracks, with
  padding and gaps. Members hug, fill or keep a fixed size.
- **Vector networks** (Shape Format ▸ Convert to Vector Network) let points join any number of
  segments. The pen, curve, freeform and scribble tools are on the Draw and Insert tabs.
- **Editable booleans** (Shape Format ▸ Merge Shapes): union, subtract, intersect and exclude keep
  their parts, so you can still move and edit them.
- **Effects** (Format pane ▸ Effects): shadows, glow, soft edges, layer blur, background blur
  (frosted glass), noise, and **Display P3** colour for wide-gamut screens.
- Numeric fields accept arithmetic (`120/2`) and can be dragged to scrub the value.

## 6. Components and styles

The **Assets pane** (View ▸ Assets) holds the deck's reusable parts:

- **Components**: make one from a selection (**Ctrl+Alt+K**). Insert **instances** of it on any
  slide; edit the main component and every instance follows, keeping the changes you made to it
  (overrides). Components can have **variants** (On/Off, Small/Large) and **properties** (text,
  true/false, which component to show). "⋯" beside a component renames it, adds or removes
  properties, or deletes it.
- **Paint, effect and grid styles**: a named fill, effect or layout grid used across the deck.
  Changing the style changes every shape that uses it; changing one shape's fill another way
  detaches that shape.

## 7. Transitions, animation and Smart Animate

- **Transitions** tab: fades, pushes, Morph and the rest, with timing and sound.
- **Smart Animate** matches layers between two slides by their identity (a duplicated slide's
  shapes keep it), then by layer name, and animates what changed: position, size, colour, and the
  members of an auto layout frame that goes from a row to a column. Easing: ease in and out, ease
  in, ease out, linear, bouncy. In `.pptx` it becomes PowerPoint's Morph.
- **Animations** tab: entrance, emphasis, exit and motion paths, with the Animation pane for order
  and timing.

## 8. Presenting

- **Slide Show ▸ From Beginning** (**F5**) or **From Current Slide** (**Shift+F5**).
- In the show: **→**, **Space** or **N** for next; **←** or **P** for previous; a number then
  **Enter** goes to that slide; **B** or **W** blanks the screen; **G** shows every slide; **Z**
  zooms; **Ctrl+P** pen, **Ctrl+L** laser; **E** erases ink; **Escape** ends.
- **Presenter view** shows your notes, the next slide, a timer and, with a talk length set (Slide
  Show ▸ Talk Length), how far ahead or behind you are. **T** pauses the timer, **R** resets it,
  **[** and **]** resize the notes.
- **Rehearse Timings** records how long each slide takes, with Pause and Repeat; the whole
  rehearsal is one undo step.
- **Interactive slides** (turn on Preferences ▸ Labs): polls and alignment scales that the audience
  answers by clicking during the show, with results kept in the deck, and prototype links that
  jump to a slide with an animation. They are experimental.

## 9. Comments

Review ▸ New Comment (**Ctrl+Alt+M**) pins a comment to the selected layer, or to the slide. A pin on a layer
follows it when it moves. Reply, resolve and reopen in the Comments pane, and filter it by All,
Open or Resolved. Comments are kept in `.pptx` as PowerPoint's comments.

## 10. Files

| Format | Open | Save | Notes |
|---|---|---|---|
| **SlideCraft** `.slidecraft` | ✔ | ✔ (default) | Keeps everything: variables, components, auto layout, interactive slides. A documented archive ([spec](slidecraft-format.md)) |
| DeckCraft `.deckcraft` | ✔ | ✔ | DeckCraft's own package; saving upgrades an old one |
| PowerPoint `.pptx` | ✔ | ✔ | SlideCraft-only features are kept in extensions PowerPoint ignores; PowerPoint sees the closest static result |
| PowerPoint 97–2003 `.ppt` | ✔ | — | Import only |
| Figma `.fig`, InDesign IDML | ✔ (File ▸ Import Figma or IDML…) | — | Best effort: frames or pages become slides; what doesn't map is listed |
| PDF | — | ✔ | Screen, **PDF/X-4** for print (CMYK, FOGRA39) or **PDF/A-2b** for archiving (File ▸ Export ▸ Create PDF Document) |
| PNG, JPEG, TIFF, BMP, GIF | — | ✔ | One picture per slide, or an animated GIF |

`deckcraft-cli inspect FILE` shows what a `.slidecraft` file holds without opening the app.

SlideCraft does not check for updates (it would have found DeckCraft's). New versions are
published at <https://github.com/Offset54/deckcraft>.

## 11. Plugins and the picture generator

**Plugins** (Insert ▸ Plugins ▸ Import Plugin…) are small WebAssembly programs that add commands.
They run in a sandbox with limits on time and memory, change the deck only through SlideCraft's
own commands (one undo step per run), never reach the network, and read or write files only if you
switch that on for the plugin. See [`plugins.md`](plugins.md).

**Generate Picture…** (Insert tab) sends a prompt to a picture-making program *you* set up on your
own computer (Preferences ▸ Image generation) and fills the shape with the result. It is off until
you set it up, and SlideCraft itself makes no network calls. See
[`image-generation.md`](image-generation.md).

## 12. Working with AI agents

Every action is a command, and agents reach the same commands through the MCP server
(`deckcraft-cli mcp`). An agent can build a whole deck from an outline with `make_deck`: it picks
library layouts, fills them, applies the theme, tidies pictures, fits text and renders previews.
To let an agent work in the open window, start SlideCraft with `--control`; agents then open and
save files only in the agent folders (Preferences ▸ AI Integrations). See [`mcp.md`](mcp.md).

## 13. Keyboard and accessibility

SlideCraft can be used entirely from the keyboard:

- **Key tips**: press and release **Alt** (or press **F10**; on macOS only F10) and each ribbon tab
  shows a letter. Type it to open the tab, then type a control's letters to use it. **Alt** with a
  tab's letter opens the tab at once.
- **Ctrl+Shift+P** opens the command palette.
- **F6** and **Shift+F6** move between the ribbon, the thumbnails, the slide and the open pane;
  **Tab** and **Shift+Tab** move through controls; **Enter** or **Space** presses the focused one.
- On the slide, **Tab** and **Shift+Tab** select the next and previous object, the arrow keys nudge
  it, and **Enter** edits its text or goes into a group.

The full list is in [`shortcuts.md`](shortcuts.md).

**Screen readers.** SlideCraft describes its interface through the system's accessibility service
(AccessKit: UI Automation on Windows, NSAccessibility on macOS, AT-SPI on Linux). Every control has
a name and a role; the Selection pane lists a slide's objects in reading order, and the Reading
Order pane marks pictures that need alt text (right-click ▸ Edit Alt Text).

**Contrast.** The interface keeps text at 4.5:1 and controls at 3:1 in Light and Dark mode
(View ▸ Dark Mode), and Preferences sets the interface size. The layout library is checked in
every built-in theme, Light and Dark, for text contrast on slides.

## 14. Preferences and where things are kept

Preferences (**Ctrl+,**, ⌘,) hold the interface language and size, AutoCorrect, Labs,
the picture generator and AI Integrations.

Settings are kept in `%APPDATA%\SlideCraft` (Windows), `~/Library/Application Support/SlideCraft`
(macOS) or `~/.config/slidecraft` (Linux). Agents' files go to `Documents/SlideCraft/Agents` unless
you choose other folders.
