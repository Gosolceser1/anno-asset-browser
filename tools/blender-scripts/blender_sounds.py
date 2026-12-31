"""Speakers for what an object of the games sounds like.

The sound files and the list of when each begins lie beside the GLB
(``rust/app/src/blender_sounds.rs``). Each sound is a speaker with strips on its own track, so it
plays with the timeline and gets into a rendered film.
"""
import json
import os

import bpy

SOUNDS = "Anno sounds"
MOST = 64                               # speakers for one sound that comes again


def configure_anno_sounds(model):
    """Makes the speakers of the GLB *model*: how many."""
    folder = os.path.splitext(model)[0] + ".sounds"
    try:
        with open(os.path.join(folder, "sounds.json"), encoding="utf-8") as own:
            told = json.load(own)["sounds"]
    except FileNotFoundError:
        return 0
    scene = bpy.context.scene
    collection = bpy.data.collections.new(SOUNDS)
    scene.collection.children.link(collection)
    second = scene.render.fps / scene.render.fps_base
    loaded = {}
    for own in told:
        file = own["file"]
        if file not in loaded:
            loaded[file] = bpy.data.sounds.load(os.path.join(folder, os.path.basename(file)))
            loaded[file].pack()         # the folder is gone when the program ends
        speaker = bpy.data.speakers.new(own["name"])
        speaker.sound = loaded[file]
        for start in _starts(own, scene, second):
            stand = _speaks(speaker, start)
            stand.name = own["name"]
            for other in list(stand.users_collection):
                other.objects.unlink(stand)
            collection.objects.link(stand)
    return len(told)


def _starts(own, scene, second):
    """The frames at which it begins, up to the end of the scene."""
    at = scene.frame_start + own["start"] * second
    for _again in range(MOST):
        yield round(at)
        at += own["every"] * second
        if own["every"] <= 0 or at > scene.frame_end:
            return


def _speaks(speaker, start):
    """A speaker that begins at the frame *start*. Only this operator makes a strip of sound."""
    bpy.ops.object.speaker_add(location=(0.0, 0.0, 0.0))
    stand = bpy.context.object
    empty, stand.data = stand.data, speaker
    bpy.data.speakers.remove(empty)
    for track in stand.animation_data.nla_tracks:
        for strip in track.strips:
            long = strip.frame_end - strip.frame_start
            strip.frame_start_ui = start
            strip.frame_end_ui = start + long
    return stand
