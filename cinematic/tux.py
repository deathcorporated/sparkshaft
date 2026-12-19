"""Sparkshaft • stylized Tux keyframe rig. build() creates its own collection."""
import bpy, math
from mathutils import Vector, Matrix
from math import sin, cos, pi

def build():
    col=bpy.data.collections.new("TUX | Kinetic miner rig")
    bpy.context.scene.collection.children.link(col)
    def take(o,name,parent=None):
        o.name=name
        for c in list(o.users_collection): c.objects.unlink(o)
        col.objects.link(o)
        o.parent=parent
        return o
    def empty(name,parent=None):
        o=bpy.data.objects.new(name,None); col.objects.link(o); o.parent=parent
        o.empty_display_size=.2
        return o
    def mat(name, rgb, rough=.35, metal=0, emit=0):
        m=bpy.data.materials.new(name); m.diffuse_color=(*rgb,1); m.use_nodes=True
        p=m.node_tree.nodes.get('Principled BSDF')
        p.inputs['Base Color'].default_value=(*rgb,1)
        p.inputs['Roughness'].default_value=rough
        p.inputs['Metallic'].default_value=metal
        p.inputs['Emission Color'].default_value=(*rgb,1)
        p.inputs['Emission Strength'].default_value=emit
        return m
    black=mat("Tux • ink-blue flight feathers",(.018,.029,.065),.26,.06)
    trims=mat("Tux • slate flipper tips",(.044,.075,.119),.48)
    ivory=mat("Tux • porcelain bib",(.87,.86,.75),.36)
    white=mat("Tux • warm sclera",(.98,.96,.85),.27)
    eye=mat("Tux • indigo pupils",(.003,.007,.024),.12)
    gleam=mat("Tux • eye glints",(.85,.96,1),.18,0,.7)
    gold=mat("Tux • tangerine keratin",(.97,.35,.035),.33)
    darkgold=mat("Tux • lower beak",(.6,.12,.016),.37)
    copper=mat("Tux • enamel hardhat",(.89,.22,.031),.26,.25)
    steel=mat("Pick • blue gunmetal",(.09,.20,.31),.26,.8)
    edge=mat("Pick • polished cutting enamel",(.29,.50,.61),.18,.7)
    blackgrip=mat("Pick • vulcanized charcoal",(.03,.055,.076),.47,.05)
    brass=mat("Pick • aged brass",(.55,.28,.083),.29,.68)
    ice=mat("Pick • cyan runic glass",(.08,.70,1.0),.24,.25,2.4)
    lamp=mat("Tux • warm headlamp tube",(.91,.53,.18),.2,.15,3.8)
    def finish(o,name,loc,material,parent,smooth=True):
        take(o,name,parent); o.location=loc
        if material: o.data.materials.append(material)
        if smooth:
            for p in o.data.polygons:p.use_smooth=True
        return o
    def globe(name,loc,scale,m,parent,n=24,rings=16):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=n,ring_count=rings)
        o=finish(bpy.context.object,name,loc,m,parent)
        o.scale=scale
        return o
    def bevel(o, width, n=3):
        q=o.modifiers.new("Machined radius","BEVEL")
        q.width=width;q.segments=n
        if hasattr(q,"affect"): q.affect='EDGES'
        w=o.modifiers.new("Weighted edges","WEIGHTED_NORMAL"); w.keep_sharp=True
    def box(name,loc,dim,m,parent,r=.04):
        bpy.ops.mesh.primitive_cube_add(size=1)
        o=bpy.context.object; o.dimensions=dim
        bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
        o=finish(o,name,loc,m,parent,False)
        if r: bevel(o,r)
        return o
    def cyl(name,loc,r,h,m,parent,n=24):
        bpy.ops.mesh.primitive_cylinder_add(vertices=n,radius=r,depth=h)
        o=finish(bpy.context.object,name,loc,m,parent);bevel(o,min(.016,h*.16),2)
        return o
    def prism(name,poly,y,m,parent,rounding=.027):
        n=len(poly); v=[(x,j,z) for j in (-y,y) for x,z in poly]
        faces=[tuple(reversed(range(n))),tuple(range(n,2*n))]
        faces.extend((i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n))
        mesh=bpy.data.meshes.new(name); mesh.from_pydata(v,[],faces);mesh.update()
        o=bpy.data.objects.new(name,mesh); col.objects.link(o); o.parent=parent;mesh.materials.append(m)
        if rounding: bevel(o,rounding)
        return o
    def dome(name, loc, p):
        n=40; h=10; vs=[]; faces=[]
        profile=[(0.0,1.0),(.09,1.025),(.18,1.0),(.28,.92),(.42,.82),(.59,.66),(.75,.49),(.88,.31),(.98,.13),(1.0,.008)]
        for dz,k in profile:
            for i in range(n):
                t=2*pi*i/n; vs.append((.585*k*cos(t), .555*k*sin(t),dz*.335))
        for j in range(h-1):
            for i in range(n):
                a=j*n+i;b=j*n+(i+1)%n;faces.append((a,b,b+n,a+n))
        faces.extend((tuple(reversed(range(n))),tuple(range((h-1)*n,h*n))))
        mesh=bpy.data.meshes.new(name);mesh.from_pydata(vs,[],faces);mesh.update()
        o=bpy.data.objects.new(name,mesh);col.objects.link(o);o.parent=p;o.location=loc
        mesh.materials.append(copper)
        for f in mesh.polygons:f.use_smooth=True
        return o

    root=empty("TUX rig • root motion")
    body=empty("TUX rig • spine squash",root)
    face=empty("TUX rig • tilt and blinks",body);face.location=(0,-.055,1.545)
    globe("Pear-shaped mantle",(0,.025,.97),(.585,.49,.79),black,body,32,24)
    globe("Cream chest marking",(0,-.295,.84),(.46,.252,.58),ivory,body,32,24)
    globe("Head", (0,0,.15),(.505,.45,.52),black,face,32,24)
    globe("Cheek shield", (0,-.304,-.06),(.381,.182,.266),ivory,face,28,20)
    eyes=[]
    for i in [-1,1]:
        a=empty(f"Blink {i}",face);a.location=(i*.185,-.343,.177);eyes.append(a)
        o=globe(f"Eye {i}",(0,0,0),(.144,.112,.187),white,a,28,20)
        o.rotation_euler.y=i*-.17
        globe(f"Pupil {i}",(.026,-.095,-.005),(.066,.029,.111),eye,a,24,16)
        globe(f"Large catchlight {i}",(.008,-.121,.044),(.023,.011,.029),gleam,a,16,12)
        globe(f"Tiny catchlight {i}",(.047,-.125,-.03),(.011,.005,.012),gleam,a,12,8)
        m=globe(f"Feather brow {i}",(i*.17,-.354,.37),(.111,.07,.033),black,face)
        m.rotation_euler.y=i*-.22
    globe("Beak • bottom",(.014,-.456,-.125),(.194,.247,.077),darkgold,face,28,16)
    globe("Beak • upper bill",(.018,-.470,-.055),(.218,.279,.099),gold,face,32,18)
    for i in [-1,1]:
        globe(f"Bill nose stamp {i}",(i*.08+.024,-.626,.005),(.016,.023,.009),darkgold,face,12,8)
    dome("Mine hardhat • forged dome",(0,.026,.477),face)
    globe("Hardhat brim",(0,-.036,.488),(.63,.59,.056),copper,face,32,16)
    globe("Hardhat dark gasket",(0,.005,.464),(.592,.53,.041),blackgrip,face,28,16)
    for i in [-1,1]:
        for j in [-1,1]:
            globe(f"Helmet rivet {i} {j}",(i*.50,j*.19,.536),(.036,.044,.036),brass,face,16,10)
    for na,lo,r,h,ma in [("Headlamp housing",(0,-.497,.587),.122,.13,steel),
                          ("Headlamp lens rim",(0,-.563,.587),.106,.037,brass),
                          ("Headlamp luminous core",(0,-.584,.587),.086,.026,lamp)]:
        o=cyl(na,lo,r,h,ma,face);o.rotation_euler.x=pi/2
    box("Hardhat cyan maker stamp",(.307,-.407,.58),(.065,.024,.016),ice,face,.006)
    tail=globe("Wedge tail",(0,.418,.49),(.235,.284,.145),black,body);tail.rotation_euler.x=.32
    # Low-slung rear utility pack, restrained warm stripe geometry.
    box("Miner pack • body",(0,.453,1.13),(.595,.306,.56),blackgrip,body,.079)
    box("Miner pack • copper lid",(0,.487,1.396),(.608,.31,.113),copper,body,.037)
    for i in [-1,1]:
        box(f"Harness shoulder tab {i}",(i*.33,-.148,1.413),(.086,.203,.146),blackgrip,body,.025)
        box(f"Brass harness buckle {i}",(i*.326,-.237,1.375),(.083,.039,.096),brass,body,.014)
    feet=[]
    for i in [-1,1]:
        f=empty(f"TUX rig • step {i}",root);feet.append(f)
        globe(f"Foot {i} • pad",(0,-.135,.098),(.263,.362,.1),darkgold,f,28,14)
        globe(f"Foot {i} • web",(0,-.152,.129),(.242,.335,.106),gold,f,30,17)
        for j in [-1,0,1]:
            o=globe(f"Foot {i} • toe {j}",(.116*j,-.373+abs(j)*.04,.132),(.092,.15,.068),gold,f,18,12)
            o.rotation_euler.z=j*.2
    wings=[]; mitts=[]
    for i in [-1,1]:
        a=globe(f"Flipper {i} • keyed IK", (0,0,0),(.185,.146,.36),black,None,28,16)
        b=globe(f"Flipper {i} • gripping tip",(0,0,0),(.123,.101,.174),trims,None,24,16)
        a.rotation_mode=b.rotation_mode='QUATERNION'
        wings.append(a);mitts.append(b)
    tool=empty("PICK rig • grip and swing");tool.rotation_mode='QUATERNION'
    cyl("Pick • ash shaft",(0,0,.32),.067,1.82,brass,tool)
    cyl("Pick • knurled handle",(0,0,-.044),.100,.63,blackgrip,tool)
    cyl("Pick • steel neck",(0,0,1.07),.13,.28,steel,tool)
    for j in range(7):
        cyl(f"Handle knurl {j}",(0,0,-.272+j*.076),.105,.022,steel,tool,16)
    for zz in [-.423,.35,.88]:
        cyl(f"Collar {zz}",(0,0,zz),.102,.067,edge,tool)
    prism("Pick • forged crescent", [(-.82,1.135),(-.67,1.28),(-.41,1.46),(-.17,1.48),
          (.20,1.44),(.47,1.31),(.68,1.11),(.72,.93),(.56,1.02),(.31,1.15),(.09,1.19),
          (-.18,1.16),(-.40,1.10),(-.62,1.01)], .093,steel,tool,.044)
    prism("Pick • swept polished spike",[(-.88,1.07),(-.63,1.22),(-.43,1.33),(-.23,1.32),
          (-.47,1.20),(-.68,1.06)], .098,edge,tool,.022)
    prism("Pick • bright edge",[(.20,1.336),(.43,1.245),(.672,1.073),(.752,.919),
          (.562,1.001),(.371,1.13)], .098,edge,tool,.018)
    prism("Pick • crystal badge",[(-.205,1.28),(0,1.48),(.207,1.28),(0,1.083)], .113,brass,tool,.035)
    prism("Pick • cyan inset", [(-.122,1.276),(0,1.408),(.122,1.276),(0,1.145)],.137,ice,tool,.015)
    prism("Pick • razor lightning inlay", [(-.049,1.298),(.017,1.349),(.004,1.29),(.046,1.28),
          (-.026,1.208),(-.007,1.266),(-.048,1.265)], .143,gleam,tool,.005)
    def key(o, frame,*props):
        for p in props:o.keyframe_insert(p,frame=frame,group=o.name)
    s=bpy.context.scene
    # fr, x, heading, body bob/lean, left/right in root space, tool relative grip and shaft axis
    poses=[
      (1,-4.2,.90,.00,.025,(.26,-.12,0),(-.26,.10,0),(.37,-.43,1.24),(-.23,.04,.97)),
      (9,-3.76,.94,.045,.02,(.26,.11,0),(-.26,-.33,.16),(.38,-.43,1.27),(-.27,.13,.96)),
      (17,-3.27,.94,-.008,.04,(.26,-.18,.018),(-.26,.02,0),(.36,-.41,1.22),(-.21,.06,.98)),
      (25,-2.80,.95,.049,.015,(.26,-.34,.16),(-.26,.12,0),(.39,-.40,1.26),(-.27,.02,.96)),
      (33,-2.35,.96,-.008,.045,(.26,.05,0),(-.26,-.19,.018),(.37,-.41,1.23),(-.23,.03,.97)),
      (41,-1.89,.94,.04,.022,(.26,.13,0),(-.26,-.34,.15),(.36,-.42,1.27),(-.21,.06,.98)),
      (50,-1.39,.96,-.025,.075,(.26,-.19,0),(-.26,-.12,0),(.42,-.45,1.21),(-.31,-.02,.95)),
      (60,-1.25,.84,.025,-.065,(.26,-.15,0),(-.26,.03,0),(.36,-.44,1.29),(-.34,.02,.94)),
      (69,-1.23,.96,-.13,-.17,(.28,-.20,0),(-.27,.19,0),(.24,-.47,1.08),(-.78,-.20,.60)),
      (77,-1.29,.85,-.03,-.20,(.27,-.23,0),(-.27,.19,0),(.13,-.42,1.54),(-.78,-.12,.62)),
      (83,-1.24,.88,.13,-.22,(.24,-.30,.015),(-.28,.13,0),(.48,-.41,1.72),(-.12,-.06,.99)),
      (87,-.92,1.04,.10,.00,(.27,-.25,.01),(-.25,.18,0),(.74,-.40,1.66),(.70,.07,.71)),
      (89,-.72,1.20,-.045,.22,(.28,-.26,0),(-.28,.25,0),(.91,-.385,1.50),(.96,.19,-.12)),
      (94,-.65,1.08,-.16,.22,(.29,-.21,0),(-.29,.16,0),(.85,-.38,1.07),(.72,-.16,-.67)),
      (105,-.80,.89,-.07,.04,(.26,-.13,0),(-.27,.13,0),(.60,-.41,1.19),(.73,-.13,.67)),
      (119,-.94,.53,.035,-.09,(.25,-.11,0),(-.26,.09,0),(.48,-.51,1.39),(-.15,-.15,.98)),
      (132,-.96,.28,.08,-.07,(.26,-.14,0),(-.26,.09,0),(.44,-.54,1.55),(-.21,.04,.97)),
      (144,-.96,.30,.047,-.05,(.26,-.14,0),(-.26,.09,0),(.44,-.54,1.48),(-.19,.03,.98)),
      (168,-.96,.29,.066,-.03,(.26,-.14,0),(-.26,.09,0),(.44,-.54,1.51),(-.20,.04,.98))
    ]
    for fr,x,turn,z,lean,l,r,offset,axis in poses:
        root.location=(x,0,0);root.rotation_euler.z=turn
        body.location.z=z;body.rotation_euler.y=lean
        body.scale=(1.03 if z<-.05 else .99,1.,.945 if z<-.05 else 1.025 if z>.09 else 1)
        face.rotation_euler=(.07 if 60<=fr<=83 else -.08 if fr>=119 else 0,
                            -.11 if 60<=fr<=83 else .08 if fr>=119 else 0,
                             -.14 if fr>=119 else 0)
        key(root,fr,'location','rotation_euler')
        key(body,fr,'location','rotation_euler','scale')
        key(face,fr,'rotation_euler')
        for f,loc in zip(feet,[l,r]):
            f.location=loc;f.rotation_euler.x=-loc[2]*2.2
            key(f,fr,'location','rotation_euler')
        grip=Vector((x+offset[0],offset[1],offset[2]))
        a=Vector(axis).normalized(); view=Vector((0,-1,0))
        v=(view-a*view.dot(a)).normalized()
        u=v.cross(a).normalized()
        tool.location=grip;tool.rotation_quaternion=Matrix((u,v,a)).transposed().to_quaternion()
        key(tool,fr,'location','rotation_quaternion')
        s.frame_set(fr)
        for j,(w,m) in enumerate(zip(wings,mitts)):
            sx=-.455 if j==0 else .455
            shoulder=body.matrix_world@Vector((sx,-.055,1.26))
            if j==0 and fr>=119: # open flipper at the camera on the resolve beat
                end=body.matrix_world@Vector((-.86,-.24,.88))
            else:
                end=grip+a*(-.28 if j==0 else .12)
                if j==0:end.y+=.075
                else:end.y-=.03
            d=end-shoulder
            w.location=shoulder.lerp(end,.48); w.rotation_quaternion=d.to_track_quat('Z','Y')
            w.scale=(.170,.130,max(.21,d.length*.59))
            m.location=end;m.rotation_quaternion=w.rotation_quaternion
            key(w,fr,'location','rotation_quaternion','scale');key(m,fr,'location','rotation_quaternion')
    for f in eyes:
        for fr,sz in [(1,1),(29,1),(31,.06),(34,1),(64,1),(66,.08),(68,1),
                      (87,1),(89,.34),(92,1),(144,1),(146,.06),(149,1),(168,1)]:
            f.scale.z=sz; key(f,fr,'scale')
    s.frame_set(1)
    return root

