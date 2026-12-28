"""The matrices of all bits of debris in the air, worked out by rust/effects (debris.rs) in one
call a picture; without the library debris.stands does it, bit by bit."""
from __future__ import annotations

import ctypes
from array import array

import rust_breaking
import rust_library

EACH = 16                   # numbers of a matrix


def _library():
    library = rust_library.load("effects", rust_breaking.VERSION)
    if library is not None and library.anno_effects_debris.argtypes is None:
        there, number = ctypes.c_void_p, ctypes.c_double
        library.anno_effects_debris.argtypes = (
            there, ctypes.c_size_t, number, number, number, there)
    return library


class Stands:
    """Where all bits of one kind are: *count* matrices, column by column, in one *buffer* for the
    graphics card. One by one it gives ``(matrix, pose)``, as a list of them would."""

    def __init__(self, buffer, pose):
        self.buffer, self.count, self._pose = buffer, len(buffer) // EACH, pose

    def __len__(self):
        return self.count

    def __iter__(self):
        return ((self.buffer[at:at + EACH], self._pose)
                for at in range(0, len(self.buffer), EACH))


class Bits:
    """The debris.Chips that fly, told to the library again only when others do."""

    def __init__(self):
        self._chips, self._kinds, self._told = None, None, array("d")
        self._ends = []         # after how many bits those of each kind end

    def _tell(self, chips, kinds):
        if self._kinds is kinds and self._chips == chips:
            return
        told, self._ends = array("d"), []
        own_kind = [[] for _kind in kinds]
        for chip in chips:
            own_kind[chip.kind].append(chip)
        for own, bits in zip(kinds, own_kind):
            for chip in bits:
                feel = chip.feel
                told.extend((*chip.place, *chip.push, *chip.axis, chip.spin, chip.size,
                             chip.starts, chip.falls, chip.rests, feel.pull, feel.bounce,
                             chip.late, chip.stays, chip.back, own.long, *own.middle))
            self._ends.append(len(bits) + (self._ends[-1] if self._ends else 0))
        self._chips, self._kinds, self._told = list(chips), kinds, told

    def stands(self, chips, kinds, clock, diagonal, gone):
        """The Stands of each of the *kinds*, see debris.stands; None without the library."""
        library = _library()
        if library is None or not chips:
            return None
        self._tell(chips, kinds)
        found = array("f", bytes(4 * EACH * len(chips)))
        if library.anno_effects_debris(self._told.buffer_info()[0], len(chips), clock, diagonal,
                                       gone, found.buffer_info()[0]) != rust_library.DONE:
            return None
        return [Stands(found[EACH * begins:EACH * ends], own.pose)
                for own, begins, ends in zip(kinds, (0, *self._ends), self._ends)]
