"""Audit the static Blender image preview end to end.

Renders representative package GLBs from ``reports/`` plus an Anno 1800
package, checks Blender's glTF import result and PNG dimensions/alpha/variance,
then feeds truncated, blank and wrong-size images to the validator. Run with
``python tools/dev/verify_static_render.py`` from the project folder.

Exits 0 only when every case passed. It exits 1 when a package render
FAILED, a corrupt input rendered (UNEXPECTED SUCCESS), a bad PNG passed the
validator (UNEXPECTED PASS), or a GLB fixture is MISSING.

GLB fixtures (``reports/`` is ignored by git, so a fresh clone has none):

- ``reports/scene-marker-e2e.glb``: Anno 117
  ``fire_basket_01_burning.cfg`` package.
- ``reports/institution-01-package.glb``: Anno 117 ``institution_01.cfg``
  package.
- ``reports/marsh-aurochs-package.glb``: Anno 117 marsh aurochs package;
  the source CFG is not recorded, most likely
  ``data/base/graphics/celtic/buildings/production/marsh/aurochs/marsh_aurochs.cfg``.
- ``reports/anno1800-3rd-party-06-package.glb``: an Anno 1800 package from
  ``data/graphics/buildings/3rd_party/3rd_party_06/``; which CFG there was
  used is not recorded.

They are complete-package GLBs built by the Asset Browser's package builder
(``AssetBrowser._build_cfg_package_glb``). To regenerate one: open the CFG in
the Asset Browser, press "Export GLB" (complete package) and save the file
under the name above in ``reports/``.
"""
import os
import shutil
import struct
import sys
import tempfile
import time

from PIL import Image, ImageStat

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import project_paths  # noqa: E402

ROOT = project_paths.project_root()
sys.path.insert(0, os.path.join(ROOT, "app"))
import anno_asset_browser as ab  # noqa: E402
import debug_tools  # noqa: E402

# project_paths sends tool logs (and the Blender child's, which inherits the
# environment) to logs/tools/, so read that log, not the user's session log.
LOG = debug_tools.LOG_PATH



def _write_test_render(path):
    """A small render-like PNG (shaded shape on a plain background)."""
    from PIL import Image, ImageDraw
    image = Image.new("RGB", (320, 240), (60, 64, 70))
    draw = ImageDraw.Draw(image)
    for step in range(60):
        shade = 90 + step * 2
        draw.ellipse((100 + step, 60 + step // 2, 220 - step, 200 - step // 2),
                     fill=(shade, shade - 20, shade - 40))
    image.save(path)


class FakeBrowser(ab.AssetBrowser):
    def __init__(self):
        self.blender = ab.find_blender("")
        self.rdm4 = ab.find_rdm4("")
        self.texconv = ab.find_texconv("")
        self.filedb = ab.find_filedb("")


CASES = [
    ("small-package", os.path.join(ROOT, "reports", "scene-marker-e2e.glb")),
    ("marsh-package", os.path.join(ROOT, "reports", "marsh-aurochs-package.glb")),
    ("institution-package", os.path.join(ROOT, "reports", "institution-01-package.glb")),
    ("1800-package", os.path.join(ROOT, "reports", "anno1800-3rd-party-06-package.glb")),
]

# Result statuses that mean the check did not pass.
FAILING_STATUSES = ("FAILED", "UNEXPECTED SUCCESS", "UNEXPECTED PASS", "MISSING")


def failed_cases(results):
    """Labels of the (label, status, detail) rows whose status is a failure."""
    return [label for label, status, _detail in results if status in FAILING_STATUSES]


def png_stats(path):
    with Image.open(path) as image:
        image.load()
        stat = ImageStat.Stat(image.convert("RGB"))
        alpha = image.getchannel("A").getbbox() if "A" in image.getbands() else None
        colors = image.convert("RGB").getcolors(maxcolors=2_000_000)
        return {
            "size": image.size,
            "bytes": os.path.getsize(path),
            "stddev": tuple(round(value, 2) for value in stat.stddev),
            "alpha_bbox": alpha,
            "colors": len(colors) if colors else ">2M",
        }


def read_new_log(offset):
    try:
        with open(LOG, "rb") as fh:
            fh.seek(offset)
            return fh.read().decode("utf-8", "replace")
    except OSError:
        return ""


def main():
    browser = FakeBrowser()
    print("blender:", browser.blender, flush=True)
    folder = tempfile.mkdtemp(prefix="anno-static-audit-")
    results = []
    try:
        for label, glb in CASES:
            if not os.path.isfile(glb):
                print(f"{label}: MISSING {glb}", flush=True)
                results.append((label, "MISSING", glb))
                continue
            png = os.path.join(folder, label + ".png")
            trace = f"static-audit-{label}-{time.time_ns():x}"
            offset = os.path.getsize(LOG) if os.path.isfile(LOG) else 0
            started = time.perf_counter()
            try:
                rendered = browser._render_glb_to_png(
                    glb, png, (900, 640), trace_id=trace, asset_path=glb,
                    timeout=420, render_kind="static audit")
                elapsed = round((time.perf_counter() - started) * 1000, 1)
                stats = png_stats(png)
                log = read_new_log(offset)
                import_lines = [line for line in log.splitlines()
                                if "import complete" in line]
                render_lines = [line for line in log.splitlines()
                                if "render complete" in line]
                preview = "PREVIEW:" in (rendered.stdout or "")
                print(f"{label}: OK rc={rendered.returncode} {elapsed} ms "
                      f"stdout_preview={preview} stats={stats}", flush=True)
                if import_lines:
                    print("  import:", import_lines[-1][:400], flush=True)
                if render_lines:
                    print("  render:", render_lines[-1][:300], flush=True)
                results.append((label, "OK", stats))
            except Exception as exc:  # noqa: BLE001
                elapsed = round((time.perf_counter() - started) * 1000, 1)
                print(f"{label}: FAILED in {elapsed} ms: {type(exc).__name__}: {exc}",
                      flush=True)
                results.append((label, "FAILED", str(exc)))

        # Deliberate corruption cases: the validator must reject them.
        corrupt_glb = os.path.join(folder, "corrupt.glb")
        # A GLB header that promises more bytes than the file holds (built
        # here, so the check needs no file under reports/).
        with open(corrupt_glb, "wb") as fh:
            fh.write(b"glTF" + struct.pack("<II", 2, 4096)
                     + struct.pack("<I", 1024) + b"JSON" + b"{" * 180)

        for label, glb in (("corrupt-glb", corrupt_glb),
                           ("not-a-glb", os.path.join(ROOT, "README.md"))):
            png = os.path.join(folder, label + ".png")
            trace = f"static-audit-{label}-{time.time_ns():x}"
            started = time.perf_counter()
            try:
                browser._render_glb_to_png(
                    glb, png, (900, 640), trace_id=trace, asset_path=glb,
                    timeout=180, render_kind="static audit")
                print(f"{label}: UNEXPECTED SUCCESS", flush=True)
                results.append((label, "UNEXPECTED SUCCESS", ""))
            except Exception as exc:  # noqa: BLE001
                print(f"{label}: rejected in "
                      f"{round((time.perf_counter() - started) * 1000, 1)} ms: "
                      f"{type(exc).__name__}: {str(exc)[:300]}", flush=True)
                results.append((label, "rejected", ""))

        # PNG validator unit checks.
        valid = os.path.join(folder, "valid.png")
        _write_test_render(valid)
        truncated = os.path.join(folder, "truncated.png")
        with open(valid, "rb") as fh:
            data = fh.read()
        with open(truncated, "wb") as fh:
            fh.write(data[: len(data) // 3])
        blank = os.path.join(folder, "blank.png")
        Image.new("RGB", (900, 640), (10, 10, 10)).save(blank)
        wrong_size = os.path.join(folder, "wrong.png")
        Image.new("RGB", (320, 200), (10, 10, 10)).save(wrong_size)
        for label, path in (("truncated-png", truncated),
                            ("blank-png", blank),
                            ("wrong-size-png", wrong_size)):
            try:
                ab.AssetBrowser._validate_rendered_png(path, (900, 640))
                print(f"{label}: UNEXPECTED PASS", flush=True)
                results.append((label, "UNEXPECTED PASS", ""))
            except Exception as exc:  # noqa: BLE001
                print(f"{label}: rejected: {str(exc)[:200]}", flush=True)
                results.append((label, "rejected", ""))

        print("\nSUMMARY", flush=True)
        for row in results:
            print(" ", row[0], row[1], flush=True)
    finally:
        shutil.rmtree(folder, ignore_errors=True)
    failed = failed_cases(results)
    if failed:
        print(f"FAILED {len(failed)} of {len(results)} checks: {', '.join(failed)}",
              file=sys.stderr, flush=True)
        return 1
    print(f"all {len(results)} checks passed", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

