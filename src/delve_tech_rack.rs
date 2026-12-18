// SPDX-License-Identifier: GPL-3.0-only
//! Real expedition field/armor transactions. This code never grants a new
//! gadget use, creates a hit, duplicates an item or changes a saved format.
use super::*;
use crate::{delve::mech::Mech,expedition_tools::{Field,Tool}};
type XY=(f32,f32);
fn xy(p:&Shot)->XY{(p.x,p.y)}
fn d2(a:XY,b:XY)->f32{dist2(a.0-b.0,a.1-b.1)}
fn path(cover:&[Rect],a:XY,b:XY,r:f32)->bool {
    !blocked(cover,b.0,b.1,r) && line_clear(cover,a,b)
}
fn brake_path(cover:&[Rect],a:XY,b:XY)->bool {
    let steps=(d2(a,b).sqrt().ceil() as usize).max(1);
    (1..=steps).all(|step|{
        let t=step as f32 / steps as f32;
        !blocked(cover,a.0+(b.0-a.0)*t,a.1+(b.1-a.1)*t,1.)
    })
}
fn live(p:&Shot,m:Motion)->bool{
    p.age>1 && !p.hostile && !p.subshot && p.motion==m
}
impl Shot {
    pub fn tech_brake_crossed(&self)->bool { self.motion==Motion::TechRackCrossed && !self.hostile }
}
fn turn(s:&mut Shot,dir:XY){
    s.heading=dir;s.vx=dir.0*s.speed;s.vy=dir.1*s.speed;
}
impl Run {
    pub(super) fn tech_projectile_field(&mut self,p:&mut Shot,f:&mut Field)->bool {
        use Motion::*;
        if !matches!((f.tool,p.motion),
            (Tool::Decoy,TechRackDecoy)|(Tool::Cover,TechRackCover)|(Tool::Mine,TechRackMine))
            || p.hostile || p.subshot || p.age<=1
        {return false;}
        let center=(f.x,f.y);let at=xy(p);let next=(p.x+p.vx,p.y+p.vy);
        if !path(&self.layout.cover,at,next,1.) || !path(&self.layout.cover,at,center,1.)
            || d2(center,next)>f.radius.powi(2)
        {return false;}
        match (f.tool,p.motion) {
            (Tool::Decoy,TechRackDecoy) if live(p,TechRackDecoy) && f.charges>0 => {
                let to=(f.x+p.heading.0*15.,f.y+p.heading.1*15.);
                if !path(&self.layout.cover,center,to,4.) {return false;}
                (f.x,f.y)=to;self.effect(to.0,to.1,9.,12,1);
            }
            (Tool::Cover,TechRackCover) if live(p,TechRackCover) && f.charges<8 => {
                f.charges += 1;
                self.effect(f.x,f.y,11.,10,5);
            }
            (Tool::Mine,TechRackMine) if live(p,TechRackMine) && f.charges==1 && f.ticks<=220 => {
                if !self.enemies.iter().any(|e| {
                    e.hp>0 && d2((e.x,e.y),center)>f.radius.powi(2)
                        && d2((e.x,e.y),center)<(f.radius+8.).powi(2)
                        && line_clear(&self.layout.cover,center,(e.x,e.y))
                }) { return false; }
                self.area(f.x,f.y,f.radius+8.,5,None);
                f.radius+=8.;f.charges=0;f.ticks=16;
            }
            _=>return false
        }
        true
    }
    pub(super) fn tech_slowed_collisions(&mut self, shots: &mut [Shot]) {
        let Some(field)=self.expedition_field().filter(|f|f.tool==Tool::Brake) else{return;};
        for i in 0..shots.len() {
            let cover=&self.layout.cover;
            let friendly=&shots[i];
            if !live(friendly,Motion::TechRackBrake){continue;}
            let from=xy(friendly);
            let speed=friendly.vx.hypot(friendly.vy);
            if speed<0.1 {continue;}
            let own_dir=(friendly.vx/speed,friendly.vy/speed);
            let Some((_,j,near,own_new,hostile_new,hostile_speed))=shots.iter().enumerate().filter_map(|(j,threat)|{
                let other=xy(threat);
                if !threat.hostile || !threat.tech_brake_slowed || threat.age<2
                    || d2((field.x,field.y),other)>field.radius.powi(2)
                    || d2(from,other)>12.*12.
                {return None;}
                let hostile_speed=threat.vx.hypot(threat.vy);
                if hostile_speed<0.1{return None;}
                let hostile_dir=(threat.vx/hostile_speed,threat.vy/hostile_speed);
                if own_dir.0*hostile_dir.0+own_dir.1*hostile_dir.1>0.70{return None;}
                let sep=(other.0-from.0,other.1-from.1);
                let diff=(threat.vx-friendly.vx,threat.vy-friendly.vy);
                let square=dist2(diff.0,diff.1);
                if square<=0.01{return None;}
                let t=(-(sep.0*diff.0+sep.1*diff.1)/square).clamp(0.,1.);
                let hit=(from.0+friendly.vx*t,from.1+friendly.vy*t);
                let there=(other.0+threat.vx*t,other.1+threat.vy*t);
                let next_a=(from.0+hostile_dir.0*speed,from.1+hostile_dir.1*speed);
                let next_b=(other.0+own_dir.0*hostile_speed,other.1+own_dir.1*hostile_speed);
                if t<=0. || d2(hit,there)>4.8*4.8
                    || !brake_path(cover,from,hit) || !brake_path(cover,other,there)
                    || !brake_path(cover,hit,there)
                    || !brake_path(cover,from,next_a) || !brake_path(cover,other,next_b)
                {return None;}
                Some((t,j,hit,hostile_dir,own_dir,hostile_speed))
            }).min_by(|a,b|a.0.total_cmp(&b.0)) else {continue;};
            // The receipt changes only actual headings. Their velocities keep
            // their separate magnitudes; neither shot is spawned, repositioned,
            // refreshed, reassigned, or given a fabricated pair/relic contact.
            let friendly=&mut shots[i];
            friendly.heading=own_new;
            (friendly.vx,friendly.vy)=(own_new.0*speed,own_new.1*speed);
            friendly.motion=Motion::TechRackCrossed;
            let threat=&mut shots[j];
            threat.heading=hostile_new;
            (threat.vx,threat.vy)=(hostile_new.0*hostile_speed,hostile_new.1*hostile_speed);
            threat.tech_brake_slowed=false;
            self.effect(near.0,near.1,8.,11,5);
        }
    }
    pub(super) fn tech_backflow_relay(&mut self, shots:&mut [Shot], gained:f32){
        if gained<0.5{return;}
        let at=(self.px,self.py);
        let Some(s)=shots.iter_mut().rev().find(|p|
            live(p,Motion::TechRackBackflow)&&d2(at,xy(p))<40.*40.
              && line_clear(&self.layout.cover,at,xy(p))) else{return;};
        let side=if s.heading.0*(s.y-self.py)-s.heading.1*(s.x-self.px)>=0. {1.}else{-1.};
        let dest=rotate(s.heading,side*0.99);
        let q=(s.x+dest.0*6.,s.y+dest.1*6.);
        let spend=gained.min(8.).min(self.stamina);
        if spend<0.5||!path(&self.layout.cover,xy(s),q,1.){return;}
        self.stamina-=spend;turn(s,dest);s.motion=Motion::TechRackSpent;
        self.effect(q.0,q.1,8.,10,2);
    }
    pub(super) fn tech_clamp_before(&self)->Vec<Option<XY>>{
        if !self.shots.iter().any(|p|live(p,Motion::TechRackClamp)){return Vec::new();}
        self.enemies.iter().map(|e|(e.hp>0&&!guardian(e.kind)).then_some((e.x,e.y))).collect()
    }
    pub(super) fn tech_clamp_actual(&mut self,before:&[Option<XY>]){
        for (n,old) in before.iter().enumerate().filter_map(|(n,v)|v.map(|p|(n,p))){
            let e=&self.enemies[n];let new=(e.x,e.y);
            if e.hp<=0||d2(old,new)<4.*4.{continue;}
            let Some(p)=self.shots.iter_mut().rev().find(|p|
                live(p,Motion::TechRackClamp)&&d2(old,xy(p))<20.*20.
                    && line_clear(&self.layout.cover,old,xy(p)))else{continue;};
            let to=(p.x+new.0-old.0,p.y+new.1-old.1);
            if !path(&self.layout.cover,xy(p),to,2.){continue;}
            (p.x,p.y)=to;p.motion=Motion::TechRackSpent;
            self.effect(to.0,to.1,8.,12,1);
            break;
        }
    }
    pub(super) fn tech_front_after_hit(&mut self,n:usize,before:i16)->bool{
        let e=&self.enemies[n];let at=(e.x,e.y);
        if e.hp<=0||e.hp>=before||guardian(e.kind){return false;}
        let here=(self.px,self.py);let aim=unit(e.x-here.0,e.y-here.1);
        let side=(-aim.1,aim.0);let to=(e.x+side.0*15., e.y+side.1*15.);
        let Some(p)=self.shots.iter_mut().rev().find(|p|
            live(p,Motion::TechRackFront)&&d2(at,xy(p))<28.*28.
                && path(&self.layout.cover,xy(p),to,2.))else{return false;};
        (p.x,p.y)=to;p.motion=Motion::TechRackSpent;
        turn(p,unit(at.0-to.0,at.1-to.1));
        self.effect(to.0,to.1,8.,12,1);
        true
    }
    pub(super) fn tech_mech_wave_paid(&mut self){
        let Mech::Mounted{armor}=self.mech else{return;};
        if armor<=1{return;}
        let at=(self.px,self.py);
        let Some(p)=self.shots.iter_mut().rev().find(|p|
            live(p,Motion::TechRackMech)&&p.pierce<4&&d2(at,xy(p))<38.*38.
                && line_clear(&self.layout.cover,at,xy(p)))else{return;};
        self.mech=Mech::Mounted{armor:armor-1};
        p.pierce+=1;p.motion=Motion::TechRackSpent;
        let (x,y)=xy(p);self.effect(x,y,8.,12,5);
    }
}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::ranged_tech_rack::FIRST;
 fn foe(x:f32,y:f32,kind:u8)->Enemy{
  Enemy{x,y,hp:60,max_hp:60,kind,windup:0,recovery:600,attack_dir:(1.,0.),marked:0,cooldown:600,lunge:0}
 }
 fn run(i:usize, tool:Option<Tool>)->Run {
  let mut r=Run::new();r.enter(1,0);(r.px,r.py)=(180.,125.);r.auto_aim=false;
  r.layout.cover.clear();r.props.clear();r.enemies=vec![foe(345.,194.,0)];
  r.gun_ids[0]=(FIRST+i) as u16;r.equip_expedition_tool(tool);r
 }
 fn wait(r:&mut Run,frames:u8){for _ in 0..frames{r.step(Input::default());}}
 fn press(r:&mut Run){r.step(Input{ax:1,tool:true,..Default::default()});assert!(r.tool_used());}
 fn shoot(r:&mut Run){r.step(Input{ax:1,fire:true,..Default::default()});}
 fn hostile(r:&mut Run,at:XY,dir:XY){
  r.friendly(at.0,at.1,dir,r.build.stats(),false,false,1);
  r.shots.last_mut().unwrap().hostile=true;
 }
 #[test]
 fn rack_decoy_moves_a_real_deployed_field_without_resetting_use_or_charges(){
  let mut r=run(0,Some(Tool::Decoy));press(&mut r);
  let before=r.expedition_field().unwrap();shoot(&mut r);wait(&mut r,18);
  let after=r.expedition_field().unwrap();
  assert!(after.x>before.x+10.);assert_eq!(after.charges,before.charges);
  assert!(after.ticks<before.ticks);assert!(r.tool_used());
  press(&mut r);assert_eq!(r.expedition_field().unwrap().x,after.x);
 }
 #[test]
 fn rack_cover_spends_a_round_to_restore_a_genuinely_consumed_field_charge(){
  let mut r=run(1,Some(Tool::Cover));press(&mut r);
  let f=r.expedition_field().unwrap();
  hostile(&mut r,(f.x+9.,f.y),(-1.,0.));wait(&mut r,1);
  assert_eq!(r.expedition_field().unwrap().charges,7);
  let before=r.expedition_field().unwrap().ticks;
  shoot(&mut r);wait(&mut r,13);
  let after=r.expedition_field().unwrap();
  assert_eq!(after.charges,8);assert!(after.ticks<before);
  assert!(!r.shots.iter().any(|p|p.motion==Motion::TechRackCover));
 }
 #[test]
 fn rack_backflow_relay_trades_only_real_noncap_energy_and_never_a_free_turn(){
  let mut r=run(2,Some(Tool::Backflow));press(&mut r);shoot(&mut r);
  let f=r.expedition_field().unwrap();r.stamina=38.;r.stamina_delay=28;
  hostile(&mut r,(f.x+12.,f.y+8.),(-1.,0.));wait(&mut r,1);
  let q=r.shots.iter().find(|p|p.motion==Motion::TechRackSpent).unwrap();
  assert!(q.vy.abs()>1.);assert_eq!(r.expedition_field().unwrap().charges,4);
  assert!((r.stamina-38.).abs()<0.1);
  let mut cap=run(2,Some(Tool::Backflow));press(&mut cap);shoot(&mut cap);
  let f=cap.expedition_field().unwrap();
  hostile(&mut cap,(f.x+12.,f.y+8.),(-1.,0.));wait(&mut cap,1);
  assert_eq!(cap.expedition_field().unwrap().charges,4);
  assert!(!cap.shots.iter().any(|p|p.motion==Motion::TechRackSpent));
 }
 #[test]
 fn rack_brake_trades_real_headings_once_without_consuming_or_converting_rounds(){
  let mut r=run(3,Some(Tool::Brake));shoot(&mut r);
  let q=xy(&r.shots[0]);hostile(&mut r,(q.0+7.,q.1),(-1.,0.));
  let own_speed=r.shots[0].vx.hypot(r.shots[0].vy);
  let slow_expected=r.shots[1].vx.hypot(r.shots[1].vy)*0.40;
  let old_ages=(r.shots[0].age,r.shots[1].age);
  let old_damage=(r.shots[0].damage,r.shots[1].damage);
  let old_owner=(r.shots[0].frame,r.shots[1].frame);
  press(&mut r);
  assert_eq!(r.shots.len(),2);
  let a=r.shots.iter().find(|p|!p.hostile).unwrap();
  let b=r.shots.iter().find(|p|p.hostile).unwrap();
  assert_eq!(a.motion,Motion::TechRackCrossed);
  assert!(!b.tech_brake_slowed);
  assert!(a.vx<0.&&b.vx>0.);
  assert!((a.vx.hypot(a.vy)-own_speed).abs()<0.01);
  assert!((b.vx.hypot(b.vy)-slow_expected).abs()<0.01);
  assert_eq!((a.age+1,b.age+1),old_ages);
  assert_eq!((a.damage,b.damage),old_damage);
  assert_eq!((a.frame,b.frame),old_owner);
  let (a_dir,b_dir)=(a.heading,b.heading);
  wait(&mut r,2);
  assert_eq!(r.shots.len(),2);
  assert_eq!((r.shots[0].heading,r.shots[1].heading),(a_dir,b_dir));

  let mut miss=run(3,Some(Tool::Brake));shoot(&mut miss);
  let q=xy(&miss.shots[0]);hostile(&mut miss,(q.0+8.,q.1+12.),(-1.,0.));
  press(&mut miss);wait(&mut miss,3);
  assert_eq!(miss.shots.len(),2);
  assert!(miss.shots.iter().any(|p|p.motion==Motion::TechRackBrake));
 }
 #[test]
 fn rack_brake_rejects_a_swap_into_a_real_wall_and_an_unbraked_pair(){
  let mut wall=run(3,Some(Tool::Brake));shoot(&mut wall);
  let q=xy(&wall.shots[0]);hostile(&mut wall,(q.0+7.,q.1),(-1.,0.));
  wall.layout.cover.push(Rect{x:q.0.floor() as i32-4,y:q.1.floor() as i32-7,w:2,h:15});
  press(&mut wall);
  // On this contact the swapped return intersects the wall. A later,
  // physically clear contact is not barred by an earlier rejection.
  assert!(wall.shots.iter().any(|p|p.motion==Motion::TechRackBrake&&p.vx>0.));
  assert!(!wall.shots.iter().any(|p|p.motion==Motion::TechRackCrossed));

  let mut unbraked=run(3,Some(Tool::Brake));shoot(&mut unbraked);
  let q=xy(&unbraked.shots[0]);hostile(&mut unbraked,(q.0+7.,q.1),(-1.,0.));
  wait(&mut unbraked,3);
  assert!(!unbraked.tool_used());
  assert!(unbraked.shots.iter().any(|p|p.motion==Motion::TechRackBrake&&p.vx>0.));
 }
 #[test]
 fn rack_clamp_moves_existing_shell_by_real_enemy_displacement(){
  let mut r=run(4,Some(Tool::Clamp));shoot(&mut r);
  let from=xy(&r.shots[0]);let enemy=foe(from.0+17.,from.1+8.,0);
  let old=(enemy.x,enemy.y);r.enemies.push(enemy);
  press(&mut r);
  let e=&r.enemies[1];let dx=e.x-old.0;let dy=e.y-old.1;
  assert!(dx.abs()+dy.abs()>4.);
  let p=r.shots.iter().find(|p|p.motion==Motion::TechRackSpent).unwrap();
  assert!((p.x-from.0-p.vx-dx).abs()<0.1);
  assert!((p.y-from.1-p.vy-dy).abs()<0.1);
 }
 #[test]
 fn rack_mine_has_one_real_outer_edge_detonation_and_no_empty_trigger(){
  let mut r=run(5,Some(Tool::Mine));press(&mut r);
  let f=r.expedition_field().unwrap();r.enemies.push(foe(f.x+30.,f.y,0));
  wait(&mut r,24);assert_eq!(r.expedition_field().unwrap().charges,1);
  shoot(&mut r);wait(&mut r,17);
  let after=r.expedition_field();
  assert!(after.is_none() || after.unwrap().charges==0);
  let hp=r.enemies[1].hp;assert_eq!(hp,55);
  wait(&mut r,10);assert_eq!(r.enemies[1].hp,hp);
  let mut empty=run(5,Some(Tool::Mine));press(&mut empty);
  wait(&mut empty,24);shoot(&mut empty);wait(&mut empty,16);
  assert_eq!(empty.expedition_field().unwrap().charges,1);
 }
 #[test]
 fn rack_front_repositions_one_round_only_after_real_ordinary_enemy_damage(){
  let mut r=run(6,Some(Tool::Front));shoot(&mut r);
  let p=xy(&r.shots[0]);r.enemies.push(foe(p.0+19.,p.1,0));
  press(&mut r);
  assert!(r.enemies[1].hp<60);
  let q=r.shots.iter().find(|p|p.motion==Motion::TechRackSpent).unwrap();
  assert!(q.y>p.1+7.&&q.vy<0.);
  let mut boss=run(6,Some(Tool::Front));shoot(&mut boss);
  let p=xy(&boss.shots[0]);boss.enemies.push(foe(p.0+19.,p.1,4));
  press(&mut boss);
  assert!(boss.shots.iter().any(|p|p.motion==Motion::TechRackFront));
 }
 #[test]
 fn rack_mech_trades_one_real_armor_on_the_paid_wave_but_never_last_plate(){
  let mut r=run(7,None);assert!(r.restore_mech_checkpoint("m,3"));
  shoot(&mut r);r.stamina=56.;
  r.step(Input{ax:1,dodge:true,..Default::default()});
  assert_eq!(r.mech.armor(),2);
  assert!(r.mech_wave_cd>0);assert!(r.stamina<26.);
  assert!(r.shots.iter().any(|p|p.motion==Motion::TechRackSpent&&p.pierce>=1));
  assert_eq!(r.mech_checkpoint(),"m,2");
  r.step(Input{ax:1,dodge:true,..Default::default()});
  assert_eq!(r.mech.armor(),2);
  let mut last=run(7,None);assert!(last.restore_mech_checkpoint("m,1"));
  shoot(&mut last);last.stamina=56.;
  last.step(Input{ax:1,dodge:true,..Default::default()});
  assert_eq!(last.mech.armor(),1);
  assert!(last.shots.iter().any(|p|p.motion==Motion::TechRackMech));
 }
}
