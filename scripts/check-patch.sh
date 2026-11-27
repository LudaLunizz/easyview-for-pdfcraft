#!/usr/bin/env bash
# Apply patches/0001-viewer-mode.patch to PdfCraft and report whether it applies.
# Usage: scripts/check-patch.sh pinned|main [DIR]
#   pinned  the PdfCraft commit the patch was made against (must apply)
#   main    PdfCraft's current main (early warning that the patch needs a rebase)
#   DIR     keep the patched checkout in DIR/pdfcraft (CI builds it there); without it the
#           check runs in a temporary folder that is removed afterwards. DIR/pdfcraft
#           must not exist yet.
set -euo pipefail

# The PdfCraft commit the patch is made against (PdfCraft main, 24 Nov 2026); keep in step with the README.
PINNED=6e910675c68dd5092e889065cfe8d0274c1b2742

# Check the argument before touching any folder.
case "${1:-pinned}" in
  pinned) ref="$PINNED" ;;
  main) ref=main ;;
  *) echo "usage: $0 pinned|main [DIR]" >&2; exit 2 ;;
esac

patch="$(cd "$(dirname "$0")/.." && pwd)/patches/0001-viewer-mode.patch"
if [ -n "${2:-}" ]; then
  work="$2"
  # A checkout left by an earlier run would keep its old remote, files and patch: start clean.
  if [ -e "$work/pdfcraft" ]; then
    echo "$work/pdfcraft exists already; remove it or pick another DIR" >&2
    exit 2
  fi
else
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
fi

git init -q "$work/pdfcraft"
cd "$work/pdfcraft"
git remote add origin https://github.com/storytold/pdfcraft.git
git fetch -q --depth 1 origin "$ref"
git checkout -q FETCH_HEAD
echo "PdfCraft $(git rev-parse --short HEAD) ($ref)"
git apply --check "$patch"
echo "patch applies"
if [ -n "${2:-}" ]; then
  git apply "$patch"
  echo "patched checkout kept in $work/pdfcraft"
fi
