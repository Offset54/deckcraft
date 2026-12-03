# 009: Answers to the open questions of the Phase 7 report

> **Decided:** 2026-12-03 by the owner ("go with the recommendations") · **Status:** applied on
> `claude/phase-7-extensibility` · **Closes:** [Phase 7 report](../reports/phase-7.md) §5 items
> 1–5

## Decisions

Each answer keeps what Phase 7 shipped, so no code changed.

| Question | Decision | What changed |
|---|---|---|
| Who may set up the image generator? (§5.1) | **Only the person**: Preferences ▸ Image generation, or `deckcraft-cli mcp --image-generator`. No command, control-channel or MCP call sets it, so an agent can use the hook but can't choose the program it runs | Nothing; as shipped ([`image-generation.md`](../image-generation.md)) |
| Plugin file access: one switch, per folder, or per run? (§5.2) | **One switch per plugin** (`plugin.grant {id, files}`), off until the person grants it, lost when a new version is imported, and still inside any automation roots in force | Nothing; as shipped ([`plugins.md`](../plugins.md) §2) |
| A parameter form for the Plugins menu? (§5.3) | **Phase 8 polish.** Until then the menu runs a plugin's commands with their default parameters; `plugin.run {params}` takes others | Nothing now; on the Phase 8 list |
| `make_deck`: layouts by rule, or left to the agent? (§5.4) | **By rule**, as shipped. An agent can still name a layout per slide, and the rule only picks for slides that name none | Nothing; as shipped ([`mcp.md`](../mcp.md), "Make me a deck") |
| PowerPoint's own shape anchors for modern comments in `.pptx`? (§5.5) | **Not written.** Pins keep riding in SlideCraft's slide extension, and PowerPoint sees each comment's place on the slide. Revisit only if a check in PowerPoint becomes possible | Nothing; as shipped |

## Still open

Not part of this decision, and still waiting on the owner:
- the Phase 6 report's §5, first the `.slidecraft` name clash (the extension stays in
  `brand::NATIVE_EXT`);
- shared crates, branches and merging, and the installer identity step (decision 007);
- the craft-libs slots and the 2026-12-14 date (decision 004).

Corpus item 7 (deck 11's narration length) stays out of scope.
