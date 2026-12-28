#!/usr/bin/env sh
# Numbered menu. Every action applies to the selected game; G switches game.
# Same numbering as scripts/windows/console-menu.cmd. Each action is defined
# once, in presets/linux/, and this menu only calls it (as Windows calls
# presets/windows/). Presets run through `sh`, so they need no exec bit.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
PRESETS="$here/presets/linux"
ANNO_GAME=${ANNO_GAME:-117}
export ANNO_GAME

label() {
    case "$ANNO_GAME" in
        117) printf 'Anno 117: Pax Romana' ;;
        1800) printf 'Anno 1800' ;;
        2070) printf 'Anno 2070' ;;
        *) printf 'game %s' "$ANNO_GAME" ;;
    esac
}

preset() {
    sh "$PRESETS/$1"
}

open_readme() {
    if command -v xdg-open >/dev/null 2>&1; then
        xdg-open "$here/README.md"
    elif command -v open >/dev/null 2>&1; then
        open "$here/README.md"
    else
        ${PAGER:-less} "$here/README.md"
    fi
}

pick_game() {
    clear 2>/dev/null || true
    cat <<EOF
  Which game?

    1   Anno 117: Pax Romana      (~156 GiB of archives)
    2   Anno 1800                 (~75 GiB of archives)
    3   Anno 2070                 (RDA v2.0)

EOF
    printf 'Game [1-3]: '
    IFS= read -r choice || return 0
    case "$choice" in
        1) ANNO_GAME=117 ;;
        2) ANNO_GAME=1800 ;;
        3) ANNO_GAME=2070 ;;
    esac
}

while :; do
    clear 2>/dev/null || true
    cat <<EOF
================================================================
   Anno Asset Browser
   game: $(label)          [ G changes game ]
================================================================

   0   Graphical UI (opens a window)

  EXTRACT
   1   Extract this game - everything
   2   Browse Blender assets                  (preview, pick object/folder)
   3   Extract this game - only what patches changed
   4   Dry run - what would be written, no bytes copied

  INSPECT
   5   Show the archive load order
   6   Profiles, with file counts and sizes
   7   Find an asset in the archives
   8   Inspect every layer of one path
   9   Check that every archive reads cleanly
  10   Folder sizes - what is big

  ANALYSE
  11   What patches replace (HTML report)
  12   Verify an extraction against the game's index
  13   Open the README
  14   Check Blender files
  15   Extract ALL Blender assets (large)

   G   Change game      (now $ANNO_GAME)
   Q   Quit

EOF
    printf 'Choose: '
    IFS= read -r pick || exit 0
    case "$pick" in
        0) "$here/scripts/linux/anno-rda-gui.sh" & continue ;;
        1) preset extract-this-game.sh ;;
        2) preset extract-blender.sh ;;
        3) preset extract-patch-changes.sh ;;
        4) "$here/scripts/linux/rda-extract.sh" --game "$ANNO_GAME" --dry-run ;;
        5) preset show-order.sh ;;
        6) preset show-profiles.sh ;;
        7) preset find-asset.sh ;;
        8) preset inspect-path.sh ;;
        9) preset check-archives.sh ;;
        10) preset show-sizes.sh ;;
        11) preset show-overwrites.sh ;;
        12) preset verify-extraction.sh ;;
        13) open_readme ;;
        14) preset check-blender.sh ;;
        15) preset extract-all-blender.sh ;;
        g|G) pick_game; continue ;;
        q|Q) exit 0 ;;
        *) continue ;;
    esac
    printf '\nPress Enter to continue...'
    IFS= read -r _ || exit 0
done
