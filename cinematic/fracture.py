import bpy, math, random
from mathutils import Vector

def build():
    rng = random.Random(4792)
    hit = Vector((1.12,-.14,1.35))
    def material(name, color, glow, metal=.34):
        x=bpy.data.materials.new(name); x.diffuse_color=(*color,1); x.use_nodes=True
        p=x.node_tree.nodes.get('Principled BSDF')
        for k,v in [('Base Color',(*color,1)),('Roughness',.27),('Metallic',metal),('Emission Color',(*color,1)),('Emission Strength',glow)]:
            p.inputs[k].default_value=v
        return x
    blue=[material('Window · '+str(i),c,e) for i,(c,e) in enumerate((
        ((.006,.26,.95),.52),((.015,.53,1),.7),((.005,.12,.59),.42),((.011,.32,.82),.57)))]
    edge=material('Window · cobalt polished bevel',(.005,.025,.095),.08,.67)
    aqua=material('Impact · arc blue',(.09,.65,1),4.3,.12)
    gold=material('Impact · molten amber',(1,.23,.015),6,.12)
    white=material('Impact · white hot',(1,.86,.54),9,.1)
    def anim(o, rows):
        for frame, at, scale, rot in rows:
            o.location=at; o.scale=(scale,)*3; o.rotation_euler=rot
            for key in ('location','scale','rotation_euler'): o.keyframe_insert(data_path=key,frame=frame)
    zero=(0,0,0)
    def shard(ind,poly,mat):
        cen=Vector((sum(p[0] for p in poly)/len(poly),0,sum(p[1] for p in poly)/len(poly)))
        v=[(a-cen.x,y,b-cen.z) for y in (-.11,.11) for a,b in poly]
        n=len(poly); f=[tuple(range(n)),tuple(reversed(range(n,2*n)))]
        f.extend(((j,(j+1)%n,(j+1)%n+n,j+n) for j in range(n)))
        mesh=bpy.data.meshes.new('Stained window crystal'); mesh.from_pydata(v,[],f); mesh.update()
        o=bpy.data.objects.new('Window shard %02d'%ind,mesh); bpy.context.collection.objects.link(o)
        for m in (mat,edge): o.data.materials.append(m)
        for p in mesh.polygons: p.material_index=int(p.index>=2)
        b=o.modifiers.new('Polished edge', 'BEVEL'); b.width=.014; b.segments=2
        nrm=o.modifiers.new('Weighted normals', 'WEIGHTED_NORMAL')
        s=cen + Vector((1.55,0,1.35))
        drift=Vector((0,0,.065))
        vel=Vector((rng.uniform(.5,2.1)+(s.x-hit.x)*.42,rng.uniform(-1.5,1.1),(s.z-hit.z)*.9+rng.uniform(.25,1.15)))
        turn=tuple(rng.uniform(-2.2,2.2) for _ in range(3))
        dead=tuple(t*2 for t in turn)
        anim(o,[(1,s,1,zero),(44,s+drift,1,zero),(78,s-drift*.6,1,zero),(88,s,1,zero),
            (97,s+vel*.53,1,tuple(t*.45 for t in turn)),(111,s+vel*1.14-Vector((0,0,.48)),.83,turn),
            (130,s+vel*1.88-Vector((0,0,1.82)),.0001,dead),(168,s+vel*1.88-Vector((0,0,1.82)),.0001,dead)])
    # Four perspective panes, triangulated along a jagged split and slightly separated.
    for i,(lo,hi) in enumerate(((False,True),(True,True),(False,False),(True,False))):
        x0,x1=(.045,1.02) if lo else (-.94,-.045)
        z0,z1=(.045,.90) if hi else (-.90,-.045)
        def tilt(x,z):
            return (x,z*(1+.12*x))
        corners=[tilt(x0,z0),tilt(x1,z0),tilt(x1,z1),tilt(x0,z1)]
        hub=tilt((x0+x1)/2+rng.uniform(-.13,.13),(z0+z1)/2+rng.uniform(-.11,.11))
        for j in range(4):
            tri=[corners[j],corners[(j+1)%4],hub]
            q=(sum(p[0] for p in tri)/3,sum(p[1] for p in tri)/3)
            shard(i*4+j,[tuple(h*.997+t*.003 for h,t in zip(p,q)) for p in tri],blue[i])
    def curve(name,points,mat,thick,cyclic=False):
        data=bpy.data.curves.new(name,'CURVE'); data.dimensions='3D'; data.resolution_u=1; data.bevel_depth=thick; data.bevel_resolution=1
        sp=data.splines.new('POLY'); sp.points.add(len(points)-1)
        for p,v in zip(sp.points,points): p.co=(*v,1)
        sp.use_cyclic_u=cyclic
        o=bpy.data.objects.new(name,data); bpy.context.collection.objects.link(o); o.data.materials.append(mat)
        return o
    for i in range(2):
        pts=[(math.cos(j*math.tau/64),0,math.sin(j*math.tau/64)) for j in range(64)]
        o=curve('Shock front '+str(i),pts,[gold,aqua][i],[.023,.012][i],True)
        d=3*i
        anim(o,[(1,hit,.0001,zero),(87+d,hit,.0001,zero),(89+d,hit,.24,zero),(95+d,hit,1.25,zero),
              (102+d,hit,2.24,zero),(103+d,hit,.0001,zero)])
    for i in range(44):
        a=rng.uniform(0,math.tau); r=rng.uniform(.54,2.8)
        m=[gold,white,aqua][i%3]
        tail=rng.uniform(.05,.46)
        o=curve('Impact spark %02d'%i,[(0,0,0),(-math.cos(a)*tail*.6,0,-math.sin(a)*tail*.5),
            (-math.cos(a)*tail,0,-math.sin(a)*tail*1.2)],m,rng.uniform(.009,.027))
        off=Vector((math.cos(a)*r,rng.uniform(-.74,.34),math.sin(a)*r))
        end=hit+1.6*off-Vector((0,0,rng.uniform(.38,.86)))
        anim(o,[(1,hit,.0001,zero),(88,hit,.0001,zero),(90,hit+off*.12,.9,zero),
            (95+i%5,hit+off*.72,1.2,zero),(108+i%7,end,.0001,zero)])
    flash=bpy.data.lights.new('Hit · amber practical','POINT'); flash.color=(1,.27,.055); flash.shadow_soft_size=1.1
    o=bpy.data.objects.new(flash.name,flash); bpy.context.collection.objects.link(o); o.location=hit
    for f,p in [(1,0),(86,0),(88,175),(89,1100),(92,630),(97,53),(104,0)]:
        flash.energy=p; flash.keyframe_insert(data_path='energy',frame=f)
    return hit

