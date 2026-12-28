"""What the graphics card needs to pose a package's skeletons (gl_pose).

Anno 117 poses on the graphics card (shipped animation.fx: two keys per bone,
blend, parent chain). Fixed tables hold the keys and the skeletons; a frame
then adds per skeleton only its clips, their moments and shares, and where it
stands. The rules themselves are rdm_skin's, for both games.

``Unsupported`` names a package this layout cannot hold; the caller then
poses it with ``CompositeRig.sample``.
"""
from __future__ import annotations

from array import array
from itertools import chain

from joint_pose import JointPose
from rdm_animation import one_hemisphere
from rdm_skin import IDENTITY, SkinRig, clip_duration, mat_mul, play_at

LIVE, BAKED, REST = 0, 1, 2     # how joints combine (gl_pose.FRAGMENT_SHADER)
KEY_TEXELS = 2                  # rotation; translation and time
JOINT_TEXELS = 8                # rest matrix, inverse bind matrix
MATRIX_FLOATS = 16
LOOSE, HUNG = -1, -2            # in place of a part in ``slots``: stands by itself; hangs on
#                                 the bone named as its joint


class Unsupported(ValueError):
    """The package needs the poses of ``CompositeRig.sample``."""


class PoseTables:
    """The fixed tables of one ``CompositeRig`` and its ``PackageAnimation``."""

    def __init__(self, skin, animation):
        self.skin = skin
        self.animation = animation
        self.keys = array("f")          # KEY_TEXELS texels per key
        self.tracks = array("i")        # per binding and joint: first key, key count
        self.joints = array("f")        # JOINT_TEXELS texels per skeleton joint
        self.tree = array("i")          # per skeleton joint: its parent
        self.slots = array("i")         # per bone: part, joint, skeleton, placement
        self.version = 0                # rises when a table grew
        self._track_keys = {}           # id(track) -> (first key, count)
        self._bindings = {}             # (skeleton, id(clip)) -> its first row, or None
        self._clips = []                # keeps the ids above valid
        self.pose_skeletons = []        # per part: the part that stands for its skeleton
        self.first_place = []           # per part: its first placement
        self.place_roots = []           # per part: the root joint of each placement
        self._sized = []                # per part: does the main object's size move it
        self.rest_poses = {}            # Palette._pose_of a part without a clip -> its JointPose
        self.hung = self._hung()        # what is not in a part (_name) -> the bone it hangs on
        self._read_rigs()
        for index, (clip, timing) in animation.parts.items():
            if 0 <= index < len(skin.rigs):
                for played in _clips_of(clip, timing):
                    self._binding(index, played)

    def _read_rigs(self):
        first_joint, stands_for = {}, {}
        places = 0
        for part, rig in enumerate(self.skin.rigs):
            if not isinstance(rig, SkinRig) or not _is_tree(rig.parents):
                raise Unsupported(f"part {part} is no plain skeleton")
            twins = self.skin._twins[part]
            skeleton = ("part", part) if twins is None else ("twins", twins)
            if skeleton not in first_joint:
                first_joint[skeleton] = len(self.tree) // 4
                stands_for[skeleton] = part
                for parent, rest, inverse in zip(rig.parents, rig.rest, rig.inverse_bind):
                    self.tree.extend((parent, 0, 0, 0))
                    self.joints.extend(chain(rest, inverse))
            self.pose_skeletons.append(stands_for[skeleton])
            roots = sorted(set(rig._roots))
            self.first_place.append(places)
            self.place_roots.append(roots)
            for joint, root in enumerate(rig._roots):
                self.slots.extend((part, joint, first_joint[skeleton],
                                   places + roots.index(root)))
            places += len(roots)
            start = self.skin.offsets[part]
            actor = [slot in self.skin.actor_slots for slot in range(start, start + len(rig))]
            if any(actor) != all(actor):
                raise Unsupported(f"part {part} belongs to an actor only in part")
            self._sized.append(not all(actor))
        self.part_places = places
        self.places = places + len(self.skin) - self.skin.rigid_base
        for number in range(self.places - places):
            host = self.hung.get(number)
            self.slots.extend((LOOSE if host is None else HUNG, host or 0, 0, places + number))

    def _hung(self):
        """The things that only follow one bone of a part that nothing carries, as a tool
        follows a hand: the card can do that by itself."""
        skin, found = self.skin, {}
        carried = {part for part, _carrier in skin.carriers()}
        for number in range(len(skin) - 1 - skin.rigid_base):
            kind, slot = self.name(number)
            follower = slot if kind == "follower" else skin.rigid[slot][3]
            if follower is None:
                continue
            part, joint, *_above = skin.followers[follower]
            bone = skin.offsets[part] + joint
            if part not in carried and (
                    (bone in skin.actor_slots) == (skin.rigid_base + number in skin.actor_slots)):
                found[number] = bone
        return found

    def name(self, number):
        """What the *number*-th thing behind the parts is called among the carriers."""
        rigid = len(self.skin.rigid)
        return ("rigid", number) if number < rigid else ("follower", number - rigid)

    def _binding(self, part, clip):
        """The first row in ``tracks`` of *clip* on *part*'s skeleton; None
        when it names none of the joints."""
        skeleton = self.pose_skeletons[part]
        key = (skeleton, id(clip))
        if key not in self._bindings:
            tracks = self.skin.rigs[skeleton]._joint_tracks(clip)
            self._clips.append(clip)
            row = len(self.tracks) // 4
            self._bindings[key] = row if any(tracks) else None
            if any(tracks):
                for track in tracks:
                    self.tracks.extend((*self._keys_of(track), 0, 0))
                self.version += 1
        return self._bindings[key]

    def _keys_of(self, track):
        if track is None:
            return 0, 0
        found = self._track_keys.get(id(track))
        if found is None:
            first = len(self.keys) // (4 * KEY_TEXELS)
            # In Python's precision: for keys half a turn apart the card's rounding
            # could choose the other way round.
            turns = track.rotations if track.aligned else one_hemisphere(track.rotations)
            self.keys.extend(chain.from_iterable(chain.from_iterable(
                zip(turns, track.translations, zip(track.times), strict=True))))
            found = self._track_keys[id(track)] = (first, len(track.times))
        return found

    def frame(self, seconds, context=None):
        """The ``Frame`` *seconds* into the package's animation. Feedback
        actors must already stand where they are then (step_feedback_actors)."""
        palette = self.palette(seconds, context)
        return Frame(self._packed(*palette.told()), palette)

    def palette(self, seconds, context=None):
        """The ``palette`` of that frame, for who shows no picture of it."""
        skin = self.skin
        return self.some(range(len(skin.rigs)), range(len(skin) - 1 - skin.rigid_base),
                         seconds, context)

    def some(self, parts, loose, seconds, context=None):
        """The ``palette`` of *parts* and of the things behind the parts with the numbers
        *loose*, which must hold all that these hang on."""
        skin = self.skin
        plays = _Plays(self.animation.parts, seconds)
        placements = {part: [skin.rigs[part].root_prefix.get(root)
                             for root in self.place_roots[part]] for part in parts}
        poses, behind = {}, {}
        carriers = skin.carriers_of(placements)
        wanted = [carrier for _part, carrier in carriers]
        for number in loose:
            name = self.name(number)
            if number in self.hung:
                behind[number] = skin.behind_host(*name, seconds, context)
            else:
                wanted.append(name)
        deltas = skin.placement_deltas(Palette(self, plays, placements, {}, {}, poses),
                                       seconds, context, wanted=wanted) if wanted else {}
        for part, carrier in carriers:
            delta = deltas.get(carrier)
            if delta is not None:
                placements[part] = [delta if place is None else mat_mul(delta, place)
                                    for place in placements[part]]
        size = skin.object_size
        alone = {number: deltas[self.name(number)] for number in loose if number not in behind}
        alone[len(skin) - 1 - skin.rigid_base] = list(IDENTITY)
        if size is not None:
            placements = {part: [size if place is None else mat_mul(size, place)
                                 for place in own] if self._sized[part] else own
                          for part, own in placements.items()}
            alone = {number: matrix if skin.rigid_base + number in skin.actor_slots
                     else mat_mul(size, matrix) for number, matrix in alone.items()}
        return Palette(self, plays, placements, alone, behind, poses)

    def _packed(self, plays, placements, loose):
        """One texel table: every placement, then per part its layers' place,
        count and mode, then the layers (row in ``tracks``, seconds, share)."""
        fades = self.skin.opacities()
        matrices = array("f", chain.from_iterable(place or IDENTITY for place in chain(
            chain.from_iterable(placements[part] for part in range(len(placements))),
            (loose[number] for number in range(len(loose))))))
        parts, layers = array("f"), array("f")
        first_layer = len(matrices) // 4 + len(placements)
        for part in range(len(placements)):
            mode, shown = self.shown_layers(part, plays, placements[part])
            parts.extend((first_layer + len(layers) // 4 if shown else 0.0,
                          len(shown), mode, 0.0))
            layers.extend(chain.from_iterable((*layer, 0.0) for layer in shown))
        if fades:
            self._note_fades(matrices, fades)
        return matrices + parts + layers

    def shown_layers(self, part, plays, places):
        """``(mode, [(row in tracks, seconds, share), ...])`` of *part*, which stands at
        *places*."""
        # Hidden parts are shrunk to nothing: whatever they play, nothing shows.
        hidden = all(place is not None and not any(place) for place in places)
        play = None if hidden else plays[part]
        row = None if play is None else self._binding(part, play.clip)
        if row is None:
            return REST, []
        others = [(self._binding(part, clip), _clamped(clip, moment), share)
                  for clip, moment, share in play.blend]
        first = row, play.moment, 1.0 - sum(share for *_rest, share in others)
        return (LIVE if play.live else BAKED,
                [first, *(layer for layer in others if layer[0] is not None)])

    def _note_fades(self, matrices, fades):
        """What an opacity lacks to 1, in the bottom row (GLMeshRenderer.set_bones)."""
        skin = self.skin
        for part, offset in enumerate(skin.offsets):
            opacity = fades.get(offset)
            if opacity is not None:
                first = self.first_place[part]
                for place in range(first, first + len(self.place_roots[part])):
                    matrices[place * MATRIX_FLOATS + 3] = 1.0 - opacity
        for slot, opacity in fades.items():
            if slot >= skin.rigid_base:
                place = self.part_places + slot - skin.rigid_base
                matrices[place * MATRIX_FLOATS + 3] = 1.0 - opacity


class _Plays:
    """``CompositeRig.plays``, worked out for the parts that are asked for."""

    def __init__(self, parts, seconds):
        self._parts = parts
        self._seconds = seconds
        self._found = {}

    def __getitem__(self, part):
        if part not in self._found:
            played = self._parts.get(part)
            self._found[part] = None if played is None else play_at(*played, self._seconds)
        return self._found[part]


class Frame:
    """One moment: ``texels`` for the card and the ``palette`` for whoever
    needs a single bone (effects, lamps, the bone overlay)."""

    __slots__ = ("texels", "palette", "following", "seconds")

    def __init__(self, texels, palette, following=0, seconds=0.0):
        self.texels = texels
        self.palette = palette
        self.following = following      # texels from a step to the one after it (pose_steps),
        self.seconds = seconds          # and the moment between the two; 0: this is no step


class Palette:
    """Reads like the list of ``CompositeRig.sample``, but poses a bone only
    when it is asked for. It keeps its own moment when the rigs move on."""

    def __init__(self, tables, plays, placements, loose, behind, poses=None):
        self.tables = self._tables = tables
        self._plays = plays
        self._placements = placements
        self._loose = loose     # by their numbers: what stands by itself,
        self._behind = behind   # and what hangs on a bone (CompositeRig.behind_host)
        self._done = {}         # slot -> matrix
        # Per pose (_pose_of) its JointPose, not yet placed.
        self._poses = {} if poses is None else poses

    def __len__(self):
        return len(self._tables.skin)

    def __getitem__(self, slot):
        if not 0 <= slot < len(self):
            raise IndexError(slot)
        skin = self._tables.skin
        if slot >= skin.rigid_base:
            number = slot - skin.rigid_base
            if number not in self._loose:
                self._loose[number] = mat_mul(self[self._tables.hung[number]],
                                              self._behind[number])
            return self._loose[number]
        if slot not in self._done:
            part, joint, _skeleton, place = self._tables.slots[slot * 4:slot * 4 + 4]
            stand = self._placements[part][place - self._tables.first_place[part]]
            if stand is None:
                self._done[slot] = self._pose(part)[joint]
            elif any(stand):
                self._done[slot] = mat_mul(stand, self._pose(part)[joint])
            else:
                self._done[slot] = stand        # hidden, however it is posed
        return self._done[slot]

    def told(self):
        """What was said of its moment: the plays, the placements, and per thing behind the
        parts its matrix, or what comes behind the one of its bone."""
        return self._plays, self._placements, {**self._loose, **self._behind}

    def stand(self, part):
        """The matrix that places *part*, by its first root; None: as it was built."""
        return self._placements[part][0]

    def shown(self, part):
        """The rdm_skin.Play of *part*, None at rest, and where each of its roots stands."""
        return self._plays[part], self._placements[part]

    def _pose(self, part):
        play = self._plays[part]
        poses = self._poses if play is not None else self._tables.rest_poses
        key = self._pose_of(part)
        if key not in poses:
            poses[key] = JointPose(self._tables.skin.rigs[part], play)
        return poses[key]

    def _pose_of(self, part):
        """Equal for parts with the same skeleton at the same moment of the
        same clips: a crowd repeats few poses."""
        play = self._plays[part]
        return self._tables.pose_skeletons[part], play and (
            id(play.clip), play.moment, play.live,
            tuple((id(clip), *rest) for clip, *rest in play.blend))


def _is_tree(parents):
    """True when every joint leads to a root."""
    for slot in range(len(parents)):
        for _step in parents:
            slot = parents[slot]
            if slot < 0:
                break
            if slot >= len(parents):
                return False
        else:
            return False
    return True


def _clips_of(clip, timing):
    """Every clip a part can show, also inside its windows' own sequences."""
    found = {} if clip is None else {id(clip): clip}
    for entry in (timing or {}).get("clips") or ():
        for played in _clips_of(entry.get("clip"), entry.get("timing")):
            found[id(played)] = played
    return list(found.values())


def _clamped(clip, seconds):
    return max(0.0, min(float(seconds), clip_duration(clip)))
