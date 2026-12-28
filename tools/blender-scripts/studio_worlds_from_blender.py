"""Writes app/studio_worlds.py and app/studio_pictures/ from the studio worlds
Blender ships (CC0, license.txt goes along).

    blender -b --factory-startup --python tools/blender-scripts/studio_worlds_from_blender.py

As EEVEE splits a world picture (eevee_lightprobe_sphere_bake.bsl.hh): what is
brighter than the world's sun_threshold becomes one sun with a shadow, the
rest is the sky.

A picture is a PNG, bottom row first, whose four bytes per texel are GL's
shared-exponent RGB9_E5, not a colour. app/gl_studio_blur.py blurs it.
"""
import glob
import os
import shutil
import struct
import zlib

import bpy
import numpy as np

OUT = os.path.join(os.path.dirname(__file__), os.pardir, os.pardir,
                   "app", "studio_worlds.py")
PICTURES = os.path.join(os.path.dirname(OUT), "studio_pictures")
HEAD = '''"""Blender {version}'s studio worlds as numbers. Generated: do not edit, run
tools/blender-scripts/studio_worlds_from_blender.py.

App axes (Y up), scene-linear, for a surface of albedo 1:
sh       light of the sky by normal: 1, y, z, x, xz, yz, 3y^2-1, xy, x^2-z^2
sun_dir  toward the sun
sun_col  light of the sun on a surface that faces it

SUN_THRESHOLD is a world's own: brighter light is the sun's.
SURFACE_INDIRECT_CLAMP is the scene's Clamp > Surface > Indirect Light.
"""
SUN_THRESHOLD = {threshold!r}
SURFACE_INDIRECT_CLAMP = {clamp!r}
DEFAULT_WORLD = {default!r}
WORLDS = {{
'''


def numbers(values):
    return "(" + ", ".join(f"{float(value):.5g}" for value in values) + ")"


def sky_and_sun(picture, threshold):
    height, width = picture.shape[:2]
    up = ((np.arange(height) + 0.5) / height - 0.5) * np.pi
    around = (0.5 - (np.arange(width) + 0.5) / width) * 2.0 * np.pi
    flat = np.cos(up)[:, None]
    x = flat * np.cos(around)
    y = np.repeat(np.sin(up)[:, None], width, 1)
    z = -flat * np.sin(around)
    solid = np.repeat(flat * (np.pi / height) * (2.0 * np.pi / width), width, 1)

    peak = picture.max(-1)
    sky = picture * np.minimum(1.0, threshold / np.maximum(peak, 1e-9))[..., None]
    sun = picture - sky

    def mean(shape):
        return (sky * (shape * solid)[..., None]).sum((0, 1)) / (4.0 * np.pi)

    # Cosine-convolved spherical harmonics (band factors 1, 2/3, 1/4) over pi.
    bands = [mean(np.ones_like(x)), 2.0 * mean(y), 2.0 * mean(z), 2.0 * mean(x),
             15.0 / 4.0 * mean(x * z), 15.0 / 4.0 * mean(y * z),
             5.0 / 16.0 * mean(3.0 * y * y - 1.0), 15.0 / 4.0 * mean(x * y),
             15.0 / 16.0 * mean(x * x - z * z)]
    strength = np.linalg.norm(sun, axis=-1) * solid
    toward = np.array([(axis * strength).sum() for axis in (x, y, z)])
    return bands, toward / np.linalg.norm(toward), (sun * solid[..., None]).sum((0, 1)) / np.pi


def shared_exponent(picture):
    """GL_RGB9_E5 texels (EXT_texture_shared_exponent), as little-endian bytes."""
    color = np.clip(picture, 0.0, 511.0 / 512.0 * 2.0 ** 16)
    peak = np.maximum(color.max(-1), 2.0 ** -40)
    exponent = np.maximum(-16, np.floor(np.log2(peak))) + 16
    exponent += np.floor(peak / 2.0 ** (exponent - 24) + 0.5) == 512
    mantissa = np.floor(color / 2.0 ** (exponent - 24)[..., None] + 0.5).astype(np.uint32)
    return (mantissa[..., 0] | mantissa[..., 1] << 9 | mantissa[..., 2] << 18
            | exponent.astype(np.uint32) << 27).astype("<u4")


def write_picture(path, picture):
    width = picture.shape[1]
    data = shared_exponent(picture).view(np.uint8).reshape(-1, width * 4)
    before = np.vstack([np.zeros((1, width * 4), np.uint8), data[:-1]])
    lines = np.hstack([np.full((len(data), 1), 2, np.uint8), data - before])  # filter "up"

    def chunk(kind, body):
        return (struct.pack(">I", len(body)) + kind + body
                + struct.pack(">I", zlib.crc32(kind + body)))

    with open(path, "wb") as handle:
        handle.write(b"\x89PNG\r\n\x1a\n"
                     + chunk(b"IHDR", struct.pack(">IIBBBBB", width, len(data), 8, 6, 0, 0, 0))
                     + chunk(b"IDAT", zlib.compress(lines.tobytes(), 9)) + chunk(b"IEND", b""))


def main():
    threshold = bpy.data.worlds.new("defaults").sun_threshold
    default = next(area.spaces[0].shading for screen in bpy.data.screens
                   for area in screen.areas if area.type == "VIEW_3D")
    default.type = "MATERIAL"
    folder = os.path.join(bpy.utils.resource_path("LOCAL"), "datafiles/studiolights/world")
    os.makedirs(PICTURES, exist_ok=True)
    shutil.copy(os.path.join(folder, "license.txt"), PICTURES)
    text = HEAD.format(version=bpy.app.version_string, threshold=threshold,
                       clamp=bpy.context.scene.eevee.clamp_surface_indirect,
                       default=default.studio_light.removesuffix(".exr"))
    for path in sorted(glob.glob(os.path.join(folder, "*.exr"))):
        image = bpy.data.images.load(path)
        width, height = image.size
        pixels = np.empty(width * height * 4, np.float32)
        image.pixels.foreach_get(pixels)
        picture = pixels.reshape(height, width, 4)[:, :, :3].astype(np.float64)
        bands, toward, light = sky_and_sun(picture, threshold)
        write_picture(os.path.join(PICTURES, os.path.basename(path)[:-4] + ".png"), picture)
        text += f'    "{os.path.basename(path)[:-4]}": {{\n        "sh": (\n'
        text += "".join(f"            {numbers(band)},\n" for band in bands)
        text += f'        ),\n        "sun_dir": {numbers(toward)},\n'
        text += f'        "sun_col": {numbers(light)},\n    }},\n'
    with open(OUT, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text + "}\n")


main()
