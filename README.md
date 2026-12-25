# EasyView for PdfCraft

> **Third-party project, not affiliated with PdfCraft.** This is an independent add-on made by [LudaLunizz](https://github.com/LudaLunizz). It is not made, endorsed, sponsored or supported by the PdfCraft authors or by storytold. It only builds on their open-source software: PdfCraft is theirs, and it keeps its own licence and its own name. "PdfCraft" is used here only to say which program this works with.

A "viewer mode" for [PdfCraft](https://github.com/storytold/pdfcraft): a stripped-down, browser-like window with only a tab strip and the page area, for reading several PDFs side by side in tabs.

<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/LudaLunizz/easyview-for-pdfcraft/main/assets/demo-dark.gif"><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/LudaLunizz/easyview-for-pdfcraft/main/assets/demo-light.gif"><img src="https://raw.githubusercontent.com/LudaLunizz/easyview-for-pdfcraft/main/assets/demo-dark.gif" width="860" alt="PdfCraft with EasyView: the full editor with three PDFs open, then viewer mode hides the tools and panels so only the tabs and the page are left, and Ctrl+Tab steps through the open PDFs"></picture>

PdfCraft has no plugin system, so this ships as a source patch.

## Status: v0.5.1 (latest release, for PdfCraft main `5a110ea`, 0.23.1)

v0.5.1 (25 Dec 2026): fixes from a code review (#49). Nothing acts unseen in viewer mode any more: the hidden form and edit panels stay still, and a tool set from the page menu or a side panel opened with F4 brings the full interface back. Turning Read mode off keeps viewer mode, "open my set at startup" keeps the set in front of the files PdfCraft reopens from last time, and a click on a tab group's pill counts while the wheel is still turning. The patch check now tells a patch that does not apply (exit code 3) from a failed download, and CI also builds the desktop app and runs PdfCraft's command and parity checks (#50). Same PdfCraft base as v0.4.x and v0.5.0. Turn off PdfCraft's update check, or it installs the stock release over your EasyView build (#36). Viewer mode is tested in the headless UI harness and by hand in a real window; "my set", "open my set at startup" and the wheel over the tabs in the UI harness only so far. For PdfCraft 0.22.0, use the [v0.2.4 release](https://github.com/LudaLunizz/easyview-for-pdfcraft/releases/tag/v0.2.4) patch. [Older releases](https://github.com/LudaLunizz/easyview-for-pdfcraft/releases)

- **Tools:** picking a tool or workspace (from the palette, a shortcut, Home or the page menu) or a side panel (F4) brings the full interface back, so no tool works unseen; Select, Hand and Marquee zoom stay in viewer mode, and so does turning Read mode on and off. The page grid closes on entering.
- **Turn on:** the eye button in the title bar, View ▸ Viewer mode, or Ctrl+E (⌘E on macOS). **Turn off:** the crossed-out eye in the title bar, Ctrl+E or Esc. Viewer mode keeps the title bar with its tabs and the pages; the mode bar, the side rail, the panels and the quick toolbar go away.
- **Tabs:** click to switch, or turn the mouse wheel over the tabs to bring the next or previous PDF to the front (one per notch, stopping at the ends; a tab group's pill is stepped over, not folded); close with the ×, a middle click, Ctrl+W or the right-click menu (unsaved changes ask first); Ctrl+Tab / Ctrl+Shift+Tab step through them.
- **Pages:** Page Up/Down, Home/End, arrows and the wheel work as usual.
- **My set (the PDFs you read every day):** open them, then press the bookmark button in the title bar (in viewer mode) (or View ▸ My set ▸ Save open tabs as my set). From then on the files button next to it (or View ▸ My set ▸ Open my set in viewer mode) opens them all together in viewer mode. Files already open are not opened twice; moved or deleted files are reported. The set is kept in PdfCraft's own settings, as absolute paths; files never saved to disk are left out. A set saved with the PdfCraft 0.22.0 build comes over when PdfCraft moves its old settings file to the new one.
- **My set at startup:** View ▸ My set ▸ Open my set at startup (a checkbox, off by default) opens the set in viewer mode whenever PdfCraft starts without a file, in front of any files PdfCraft reopens from last time. A PDF you double-click still opens alone.
- The patch follows PdfCraft's own contributor rules (`AGENTS.md`): user-facing text goes through `tl!`, no lint `allow`s, `parity/acrobat-features.toml` has entries `view.viewer-mode` and `view.viewer-set` citing the tests, so it can be taken into PdfCraft as one PR.
- These are registered commands (`view.viewer_mode`, `view.viewer_set.open`, `view.viewer_set.save`, `view.viewer_set.at_start`), so they are in the palette and the shortcuts list too.
- Twenty-eight UI tests in `crates/ui-egui/tests/it/viewer_mode.rs` pass on PdfCraft main. The 0.22.0 version was tried by hand in a real window by the maintainer; the port to main is tested in the UI harness only so far.

## Apply

Made against PdfCraft `storytold/pdfcraft` main at commit `5a110ea` (9 Dec 2026, PdfCraft 0.23.1). For PdfCraft main at `6e91067` (24 Nov 2026), take the patch from the [v0.3.2 release](https://github.com/LudaLunizz/easyview-for-pdfcraft/releases/tag/v0.3.2); for PdfCraft 0.22.0 itself, take `0001-viewer-mode.patch` from the [v0.2.4 release](https://github.com/LudaLunizz/easyview-for-pdfcraft/releases/tag/v0.2.4) and check out `v0.22.0` instead.

```bash
git clone https://github.com/storytold/pdfcraft
cd pdfcraft
git checkout 5a110ea678d657344766eb77a088afb69966627b
git apply /path/to/patches/0001-viewer-mode.patch
cargo build --release -p pdfcraft
./target/release/pdfcraft
```

The build takes a while the first time (about 15 minutes on a fast PC). The program is `target/release/pdfcraft` (`pdfcraft.exe` on Windows); it uses the same settings as an installed PdfCraft, so your own preferences and "my set" carry over. To only check that the patch compiles, `cargo check -p pdfcraft-ui-egui` is enough.

> **Turn off PdfCraft's update check, or it removes EasyView.** PdfCraft checks for updates when it starts. Your EasyView build reports an older version than the newest PdfCraft release, so PdfCraft downloads the stock release and installs it over your build: after the next start the eye button and the viewer strip are gone. Before you run your build, turn off **Edit ▸ Preferences ▸ General ▸ Check for updates when PdfCraft starts** (in the settings file: `update_check_at_start = false` under `[layout]`), and don't press Update in Help ▸ Check for updates. To move to a newer PdfCraft, build EasyView again on top of it.

The twenty-eight viewer-mode tests pass on that commit (`cargo test -p pdfcraft-ui-egui --test it viewer_mode`, 25 Dec 2026), and CI runs them on every change, together with a build of the desktop app and PdfCraft's command and parity checks. On a newer PdfCraft the patch may need changes; the places it touches most are the window shell (`crates/ui-egui/src/chrome.rs`), the dock (`crates/ui-egui/src/panels/side_panels.rs`) and the settings (`crates/ui-egui/src/app/settings.rs`).

## License

Dual-licensed, like PdfCraft itself: **MIT OR Apache-2.0**, at your option. See [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE). Copyright (c) 2026 LudaLunizz.

This is a third-party, unofficial patch and is not affiliated with PdfCraft. It is not made, endorsed or supported by the PdfCraft maintainers; PdfCraft is theirs and keeps its own licence (MIT OR Apache-2.0). Problems in PdfCraft itself belong in [storytold/pdfcraft](https://github.com/storytold/pdfcraft); see [SECURITY.md](SECURITY.md) and [CONTRIBUTING.md](CONTRIBUTING.md) for this repository.
