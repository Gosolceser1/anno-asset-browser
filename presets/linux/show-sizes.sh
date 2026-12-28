#!/usr/bin/env sh
# Folder sizes and largest files of the merged game view.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
exec "$ROOT/scripts/linux/rda-extract.sh" sizes --game "$GAME" --depth 2 --top 30 "$@"
