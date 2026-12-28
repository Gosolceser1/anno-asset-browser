"""The material blocks of Anno 1800's effects, read by rust/files (effects.rs) for all of them at
once. The rules are those of material_params, whose Python does the work when this answers None.
"""
from __future__ import annotations

import ctypes

import rust_library
import rust_names


def read(sources, effects, keywords):
    """``[(entries, problems)]`` for each path of *effects*: what material_params.
    parse_fx_materials gives, with the problems of the preprocessor before the others; or None.

    *sources*() gives ``{path: text}`` of every file that is there and ``{(file, target): path}``
    for every #include in them."""
    library = rust_library.load("files", rust_names.VERSION)
    if library is None:
        return None
    files, includes = sources()
    grammar = (keywords["material"], keywords["category"], keywords["define"], *keywords["types"])
    texts = []
    for pieces in ([piece for item in files.items() for piece in item],
                   [piece for place, path in includes.items() for piece in (*place, path)],
                   effects, grammar):
        if any("\0" in piece for piece in pieces):
            return None
        try:
            text = "\0".join(pieces).encode()
        except UnicodeEncodeError:
            return None
        texts += text, ctypes.c_size_t(len(text))
    found, length = ctypes.c_void_p(), ctypes.c_size_t()
    if library.anno_files_effects(*texts, ctypes.byref(found), ctypes.byref(length)) \
            != rust_library.DONE:
        return None
    try:
        told = ctypes.string_at(found, length.value).decode()
    finally:
        library.anno_files_text_free(found, length)
    pieces = iter(told.split("\0"))
    return [_effect(path, pieces) for path in effects]


def _effect(path, pieces):
    """One effect: how many problems, each as (material, text), then how many entries, each as
    kind, name, material and how many fields, each as (key, value)."""
    problems = []
    for _ in range(int(next(pieces))):
        material, text = next(pieces), next(pieces)
        problems.append(f"{path}: material {material}: unexpected token {text!r}" if material
                        else text)
    entries = []
    for _ in range(int(next(pieces))):
        kind, name, material = next(pieces), next(pieces), next(pieces)
        fields = {}
        for _ in range(int(next(pieces))):
            key = next(pieces)
            fields[key] = next(pieces)
        entries.append((kind, name, fields, material))
    return entries, problems
