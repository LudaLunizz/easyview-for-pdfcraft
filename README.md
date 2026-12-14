# EasyView for PdfCraft

> **Third-party project, not affiliated with PdfCraft.** This is an independent add-on made by [LudaLunizz](https://github.com/LudaLunizz). It is not made, endorsed, sponsored or supported by the PdfCraft authors or by storytold. It only builds on their open-source software: PdfCraft is theirs, and it keeps its own licence and its own name. "PdfCraft" is used here only to say which program this works with.

A "viewer mode" for [PdfCraft](https://github.com/storytold/pdfcraft): a stripped-down, browser-like window with only a tab strip and the page area, for reading several PDFs side by side in tabs.

PdfCraft has no plugin system, so this ships as a source patch.

## Status: v0.4.1 (latest release, for PdfCraft main `5a110ea`, 0.23.1); viewer mode tested in the headless UI harness and by hand in a real window (19 Nov 2026); "my set" and "open my set at startup" (21 Nov 2026) tested in the UI harness only so far. v0.2.1 (21 Nov 2026) fixes 5 bugs (#16), each with a UI-harness test, not yet tried by hand. v0.2.2 (21 Nov 2026) fixes the web (wasm) build that v0.2.1 broke (#18). v0.2.3 (21 Nov 2026): "Save open tabs as my set" now works from the Home tab too, and CI builds the patch (wasm check and the viewer mode tests) on every change (#20). v0.2.4 (24 Nov 2026): moved to PdfCraft 0.22.0 (#22); the patch itself is unchanged apart from line offsets. **v0.3.0 (24 Nov 2026): ported to PdfCraft main (#26)**, which rebuilt its window; the buttons now sit in PdfCraft's own title bar (see below). **v0.3.1 (28 Nov 2026): ten fixes found in a review (a tool picked in viewer mode no longer stays active unseen, the page grid closes, my set is written at once and keeps more than 64 files, the my-set buttons gray out, messages are translatable, and fixes to `check-patch.sh` and the docs).** **v0.3.2 (5 Dec 2026): deslopfy lint cleanup of the patch, no change in behaviour (#31).** **v0.4.0 (10 Dec 2026): ported to PdfCraft main `5a110ea` (0.23.1) and made ready to integrate upstream (#33): parity entries, `tempfile` for the test temp folder, upstream checks pass.** **v0.4.1 (14 Dec 2026): README only, same patch as v0.4.0: turn off PdfCraft's update check, or it installs the stock release over your EasyView build (#36).** For PdfCraft 0.22.0, use the [v0.2.4 release](https://github.com/LudaLunizz/easyview-for-pdfcraft/releases/tag/v0.2.4) patch.

- **Tools:** picking a tool or workspace (from the palette, a shortcut or Home) brings the full interface back, so no tool works unseen; Select, Hand and Marquee zoom stay in viewer mode. The page grid closes on entering.
- **Turn on:** the eye button in the title bar, View ▸ Viewer mode, or Ctrl+E (⌘E on macOS). **Turn off:** the crossed-out eye in the title bar, Ctrl+E or Esc. Viewer mode keeps the title bar with its tabs and the pages; the mode bar, the side rail, the panels and the quick toolbar go away.
- **Tabs:** click to switch; close with the ×, a middle click, Ctrl+W or the right-click menu (unsaved changes ask first); Ctrl+Tab / Ctrl+Shift+Tab step through them.
- **Pages:** Page Up/Down, Home/End, arrows and the wheel work as usual.
- **My set (the PDFs you read every day):** open them, then press the bookmark button in the title bar (in viewer mode) (or View ▸ My set ▸ Save open tabs as my set). From then on the files button next to it (or View ▸ My set ▸ Open my set in viewer mode) opens them all together in viewer mode. Files already open are not opened twice; moved or deleted files are reported. The set is kept in PdfCraft's own settings, as absolute paths; files never saved to disk are left out. A set saved with the PdfCraft 0.22.0 build comes over when PdfCraft moves its old settings file to the new one.
- **My set at startup:** View ▸ My set ▸ Open my set at startup (a checkbox, off by default) opens the set in viewer mode whenever PdfCraft starts without a file. A PDF you double-click still opens alone.
- The patch follows PdfCraft's own contributor rules (`AGENTS.md`): user-facing text goes through `tl!`, no lint `allow`s, `parity/acrobat-features.toml` has entries `view.viewer-mode` and `view.viewer-set` citing the tests, so it can be taken into PdfCraft as one PR.
- These are registered commands (`view.viewer_mode`, `view.viewer_set.open`, `view.viewer_set.save`, `view.viewer_set.at_start`), so they are in the palette and the shortcuts list too.
- Twenty UI tests in `crates/ui-egui/tests/it/viewer_mode.rs` pass on PdfCraft main. The 0.22.0 version was tried by hand in a real window by the maintainer; the port to main is tested in the UI harness only so far.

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

The twenty viewer-mode tests pass on that commit (`cargo test -p pdfcraft-ui-egui --test it viewer_mode`, 10 Dec 2026), and CI runs them on every change. On a newer PdfCraft the patch may need changes; the places it touches most are the window shell (`crates/ui-egui/src/chrome.rs`), the dock (`crates/ui-egui/src/panels/side_panels.rs`) and the settings (`crates/ui-egui/src/app/settings.rs`).

## License

Dual-licensed, like PdfCraft itself: **MIT OR Apache-2.0**, at your option. See [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE). Copyright (c) 2026 LudaLunizz.

This is a third-party, unofficial patch and is not affiliated with PdfCraft. It is not made, endorsed or supported by the PdfCraft maintainers; PdfCraft is theirs and keeps its own licence (MIT OR Apache-2.0). Problems in PdfCraft itself belong in [storytold/pdfcraft](https://github.com/storytold/pdfcraft); see [SECURITY.md](SECURITY.md) and [CONTRIBUTING.md](CONTRIBUTING.md) for this repository.
