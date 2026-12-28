"""Edge smoothing of the preview: the frame is drawn multisampled, then averaged.

Anno 1800 uses the same method (MSAA; its Anti-Aliasing menu offers Off, 2x,
4x and 8x, and posteffect_aa_bloom.fx tone maps every sample before averaging).
The preview takes the menu's highest step the graphics driver accepts. Anno 117
smooths finished pixels with SMAA (smaa.fx) instead; multisampling stands in
for it here.

The game's average is a plain one. Averaged straight into the window, a graphics
driver may brighten it (measured: half white, half black gave 0.74), so the frame
is averaged off-screen and the finished picture copied.
"""
from __future__ import annotations

import ctypes

from gl_targets import GL_RGBA8, RenderTarget

GL_MAX_SAMPLES = 0x8D57
# Anno 1800 Anti-Aliasing menu, best first (setting +0x60 of Anno1800.exe).
MENU_SAMPLES = (8, 4, 2)
WINDOW = 0                       # its framebuffer


class SceneAntialiasing:
    """The multisampled frame the renderer draws into."""

    def __init__(self, renderer):
        self.renderer = renderer
        self.target = RenderTarget(renderer.gl, GL_RGBA8)
        self.averaged = RenderTarget(renderer.gl, GL_RGBA8, has_depth=False)
        self.refused = False     # the off-screen average, by the driver
        self.choices = None      # sample counts still worth trying, best first

    @property
    def samples(self):
        return self.target.samples

    def ensure(self, width, height):
        """The framebuffer to draw into, or None when the driver has no MSAA."""
        if self.choices is None:
            self.choices = self._driver_choices()
        while self.choices:
            status = self.target.ensure(width, height, self.choices[0])
            if not status:
                return self.target.fbo
            self._log("multisampled frame refused", samples=self.choices[0],
                      status=hex(status), level="WARN")
            self.choices.pop(0)
        return None

    def resolve(self, target_fbo, with_depth=False):
        """Average the frame into *target_fbo*; the window (0) takes no depth."""
        if target_fbo != WINDOW:
            self.target.resolve(target_fbo, with_depth)
            return
        width, height, _samples = self.target.shape
        if self.averaged.ensure(width, height):
            if not self.refused:
                self.refused = True
                self._log("off-screen average refused: edges may be too bright", level="WARN")
            self.target.resolve(WINDOW)
            return
        self.target.resolve(self.averaged.fbo)
        self.averaged.resolve(WINDOW)

    def destroy(self):
        self.target.release()
        self.averaged.release()

    def _driver_choices(self):
        gl = self.renderer.gl
        limit = ctypes.c_int(0)
        if hasattr(gl, "glTexImage2DMultisample") and hasattr(gl, "glBlitFramebuffer"):
            gl.glGetIntegerv(GL_MAX_SAMPLES, ctypes.byref(limit))
        choices = [count for count in MENU_SAMPLES if count <= limit.value]
        if choices:
            self._log("edge smoothing", samples=choices[0])
        else:
            self._log("edge smoothing is off: the graphics driver has no multisampling",
                      max_samples=limit.value, level="WARN")
        return choices

    @staticmethod
    def _log(message, **fields):
        from gl_viewer import _dbg_viewer
        _dbg_viewer(message, **fields)
