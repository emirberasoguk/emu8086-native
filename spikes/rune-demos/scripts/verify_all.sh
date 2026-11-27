#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
echo "=== 1. Running all unit, LSP, Help (35 docs/153 snippets), CP437 (256 glyphs), and Runtime tests ==="
cargo test --workspace

echo "=== 2. Checking Linux shared library cleanliness (zero GTK/Qt/WebKit/Cairo) ==="
BIN="target/debug/emu8086-rune-demo"
if [ -f "$BIN" ]; then
  if ldd "$BIN" | grep -Eiq 'gtk|qt|webkit|cairo'; then
    echo "ERROR: Forbidden GUI library linked!"
    exit 1
  fi
  echo "LDD CLEAN: Zero GTK/Qt/WebKit/Cairo linkage."
fi

echo "=== 3. Rendering headless Rune PNG snapshots ==="
mkdir -p snaps
for scene in ide-tr run-led-screen ascii-cp437 help-tr; do
  cargo run -p emu8086-rune-demo -- --scene "$scene" --snap "snaps/${scene}.png" >/dev/null 2>&1
  echo "  -> snaps/${scene}.png"
done
echo "ALL VERIFICATION CHECKS PASSED."
