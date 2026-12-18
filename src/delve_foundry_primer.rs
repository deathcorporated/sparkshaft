// SPDX-License-Identifier: GPL-3.0-only
use super::*;
type XY=(f32,f32);
const SPAN:f32=14.;
fn plus(a:XY,d:XY,n:f32)->XY{(a.0+d.0*n,a.1+d.1*n)}
fn dist(a:XY,b:XY)->f32{dist2(a.0-b.0,a.1-b.1)}
fn side(a:XY)->XY{(-a.1,a.0)}
fn seg_d2(a:XY,b:XY,p:XY)->f32{
 let (dx,dy)=(b.0-a.0,b.1-a.1);let den=dist2(dx,dy);
 let t=if den < 1E-6 {0.}else{(((p.0-a.0)*dx+(p.1-a.1)*dy)/den).clamp(0.,1.)};
 dist(plus(a,(dx,dy),t),p)
}
impl Run {
 pub(super) fn primer_port(&self,at:XY,aim:XY,m:Motion)->Option<XY>{
   let signed=match m {
    Motion::PrimerAlternate => if self.primer_left {-10.} else {10.},
    Motion::PrimerCrossL => -12.,
    Motion::PrimerCrossR => 12.,
    _=>return Some(at)
   };
   let axis=side(aim);
   let clear=|to:XY|!blocked(&self.layout.cover,to.0,to.1,1.)&&line_clear(&self.layout.cover,at,to);
   let to=plus(at,axis,signed);
   if clear(to){return Some(to);}
   if m!=Motion::PrimerAlternate{return None;}
   let other=plus(at,axis,-signed);
   if clear(other){Some(other)}else{None}
 }
 pub(super) fn primer_port_paid(&mut self,at:XY,aim:XY,to:XY) {
    let n=side(aim);
    self.primer_left=(to.0-at.0)*n.0+(to.1-at.1)*n.1>0.;
 }
 pub fn primer_next_left(&self)->Option<bool>{
    (crate::ranged_foundry_primer::relative(self.active_gun_id())==Some(0)).then_some(self.primer_left)
 }
 fn primer_clip(&self,at:XY,axis:XY)->XY {
    let mut clear=at;
    for step in 1..=7 {
        let to=plus(at,axis,SPAN*step as f32/7.);
        if blocked(&self.layout.cover,to.0,to.1,0.)||!line_clear(&self.layout.cover,clear,to){break;}
        clear=to;
    }
    clear
 }
 fn primer_span_at(&self,p:&Shot,at:XY)->(XY,XY) {
    let n=side(unit(p.vx,p.vy));
    (self.primer_clip(at,(-n.0,-n.1)),self.primer_clip(at,n))
 }
 pub fn primer_visible_bar(&self,p:&Shot)->Option<(XY,XY)>{
    (!p.hostile&&p.motion==Motion::PrimerBeam).then(||self.primer_span_at(p,(p.x,p.y)))
 }
 pub(super) fn primer_body(&self,p:&Shot,next:XY)->Option<usize>{
    if p.hostile||p.motion!=Motion::PrimerBeam{return None;}
    let at=(p.x,p.y);
    let mid=((p.x+next.0)*0.5,(p.y+next.1)*0.5);
    let checks=[(at,self.primer_span_at(p,at)),(mid,self.primer_span_at(p,mid)),(next,self.primer_span_at(p,next))];
    checks.into_iter().find_map(|(center,(left,right))|{
      self.enemies.iter().enumerate().filter_map(|(n,e)|{
        let q=(e.x,e.y);
        if e.hp<=0||hit_bit(n)&p.hit_mask!=0||!line_clear(&self.layout.cover,center,q){return None;}
        (seg_d2(left,right,q)<e.radius().powi(2)).then_some((n,dist(center,q)))
      }).min_by(|a,b|a.1.total_cmp(&b.1)).map(|(n,_)|n)
    })
 }
}
pub(super) fn velocity(p:&Shot)->Option<XY>{
 if p.motion!=Motion::PrimerLoop || p.bounced || p.hostile{return None;}
 let phase=f32::from(p.elapsed.saturating_sub(1).min(18))/18.;
 let aim=rotate(p.heading,-std::f32::consts::PI*(1.-phase));
 Some((aim.0*p.speed,aim.1*p.speed))
}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::ranged_foundry_primer::FIRST;
 fn foe(x:f32,y:f32)->Enemy{
  Enemy{x,y,hp:50,max_hp:50,kind:0,windup:0,recovery:600,attack_dir:(1.,0.),marked:0,cooldown:600,lunge:0}
 }
 fn lab(i:usize)->Run{
  let mut r=Run::new();r.enter(1,0);(r.px,r.py)=(190.,125.);r.auto_aim=false;
  r.layout.cover.clear();r.props.clear();r.enemies=vec![foe(345.,185.)];r.gun_ids[0]=(FIRST+i) as u16;r
 }
 fn fire(r:&mut Run){r.step(Input{fire:true,ax:1,..Input::default()});}
 fn wait(r:&mut Run,n:u8){for _ in 0..n{r.step(Input::default());}}
 #[test]
 fn primer_alternates_real_ports_and_uses_a_clear_one_instead_of_wall_spawn(){
  let mut r=lab(0);assert_eq!(r.primer_next_left(),Some(false));fire(&mut r);
  let a=r.shots[0].origin;assert!(a.1>r.py);
  while r.shot_cd>0{wait(&mut r,1);}let count=r.attack_count;
  fire(&mut r);assert_eq!(r.attack_count,count+1);
  assert!(r.shots.iter().any(|p|p.motion==Motion::PrimerAlternate&&p.origin.1<r.py));
  let mut clipped=lab(0);
  clipped.layout.cover.push(Rect{x:185,y:130,w:20,h:13});
  fire(&mut clipped);
  assert_eq!(clipped.shots.len(),1);
  assert!(clipped.shots[0].origin.1<clipped.py);
 }
 #[test]
 fn primer_two_existing_rounds_cross_and_continue_without_creating_any(){
  let mut r=lab(1);fire(&mut r);
  assert_eq!(r.shots.len(),2);
  let initial=r.shots[0].y-r.shots[1].y;
  assert!(initial<0.);
  wait(&mut r,17);assert_eq!(r.shots.len(),2);
  assert!(r.shots[0].y-r.shots[1].y>0.);
  let mut clipped=lab(1);
  clipped.layout.cover.push(Rect{x:184,y:132,w:18,h:11});fire(&mut clipped);
  assert_eq!(clipped.shots.len(),1);
 }
 #[test]
 fn primer_rear_arc_is_one_continuous_projectile_and_does_not_cross_a_wall(){
  let mut r=lab(2);fire(&mut r);
  assert_eq!(r.shots.len(),1);assert!(r.shots[0].vx<0.);
  let launch=r.shots[0].origin;
  wait(&mut r,9);assert!(r.shots[0].x<launch.0&&r.shots[0].y<launch.1);
  wait(&mut r,13);assert_eq!(r.shots.len(),1);assert!(r.shots[0].vx>0.);
  let mut wall=lab(2);wall.layout.cover.push(Rect{x:174,y:111,w:8,h:23});
  fire(&mut wall);wait(&mut wall,12);assert!(wall.shots.is_empty());
 }
 #[test]
 fn primer_bar_hits_one_body_across_real_width_but_does_not_leak_through_cover(){
  let mut r=lab(3);
  r.enemies.push(foe(221.,138.));r.enemies.push(foe(222.,112.));
  fire(&mut r);
  let (a,b)=r.primer_visible_bar(&r.shots[0]).unwrap();
  assert!((a.1-b.1).abs()>25.);
  wait(&mut r,9);
  assert_eq!((1..=2).filter(|&i|r.enemies[i].hp<50).count(),1);
  assert!(!r.shots.iter().any(|p|p.motion==Motion::PrimerBeam));
  let mut clipped=lab(3);
  clipped.enemies.push(foe(222.,143.));
  clipped.layout.cover.push(Rect{x:188,y:132,w:62,h:7});
  fire(&mut clipped);
  let (a,b)=clipped.primer_visible_bar(&clipped.shots[0]).unwrap();
  assert!((a.1-b.1).abs()<25.);
  wait(&mut clipped,10);
  assert_eq!(clipped.enemies[1].hp,50);
 }
}
