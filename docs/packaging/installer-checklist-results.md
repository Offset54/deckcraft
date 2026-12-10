# Installer checklist results (decision 007)

Test run of [decision 007](../decisions/007-installer-identity.md)'s checklist on the owner's own
machines, on the throwaway branch `claude/installer-checklist-test`. The branch is `main` at
`4cb0084` plus the held patch [`slidecraft-installer-identity.patch`](slidecraft-installer-identity.patch)
applied with `git am`. Nothing here is a release; builds are unsigned.

Result marks: ✅ pass · ❌ fail · ⚠️ pass with a note · ⏳ not run yet · ➖ accepted as not tested

## Prepared in the cloud (Linux container, 2026-12-10)

| Check | Result |
|---|---|
| `git apply --check` / `git am` on `4cb0084` | ✅ applies cleanly, no drift |
| `cargo test -p deckcraft --bin deckcraft -- every_desktop windows_resource` | ✅ 2 passed |
| `cargo test -p deckcraft-ui-egui --test flatpak_updates` | ✅ 1 passed |
| `cargo test -p deckcraft-ui-egui --lib os_window` | ✅ 1 passed |
| `cargo xtask assets` | ✅ all 137 asset files attributed |
| `desktop-file-validate` on the `.desktop` file | ✅ |
| `appstreamcli validate --no-net` on the metainfo (version and date filled in) | ✅ |
| `update-mime-database`: `*.slidecraft` → `application/vnd.offset54.slidecraft-archive+zip` | ✅ |
| `bash -n` on the Linux, FreeBSD and macOS package scripts | ✅ |
| Installer builds (MSI, DMG, deb/rpm/AppImage, Flatpak) | not possible here; done on the owner's machines |

## Windows (owner's laptop)

Machine: ⏳ · Build revision: ⏳ · Existing DeckCraft install: yes (version ⏳)

| # | Step | What passes | Result |
|---|---|---|---|
| W1 | Run the unsigned MSI | SmartScreen shows "Unknown publisher"; *More info → Run anyway* starts setup titled SlideCraft | ⏳ |
| W2 | Install for the current user | Installs to `%LOCALAPPDATA%\Programs\Offset54\SlideCraft` | ⏳ |
| W3 | Beside DeckCraft | DeckCraft is still in Apps & Features and its Start menu entry still starts DeckCraft; its folder is untouched | ⏳ |
| W4 | Start menu and window | Entry is named **SlideCraft** with the SlideCraft icon; the taskbar icon and the window title say SlideCraft | ⏳ |
| W5 | Apps & Features | Name **SlideCraft**, publisher **Offset54**, links go to `github.com/Offset54/deckcraft` | ⏳ |
| W6 | Double-click `.slidecraft` | Opens in SlideCraft (or "Open with" offers SlideCraft) | ⏳ |
| W7 | Double-click `.deckcraft` | Offers SlideCraft; DeckCraft stays available as a choice | ⏳ |
| W8 | "Open with" for `.pptx` | SlideCraft is listed | ⏳ |
| W9 | Updater off | No update prompt at start; Help ▸ Check for Updates says new versions are published at github.com/Offset54/deckcraft and checks nothing | ⏳ |
| W10 | Same-version reinstall | Running the same MSI again repairs or reinstalls in place: one SlideCraft entry, not two | ⏳ |
| W11 | `check-install-policy.ps1` | Exits without errors | ⏳ |
| W12 | Uninstall (current user) | SlideCraft is gone from Apps & Features, the Start menu and the install folder; DeckCraft still works | ⏳ |
| W13 | Install for all users | Installs to `C:\Program Files\Offset54\SlideCraft` after an admin prompt; W4–W8 still hold | ⏳ |
| W14 | Uninstall (all users) | As W12 | ⏳ |

## Linux

Machine: ⏳ (VM or real) · Build revision: ⏳

| # | Step | What passes | Result |
|---|---|---|---|
| L1–L… | written when we get to Linux | | ⏳ |

## macOS

Machine: ⏳ · Build revision: ⏳

| # | Step | What passes | Result |
|---|---|---|---|
| M1–M… | written when we get to macOS | | ⏳ |

## Outcome

⏳ Not finished.

## Release checklist (out of scope here)

- Code signing: Windows Authenticode for the MSI and exes, macOS Developer ID signing and
  notarisation. These test builds are unsigned, so SmartScreen and Gatekeeper warn.
