"""Locate the project root from a script anywhere under tools/."""
import os
from pathlib import Path


def project_root(start=None):
    candidates = []
    if start is not None:
        candidates.append(Path(start).resolve())
    candidates.append(Path(__file__).resolve())
    for origin in candidates:
        for parent in (origin, *origin.parents):
            if (parent / "app" / "anno_rda_extract.py").is_file():
                return parent
    raise RuntimeError("could not locate the project root (app/anno_rda_extract.py)")


# Audit and dev scripts import this before the app modules: send their debug
# lines to logs/tools/ so a long audit never rotates the user's own session
# log (logs/debug.log) away.
try:
    os.environ.setdefault(
        "ANNO_RDA_LOG_DIR", str(project_root() / "logs" / "tools"))
except RuntimeError:
    pass
