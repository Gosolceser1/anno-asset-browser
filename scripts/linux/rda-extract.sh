#!/usr/bin/env sh
# CLI passthrough:  ./rda-extract.sh <command> [options]
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
if [ ! -f "$here/app/anno_rda_extract.py" ]; then
    echo "app/anno_rda_extract.py is missing." >&2
    echo "If this came from a ZIP archive, extract the whole archive first." >&2
    exit 1
fi
for candidate in python3 python; do
    if command -v "$candidate" >/dev/null 2>&1; then
        exec "$candidate" "$here/app/anno_rda_extract.py" "$@"
    fi
done
echo "Python 3 is required (install python3)" >&2
exit 127
