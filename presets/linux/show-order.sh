#!/usr/bin/env sh
# Show the archive load order the selected game uses (ANNO_GAME, default 117).
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
echo
"$ROOT/scripts/linux/rda-extract.sh" order --game "$GAME" --counts "$@"
rc=$?
printf '\n  Switch game with ./launcher.sh --console, or:  ANNO_GAME=1800 %s\n' "$0"
exit "$rc"
