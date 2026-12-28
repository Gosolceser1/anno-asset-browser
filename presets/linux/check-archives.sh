#!/usr/bin/env sh
# Validate every archive of the selected game and read samples back, then audit the descriptor chains.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
echo
"$ROOT/scripts/linux/rda-extract.sh" check --game "$GAME" --deep 3 "$@"
rc=$?
echo
"$ROOT/scripts/linux/rda-extract.sh" check --game "$GAME" --chain "$@"
rc2=$?
[ "$rc2" -gt "$rc" ] && rc=$rc2
printf '\nExit code %s  (0 = clean, 2 = something needs attention)\n' "$rc"
exit "$rc"
