#!/usr/bin/env sh
# Show what later archives replace or delete, for the selected game.
# Writes an HTML report and opens it (unless ANNO_NOOPEN is set); the console also prints the table.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
mkdir -p "$ROOT/reports"
html="$ROOT/reports/overwrites-$GAME.html"

printf '\n  What patches replace  -  game %s\n\n' "$GAME"
printf '    1   all archives (full report)\n'
printf '    2   only the newest archive\n'
printf '    3   name one archive\n'
printf '    4   trace one file as well\n\n'
printf 'Choose [1-4, default 1]: '
IFS= read -r mode || exit 1

# The chosen focus/trace options go in front of the caller's own arguments.
case "$mode" in
    2) set -- --focus latest "$@" ;;
    3)
        printf 'Archive name: '
        IFS= read -r archive || exit 1
        [ -n "${archive:-}" ] && set -- --focus "$archive" "$@"
        ;;
    4)
        printf 'Virtual path: '
        IFS= read -r trace || exit 1
        [ -n "${trace:-}" ] && set -- --focus latest --trace "$trace" "$@"
        ;;
esac
[ -n "${ANNO_NOOPEN:-}" ] || set -- --open "$@"

echo
"$ROOT/scripts/linux/rda-extract.sh" overwrites --game "$GAME" --html "$html" \
    --content-diffs --visual-diffs "$@"
rc=$?
printf '\nReport: "%s"\n' "$html"
exit "$rc"
