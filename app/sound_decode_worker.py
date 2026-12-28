"""Decode game media in a child process, so the viewer's UI keeps the GIL.

The Vorbis decoder is pure Python: a two-second clip holds the interpreter
for over a second, and the viewer's frames stall while it runs (measured on
the 117 warehouse loop: a 1.7 s audio block). A child process decodes
instead; the caller only waits on a pipe, which releases the GIL.

Protocol on the child's stdin/stdout: each message is a 4-byte little-endian
length and a pickled tuple. The first request carries the codebook blobs.
Requests: ("books", blobs) and ("decode", wem bytes). Replies:
("ok", frames, stereo 48 kHz int16 bytes) or ("error", exception class name,
message).

``decode_clip`` falls back to decoding in this process when no child can be
started (no interpreter on disk, a frozen build).
"""
from __future__ import annotations

import os
import pickle
import struct
import subprocess
import sys
import threading

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

# One per four processor threads: decoding ahead must leave the viewer room.
WORKERS = max(2, (os.cpu_count() or 4) // 4)
_HERE = os.path.dirname(os.path.abspath(__file__))


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _send(stream, message):
    data = pickle.dumps(message, protocol=pickle.HIGHEST_PROTOCOL)
    stream.write(struct.pack("<I", len(data)) + data)
    stream.flush()


def _receive(stream):
    head = stream.read(4)
    if len(head) < 4:
        raise EOFError("decoder process closed its pipe")
    size = struct.unpack("<I", head)[0]
    data = stream.read(size)
    if len(data) < size:
        raise EOFError("decoder process closed its pipe")
    return pickle.loads(data)


def _decode_here(data, library):
    """(frames, stereo 48 kHz int16 samples) of one media, in this process."""
    import sound_output
    import wwise_vorbis
    info, samples = wwise_vorbis.decode_wem(data, library)
    clip = sound_output.Clip.from_pcm(samples, info.channels, info.sample_rate)
    return clip.frames, clip.samples


# ------------------------------------------------------------------ child
def _serve():
    import wwise_vorbis
    stdin, stdout = sys.stdin.buffer, sys.stdout.buffer
    library = None
    while True:
        try:
            request = _receive(stdin)
        except EOFError:
            return
        if request[0] == "books":
            library = wwise_vorbis.CodebookLibrary(request[1])
            continue
        try:
            frames, samples = _decode_here(request[1], library)
            _send(stdout, ("ok", frames, samples.tobytes()))
        except Exception as exc:  # noqa: BLE001 - the parent re-raises it
            _send(stdout, ("error", type(exc).__name__, str(exc)))


# ----------------------------------------------------------------- parent
class _Worker:
    def __init__(self):
        python = sys.executable
        if os.path.basename(python).lower() == "pythonw.exe":
            candidate = os.path.join(os.path.dirname(python), "python.exe")
            python = candidate if os.path.exists(candidate) else python
        flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        self.process = subprocess.Popen(
            [python, "-I", "-c",
             f"import sys; sys.path.insert(0, {_HERE!r}); "
             "import sound_decode_worker; sound_decode_worker._serve()"],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
            creationflags=flags)
        self.lock = threading.Lock()
        self.books_sent = False

    def decode(self, data, blobs):
        with self.lock:
            if not self.books_sent and blobs is not None:
                _send(self.process.stdin, ("books", blobs))
                self.books_sent = True
            _send(self.process.stdin, ("decode", bytes(data)))
            return _receive(self.process.stdout)

    def close(self):
        try:
            self.process.stdin.close()
        except OSError:
            pass
        try:
            self.process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            self.process.kill()
            try:
                self.process.wait(timeout=2)
            except subprocess.TimeoutExpired:
                pass
        finally:
            # Popen does not close the pipe it created. Leaving stdout open
            # emits a ResourceWarning at interpreter shutdown (and leaks the
            # handle on Windows when a viewer is opened/closed repeatedly).
            try:
                self.process.stdout.close()
            except OSError:
                pass


class DecoderPool:
    """A few decoder processes, started on first use and reused."""

    def __init__(self, workers=WORKERS):
        self.size = workers
        self._workers = []
        self._lock = threading.Lock()
        self._next = 0
        self.disabled = getattr(sys, "frozen", False) or not sys.executable

    def _worker(self):
        with self._lock:
            if len(self._workers) < self.size:
                worker = _Worker()
                self._workers.append(worker)
                return worker
            worker = next((w for w in self._workers if not w.lock.locked()), None)
            if worker is None:
                worker = self._workers[self._next % len(self._workers)]
                self._next += 1
            return worker

    def decode(self, data, library):
        """(frames, samples array) of a media; raises the decoder's error."""
        import array

        import wwise_vorbis
        if self.disabled:
            return _decode_here(data, library)
        blobs = library.blobs if library is not None else None
        try:
            worker = self._worker()
            reply = worker.decode(data, blobs)
        except (OSError, EOFError, pickle.PickleError) as exc:
            _dbg("sound", "decoder process unavailable; decoding in the viewer process",
                 error=f"{type(exc).__name__}: {exc}")
            self._drop_all()
            self.disabled = True
            return _decode_here(data, library)
        if reply[0] == "error":
            error_class = getattr(wwise_vorbis, reply[1], None)
            if not (isinstance(error_class, type) and issubclass(error_class, Exception)):
                error_class = wwise_vorbis.VorbisError
            raise error_class(reply[2])
        samples = array.array("h")
        samples.frombytes(reply[2])
        return reply[1], samples

    def _drop_all(self):
        with self._lock:
            workers, self._workers = self._workers, []
        for worker in workers:
            worker.close()

    def close(self):
        self._drop_all()


POOL = DecoderPool()

import atexit  # noqa: E402 - the pool closes its children when the app exits
atexit.register(POOL.close)
