#!/usr/bin/env sh
# Check an extracted folder against the selected game's index, or (when the
# folder has a run manifest) against exactly what that run wrote.
# Usage:  ./verify-extraction.sh                      -> checks out/Anno<game>
#         ./verify-extraction.sh ~/Anno1800           -> checks that folder
#         ./verify-extraction.sh ~/Anno1800 --quick
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
DEFAULT="$ROOT/out/Anno$GAME"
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
mkdir -p "$ROOT/reports"
report="$ROOT/reports/diffs-$GAME.tsv"

printf '\n  Verifying "%s"  (game %s)\n' "$dir" "$GAME"
echo "  With a manifest: exactly what that run wrote."
echo "  Without one: the whole game view, so a partial extract shows as missing."
echo "  Missing = a patch should have added it, extra = a patch deleted it,"
echo "  differs = a patch replaced it."
echo

"$ROOT/scripts/linux/rda-extract.sh" verify --game "$GAME" --dir "$dir" \
    --report "$report" --manifest "$@"
rc=$?
printf '\nReport: "%s"\n' "$report"
exit "$rc"
