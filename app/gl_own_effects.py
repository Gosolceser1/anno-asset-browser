"""Draws game effects that a tool of the viewer plays itself: the fire of the burning hole
(burn_fire), the dust of the exploded view (floor_dust)."""
from __future__ import annotations

import gl_dust_shade
import gl_particles
import gl_refraction
import gl_thin_layer
import particle_scene


class OwnEffects:
    """The passes for the effects of one tool in *renderer*."""

    def __init__(self, renderer, thin=False):
        """*thin*: soft clouds that lie over each other are drawn small (gl_thin_layer)."""
        self._layer = gl_thin_layer.ThinLayer(renderer) if thin else None
        self._pass = gl_particles.ParticlePass(renderer)
        # The dust of a hit goes the way that billows gives it. The waves of air, one from each hit,
        # threw all of it into a ring and sucked that in again, over and over.
        self._pass.blown = not thin
        self._shade = gl_dust_shade.DustShade(renderer) if thin else None
        self._haze = gl_refraction.RefractionPass(self._pass, changing=True)
        self._waits = self._seconds = self._scene = None

    def ready(self, effects, seconds, every, log):
        """Get ready to draw *effects*, *seconds* in; *every*() lists all that may ever
        be drawn of them. True when there is something to draw."""
        if effects is None:
            return False
        if self._pass.effects is not effects:
            self._pass.set_effects(effects)
            self._haze.ready(effects.game, log)
            self._waits = self._pass.prepare(every(), log)
        if self._waits is not None:
            if next(self._waits, "done") == "done":
                self._waits = None
            self._pass.restore_scene_state()
        self._seconds = seconds
        return True

    def stand_in(self, around):
        """*around*(pass): the particle_scene.Scene of this frame."""
        self._scene = around(self._pass)

    def draw_haze(self, proj, view, hdr, log):
        """The hot air, before anything that is drawn over it."""
        self._haze.draw(proj, view, self._seconds, hdr, log=log, scene=self._scene)

    def draw(self, proj, view, hdr, light, log=None):
        """The sprites; how many there are."""
        effects = self._pass.effects
        if self._shade is not None and self._shade.make(
                getattr(effects, "clouds", None), light, hdr):
            if self._scene is not None and self._scene.depth is None:
                self._scene.depth = hdr.copy_depth()
            self._shade.fall(proj, view, particle_scene.camera_place(view), hdr,
                             self._scene.depth if self._scene is not None else 0,
                             light, effects.ground)
        self._pass.dust_shade = self._shade
        return self._pass.draw(proj, view, self._seconds, hdr, light=light, log=log,
                               scene=self._scene, layer=self._layer)
