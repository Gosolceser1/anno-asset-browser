#!/usr/bin/env sh
# Extract everything for the selected game (ANNO_GAME, default 117).
# Extra arguments are passed through, e.g.:  ./extract-this-game.sh --dry-run
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
DEFAULT="$ROOT/out/Anno$GAME"
printf '\nOutput folder [%s]: ' "$DEFAULT"
IFS= read -r out || exit 1
[ -n "${out:-}" ] || out=$DEFAULT
case "$out" in
    "~") out=$HOME ;;
    "~/"*) out=$HOME/${out#"~/"} ;;
esac

printf '\n  Game %s  ->  "%s"\n' "$GAME" "$out"
printf "  Load order comes from the game's own index, patchfiles last.\n\n"

"$ROOT/scripts/linux/rda-extract.sh" --game "$GAME" --out "$out" "$@"
rc=$?

echo
if [ "$rc" -eq 0 ]; then
    echo "Done. Folder: \"$out\""
else
    echo "Finished with exit code $rc (see the log in the output folder)."
fi
exit "$rc"
