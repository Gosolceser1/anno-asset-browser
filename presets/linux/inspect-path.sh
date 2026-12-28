#!/usr/bin/env sh
# Show every archive layer of one virtual path, for the selected game.
# Usage:  ./inspect-path.sh data/base/config/export/main/asset/assets.xml
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
vpath=${1:-}
[ "$#" -gt 0 ] && shift
if [ -z "$vpath" ]; then
    printf 'Virtual path: '
    IFS= read -r vpath || exit 1
fi
[ -n "${vpath:-}" ] || exit 0

echo
exec "$ROOT/scripts/linux/rda-extract.sh" stat --game "$GAME" "$vpath" -d "$ROOT/out/Anno$GAME" "$@"
