## Summary

## Testing

- [ ] `scripts/check-patch.sh pinned` (the patch applies to the PdfCraft commit in the README)
- [ ] `cargo test -p pdfcraft-ui-egui --test it viewer_mode` on the patched PdfCraft
- [ ] `cargo check -p pdfcraft-ui-egui --target wasm32-unknown-unknown` (the web build; v0.2.1 applied and tested fine but broke it, #18)
- [ ] Tried in a real PdfCraft window
