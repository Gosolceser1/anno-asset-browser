#!/usr/bin/env sh
# Blender-oriented subset for the selected game (ANNO_GAME, default 117).
# ALL object assets (large): every .cfg/.rdm/.ifo/.fc/.prp and .dds texture.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$here/../.." && pwd)
GAME=${ANNO_GAME:-117}
DEFAULT="$ROOT/out/Anno$GAME-Blender"
printf '\nOutput folder [%s]: ' "$DEFAULT"
IFS= read -r out || exit 1
[ -n "${out:-}" ] || out=$DEFAULT
case "$out" in
    "~") out=$HOME ;;
    "~/"*) out=$HOME/${out#"~/"} ;;
esac

printf '\n  Game %s  ->  "%s"\n' "$GAME" "$out"
printf '  Profile: blender  (ALL objects/props + textures; large)\n\n'

"$ROOT/scripts/linux/rda-extract.sh" --game "$GAME" --out "$out" --profile blender "$@"
rc=$?

echo
if [ "$rc" -eq 0 ]; then
    echo "Done. Folder: \"$out\""
    echo "In the Blender add-on, set the \"rda path\" to: \"$out\""
    echo "It also needs rdm4, texconv, FileDBReader and AnnoFCConverter installed."
    echo "Island import is separate: --profile blender-islands --unpack-a7m"
else
    echo "Finished with exit code $rc (see the log in the output folder)."
fi
exit "$rc"
