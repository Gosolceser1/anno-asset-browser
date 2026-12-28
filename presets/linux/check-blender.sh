#!/usr/bin/env sh
# Check that every .cfg in an extraction has the .rdm/.dds/.ifo/.fc it references.
# Usage:  ./check-blender.sh [FOLDER] [blendercheck options]
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
DEFAULT="$ROOT/out/Anno$GAME-Blender"
dir=${1:-}
[ "$#" -gt 0 ] && shift
if [ -z "$dir" ]; then
    printf 'Extracted folder [%s]: ' "$DEFAULT"
    IFS= read -r dir || exit 1
fi
[ -n "${dir:-}" ] || dir=$DEFAULT
case "$dir" in
    "~") dir=$HOME ;;
    "~/"*) dir=$HOME/${dir#"~/"} ;;
esac

echo
"$ROOT/scripts/linux/rda-extract.sh" blendercheck --game "$GAME" --dir "$dir" "$@"
rc=$?
echo
if [ "$rc" -eq 0 ]; then
    echo "Every .cfg reference that ships with the game is present."
else
    echo "Missing references above; the Blender import will fail on those."
fi
exit "$rc"
