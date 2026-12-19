import bpy, math, random
from mathutils import Vector

def build():
    rng=random.Random(71241)
    col=bpy.data.collections.new('01 · Copper Delve / environment'); bpy.context.scene.collection.children.link(col)
    def mat(n,c,metal=0.,rough=.64,e=0.):
        a=bpy.data.materials.new(n); a.use_nodes=True; a.diffuse_color=(*c,1)
        q=a.node_tree.nodes.get('Principled BSDF'); q.inputs['Base Color'].default_value=(*c,1); q.inputs['Metallic'].default_value=metal; q.inputs['Roughness'].default_value=rough
        if e: q.inputs['Emission Color'].default_value=(*c,1); q.inputs['Emission Strength'].default_value=e
        return a
    stone=[mat('Mine · slate %d'%i,c) for i,c in enumerate(((.042,.035,.063),(.064,.046,.078),(.091,.059,.089),(.117,.067,.088),(.028,.03,.051)))]
    floor=mat('Mine · scattered copper dust',(.11,.065,.052),.14,.72)
    tree=floor.node_tree; q=tree.nodes.get('Principled BSDF'); tex=tree.nodes.new('ShaderNodeTexNoise'); tex.inputs['Scale'].default_value=8.5; tex.inputs['Detail'].default_value=2.4
    co=tree.nodes.new('ShaderNodeTexCoord'); tree.links.new(co.outputs['Object'],tex.inputs['Vector']); mp=tree.nodes.new('ShaderNodeValToRGB'); mp.color_ramp.elements[0].position=.25; mp.color_ramp.elements[0].color=(.033,.022,.035,1); mp.color_ramp.elements[1].position=.75; mp.color_ramp.elements[1].color=(.17,.102,.069,1); tree.links.new(tex.outputs['Fac'],mp.inputs[0]); tree.links.new(mp.outputs[0],q.inputs['Base Color']); bump=tree.nodes.new('ShaderNodeBump'); bump.inputs['Strength'].default_value=.17; bump.inputs['Distance'].default_value=.07; tree.links.new(tex.outputs['Fac'],bump.inputs['Height']); tree.links.new(bump.outputs['Normal'],q.inputs['Normal'])
    iron=mat('Mine · forged charcoal',(.055,.058,.081),.72,.38); brass=mat('Mine · oxidized brass',(.43,.177,.066),.72,.37); rail=mat('Mine · polished copper rail',(.42,.202,.093),.86,.28); wood=mat('Mine · charred oak',(.095,.038,.026),.05,.73); amber=mat('Mine · filament amber', (1.,.326,.038),.12,.34,4.4); violet=mat('Mine · amethyst fracture',(.17,.032,.48),.25,.25,1.05); cyan=mat('Mine · rare blue inclusion',(.02,.38,.50),.45,.29,1.2)
    d={}
    def add(m,vs,fs):
        a,b=d.setdefault(m,([],[])); k=len(a); a.extend(vs); b.extend(tuple(k+j for j in f) for f in fs)
    faces=[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    corners=[(-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1),(-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1)]
    def box(m,o,s,ang=0.):
        c=math.cos(ang); h=math.sin(ang); add(m,[(o[0]+c*x*s[0]-h*y*s[1],o[1]+h*x*s[0]+c*y*s[1],o[2]+z*s[2]) for x,y,z in corners],faces)
    def beam(m,a,b,w,dep):
        a,b=Vector(a),Vector(b); axis=(b-a).normalized(); u=axis.cross(Vector((0,1,0))); u=(u if u.length>.01 else axis.cross(Vector((1,0,0)))).normalized(); v=axis.cross(u).normalized(); verts=[tuple(p+x*u*w+y*v*dep) for p in (a,b) for x,y in ((-1,-1),(1,-1),(1,1),(-1,1))]; add(m,verts,faces)
    def boulder(m,x,y,z,sx,sy,sz):
        n=6; phase=rng.random()*6.28; vs=[]
        for k,r in enumerate((.66,1.,.68)):
            for i in range(n):
                a=phase+i*math.tau/n; scale=r*rng.uniform(.78,1.25); vs.append((x+math.cos(a)*sx*scale,y+math.sin(a)*sy*scale,z+sz*(k-1+rng.uniform(-.26,.26))))
        fs=[tuple(reversed(range(n))),tuple(range(n*2,n*3))]
        for k in range(2):
            for i in range(n):
                a=k*n+i; b=k*n+(i+1)%n; fs.extend(((a,b,b+n),(a,b+n,a+n)))
        add(m,vs,fs)
    def crystal(m,x,y,z,w,h,tilt):
        vs=[]; n=5; phase=rng.random()*6.28
        for k,s in enumerate((.69,1.)):
            for i in range(n):
                a=phase+math.tau*i/n; vs.append((x+s*w*math.cos(a)+k*tilt*.46,y+s*w*math.sin(a),z+k*h*.72))
        vs.append((x+tilt,y+w*.16,z+h)); fs=[]
        for i in range(n):
            j=(i+1)%n; fs.extend(((i,j,j+n,i+n),(i+n,j+n,2*n)))
        add(m,vs,fs)
    def point(n,p,c,s):
        q=bpy.data.lights.new(n,'POINT'); q.color=c; q.energy=s; q.shadow_soft_size=.43; ob=bpy.data.objects.new(n,q); col.objects.link(ob); ob.location=p
    box(floor,(0,1,-.22),(15,15,.22))
    # Parallel tracks frame the clear action pad, fading into the cavern wings.
    for cy in (-3.15,2.38):
        for i in range(-23,24):
            x=i*.57
            box(wood,(x,cy,.037),(.095,.58,.035),rng.uniform(-.045,.045))
        for ly in (cy-.32,cy+.32):
            box(iron,(0,ly,.078),(13.2,.058,.043)); box(rail,(0,ly,.126),(13.2,.043,.018))
            for i in range(-22,23): box(brass,(i*.57,ly+(.078 if ly>cy else -.078),.086),(.027,.03,.021))
    # Three lines of angular strata; broken depth and color, not a flat wall.
    for row in range(3):
        for j in range(15):
            x=-15+j*2.15+rng.uniform(-.6,.6); y=8.6+row*.88+rng.uniform(-.58,.44)
            if row==0 and abs(x-1.6)<2.05: continue
            boulder(rng.choice(stone),x,y,1.5+row*2.3+rng.uniform(-.48,.46),rng.uniform(1.45,2.7),rng.uniform(1.15,1.9),rng.uniform(1.25,2.2))
    # Receding trapezoidal supports. No overhead beam in the action plane.
    for index,y in enumerate((3.66,5.75,7.94,10.05)):
        x=1.5; ztop=4.5; width=4.98; q=[(x-width,y,0),(x-width+.14,y,3.54),(x-width+1.12,y,ztop),(x+width-1.12,y,ztop),(x+width-.14,y,3.54),(x+width,y,0)]
        for a,b in zip(q,q[1:]): beam(iron,a,b,.19,.16)
        for a in q[1:-1]: box(brass,(a[0],a[1]-.175,a[2]),(.18,.048,.155))
        if index<3:
            for sx in (-1,1):
                lx=x+sx*(width-1.22); lp=(lx,y-.23,3.73); box(iron,lp,(.2,.15,.13)); box(amber,(lx,y-.396,3.726),(.154,.021,.063)); point('Practical • copper bulb', (lx,y-.53,3.53),(1,.315,.092),80 if index==0 else 33)
    box(stone[4],(1.5,12,2.3),(4.5,.23,2.3))
    # Inlaid apron guides and perimeter grit.
    for lx in (-5.35,4.83):
        for tick in range(5): box(brass,(lx,-1.47+tick*.19,.007),(.13,.027,.009),-.38)
    for xx,yy,z,spread in [(-6.0,2.6,.26,1.06),(6.1,2.5,.23,1.1),(5.0,5.4,.15,.75),(-4.3,4.15,.16,.66),(-6.55,-4.2,.23,.95),(6.6,-4.35,.2,.77)]:
        for i in range(8):
            a=rng.random()*math.tau; u=rng.random()*spread; x=xx+math.cos(a)*u; y=yy+math.sin(a)*u
            boulder(rng.choice(stone),x,y,z*.45,rng.uniform(.15,.55),rng.uniform(.13,.48),rng.uniform(.12,.34))
        for i in range(6):
            a=rng.random()*math.tau; u=rng.random()*spread*.57; x=xx+math.cos(a)*u; y=yy+math.sin(a)*u
            crystal(violet if i else cyan,x,y,z*.25,rng.uniform(.074,.21),rng.uniform(.24,.71),rng.uniform(-.26,.26))
    for i in range(85):
        x=rng.uniform(-13,13); y=rng.uniform(-6.7,7.4)
        if -5.3<x<4.2 and -1.72<y<1.38: continue
        s=rng.uniform(.035,.18); boulder(rng.choice(stone),x,y,.0,s,s*rng.uniform(.61,1.5),s*.51)
    point('Crystal spill • west',(-5.96,2.24,1.14),(.32,.08,1.0),67)
    point('Crystal spill • east',(6.2,2.4,.94),(.58,.14,1.0),61)
    # Utility boxes read as a working mine rather than rocks alone.
    for x,y in ((-5.8,4.27),(7.13,3.14),(-6.94,4.74)):
        box(wood,(x,y,.36),(.38,.34,.36)); box(iron,(x,y,.706),(.42,.39,.037)); box(brass,(x,y-.35,.40),(.24,.018,.037),.05)
        for u in (-.295,.31): box(iron,(x+u,y-.35,.36),(.033,.023,.34))
    for m,(vs,fs) in d.items():
        me=bpy.data.meshes.new(m.name); me.from_pydata(vs,[],fs); me.update(); ob=bpy.data.objects.new(m.name,me); col.objects.link(ob); ob.data.materials.append(m)
    return col
