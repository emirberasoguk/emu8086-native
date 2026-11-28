#!/bin/bash
set -euo pipefail
CONTENTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
export XDG_DATA_DIRS="$CONTENTS_DIR/Resources/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export GSETTINGS_SCHEMA_DIR="$CONTENTS_DIR/Resources/share/glib-2.0/schemas"
export GTK_DATA_PREFIX="$CONTENTS_DIR/Resources"
export GTK_EXE_PREFIX="$CONTENTS_DIR/Resources"
export DYLD_FALLBACK_LIBRARY_PATH="$CONTENTS_DIR/Frameworks:${DYLD_FALLBACK_LIBRARY_PATH:-}"
exec "$CONTENTS_DIR/MacOS/emu8086-native-bin" "$@"
