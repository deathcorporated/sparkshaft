#!/usr/bin/env python3
"""Build a self-contained, editable Sparkshaft intro. Blender 4.3."""
from pathlib import Path
import os, sys
import bpy
from mathutils import Vector

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))

def area(name, xyz, target, energy, color, size, shape='DISK', sy=None):
    data=bpy.data.lights.new(name,'AREA'); data.energy=energy
    data.color=color; data.shape=shape; data.size=size
    if sy is not None: data.size_y=sy
    ob=bpy.data.objects.new(name,data); bpy.context.scene.collection.objects.link(ob)
    ob.location=xyz; ob.rotation_euler=(Vector(target)-ob.location).to_track_quat('-Z','Y').to_euler()
    return ob

def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s=bpy.context.scene
    s.name='ИСКРОШАХТА • Haul 01'
    s.frame_start=1; s.frame_end=168; s.render.fps=24
    s.render.resolution_x=960; s.render.resolution_y=540; s.render.resolution_percentage=100
    s.render.threads_mode='FIXED'; s.render.threads=2
    s.render.engine='BLENDER_EEVEE_NEXT'
    s.eevee.taa_render_samples=12
    s.render.image_settings.file_format='PNG'; s.render.image_settings.color_mode='RGB'
    s.render.image_settings.compression=8; s.render.film_transparent=False
    w=bpy.data.worlds.new('Night buried under copper'); s.world=w; w.use_nodes=True
    n=w.node_tree.nodes.get('Background'); n.inputs['Color'].default_value=(.074,.039,.116,1); n.inputs['Strength'].default_value=.32
    s.view_settings.view_transform='AgX'; s.view_settings.look='AgX - Medium High Contrast'
    import mine, tux, fracture, camera, title
    for app in (mine,tux,fracture,camera,title):
        print('SPARKSHAFT MODULE:', app.__name__, flush=True); app.build()
    area('Key / furnace skylight',(-3.9,-4.7,6.6),(-1.0,0,1.25),1250,(1.0,.62,.34),4.6)
    area('Front / silver card',(-.4,-5.9,4.7),(0,0,1.65),390,(.54,.70,1.0),5.0)
    area('Rim / violet crystal',(-1.3,3.8,5.1),(-1,0,1.0),1460,(.59,.23,1.0),4.3)
    area('Kick / ember', (4.8,2.4,4.6),(1.2,0,1.45),950,(1.,.33,.13),3.2)
    a=area('Animated azure bounce', (1.45,-.66,3.48),(-.95,0,1.1),105,(.12,.54,1.),2.2)
    for f,p in ((1,75),(70,105),(87,130),(89,820),(91,560),(96,140),(111,0),(168,0)):
        a.data.energy=p; a.data.keyframe_insert('energy',frame=f)
    s.use_nodes=True; t=s.node_tree
    t.nodes.clear(); src=t.nodes.new('CompositorNodeRLayers'); src.location=(-250,0)
    glow=t.nodes.new('CompositorNodeGlare'); glow.glare_type='FOG_GLOW'; glow.quality='MEDIUM'; glow.size=7; glow.threshold=1.35; glow.location=(0,0)
    out=t.nodes.new('CompositorNodeComposite'); out.location=(240,0)
    t.links.new(src.outputs['Image'],glow.inputs['Image']); t.links.new(glow.outputs['Image'],out.inputs['Image'])
    for f,label in [(1,'01 · THE DELVE'),(40,'02 · TUX'),(65,'03 · CHARGE'),(89,'04 · GLASS BREAK'),(128,'05 · SPARKSHAFT')]:
        s.timeline_markers.new(label,frame=f)
    sound=HERE/'sparkshaft-intro.wav'
    if sound.exists():
        se=s.sequence_editor_create()
        try:
            strips=se.strips if hasattr(se,'strips') else se.sequences
            au=strips.new_sound('Sparkshaft • Original Sound',str(sound),1,1)
            au.sound.pack()
        except (RuntimeError,AttributeError) as err: print('Audio Will Be Delivered Separately:',err)
    s.render.use_sequencer=False
    s.render.filepath='//frames/shot_'
    s.frame_set(143)
    for sc in bpy.data.screens:
        for workspace in sc.areas:
            if workspace.type=='VIEW_3D': workspace.spaces.active.region_3d.view_perspective='CAMERA'
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'Sparkshaft-Intro.blend'),compress=True)
    frames=[int(f) for f in os.environ.get('SPARK_PREVIEW','').split(',') if f]
    if frames:
        s.render.resolution_x=640; s.render.resolution_y=360
        s.eevee.taa_render_samples=int(os.environ.get('SPARK_SAMPLES','8'))
        for f in frames:
            s.frame_set(f); s.render.filepath=str(HERE/f'preview_{f:03d}.png')
            bpy.ops.render.render(write_still=True)
if __name__=='__main__': main()
