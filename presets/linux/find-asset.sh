#!/usr/bin/env sh
# Search every archive of the selected game for a path substring or glob.
# Usage:  ./find-asset.sh island
#         ./find-asset.sh '*.a7m' --limit 20
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
pattern=${1:-}
[ "$#" -gt 0 ] && shift
if [ -z "$pattern" ]; then
    printf 'Search for (substring or glob): '
    IFS= read -r pattern || exit 1
fi
[ -n "${pattern:-}" ] || exit 0

echo
exec "$ROOT/scripts/linux/rda-extract.sh" find --game "$GAME" "$pattern" --layers "$@"
