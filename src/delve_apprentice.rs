// SPDX-License-Identifier: GPL-3.0-only
//! Explicit geometry; each physical contact follows standard terrain and harm.
use super::*;
type XY=(f32,f32);
const SWEEP_R:f32=24.;
const SWEEP_START:f32=-0.75;
const STRIP_R:f32=11.;
fn plus(a:XY,d:XY,n:f32)->XY{(a.0+d.0*n,a.1+d.1*n)}
fn d2(a:XY,b:XY)->f32{dist2(a.0-b.0,a.1-b.1)}
fn normal(a:XY)->XY{(-a.1,a.0)}
fn pos(p:&Shot)->XY{(p.x,p.y)}
fn segment(a:XY,b:XY,e:XY)->(f32,f32){
 let d=(b.0-a.0,b.1-a.1);let dd=dist2(d.0,d.1);
 let t=if dd<1E-6 {0.}else {(((e.0-a.0)*d.0+(e.1-a.1)*d.1)/dd).clamp(0.,1.)};
 (d2(plus(a,d,t),e),t)
}
fn twin(m:Motion)->bool{matches!(m,Motion::ApprenticeTwinL|Motion::ApprenticeTwinR)}
impl Run{
 pub(super) fn apprentice_origin(&self,at:XY,aim:XY,m:Motion)->Option<XY>{
   let to=match m {
      Motion::ApprenticeSweep=>plus(at,rotate(aim,SWEEP_START),SWEEP_R),
      Motion::ApprenticeTwinL=>plus(at,normal(aim),-10.),
      Motion::ApprenticeTwinR=>plus(at,normal(aim),10.),
      _=>return Some(at)
   };
   (!blocked(&self.layout.cover,to.0,to.1,1.)&&line_clear(&self.layout.cover,at,to)).then_some(to)
 }
 pub(super) fn apprentice_set_twin(&mut self,before:usize){
   let emitted=&mut self.shots[before..];
   if emitted.len()!=2 || !emitted.iter().all(|p|twin(p.motion)){return;}
   for p in emitted{p.apprentice_pair=Some(self.attack_count);}
 }
 pub(super) fn apprentice_live_twins(&self,shots:&[Shot])->Vec<u32>{
   let mut pairs:Vec<_>=shots.iter().filter_map(|p| {
       (p.age>1&&twin(p.motion)).then_some(p.apprentice_pair).flatten()
   }).collect();
   pairs.sort_unstable();
   pairs.windows(2).filter(|p|p[0]==p[1]).map(|p|p[0]).collect()
 }
 pub(super) fn apprentice_spare(&mut self,before:&[u32],after:&mut [Shot]){
   for &key in before {
      let mut survivors=after.iter_mut().filter(|p|p.age>1&&twin(p.motion)&&p.apprentice_pair==Some(key));
      let Some(p)=survivors.next() else {continue;};
      if survivors.next().is_some(){continue;}
      p.motion=if p.motion==Motion::ApprenticeTwinL{Motion::ApprenticeShiftL}else{Motion::ApprenticeShiftR};
      // Counting remaining travel would depend on the donor and its modules.
      // Explicitly give this same shot eight lateral steps; retain its true TTL.
      p.apprentice_pair=Some(u32::from(p.elapsed));
   }
 }
 pub(super) fn apprentice_near_graze(&self,p:&mut Shot,next:XY){
   if p.motion!=Motion::ApprenticeGraze||p.hostile{return;}
   let a=pos(p);
   let Some((_,target))=self.enemies.iter().filter_map(|e| {
      if e.hp<=0 || !line_clear(&self.layout.cover,a,(e.x,e.y)){return None;}
      let at=(e.x,e.y);
      let (dist,t)=segment(a,next,at);
      let forward=(e.x-a.0)*p.heading.0+(e.y-a.1)*p.heading.1;
      ((e.radius()+0.8).powi(2)<dist && dist<(e.radius()+5.1).powi(2) && t>0.2 && forward>4.)
        .then_some((dist,at))
   }).min_by(|a,b|a.0.total_cmp(&b.0)) else{return;};
   let to=unit(target.0-a.0,target.1-a.1);
   // One honest lead correction; a wall or different next movement can
   // still prevent contact. No emergency damage is credited at this point.
   p.heading=to;p.vx=to.0*p.speed;p.vy=to.1*p.speed;p.motion=Motion::ApprenticeTurn;
 }
 fn clip_apprentice_end(&self,at:XY,dir:XY)->XY{
   let mut here=at;
   for j in 1..=6{
     let next=plus(at,dir,STRIP_R*j as f32/6.);
     if blocked(&self.layout.cover,next.0,next.1,0.)||!line_clear(&self.layout.cover,here,next){break;}
     here=next;
   }
   here
 }
 fn apprentice_span(&self,p:&Shot,at:XY,t:f32)->(XY,XY){
   let n=normal(rotate(p.heading,t*0.38));
   (self.clip_apprentice_end(at,(-n.0,-n.1)),self.clip_apprentice_end(at,n))
 }
 pub fn apprentice_visible_rotor(&self,p:&Shot)->Option<(XY,XY)>{
   (!p.hostile&&p.motion==Motion::ApprenticeRotor).then(||self.apprentice_span(p,pos(p),f32::from(p.elapsed)))
 }
 pub(super) fn apprentice_rotor_hit(&self,p:&Shot,next:XY)->Option<usize>{
   let a=pos(p);
   let t=f32::from(p.elapsed);
   for (at,angle) in [(a,t-1.),(((a.0+next.0)*0.5,(a.1+next.1)*0.5),t-0.5),(next,t)]{
       let (l,r)=self.apprentice_span(p,at,angle);
       if let Some((n,_))=self.enemies.iter().enumerate().filter_map(|(n,e)|{
         let q=(e.x,e.y);
         let (ds,_)=segment(l,r,q);
         (e.hp>0 && ds<e.radius().powi(2) && p.hit_mask&hit_bit(n)==0
           && line_clear(&self.layout.cover,at,q)).then_some((n,d2(at,q)))
       }).min_by(|a,b|a.1.total_cmp(&b.1)){return Some(n);}
   }
   None
 }
}
pub(super) fn velocity(p:&mut Shot)->Option<XY>{
 use Motion::*;
 if p.hostile||p.bounced{return None;}
 let h=p.heading;let n=normal(h);
 match p.motion{
  ApprenticeSweep=>{
   if p.elapsed>12{return Some((0.,0.));}
   let pivot=plus(p.origin,rotate(h,SWEEP_START),-SWEEP_R);
   let a=SWEEP_START+1.50*f32::from(p.elapsed)/12.;
   let q=plus(pivot,rotate(h,a),SWEEP_R);
   Some((q.0-p.x,q.1-p.y))
  }
  ApprenticeSaw=>{
   let a=if (p.elapsed-1)%12<6{0.74}else{-0.74};
   Some(((h.0+n.0*a)*p.speed,(h.1+n.1*a)*p.speed))
  }
  ApprenticeShiftL|ApprenticeShiftR=>{
   let start=p.apprentice_pair.unwrap_or(u32::from(p.elapsed));
   let dt=u32::from(p.elapsed).saturating_sub(start);
   if dt>8 {p.motion=Motion::Normal;p.apprentice_pair=None;return Some((h.0*p.speed,h.1*p.speed));}
   let a=if p.motion==ApprenticeShiftL {20./8.}else{-20./8.};
   Some((h.0*p.speed+n.0*a,h.1*p.speed+n.1*a))
  }
  _=>None
 }
}
impl Shot{
 pub fn apprentice_high(&self)->bool{self.motion==Motion::ApprenticeLoft&&(5..=13).contains(&self.elapsed)}
}
