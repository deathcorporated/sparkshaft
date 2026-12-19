"""Sparkshaft 7-second intro: editorial camera and timeline cues."""
import math
import bpy
from mathutils import Quaternion, Vector

def build():
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.render.fps_base = 1
    scene.frame_start = 1
    scene.frame_end = 168

    data = bpy.data.cameras.new("Sparkshaft | 36 mm cinematic")
    data.sensor_fit = 'HORIZONTAL'
    data.sensor_width = 36
    data.clip_start = 0.06
    data.clip_end = 160
    cam = bpy.data.objects.new("SPARKSHAFT | Cinematic", data)
    scene.collection.objects.link(cam)
    scene.camera = cam
    cam.rotation_mode = 'QUATERNION'
    # Frame, camera (left/right, dolly, pedestal), target, lens (mm), bank (deg).
    keys = [
        (1,   (-1.9,-11.2,3.55), (-1.25,0,1.27), 38.0, -2.0),
        (24,  (-1.3,-10.7,3.27), (-1.08,0,1.25), 39.0, -1.6),
        (56,  (-.77,-9.6,2.77),  (-.19,0,1.31), 40.3, -.55),
        (78,  (-.30,-8.7,2.41),  (.02,0,1.43), 42.0, -.2),
        (88,  (-.24,-8.55,2.40), (.03,0,1.45), 42.0, 0.0),
        (89,  (-.19,-8.50,2.51), (.10,0,1.39), 41.8, 1.65),
        (91,  (-.35,-8.58,2.34), (-.03,0,1.48), 42.0, -1.2),
        (94,  (-.18,-8.65,2.43), (.06,0,1.43), 41.9, .55),
        (98,  (-.21,-8.75,2.38), (.04,0,1.44), 41.5, 0.0),
        (120, (.16,-9.0,2.45),   (.31,0,1.43), 41.3, 0.0),
        (139, (.43,-9.1,2.51),   (.48,0,1.44), 41.2, 0.0),
        (168, (.67,-9.18,2.59),  (.60,0,1.45), 40.9, 0.0),
    ]
    prior_q = None
    for frame, pos, tgt, lens, bank in keys:
        cam.location = pos
        q = (Vector(tgt)-Vector(pos)).to_track_quat('-Z','Y') @ Quaternion((0,0,1),math.radians(bank))
        if prior_q is not None and prior_q.dot(q) < 0:
            q.negate()
        cam.rotation_quaternion = q
        prior_q = q.copy()
        data.lens = lens
        cam.keyframe_insert(data_path='location',frame=frame,group='Cinematography')
        cam.keyframe_insert(data_path='rotation_quaternion',frame=frame,group='Cinematography')
        data.keyframe_insert(data_path='lens',frame=frame,group='Cinematography')
    for f, name in [(1,'01 | Downshaft'),(55,'02 | Face-off'),(89,'03 | Impact'),(126,'04 | Title & hold')]:
        if not scene.timeline_markers.get(name):
            scene.timeline_markers.new(name,frame=f)
    scene.frame_set(1)
    return cam

