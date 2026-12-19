import os, time
from pathlib import Path
import bpy
p = Path(__file__).resolve().parent
s=bpy.context.scene
s.render.resolution_x=640;s.render.resolution_y=360;s.render.resolution_percentage=100
s.render.image_settings.file_format='JPEG';s.render.image_settings.quality=93
s.eevee.taa_render_samples=3
s.eevee.shadow_pool_size='128'; s.eevee.shadow_ray_count=1;s.eevee.shadow_step_count=2
for light in bpy.data.lights:
    light.use_shadow=light.name.startswith('Key / ')
    if light.use_shadow:
        light.use_shadow_jitter=False
        light.shadow_maximum_resolution=.05
s.eevee.volumetric_samples=4
s.render.use_compositing=True
frames=set(range(1,169,2))
frames.update(range(87,105))
frames.add(168)
priority=[68,89,96,145]
frames=priority+sorted(frames-set(priority))
for i,f in enumerate(frames,1):
    out=p/'motion'/f'shot_{f:04d}.jpg'
    if out.exists(): continue
    t=time.monotonic(); s.frame_set(f); s.render.filepath=str(out)
    bpy.ops.render.render(write_still=True)
    print(f'MOTION_DONE f={f:03d} {i}/{len(frames)} sec={time.monotonic()-t:.2f}',flush=True)
