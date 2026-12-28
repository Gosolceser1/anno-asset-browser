"""The passes of a frame, timed for the frame debugger."""
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import frame_passes  # noqa: E402
import frame_trace  # noqa: E402


class Card:
    """A card whose clock goes on by a millisecond with every draw."""

    def __init__(self):
        self.now, self.stamps, self.names = 0, {}, 0
        for name in ("glDrawArrays", "glGenQueries", "glDeleteQueries", "glQueryCounter",
                     "glGetQueryObjectui64v", "glGetInteger64v"):
            setattr(self, name, getattr(type(self), "_" + name).__get__(self))
        self.kept = dict(self.__dict__)

    def _glDrawArrays(self, *_args):
        self.now += 1_000_000

    def _glGenQueries(self, count, into):
        for index in range(count):
            self.names += 1
            into[index] = self.names

    def _glDeleteQueries(self, *_args):
        pass

    def _glQueryCounter(self, query, _what):
        self.stamps[query] = self.now

    def _glGetQueryObjectui64v(self, query, what, into):
        into._obj.value = (1 if what == frame_passes.GL_QUERY_RESULT_AVAILABLE
                           else self.stamps[query])

    def _glGetInteger64v(self, _what, into):
        into._obj.value = self.now

    def swap(self):
        pass

    def _ext_optional(self, *_args):
        """No compute shaders here."""


class Renderer:
    def __init__(self):
        self.gl = Card()

    def render(self):
        self._update_shadow_map()
        self.gl.glDrawArrays()

    def _update_shadow_map(self):
        for _ in range(3):
            self.gl.glDrawArrays()


class PassesTests(unittest.TestCase):
    def watched(self, frames=6):
        renderer, trace = Renderer(), frame_trace.FrameTrace()
        trace.start(renderer)
        for _ in range(frames):
            trace.frame(renderer.render)
        return renderer, trace

    def test_every_pass_has_its_draws_and_the_cards_time(self):
        _renderer, trace = self.watched()
        trace.stop()
        self.assertEqual((trace.passes.frames, trace.passes.card_frames), (2, 2))
        whole, shadow = (trace.passes.found[key] for key in (
            ("the whole picture",), ("the whole picture", "sun shadow")))
        self.assertEqual((whole.draws, whole.times, shadow.draws), (8, 2, 6))
        self.assertAlmostEqual(whole.card, 0.008)
        self.assertAlmostEqual(shadow.card, 0.006)

    def test_nothing_is_left_on_the_renderer(self):
        renderer, trace = self.watched()
        self.assertIn("render", renderer.__dict__)
        trace.stop()
        self.assertEqual(set(renderer.__dict__), {"gl"})
        own = {name: value for name, value in renderer.gl.__dict__.items() if name[:2] == "gl"}
        self.assertEqual(own, {name: value for name, value in renderer.gl.kept.items()
                               if name[:2] == "gl"})
        self.assertNotIn("swap", renderer.gl.__dict__)

    def test_no_frame_waits_for_its_moment_on_the_screen_meanwhile(self):
        renderer, trace = Renderer(), frame_trace.FrameTrace()
        pace = renderer.gl.pace = types.SimpleNamespace(rests=False, refresh_ms=lambda: 16.7)
        trace.start(renderer)
        self.assertTrue(pace.rests)
        for _ in range(4):
            trace.frame(renderer.render)
        trace.stop()
        self.assertFalse(pace.rests)
        self.assertTrue(any("wants one every 16.7 ms" in said for said in trace.answer()))

    def test_the_report_begins_with_the_answer(self):
        _renderer, trace = self.watched()
        report = trace.stop()
        self.assertTrue(report.startswith("ANSWER"))
        self.assertIn("sun shadow", report)

    def test_other_programs_are_named_first(self):
        _renderer, trace = self.watched()
        trace.stop()
        trace.busy = 0.1, 0.5
        self.assertIn("MEASURE AGAIN", trace.answer()[0])
        trace.busy = 0.1, 0.05
        self.assertNotIn("MEASURE AGAIN", trace.answer()[0])

    def test_the_card_is_blamed_only_when_it_is_late(self):
        _renderer, trace = self.watched()
        trace.stop()
        trace.plain, trace.apart = [20.0] * 4, [22.0] * 4
        trace.passes.behind, trace.passes.waits = [0.0005] * 4, {}
        self.assertEqual(trace.answer()[-3 if trace.busy else -2][:16], "The dearest pass")
        self.assertTrue(any(said == "Python is the limit." for said in trace.answer()))
        trace.passes.behind = [0.015] * 4               # late, but it had less to do
        self.assertTrue(any(said == "Python is the limit." for said in trace.answer()))
        trace.passes.found["the whole picture",].card = 0.021 * trace.passes.card_frames
        self.assertTrue(any("graphics card is the limit" in said for said in trace.answer()))

    def test_a_card_without_a_clock_is_still_counted(self):
        renderer = types.SimpleNamespace(gl=types.SimpleNamespace(
            glDrawArrays=lambda *_args: None, _ext_optional=lambda *_args: None))
        renderer._draw_parts = lambda: renderer.gl.glDrawArrays()
        passes = frame_passes.Passes()
        self.assertFalse(passes.start(renderer))
        passes.begin()
        renderer._draw_parts()
        passes.end()
        passes.stop()
        self.assertEqual(passes.found[("parts with their materials",)].draws, 1)


if __name__ == "__main__":
    unittest.main()
