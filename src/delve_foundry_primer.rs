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
