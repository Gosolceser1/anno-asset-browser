#!/usr/bin/env sh
# List the built-in selection profiles for the selected game, with counts and sizes.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
exec "$ROOT/scripts/linux/rda-extract.sh" profiles --game "$GAME" --estimate "$@"
