"""Offscreen OpenGL render targets, single-sampled or multisampled."""
from __future__ import annotations

import ctypes

GL_TEXTURE_2D = 0x0DE1
GL_TEXTURE_2D_MULTISAMPLE = 0x9100
GL_FRAMEBUFFER = 0x8D40
GL_READ_FRAMEBUFFER = 0x8CA8
GL_DRAW_FRAMEBUFFER = 0x8CA9
GL_COLOR_ATTACHMENT0 = 0x8CE0
GL_DEPTH_ATTACHMENT = 0x8D00
GL_FRAMEBUFFER_COMPLETE = 0x8CD5
GL_RGBA8 = 0x8058
GL_RGBA16F = 0x881A
GL_RGBA = 0x1908
GL_FLOAT = 0x1406
GL_DEPTH_COMPONENT = 0x1902
GL_DEPTH_COMPONENT24 = 0x81A6
GL_TEXTURE_MIN_FILTER = 0x2801
GL_TEXTURE_MAG_FILTER = 0x2800
GL_NEAREST = 0x2600
GL_TEXTURE_WRAP_S = 0x2802
GL_TEXTURE_WRAP_T = 0x2803
GL_CLAMP_TO_EDGE = 0x812F
GL_COLOR_BUFFER_BIT = 0x4000
GL_DEPTH_BUFFER_BIT = 0x0100
GL_TRUE = 1


class RenderTarget:
    """Colour textures and an optional depth texture behind one framebuffer.

    ``samples`` 0 makes ordinary textures; above 0 makes multisampled ones,
    which shaders read with ``sampler2DMS`` and :meth:`resolve` averages.
    """

    def __init__(self, gl, color_format, color_count=1, has_depth=True):
        self.gl = gl
        self.color_format = color_format
        self.color_count = color_count
        self.has_depth = has_depth
        self.shape = None        # (width, height, samples) once ready
        self.fbo = 0
        self.colors = ()
        self.depth = 0

    @property
    def samples(self):
        return self.shape[2] if self.shape else 0

    @property
    def texture_target(self):
        return GL_TEXTURE_2D_MULTISAMPLE if self.samples else GL_TEXTURE_2D

    def ensure(self, width, height, samples=0):
        """Make the target this size; returns 0 or the failed GL status."""
        shape = (width, height, samples)
        if self.shape == shape:
            return 0
        self.release()
        gl = self.gl
        self.colors = tuple(self._texture(shape, self.color_format, GL_RGBA)
                            for _ in range(self.color_count))
        if self.has_depth:
            self.depth = self._texture(shape, GL_DEPTH_COMPONENT24, GL_DEPTH_COMPONENT)
        fbo = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(fbo))
        self.fbo = fbo.value
        kind = GL_TEXTURE_2D_MULTISAMPLE if samples else GL_TEXTURE_2D
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.fbo)
        for index, texture in enumerate(self.colors):
            gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + index,
                                      kind, texture, 0)
        if self.depth:
            gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, kind, self.depth, 0)
        status = gl.glCheckFramebufferStatus(GL_FRAMEBUFFER)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        if status != GL_FRAMEBUFFER_COMPLETE:
            self.release()
            return status or -1
        self.shape = shape
        return 0

    def draw_to(self, *indices):
        """Send shader outputs 0.. to these colour attachments (while bound)."""
        values = (ctypes.c_uint * len(indices))(
            *(GL_COLOR_ATTACHMENT0 + index for index in indices))
        self.gl.glDrawBuffers(len(indices), values)

    def resolve(self, target_fbo, with_depth=False):
        """Average the first colour attachment into *target_fbo*."""
        self._blit(0, target_fbo,
                   GL_COLOR_BUFFER_BIT | (GL_DEPTH_BUFFER_BIT if with_depth else 0))

    def resolve_depth(self, target_fbo):
        """Copy the depth into *target_fbo*, one sample of each pixel."""
        self._blit(0, target_fbo, GL_DEPTH_BUFFER_BIT)

    def resolve_colors(self, target):
        """Average every colour attachment into the same one of *target*."""
        gl = self.gl
        for index in range(self.color_count):
            gl.glBindFramebuffer(GL_FRAMEBUFFER, target.fbo)
            target.draw_to(index)
            self._blit(index, target.fbo, GL_COLOR_BUFFER_BIT)

    def release(self):
        gl = self.gl
        if self.fbo:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self.fbo)))
        textures = [texture for texture in (*self.colors, self.depth) if texture]
        if textures:
            gl.glDeleteTextures(len(textures), (ctypes.c_uint * len(textures))(*textures))
        self.shape, self.fbo, self.colors, self.depth = None, 0, (), 0

    def _blit(self, index, target_fbo, mask):
        gl = self.gl
        width, height, _samples = self.shape
        gl.glBindFramebuffer(GL_READ_FRAMEBUFFER, self.fbo)
        gl.glReadBuffer(GL_COLOR_ATTACHMENT0 + index)
        gl.glBindFramebuffer(GL_DRAW_FRAMEBUFFER, target_fbo)
        gl.glBlitFramebuffer(0, 0, width, height, 0, 0, width, height, mask, GL_NEAREST)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target_fbo)

    def _texture(self, shape, internal, fmt):
        gl = self.gl
        width, height, samples = shape
        texture = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(texture))
        if samples:
            gl.glBindTexture(GL_TEXTURE_2D_MULTISAMPLE, texture.value)
            gl.glTexImage2DMultisample(GL_TEXTURE_2D_MULTISAMPLE, samples, internal,
                                       width, height, GL_TRUE)
            return texture.value
        gl.glBindTexture(GL_TEXTURE_2D, texture.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, internal, width, height, 0, fmt, GL_FLOAT, None)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_NEAREST),
                            (GL_TEXTURE_MAG_FILTER, GL_NEAREST),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        return texture.value
