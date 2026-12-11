# Handoff: installer checklist, continued in a local session

A cloud session started the decision 007 installer checklist on 2026-12-10. The owner then moved it to a
Claude Code session on their own Windows laptop, where it can build and check the installer.

## Where things stand

- Branch `claude/installer-checklist-test` on `Offset54/deckcraft`. It is `main` at `4cb0084` plus:
  - `1348d15`: the held patch [`slidecraft-installer-identity.patch`](slidecraft-installer-identity.patch),
    applied with `git am` unchanged (no drift);
  - the results file [`installer-checklist-results.md`](installer-checklist-results.md). Its cloud
    checks all pass, and it has the Windows steps W1–W14 with what counts as a pass.
- Read first: `docs/decisions/007-installer-identity.md` (the checklist), `018-updater-off.md`,
  `015-mimetype-vendor-tree.md`, `019-installer-patch-timing.md`, `AGENTS.md`.

## Owner's situation

- Only a **Windows laptop** is available. They have a **DeckCraft install** on it for the side-by-side check.
- Linux can be done in a VM on the same laptop (Hyper-V Quick Create or VirtualBox with an Ubuntu
  desktop). WSL is not enough: it has no desktop menu or file associations.
- macOS: there is no legal VM on non-Apple hardware. Options are to borrow a Mac, rent a cloud Mac (costs
  money, so it needs the owner's yes), or record it as ➖ accepted-not-tested. The owner hasn't chosen yet.
- Still unanswered: x64 or ARM, admin rights (needed for W13 all-users), and whether Git or the
  Visual Studio Build Tools are already installed.

## Building the MSI (from `packaging/windows/package.ps1`)

Needs: Git; Rust with the MSVC toolchain; the Visual Studio Build Tools ("Desktop development with C++",
which brings the Windows SDK with `rc.exe`); the .NET SDK; and WiX 5.0.2
(`dotnet tool install --global wix --version 5.0.2`; the script adds `WixToolset.UI.wixext/5.0.2`
itself). Clone `storytold/craft-fonts` next to the repo as `..\craft-fonts`, so builds embed the fonts.
Then, on the test branch:

```powershell
pwsh packaging/windows/package.ps1 -Arch x64   # or -Arch arm64
```

The output is in `dist\release`. Signing is skipped with a warning when no secrets are set, and that is
expected here. Signing is out of scope and listed for the release checklist.

## What's left

1. Windows W1–W14, one step at a time with the owner, filling in the results file.
2. Linux (VM), then macOS or the owner's decision to accept it as not tested. Write the L/M steps when you get there.
3. If a step fails, fix the patch on the test branch and rebuild.
4. When done: write the outcome into the results file, commit, and push the test branch. Tell the Phase 8
   session (`session_01XQuQYqKAPW81P7scPkWb7c`) that the checklist is done, with the results file
   and the exact patch revision to apply. If a local session can't message a cloud session, ask the
   owner to pass it on.

## Rules

Don't merge into `main`, apply the patch on `main` or open a PR unless the owner asks. No releases, tags or
published packages. Don't post to `storytold/*`. Change no workflow file. No secrets in chat. Never change
anything on the laptop outside the build folder without asking, apart from the toolchain installs the owner agrees to.
