// SPDX-License-Identifier: GPL-3.0-only
//! Input ownership and real-shot receipts for distinct single-round economies.
use super::*;

type XY=(f32,f32);
const CAP_WAIT:u16=5;
const HOLD_RECALL:u8=10;
const HOLD_SAFETY:u8=3;
const HOLD_RELAY:u8=6;
#[derive(Clone,Copy)]
struct Buffer{aim:XY,released:bool}
#[derive(Default)]
pub(super) struct State{
 slot:Option<(usize,usize)>,
 held:bool,
 ticks:u8,
 queued:Option<Buffer>,
 relay:bool,
}
fn own(g:&State,p:&Shot,m:Motion)->bool {
 !p.hostile && !p.subshot && p.donor_impression.is_none() && p.age>1 && p.motion==m
     && g.slot.is_some_and(|(model,frame)|p.primary_trigger_owner==Some((frame,model as GunId)))
     && p.elapsed<=u16::from(g.ticks).saturating_add(1)
}
impl Run {
 pub(super) fn guardrail_clear(&mut self,held:bool){
    self.guardrails=State{held,..State::default()};
 }
 pub fn guardrail_hint(&self)->Option<u8>{
    self.guardrails.queued.map(|q|if q.released{2}else{1})
      .or_else(||self.guardrails.relay.then_some(4))
      .or_else(||(self.guardrails.held && self.guardrails.ticks>=HOLD_SAFETY
        && crate::ranged_guardrails::relative(self.active_gun_id())==Some(2)).then_some(3))
 }
 // Feed the existing physical-switch branch, never fake a shot or bypass any
 // of its donor, melee, cue, or reload bookkeeping.
 pub(super) fn guardrail_transfer_input(&mut self,i:&mut Input){
  let active=(self.active_gun_id(),self.weapon);
  let g=&mut self.guardrails;
  if i.weapon_shift!=0 || i.melee_toggle || i.dodge {
     g.relay=false; g.queued=None; g.slot=None;
  } else if !i.fire && g.held && std::mem::take(&mut g.relay)
    && g.slot==Some(active)
    && self.fusion.slots.iter().all(Option::is_some)
    && !self.melee_active
  {
     i.weapon_shift=1;g.slot=None;
  }
 }
 /// Override ordinary automatic repeat only on these four physical models.
 pub(super) fn guardrail_request(&mut self,id:usize,i:Input,melee:bool)->Option<(bool,Option<XY>)>{
  let rel=crate::ranged_guardrails::relative(id);
  if melee || rel.is_none(){self.guardrail_clear(i.fire);return None;}
  if self.dodge>0 || i.dodge || i.melee_toggle || i.weapon_shift!=0 {
    self.guardrail_clear(i.fire);return Some((false,None));
  }
  let g=&mut self.guardrails;
  if g.slot!=Some((id,self.weapon)){
     *g=State{held:g.held,slot:Some((id,self.weapon)),..State::default()};
  }
  let pressed=i.fire && !g.held;
  let released=!i.fire && g.held;let elapsed=g.ticks;
  g.held=i.fire;
  g.ticks=if i.fire {elapsed.saturating_add(1)} else {0};
  if rel==Some(0) {
      if pressed && (1..=CAP_WAIT).contains(&self.shot_cd) {
          g.queued=Some(Buffer{aim:self.aim,released:false});
          return Some((false,None));
      }
      if let Some(q)=g.queued.as_mut(){
          if released && elapsed<=CAP_WAIT as u8 {q.released=true;}
          if i.fire && g.ticks>CAP_WAIT as u8 || pressed {
              g.queued=None;
              return Some((false,None));
          }
          if self.shot_cd==0 && !i.fire {
              let pay=g.queued.take().filter(|q|q.released);
              return Some((pay.is_some(),pay.map(|q|q.aim)));
          }
          return Some((false,None));
      }
  }
  if rel==Some(1) && i.fire && g.ticks==HOLD_RECALL && self.shot_cd>10 {
     let shooter=(self.px,self.py);
     if let Some(p)=self.shots.iter_mut().rev().find(|p| {
       own(g,p,Motion::TriggerRecall)&&p.hit_mask==0&&p.elapsed>=6
           && line_clear(&self.layout.cover,shooter,(p.x,p.y))
     }) {
       let at=(p.x,p.y);p.age=0;
       self.shot_cd=self.shot_cd.saturating_sub(9).max(6);
       self.effect(at.0,at.1,7.,12,1);
     }
  }
  Some((pressed,None))
 }
 pub(super) fn guardrail_safety(&self,p:&Shot)->bool{
   self.guardrails.held&&self.guardrails.ticks>=HOLD_SAFETY&&own(&self.guardrails,p,Motion::TriggerSafety)
 }
 pub(super) fn guardrail_landed(&mut self,p:&Shot){
   if self.guardrails.held&&self.guardrails.ticks>=HOLD_RELAY&&own(&self.guardrails,p,Motion::TriggerRelay)
        && self.fusion.slots.iter().all(Option::is_some)
   {self.guardrails.relay=true;}
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::{ranged_guardrails::FIRST,delve_forge::{FusedGun,Weapon}};
 fn foe(x:f32,y:f32)->Enemy{
  Enemy{x,y,hp:60,max_hp:60,kind:0,windup:0,recovery:600,attack_dir:(1.,0.),marked:0,cooldown:600,lunge:0}
 }
 fn lab(i:usize)->Run{
  let mut r=Run::new();r.enter(1,0);(r.px,r.py)=(170.,125.);
  r.auto_aim=false;r.layout.cover.clear();r.props.clear();
  r.enemies=vec![foe(348.,190.)];r.gun_ids[0]=(FIRST+i) as u16;r
 }
 fn step(r:&mut Run,hold:bool,ax:i8,ay:i8){
  r.step(Input{fire:hold,ax,ay,..Default::default()});
 }
 fn wait(r:&mut Run,n:u8){for _ in 0..n{step(r,false,1,0);}}
 fn on_late_reload(r:&mut Run) {
  step(r,true,1,0);
  while r.shot_cd>5 {step(r,false,1,0);}
 }
 #[test]
 fn trigger_short_tap_buffers_exactly_one_real_shot_while_holding_does_not_repeat(){
  let mut r=lab(0);on_late_reload(&mut r);
  let initial=r.attack_count;step(&mut r,true,0,-1);
  assert_eq!(r.attack_count,initial);assert_eq!(r.guardrail_hint(),Some(1));
  step(&mut r,false,1,0);assert_eq!(r.guardrail_hint(),Some(2));
  wait(&mut r,5);assert_eq!(r.attack_count,initial+1);
  let new=r.shots.iter().rev().find(|p|p.motion==Motion::TriggerBuffer).unwrap();
  assert!(new.vy<0.&&new.vx.abs()<0.1);
  let mut long=lab(0);on_late_reload(&mut long);let initial=long.attack_count;
  for _ in 0..9 {step(&mut long,true,1,0);}
  wait(&mut long,8);assert_eq!(long.attack_count,initial);
  let mut revoked=lab(0);on_late_reload(&mut revoked);let count=revoked.attack_count;
  step(&mut revoked,true,1,0);revoked.cancel_counterplay_charge(true);wait(&mut revoked,9);
  assert_eq!(revoked.attack_count,count);
 }
 #[test]
 fn trigger_recall_trades_one_real_unhit_round_and_cannot_refund_a_spent_round(){
  let mut hold=lab(1);let mut tap=lab(1);
  step(&mut tap,true,1,0);wait(&mut tap,9);
  for _ in 0..10 {step(&mut hold,true,1,0);}
  assert_eq!(hold.attack_count,1);assert_eq!(tap.attack_count,1);
  assert!(hold.shots.is_empty());assert_eq!(tap.shots.len(),1);
  assert_eq!(hold.shot_cd+9,tap.shot_cd);
  let mut crash=lab(1);
  crash.layout.cover.push(Rect{x:195,y:110,w:9,h:39});
  for _ in 0..10 {step(&mut crash,true,1,0);}
  assert!(crash.shots.is_empty());
  assert_eq!(crash.shot_cd,tap.shot_cd);
 }
 #[test]
 fn trigger_safety_only_saves_a_real_vulnerable_barrel_when_held(){
  let prop=arena_props::Prop{x:209.,y:125.,kind:arena_props::BARREL,fuse:0,spent:false};
  let mut guard=lab(2);guard.props.push(prop);
  for _ in 0..13 {step(&mut guard,true,1,0);}
  assert!(guard.shots.is_empty());
  assert_eq!(guard.props[0].fuse,0);assert!(!guard.props[0].spent);
  let mut normal=lab(2);normal.props.push(prop);
  step(&mut normal,true,1,0);wait(&mut normal,12);
  assert!(normal.props[0].fuse>0);
  let mut valve=lab(2);valve.props.push(arena_props::Prop{kind:arena_props::VALVE,..prop});
  for _ in 0..11 {step(&mut valve,true,1,0);}
  assert!(valve.props[0].fuse>0);
 }
 fn ready_relay()->Run{
  let mut r=lab(3);
  r.fusion.slots=[Some(FusedGun::plain(Weapon::Impulse)),Some(FusedGun::plain(Weapon::Fan))];
  r.enemies.push(foe(231.,125.));r
 }
 #[test]
 fn trigger_relay_requires_a_real_late_hit_and_release_and_never_reloads_or_fires(){
  let mut r=ready_relay();
  for _ in 0..18 {step(&mut r,true,1,0);if r.guardrail_hint()==Some(4){break;}}
  assert_eq!(r.guardrail_hint(),Some(4));assert!(r.enemies[1].hp<60);
  let cd=r.shot_cd;let count=r.attack_count;
  step(&mut r,false,1,0);
  assert_eq!(r.weapon,1);
  assert_eq!(r.attack_count,count);
  assert_eq!(r.shot_cd+1,cd);
  let mut revoked=ready_relay();
  for _ in 0..18 {step(&mut revoked,true,1,0);if revoked.guardrail_hint()==Some(4){break;}}
  assert_eq!(revoked.guardrail_hint(),Some(4));
  revoked.cancel_counterplay_charge(true);
  step(&mut revoked,false,1,0);assert_eq!(revoked.weapon,0);
  let mut miss=ready_relay();miss.enemies.remove(1);
  for _ in 0..15 {step(&mut miss,true,1,0);}
  step(&mut miss,false,1,0);assert_eq!(miss.weapon,0);
 }
}
