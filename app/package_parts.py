"""The meshes of a package, each converted once however often it is placed.

A package with a crowd asks twice (first_stage): for what stands still, which is
shown first, and then for everything. What was made the first time is there.
"""
from __future__ import annotations

import os
import threading
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed

import load_steps
import model_twins
import package_glb
import shared_parts

# Conversions at the same time, leaving two CPUs for the UI. 16 CPUs: 6 -> 12
# workers took the dam's cold build 6.2 -> 5.4 s at the same peak memory (2.2 GB).
WORKERS = 12


def key_of(instance):
    """The key of the part that a placement (rdm, owner, world, diffuses, records) shows."""
    rdm, owner, _world, diffs, overrides = instance
    return package_glb.instance_key(rdm, owner, diffs, overrides)


class PackageParts:
    """The parts of the package that *browser* builds, by key."""

    def __init__(self, browser, cfg_path, folder, trace_id, cancelled, say, log, log_exception):
        """*folder*: where decals are written, None: all stays in memory. *log*,
        *log_exception*: the browser's own."""
        self._browser, self._folder, self._trace_id = browser, folder, trace_id
        self._cancelled = cancelled or (lambda: False)
        self._say, self._log, self._log_exception = say, log, log_exception
        self._cfg_path = cfg_path
        self._specs = {}        # key -> how to convert a mesh
        self._decals = {}       # key -> the decal's GLB
        self._store = shared_parts.PartStore()
        self._lock = threading.Lock()
        self._made_skinned = set()
        self.skinned = set()    # the parts that move: they keep their skeleton
        self.converted = {}     # key -> the part's GLB
        self.errors = {}        # key -> why there is none
        self.outcomes = {}      # key -> "converted" or "failed"

    @property
    def wanted(self):
        """How many different parts the package has."""
        return len(self._specs) + len(self._decals)

    def __contains__(self, key):
        return key in self._specs

    def look_for(self, instances):
        """Find the parts of all *instances* of the package known so far."""
        browser = self._browser
        for number, instance in enumerate(instances):
            rdm, owner, _world, diffs, overrides = instance
            key = key_of(instance)
            if key in self._specs or key in self._decals:
                continue
            if rdm.startswith("__decal__:"):
                spec = browser._package_decal_specs.get(rdm)
                if spec:
                    self._add_decal(key, spec, number, owner, rdm)
                continue
            pair = browser.entries.get(rdm.lower())
            if pair:
                self._specs[key] = rdm, owner, pair, diffs, overrides
        self.skinned = self._moving(instances)
        if self.skinned:
            self._log("package", "animated parts", trace_id=self._trace_id,
                      cfg=self._cfg_path, parts=len(self.skinned))

    def _add_decal(self, key, spec, number, owner, name):
        try:
            made = self._browser._write_decal_glb(spec, self._folder, number)
            self._decals[key] = made
            self.converted[key] = made if self._folder else self._store.add(made)
        except Exception as exc:  # noqa: BLE001 - shown without it
            self._log_exception("decal", exc, action="write decal GLB", cfg=owner, path=name)

    def _moving(self, instances):
        """The parts that keep their skeleton. One whose CFG plays a clip on it,
        so the package can animate each one (a rider and the horse under them);
        a feedback actor's part counts every sequence its loop plays: a carried
        box moves in the walk sequence only, not in the idle one. And the hosts
        of bone links: the linked entry is placed on one of their joints."""
        browser = self._browser
        plays = browser._actor_part_sequences(instances)
        numbers = browser._part_model_numbers(instances)
        found = {key for key, (rdm, owner, *_rest) in self._specs.items() if key in numbers
                 and any(browser._moves_in_sequence(rdm, owner, sequence, model)
                         for model in numbers[key]
                         for sequence in (None, *sorted(plays.get(key, ()))))}
        for rig in (getattr(browser, "_package_rigs", {}) or {}).values():
            for link in rig.get("chain", ()):
                host = link.get("host") if link.get("kind") == "bone" else None
                if host and 0 < host <= len(instances):
                    key = key_of(instances[host - 1])
                    if key in self._specs:
                        found.add(key)
        return found

    def convert(self, keys=None):
        """Convert the parts named by *keys* (None: all) that are not there yet."""
        items = [(key, spec) for key, spec in self._specs.items()
                 if (keys is None or key in keys) and not self._is_made(key)]
        workers = min(WORKERS, max(2, (os.cpu_count() or 4) - 2), max(1, len(items)))
        started = time.perf_counter()
        self._log("package", "converting parts", trace_id=self._trace_id, cfg=self._cfg_path,
                  unique=len(items), workers=workers)
        with ThreadPoolExecutor(max_workers=workers) as pool:
            futures = [pool.submit(self._convert_one, *item) for item in items]
            for done, future in enumerate(as_completed(futures), 1):
                self._say(load_steps.CONVERT, done, len(futures))
                key, glb, error = future.result()
                if glb:
                    self.converted[key] = glb
                elif error:
                    self.errors[key] = error
                    self._log("package", "sub-model convert skipped", trace_id=self._trace_id,
                              rdm=key[0], error=error)
        self._log("package", "conversion stage complete", trace_id=self._trace_id,
                  cfg=self._cfg_path, attempted=len(items), converted=len(self.converted),
                  failed=len(self.errors), outcomes=dict(Counter(self.outcomes.values())),
                  ms=round((time.perf_counter() - started) * 1000, 1))

    def _is_made(self, key):
        """Whether it was converted, or could not be, with the skeleton it needs now."""
        return key in self.outcomes and (key in self._made_skinned or key not in self.skinned)

    def _convert_one(self, key, spec):
        """``(key, GLB or None, error)`` of one mesh, converted in memory."""
        if self._cancelled():
            return key, None, ""
        browser, trace_id = self._browser, self._trace_id
        rdm, owner, (archive, entry), diffs, overrides = spec
        skinned = key in self.skinned
        try:
            if isinstance(overrides, model_twins.OwnMaterials):
                diffs, overrides = browser._twin_materials(rdm, owner, overrides)
            # The viewer takes the shipped DDS textures as they are; only disk
            # exports (Blender, Export) have PNG copies made.
            glb, _slots = browser._convert_rdm_in_memory(
                rdm, archive, entry, cfg_hint=owner, diffuse_override=diffs,
                material_overrides=overrides, trace_id=trace_id, skinned=skinned,
                for_preview=self._folder is None)
            browser._verify_submodel_glb(glb, rdm_path=rdm, cfg_hint=owner, trace_id=trace_id)
        except Exception as exc:  # noqa: BLE001 - the part is listed as failed
            self._log_exception("convert", exc, trace_id=trace_id,
                                stage="sub-model conversion", path=rdm, cfg=owner)
            self._note(key, "failed", skinned)
            return key, None, f"{type(exc).__name__}: {exc}"
        self._note(key, "converted", skinned)
        return key, self._store.add(glb), ""

    def _note(self, key, outcome, skinned):
        with self._lock:
            self.outcomes[key] = outcome
            if skinned:
                self._made_skinned.add(key)
