#!/usr/bin/env sh
# Open the Blender asset browser: preview, pick a building/folder, extract only its dependencies.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
exec "$ROOT/scripts/linux/anno-rda-gui.sh" --browse "$@"
