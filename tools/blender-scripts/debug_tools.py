"""What the scripts that run inside Blender write into the logs of the program.

The folder comes in ANNO_RDA_LOG_DIR; without it nothing is written."""
import datetime
import os
import sys
import traceback

FOLDER = os.environ.get("ANNO_RDA_LOG_DIR", "").strip()
SIGNS = ("fail", "error", "missing", "cannot")   # words of a message that tells of a problem


def _adds(name, line):
    try:
        with open(os.path.join(FOLDER, name), "a", encoding="utf-8") as file:
            file.write(line + "\n")
    except OSError as why:
        print(f"{name}: {why}", file=sys.stderr)


def log(tag, message, level=None, **fields):
    if not FOLDER:
        return
    if level is None:
        level = "WARN" if any(own in message.lower() for own in SIGNS) else "INFO"
    told = "".join(f" {name}={value!r}" for name, value in fields.items())
    stamp = datetime.datetime.now().strftime("%H:%M:%S.%f")[:-3]
    line = f"{stamp} {level:<5} [{tag}] {message}{told}"[:4000]
    _adds("debug.log", line)
    if level != "INFO":
        _adds("problems.log", line)


def exception(tag, exc_info=None, **fields):
    if isinstance(exc_info, BaseException):
        exc_info = (type(exc_info), exc_info, exc_info.__traceback__)
    text = "".join(traceback.format_exception(*(exc_info or sys.exc_info())))
    log(tag, text.strip(), level="ERROR", **fields)
