#!/usr/bin/env sh
# Extract all of Anno 1800, whatever ANNO_GAME says. Same prompts as extract-this-game.sh.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ANNO_GAME=1800 exec sh "$here/extract-this-game.sh" "$@"
