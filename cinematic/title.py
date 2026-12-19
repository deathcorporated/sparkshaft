import bpy, math
S={
'И':[[(0,1),(0,0),(1,1),(1,0)]],
'С':[[(1,.94),(.81,1),(.17,1),(0,.81),(0,.19),(.17,0),(.81,0),(1,.06)]],
'К':[[(0,0),(0,1)],[(1,1),(0,.45),(1,0)]],
'Р':[[(0,0),(0,1),(.81,1),(1,.85),(1,.63),(.81,.49),(0,.49)]],
'О':[[(.18,0),(.82,0),(1,.18),(1,.82),(.82,1),(.18,1),(0,.82),(0,.18),(.18,0)]],
'Ш':[[(0,1),(0,0),(1,0),(1,1)],[(.5,0),(.5,1)]],
'А':[[(0,0),(0,.65),(.25,1),(.75,1),(1,.65),(1,0)],[(0,.4),(1,.4)]],
'Х':[[(0,0),(1,1)],[(1,0),(0,1)]],
'Т':[[(0,1),(1,1)],[(.5,1),(.5,0)]],
'S':[[(1,.94),(.81,1),(.17,1),(0,.84),(0,.63),(.18,.5),(.82,.5),(1,.36),(1,.16),(.82,0),(.14,0),(0,.06)]],
'R':[[(0,0),(0,1),(.81,1),(1,.85),(1,.63),(.81,.49),(0,.49)],[(.5,.49),(1,0)]],
'H':[[(0,0),(0,1)],[(1,0),(1,1)],[(0,.5),(1,.5)]],
'F':[[(0,0),(0,1),(1,1)],[(0,.52),(.79,.52)]],
}
for a,b in [('P','Р'),('A','А'),('K','К'),('T','Т')]:S[a]=S[b]

def mat(name,c,power):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);m.use_nodes=True
 n=m.node_tree.nodes;n.clear();o=n.new('ShaderNodeOutputMaterial');e=n.new('ShaderNodeEmission');e.inputs[0].default_value=(*c,1);e.inputs[1].default_value=power;m.node_tree.links.new(e.outputs[0],o.inputs['Surface']);return m

def build():
 sc=bpy.context.scene;c=sc.camera
 if not c:raise RuntimeError('Call title.build after camera.build')
 original=sc.frame_current;sc.frame_set(140)
 fr=c.data.view_frame(scene=sc);distance=5.
 if c.data.type=='ORTHO':
  W=max(p.x for p in fr)-min(p.x for p in fr);H=max(p.y for p in fr)-min(p.y for p in fr)
 else:
  W=distance*(max(p.x/abs(p.z) for p in fr)-min(p.x/abs(p.z) for p in fr));H=distance*(max(p.y/abs(p.z) for p in fr)-min(p.y/abs(p.z) for p in fr))
 u=W/26
 coll=bpy.data.collections.new('05 · SPARKSHAFT | camera title');sc.collection.children.link(coll)
 rig=bpy.data.objects.new('Machined title',None);coll.objects.link(rig);rig.parent=c;rig.location=(W*.23,H*.018,-distance)
 brass=mat('Molten champagne',(.97,.56,.19),1.08);gold=mat('Cut gold inlay',(.95,.76,.35),1.3);dark=mat('Blackened steel',(.013,.015,.022),1);edge=mat('Copper oxide border',(.23,.096,.038),1);soft=mat('Subheading ivory',(.54,.42,.29),1.15);teal=mat('Electric teal accents',(.03,.53,.6),1.4)
 def mesh(name,verts,faces,m,z):
  me=bpy.data.meshes.new(name);me.from_pydata([(x*u,y*u,z*u) for x,y in verts],[],faces);me.update();ob=bpy.data.objects.new(name,me);coll.objects.link(ob);ob.parent=rig;me.materials.append(m);return ob
 def shape(name,v,m,z):return mesh(name,v,[tuple(range(len(v)))],m,z)
 def segments(name,rows,th,m,z):
  vs=[];fs=[]
  for p,q in rows:
   dx=q[0]-p[0];dy=q[1]-p[1];r=math.hypot(dx,dy)
   if not r:continue
   a=dx/r*th*.2;b=dy/r*th*.2;ox=-dy/r*th*.5;oy=dx/r*th*.5
   k=len(vs);vs.extend(((p[0]-a+ox,p[1]-b+oy),(p[0]-a-ox,p[1]-b-oy),(q[0]+a-ox,q[1]+b-oy),(q[0]+a+ox,q[1]+b+oy)));fs.append((k,k+1,k+2,k+3))
  return mesh(name,vs,fs,m,z)
 def word(label,chars,w,h,g,y,th,material,z):
  x=-(len(chars)*w+(len(chars)-1)*g)/2;rows=[]
  for ch in chars:
   for path in S[ch]:
    p=[(x+w*xx,y+h*yy) for xx,yy in path];rows+=list(zip(p,p[1:]))
   x+=w+g
  segments(label,rows,th,material,z)
 poly=[(-4.68,-.46),(4.68,-.46),(4.91,-.22),(4.91,.54),(4.67,.78),(-4.67,.78),(-4.91,.54),(-4.91,-.22)]
 shape('Cut steel outer plate',poly,edge,0)
 shape('Matte plate interior',[(x*.988,(y-.16)*.93+.16) for x,y in poly],dark,.003)
 segments('Upper machined edges',[((-4.55,.77),(-1.60,.77)),((1.60,.77),(4.55,.77)),((-1.15,-.455),(1.15,-.455))],.020,gold,.010)
 word('ИСКРОШАХТА','ИСКРОШАХТА',.58,.52,.22,.11,.081,brass,.012)
 word('SPARKSHAFT','SPARKSHAFT',.223,.169,.145,-.304,.028,soft,.014)
 ins=[]
 for sign in (-1,1):
  for j in range(3):
   x=sign*(4.30+.112*j);ins.append(((x-.065,-.14),(x+.065,.11)))
  segments('Teal lamps '+str(sign),[((sign*2.15,-.24),(sign*3.65,-.24))],.018,teal,.010)
 segments('Machined gold slashes',ins,.027,gold,.011)
 for frame,k in ((123,.001),(127,.55),(132,1.035),(139,1.0),(168,1.0)):
  rig.scale=(k,k,k);rig.keyframe_insert('scale',frame=frame)
  rig.location.x=W*(.255 if frame<=123 else .225 if frame==132 else .23);rig.keyframe_insert('location',frame=frame)
 for ob in rig.children:
  for f,h in ((1,True),(123,True),(124,False),(168,False)):
   ob.hide_render=h;ob.keyframe_insert('hide_render',frame=f)
 sc.frame_set(original)
 return rig

