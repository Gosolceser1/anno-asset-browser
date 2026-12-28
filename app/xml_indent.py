"""Indentation for the XML the games ship without any, for reading only.

Nothing but the space between tags changes; what is extracted is the file
itself. A field and its value stay on one line.
"""
from __future__ import annotations

import re

STEP = "  "
_TOKEN = re.compile(r"<!--.*?-->|<!\[CDATA\[.*?\]\]>|<[^<>]*>|[^<]+|<", re.DOTALL)
_INDENTED = re.compile(r"\n[ \t]+<")


def needs_indent(text: str) -> bool:
    """XML in which no tag stands in from the edge."""
    return text.lstrip("\ufeff \r\n\t").startswith("<") and not _INDENTED.search(text[:20_000])


def indented(text: str) -> str:
    tokens = [token for token in _TOKEN.findall(text) if not token.isspace()]
    lines, depth, at = [], 0, 0
    while at < len(tokens):
        token = tokens[at]
        opens = (token.startswith("<") and token.endswith(">")
                 and not token.startswith(("</", "<?", "<!")) and not token.endswith("/>"))
        if opens:
            closing = "</" + token[1:-1].split(None, 1)[0] + ">" if token[1:-1].strip() else ""
            for length in (1, 2):       # <a></a> and <a>value</a>; the games also end with </>
                if (closing and tokens[at + length:at + length + 1] in ([closing], ["</>"])
                        and (length == 1 or not tokens[at + 1].startswith("<"))):
                    lines.append(STEP * depth + "".join(tokens[at:at + length + 1]))
                    at += length + 1
                    break
            else:
                lines.append(STEP * depth + token)
                depth += 1
                at += 1
            continue
        if token.startswith("</"):
            depth = max(0, depth - 1)
        lines.append(STEP * depth + (token if token.startswith("<") else token.strip("\r\n")))
        at += 1
    return "\n".join(lines)
