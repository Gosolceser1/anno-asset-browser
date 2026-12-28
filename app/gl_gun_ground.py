"""Draws gun_ground.Lies: the earth under the guns, what the game paints on it, their shadows."""
from __future__ import annotations

import gun_ground


def draw(figures_pass, proj, view, lies, hdr, light):
    """Before the guns themselves, with the gl_figures.FiguresPass that draws those."""
    places = [tuple(matrix[12:15]) for matrix in lies.stands]
    size = lies.size
    if lies.ground.earth is not None:
        hdr.draw_to_scene()
        figures_pass.draw_earth(proj, view, light, lies.ground.earth, gun_ground.AROUND * size,
                                lies.shown, places, gun_ground.TILE * size)
        hdr.resume_scene()
    painted = [(part.figure, [(matrix, part.clip.poses[0]) for matrix in lies.stands], lies.shown)
               for part in lies.ground.painted]
    if painted:
        figures_pass.draw(proj, view, painted, hdr, light, see_through=True)
    for matrix, place in zip(lies.stands, places):      # one by one: each has the whole picture
        own = [(figure, [(at, pose) for at, pose in stands if at is matrix], shown)
               for figure, stands, shown in lies.standing]
        figures_pass.draw_shadow_of(proj, view, own, hdr, light, gun_ground.HIGH * size,
                                    lies.shown, place)
