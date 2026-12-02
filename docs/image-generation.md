# Image generation hook

> **Status:** Phase 7 (2026-12-01), [decision 006](decisions/006-image-generation-hook.md). Off
> until you set it up. Desktop app and command line only.

SlideCraft can ask a program on your computer to make a picture for a shape or placeholder and
use it as the shape's fill. You choose the program; SlideCraft only starts it. **SlideCraft itself
makes no network call.** Whatever the program does, it does because you set it up that way.

## Setting it up

- **Desktop app:** Preferences ▸ Image generation. Name the program (a path, or a name on your
  `PATH`), its arguments (one per line), and how long it may run (default 120 s, at most 600 s).
  Leave the program empty to turn the hook off.
- **Command line and MCP server:** `deckcraft-cli mcp --image-generator PROGRAM
  [--image-generator-arg ARG]… [--image-generator-timeout SECONDS]`.

No command sets the program. An agent driving SlideCraft through MCP or the control channel can
use the hook you set up, but can't choose what it runs. `picture.generatorInfo` shows what is set
up.

## What the program gets and gives back

SlideCraft starts the program with your arguments, in a temporary folder of its own, and writes
one line of JSON to its standard input:

```json
{"version": 1, "prompt": "A lighthouse at dusk, flat illustration", "width": 960, "height": 540, "output": "/tmp/slidecraft-imagegen-…/picture"}
```

- `width` and `height` are pixels: the shape's size at 192 dpi, or what the command asked for.
- The program writes a **PNG or JPEG** to `output` and exits with status 0.
- Anything it prints on standard error (the first 4 KiB) is shown if it fails. Standard output
  is ignored.

SlideCraft then checks the picture:
- at most 64 MB;
- a PNG or JPEG that decodes;
- at most 8,192 pixels a side.

It fills the shape with the picture, as one undo step. A program that runs past its time is
stopped. A program that fails, writes nothing, or writes something else leaves the deck as it
was. The temporary folder is removed either way.

## The command

```text
picture.generateFill {prompt, id?, width?, height?} → {id, width, height, ms}
```

- `id`: the shape or placeholder to fill (default: the selected one).
- The prompt is at most 4,000 characters.
- Plugins can't call it.

A minimal program, for trying the protocol out (it ignores the prompt and writes a grey picture of
the right size; Python 3 with Pillow):

```python
import json, sys
from PIL import Image
req = json.loads(sys.stdin.readline())
Image.new("RGB", (req["width"], req["height"]), (128, 128, 128)).save(req["output"], "PNG")
```
