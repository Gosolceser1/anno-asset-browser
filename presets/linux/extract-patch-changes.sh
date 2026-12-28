#!/usr/bin/env sh
# Extract only what the patch archives added or replaced, for the selected game.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
DEFAULT="$ROOT/out/Anno$GAME-PatchChanges"
printf '\nOutput folder [%s]: ' "$DEFAULT"
IFS= read -r out || exit 1
[ -n "${out:-}" ] || out=$DEFAULT
case "$out" in
    "~") out=$HOME ;;
    "~/"*) out=$HOME/${out#"~/"} ;;
esac

printf '\n  Game %s patch changes  ->  "%s"\n' "$GAME" "$out"
printf '  Only files a patch archive added or replaced.\n\n'

"$ROOT/scripts/linux/rda-extract.sh" --game "$GAME" --out "$out" --changed-only "$@"
rc=$?

echo
if [ "$rc" -eq 0 ]; then
    echo "Done. Folder: \"$out\""
else
    echo "Finished with exit code $rc (see the log in the output folder)."
fi
exit "$rc"
