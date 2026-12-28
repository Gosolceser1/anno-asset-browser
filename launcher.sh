#!/usr/bin/env sh
# Launch choice: graphical UI or the console action menu.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ ! -f "$here/app/anno_rda_gui.py" ]; then
    echo "app/anno_rda_gui.py is missing." >&2
    echo "If this came from a ZIP archive, extract the whole archive first." >&2
    exit 1
fi

case "${1:-}" in
    --gui)
        exec "$here/scripts/linux/anno-rda-gui.sh"
        ;;
    --console)
        exec "$here/scripts/linux/console-menu.sh"
        ;;
esac

while :; do
    printf '\n'
    printf '================================================================\n'
    printf '   Anno Asset Browser\n'
    printf '================================================================\n\n'
    printf '   1   Graphical UI   (recommended)\n'
    printf '   2   Console menu   (scripted actions)\n'
    printf '   Q   Quit\n\n'
    printf 'Choose [1/2/Q]: '
    IFS= read -r pick || exit 1
    case "$pick" in
        1) exec "$here/scripts/linux/anno-rda-gui.sh" ;;
        2) exec "$here/scripts/linux/console-menu.sh" ;;
        q|Q) exit 0 ;;
        *) ;;
    esac
done
