# Keyboard shortcuts

> Generated from the command catalogue by `cargo test -p deckcraft-ui-egui keyboard_tests` (`SLIDECRAFT_BLESS=1` rewrites it). Don't edit by hand.

SlideCraft can be used without a mouse:

- **Key tips.** Press and release **Alt** (Windows, Linux) or press **F10** (all systems) to put a letter on each ribbon tab. Type a tab's letter to open it; its controls then show their letters, and typing them runs the control. **Alt+letter** opens a tab at once. **Escape** steps back.
- **Command palette.** **Ctrl+Shift+P** (⌘⇧P on macOS) finds and runs any command that needs no value.
- **Panes and dialogs.** **F6** and **Shift+F6** move between the ribbon, the thumbnails, the slide and the open pane; **Tab** and **Shift+Tab** move through a pane's or dialog's controls; **Enter** or **Space** presses the focused control; **Escape** closes a menu or dialog.
- **The slide.** **Tab** and **Shift+Tab** select the next and previous object, the arrow keys nudge it, and **Enter** edits its text or goes into a group.

Every command an agent can run is listed in [`mcp.md`](mcp.md); the test `every_command_has_a_keyboard_path` fails when one has no keyboard path.

## Animations

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Animation Painter | `Alt+Shift+C` | `⌥⇧C` | `animation.painter` |

## Arrange

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Bring Forward | `Ctrl+]` | `⌘]` | `arrange.bringForward` |
| Bring to Front | `Ctrl+Shift+]` | `⇧⌘]` | `arrange.bringToFront` |
| Create Component | `Ctrl+Alt+K` | `⌥⌘K` | `component.create` |
| Group | `Ctrl+Alt+G` | `⌥⌘G` | `arrange.group` |
| Regroup | `Ctrl+Alt+J` | `⌥⌘J` | `arrange.regroup` |
| Send Backward | `Ctrl+[` | `⌘[` | `arrange.sendBackward` |
| Send to Back | `Ctrl+Shift+[` | `⇧⌘[` | `arrange.sendToBack` |
| Tidy Up | `Ctrl+Alt+T` | `⌃⌥T` | `arrange.tidy` |
| Ungroup | `Ctrl+Alt+Shift+G` | `⌥⇧⌘G` | `arrange.ungroup` |

## Edit

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Delete | `Delete` | `⌦` | `edit.delete` |
| Duplicate | `Ctrl+D` | `⌘D` | `edit.duplicate` |
| Paste and Match Formatting | `Ctrl+Shift+V` | `⇧⌘V` | `edit.pasteText` |
| Redo | `Ctrl+Y` | `⌘Y` | `edit.redo` |
| Undo | `Ctrl+Z` | `⌘Z` | `edit.undo` |

## File

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| New Presentation | `Ctrl+N` | `⌘N` | `file.new` |
| Save | `Ctrl+S` | `⌘S` | `file.save` |

## Home

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Align Left | `Ctrl+L` | `⌘L` | `format.alignLeft` |
| Align Right | `Ctrl+R` | `⌘R` | `format.alignRight` |
| Bold | `Ctrl+B` | `⌘B` | `format.bold` |
| Center | `Ctrl+E` | `⌘E` | `format.alignCenter` |
| Change Case | `Shift+F3` | `⇧F3` | `format.case` |
| Clear All Formatting | `Ctrl+Space` | `⌘Space` | `format.clear` |
| Copy | `Ctrl+C` | `⌘C` | `edit.copy` |
| Cut | `Ctrl+X` | `⌘X` | `edit.cut` |
| Decrease Font Size | `Ctrl+Shift+,`, `Ctrl+[` | `⇧⌘,`, `⌘[` | `format.shrink` |
| Decrease List Level | `Shift+Tab` | `⇧⇥` | `format.outdent` |
| Font… | `Ctrl+T` | `⌘T` | `format.fontDialog` |
| Format Painter | `Ctrl+Shift+C` | `⇧⌘C` | `format.painter` |
| Increase Font Size | `Ctrl+Shift+.`, `Ctrl+]` | `⇧⌘.`, `⌘]` | `format.grow` |
| Increase List Level | `Tab` | `⇥` | `format.indent` |
| Italic | `Ctrl+I` | `⌘I` | `format.italic` |
| Justify | `Ctrl+J` | `⌘J` | `format.justify` |
| New Slide | `Ctrl+Shift+N` | `⇧⌘N` | `slide.new` |
| Paste | `Ctrl+V` | `⌘V` | `edit.paste` |
| Strikethrough | `Ctrl+Shift+X` | `⇧⌘X` | `format.strikethrough` |
| Superscript | `Ctrl+Shift+=` | `⇧⌘=` | `format.superscript` |
| Underline | `Ctrl+U` | `⌘U` | `format.underline` |

## Playback

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Play | `Alt+P` | `⌥P` | `media.play` |

## Review

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| New Comment | `Ctrl+Alt+M` | `⌥⌘M` | `comment.add` |
| Spelling | `F7` | `F7` | `review.spelling` |

## Slide Show

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Play from Current Slide | `Shift+F5`, `Ctrl+Enter` | `⇧F5`, `⌘⏎` | `show.fromCurrent` |

## Window

| Command | Windows and Linux | macOS | Id |
|---|---|---|---|
| Apply Animation | `Alt+Shift+V` | `⌥⇧V` | `animation.painterApply` |
| Close | `Ctrl+W` | `⌘W` | `app.closePresentation` |
| Collapse the Ribbon | `Ctrl+F1` | `⌘F1` | `view.collapseRibbon` |
| Command Palette | `Ctrl+Shift+P` | `⇧⌘P` | `app.palette` |
| Delete Text | `Backspace` | `⌫` | `text.delete` |
| Deselect | `Escape` | `⎋` | `edit.deselect` |
| Edit Text | `Enter` | `⏎` | `text.edit` |
| File | `Alt+F` | `⌥F` | `app.backstage` |
| Find… | `Ctrl+F` | `⌘F` | `app.find` |
| First Slide | `Home` | `Home` | `slide.first` |
| Fit to Window | `Ctrl+0` | `⌘0` | `view.fit` |
| Grid View | `Ctrl+Alt+B` | `⌥⌘B` | `view.grid` |
| Gridlines | `Shift+F9` | `⇧F9` | `view.gridlines` |
| Guides | `Alt+F9` | `⌥F9` | `view.guides` |
| Hyperlink… | `Ctrl+K` | `⌘K` | `app.dialog` |
| Last Slide | `End` | `End` | `slide.last` |
| Next Slide | `Page Down` | `Page Down` | `slide.next` |
| Next Window | `Ctrl+`` | `⌘`` | `window.next` |
| Open… | `Ctrl+O` | `⌘O` | `app.openDialog` |
| Paste Formatting | `Ctrl+Shift+V` | `⇧⌘V` | `format.painterApply` |
| Paste Special… | `Ctrl+Alt+V` | `⌥⌘V` | `app.pasteSpecial` |
| Preferences… | `Ctrl+,` | `⌘,` | `app.preferences` |
| Previous Slide | `Page Up` | `Page Up` | `slide.previous` |
| Print | `Ctrl+P` | `⌘P` | `app.backstage` |
| Replace… | `Ctrl+H` | `⌘H` | `app.replace` |
| Save As… | `Ctrl+Shift+S` | `⇧⌘S` | `app.saveAsDialog` |
| Slide Show | `F5`, `Ctrl+Shift+Enter` | `F5`, `⇧⌘⏎` | `show.start` |
| Thesaurus | `Shift+F7` | `⇧F7` | `review.thesaurusPane` |
| Zoom In | `Ctrl+=`, `Ctrl++` | `⌘=`, `⌘+` | `view.zoomIn` |
| Zoom Out | `Ctrl+-` | `⌘-` | `view.zoomOut` |

## Slide show and presenter view

| Action | Keys |
|---|---|
| Next | `Right`, `Down`, `Space`, `Page Down`, `N` |
| Previous | `Left`, `Up`, `Page Up`, `P` |
| First slide | `Home` |
| Last slide | `End` |
| Erase typed digit | `Backspace` |
| Cancel | `Escape` |
| Back | `-` |
| Pen | `Ctrl+P` |
| Laser | `Ctrl+L` |
| Arrow | `Ctrl+A` |
| Black screen | `B`, `.` |
| White screen | `W`, `,` |
| Erase ink | `E` |
| All slides | `G` |
| Zoom | `Z` |
| Pause or resume timer | `T` |
| Reset timer | `R` |
| Smaller notes | `[` |
| Larger notes | `]` |
| Type 0 | `0` |
| Type 1 | `1` |
| Type 2 | `2` |
| Type 3 | `3` |
| Type 4 | `4` |
| Type 5 | `5` |
| Type 6 | `6` |
| Type 7 | `7` |
| Type 8 | `8` |
| Type 9 | `9` |
