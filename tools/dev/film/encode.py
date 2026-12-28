"""blender -b --factory-startup --python encode.py -- <frames folder> <out.mp4> <megabits> <height>: joins the scenes' pictures into one H.264 video."""
import bpy, glob, os, sys
frames, out, rate, high = sys.argv[sys.argv.index("--") + 1:][:4]
scene = bpy.context.scene
scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = int(high) * 16 // 9, int(high), 100
scene.render.fps, scene.render.fps_base = 60, 1.0
scene.view_settings.view_transform = "Standard"
scene.view_settings.look = "None"
editor = scene.sequence_editor_create()
strips = editor.strips if hasattr(editor, "strips") else editor.sequences
at = 1
for folder in sorted(glob.glob(os.path.join(frames, "[0-9]*"))):
    names = sorted(os.listdir(folder))
    if not names:
        continue
    strip = strips.new_image(os.path.basename(folder), os.path.join(folder, names[0]), 1, at, fit_method="FIT")
    for name in names[1:]:
        strip.elements.append(name)
    print("STRIP", os.path.basename(folder), len(names), "at", at, round((at - 1) / 60, 2), "s", flush=True)
    at += len(names)
scene.frame_start, scene.frame_end = 1, at - 1
image = scene.render.image_settings
if hasattr(image, "media_type"):
    image.media_type = "VIDEO"
image.file_format = "FFMPEG"
ff = scene.render.ffmpeg
ff.format, ff.codec = "MPEG4", "H264"
ff.constant_rate_factor = "NONE"
kilobits = int(float(rate) * 1000)
ff.video_bitrate, ff.maxrate, ff.minrate, ff.buffersize = kilobits, int(kilobits * 2), 0, kilobits * 2
ff.ffmpeg_preset, ff.gopsize, ff.audio_codec = "BEST", 60, "NONE"
scene.render.use_sequencer, scene.render.use_file_extension = True, False
scene.render.filepath = out
bpy.ops.render.render(animation=True)
print("WROTE", out, os.path.getsize(out) if os.path.exists(out) else "missing", "frames", at - 1, flush=True)
