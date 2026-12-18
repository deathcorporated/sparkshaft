// SPDX-License-Identifier: GPL-3.0-only
//! One reaction per paid cast. Every reaction consumes or moves an already
//! emitted real projectile; none calls a spell, credits a hit, or adds damage.
use super::*;
use crate::magic_catalog::Effect as Magic;

type XY = (f32, f32);
fn xy(p: &Shot) -> XY { (p.x, p.y) }
fn distance(a: XY, b: XY) -> f32 { dist2(a.0-b.0,a.1-b.1) }
fn set_heading(s: &mut Shot, d: XY) {
    s.heading=d;
    s.vx=d.0*s.speed;
    s.vy=d.1*s.speed;
}
fn clear_body(cover: &[Rect], a: XY,b:XY, radius:f32) -> bool {
    line_clear(cover,a,b) && !blocked(cover,b.0,b.1,radius)
}
impl Shot {
    pub fn conduit_next_screen(&self) -> bool { self.motion == Motion::ConNextScreen }
}
impl Run {
    pub(super) fn next_drain_before(&self, center: XY, radius:f32) -> Vec<(usize,i16)> {
        self.enemies.iter().enumerate().filter(|(_,e)| {
            e.hp>0 && !guardian(e.kind) && distance(center,(e.x,e.y)) < radius.clamp(16.,105.).powi(2)
                && line_clear(&self.layout.cover,center,(e.x,e.y))
        }).map(|(n,e)|(n,e.hp)).collect()
    }
    pub(super) fn next_conduit_paid(&mut self, fx: Magic, from: XY, center: XY, radius:f32,
                                    hp_before:u8, drain:&[(usize,i16)]) -> bool {
        use Motion::*;
        let rule=match fx {
            Magic::Ward => ConNextWard, Magic::Blink => ConNextBlink, Magic::Push => ConNextPush,
            Magic::Pull => ConNextPull, Magic::Mend => ConNextMend, Magic::Haste => ConNextHaste,
            Magic::Drain => ConNextDrain, Magic::Echo => ConNextEcho, _ => return false
        };
        let anchor=if matches!(fx,Magic::Push|Magic::Mend|Magic::Haste|Magic::Ward|Magic::Echo|Magic::Blink) { from } else { center };
        let link = (radius.clamp(16.,105.)+18.).max(if fx == Magic::Echo { 78. } else { 0. });
        let mut candidates=self.shots.iter().enumerate().rev().filter_map(|(i,s)| {
            (s.motion==rule && !s.hostile && !s.subshot && s.age>2
                && distance(anchor,xy(s))<link.powi(2)
                && line_clear(&self.layout.cover,anchor,xy(s))).then_some(i)
        });
        let Some(i)=candidates.next() else { return false; };
        let pos=xy(&self.shots[i]);
        let mut marker=pos;
        match rule {
            ConNextWard => {
                let s=&mut self.shots[i];
                s.motion=ConNextScreen;s.age=s.age.min(32);s.pair=None;
            }
            ConNextBlink => {
                let delta=(self.px-from.0,self.py-from.1);
                let to=(pos.0+delta.0,pos.1+delta.1);
                if distance((0.,0.),delta)<16. || !clear_body(&self.layout.cover,pos,to,2.) {return false;}
                let s=&mut self.shots[i]; (s.x,s.y)=to; s.motion=ConNextReleased;
                marker=to;
            }
            ConNextPush => {
                let d=unit(from.0-pos.0,from.1-pos.1);
                if d.0*self.aim.0+d.1*self.aim.1 >= -0.5 { return false; }
                let original=(self.px,self.py);
                let (mut x,mut y)=original;
                for _ in 0..4 {
                    move_body(&self.layout.cover,&mut x,&mut y,d.0*2.25,d.1*2.25,PLAYER_R);
                }
                if distance(original,(x,y))<4. { return false; }
                (self.px,self.py)=(x,y);
                self.shots[i].age=0;
            }
            ConNextPull => {
                let Some(other)=self.shots.iter().enumerate().filter(|(_,s)| {
                    s.hostile && s.age>2 && distance(pos,xy(s)) < 12.*12.
                        && distance(center,xy(s))>8.*8.
                        && line_clear(&self.layout.cover,pos,xy(s))
                        && line_clear(&self.layout.cover,xy(s),center)
                }).min_by(|(_,a),(_,b)| distance(pos,xy(a)).total_cmp(&distance(pos,xy(b))))
                    .map(|(n,_)|n) else { return false; };
                let p=&mut self.shots[other];
                let dir=unit(center.0-p.x,center.1-p.y);
                let speed=p.vx.hypot(p.vy);
                if speed<0.1 || (p.vx*dir.0+p.vy*dir.1)/speed>0.85 {return false;}
                p.vx=dir.0*speed;p.vy=dir.1*speed;
                self.shots[i].age=0;
            }
            ConNextMend => {
                if self.hp <= hp_before || self.invuln>=18 { return false; }
                self.shots[i].age=0;
                self.invuln=18;
            }
            ConNextHaste => {
                if self.shot_cd<=10 || self.shots[i].primary_trigger_owner!=Some((self.weapon,self.active_gun_id() as GunId))
                    || crate::ranged_conduit_next::relative(self.active_gun_id())!=Some(5)
                { return false; }
                self.shot_cd=(self.shot_cd/2).max(8);
                self.shots[i].age=0;
            }
            ConNextDrain => {
                let Some(n)=drain.iter().find_map(|&(n,before)| {
                    let e=self.enemies.get(n)?;
                    (e.hp>0 && e.hp<before && !guardian(e.kind) && distance(pos,(e.x,e.y)) < 26.*26.
                        && line_clear(&self.layout.cover,pos,(e.x,e.y))).then_some(n)
                }) else { return false; };
                let e=&mut self.enemies[n];
                let original=(e.x,e.y);
                let d=unit(e.x-from.0,e.y-from.1);
                let radius=e.radius();
                let (mut x,mut y)=original;
                for _ in 0..5 { move_body(&self.layout.cover,&mut x,&mut y,d.0*2.,d.1*2.,radius); }
                if distance(original,(x,y))<4. {return false;}
                if self.enemies.iter().enumerate().any(|(other,e)| {
                    other!=n && e.hp>0 && distance((x,y),(e.x,e.y)) < (radius+e.radius()).powi(2)
                }) {return false;}
                (self.enemies[n].x,self.enemies[n].y)=(x,y);
                self.shots[i].age=0;
                marker=(x,y);
            }
            ConNextEcho => {
                let Some(j)=candidates.find(|&j| distance(pos,xy(&self.shots[j]))<78.*78.) else { return false; };
                let aim=self.aim;
                for (n, angle) in [(i,-0.49),(j,0.49)] {
                    let p=&mut self.shots[n];
                    set_heading(p,rotate(aim,angle));
                    p.motion=ConNextReleased;
                }
            }
            _ => return false,
        }
        self.effect(marker.0,marker.1,7.,12,if fx==Magic::Ward {5} else {2});
        true
    }
    pub(super) fn next_screen_collisions(&mut self, pending:&mut [Shot]) {
        for i in 0..pending.len() {
            let p=&pending[i];
            if p.age<2 || p.motion!=Motion::ConNextScreen { continue; }
            let a=xy(p);
            let best=pending.iter().enumerate().filter(|(_,s)| {
                if !s.hostile || s.age<2 || !line_clear(&self.layout.cover,a,xy(s)) {return false;}
                let close=distance(a,xy(s));
                let next=distance(a,(s.x+s.vx,s.y+s.vy));
                close<7.*7. && next<close && next<5.*5.
            }).min_by(|(_,a1),(_,b)| distance(a,xy(a1)).total_cmp(&distance(a,xy(b))))
              .map(|(j,_)|j);
            if let Some(j)=best {
                pending[j].age=0;
                pending[i].age=0;
                self.effect(a.0,a.1,8.,9,5);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{magic_catalog::SPELLS, ranged_conduit_next::FIRST};
    type TestXY=(f32,f32);
    fn foe(x:f32,y:f32,kind:u8)->Enemy {
        Enemy { x,y,hp:60,max_hp:60,kind,windup:0,recovery:450,
            attack_dir:(1.,0.),marked:0,cooldown:450,lunge:0 }
    }
    fn run(i:usize, fx:Magic)->Run {
        let mut r=Run::new(); r.enter(1,0); r.px=180.;r.py=125.;r.auto_aim=false;
        r.layout.cover.clear();r.props.clear();r.enemies=vec![foe(345.,194.,0)];
        r.gun_ids[0]=(FIRST+i) as u16;
        let spec=SPELLS.iter().position(|s|s.primary==fx && s.secondary==Magic::None)
            .or_else(||SPELLS.iter().position(|s|s.primary==fx)).unwrap();
        r.set_spellbook([Some(spec as u16),None,None,None,None]);
        r
    }
    fn shoot(r:&mut Run) {
        r.step(Input{ax:1,fire:true,..Default::default()});
    }
    fn cast(r:&mut Run,ax:i8,ay:i8) {
        r.step(Input{ax,ay,spell:Some(0),..Default::default()});
        assert!(r.spell_cooldown[0]>0);
    }
    fn hostile(r:&mut Run,at:TestXY,dir:TestXY) {
        r.friendly(at.0,at.1,dir,r.build.stats(),false,false,1);
        r.shots.last_mut().unwrap().hostile=true;
    }
    #[test]
    fn next_ward_holds_real_round_and_intercepts_the_one_approaching_it() {
        let mut r=run(0,Magic::Ward);shoot(&mut r);
        let center=xy(&r.shots[0]);
        cast(&mut r,1,0);
        assert_eq!(r.shots[0].motion,Motion::ConNextScreen);
        assert_eq!(xy(&r.shots[0]),center);
        hostile(&mut r,(center.0+6.,center.1),(-1.,0.));
        hostile(&mut r,(center.0+6.,center.1+8.),(1.,0.));
        for _ in 0..4 {r.step(Input::default());}
        assert!(!r.shots.iter().any(|s|s.conduit_next_screen()));
        assert_eq!(r.shots.iter().filter(|s|s.hostile).count(),1);
    }
    #[test]
    fn next_blink_translates_by_actual_player_displacement_but_does_not_cross_cover() {
        let mut r=run(1,Magic::Blink);shoot(&mut r);
        let before=(r.px,r.py);let p=xy(&r.shots[0]);
        cast(&mut r,0,1);
        let q=&r.shots[0];assert_eq!(q.motion,Motion::ConNextReleased);
        assert!(r.py-before.1>=16.);
        assert!((q.y-p.1-(r.py-before.1)).abs()<0.01);
        let mut wall=run(1,Magic::Blink);shoot(&mut wall);
        let p=xy(&wall.shots[0]);
        wall.layout.cover.push(Rect{x:p.0.floor() as i32+3,y:110,w:16,h:80});
        // A sideways wall stops the actual move, so a mostly blocked attempt
        // cannot teleport the already-emitted round across it.
        cast(&mut wall,1,0);
        assert!(!wall.shots.iter().any(|p|p.motion==Motion::ConNextReleased));
    }
    #[test]
    fn next_push_trades_real_forward_shell_for_controlled_backward_motion() {
        let mut r=run(2,Magic::Push);shoot(&mut r);let x=r.px;
        cast(&mut r,1,0);
        assert!(r.px<x-4.);
        assert!(!r.shots.iter().any(|p|p.motion==Motion::ConNextPush));
        let mut miss=run(2,Magic::Push);shoot(&mut miss);let x=miss.px;
        cast(&mut miss,0,1);
        assert_eq!(miss.px,x);
        assert!(miss.shots.iter().any(|p|p.motion==Motion::ConNextPush));
    }
    #[test]
    fn next_pull_bends_enemy_shell_without_stealing_ownership_or_issuing_a_hit() {
        let mut r=run(3,Magic::Pull);shoot(&mut r);let p=xy(&r.shots[0]);
        hostile(&mut r,(p.0+4.,p.1+7.),(0.,1.));
        cast(&mut r,1,0);
        assert!(!r.shots.iter().any(|p|p.motion==Motion::ConNextPull));
        let enemy=r.shots.iter().find(|s|s.hostile).unwrap();
        assert!(enemy.vx>0.&&enemy.vy<0.);
        assert_eq!(r.enemies[0].hp,60);
    }
    #[test]
    fn next_mend_needs_actual_healing_to_spend_round_and_grant_protection() {
        let mut max=run(4,Magic::Mend);shoot(&mut max);
        cast(&mut max,1,0);
        assert!(max.shots.iter().any(|p|p.motion==Motion::ConNextMend));
        assert_eq!(max.invuln,0);
        let mut hurt=run(4,Magic::Mend);hurt.hp=hurt.max_hp()-2;
        shoot(&mut hurt);let hp=hurt.hp;cast(&mut hurt,1,0);
        assert!(hurt.hp>hp&&hurt.invuln>=16);
        assert!(!hurt.shots.iter().any(|s|s.motion==Motion::ConNextMend));
    }
    #[test]
    fn next_haste_spends_round_only_when_current_chamber_needs_recovery() {
        let mut r=run(5,Magic::Haste);shoot(&mut r);let before=r.shot_cd;
        cast(&mut r,1,0);
        assert!(r.shot_cd<before-8);
        assert!(!r.shots.iter().any(|s|s.motion==Motion::ConNextHaste));
        let mut ready=run(5,Magic::Haste);shoot(&mut ready);ready.shot_cd=4;
        cast(&mut ready,1,0);
        assert!(ready.shots.iter().any(|s|s.motion==Motion::ConNextHaste));
    }
    #[test]
    fn next_haste_follows_real_physical_hand_not_authored_chassis() {
        use crate::delve_forge::{FusedGun,Weapon};
        let mut r=run(5,Magic::Haste);
        r.fusion.slots=[Some(FusedGun::plain(Weapon::Impulse)),Some(FusedGun::plain(Weapon::Fan))];
        r.gun_ids[1]=(FIRST+5) as u16;
        r.weapon=1;
        shoot(&mut r);
        assert_eq!(r.shots[0].frame,0,"authored chassis does not follow the hand");
        assert_eq!(r.shots[0].primary_trigger_owner,Some((1,(FIRST+5) as u16)));
        let before=r.shot_cd;
        cast(&mut r,1,0);
        assert!(r.shot_cd<before-8);
        assert!(!r.shots.iter().any(|p|p.motion==Motion::ConNextHaste));

        let mut swapped=run(5,Magic::Haste);
        swapped.fusion.slots=r.fusion.slots;
        swapped.gun_ids[1]=(FIRST+5) as u16;
        shoot(&mut swapped);
        swapped.step(Input{weapon_shift:1,..Default::default()});
        assert_eq!(swapped.weapon,1);
        let before=swapped.shot_cd;
        cast(&mut swapped,1,0);
        assert_eq!(swapped.shot_cd+1,before);
        assert!(swapped.shots.iter().any(|p|p.motion==Motion::ConNextHaste));
    }
    #[test]
    fn next_drain_pays_only_on_real_harm_and_live_nonboss_displacement() {
        let mut r=run(6,Magic::Drain);shoot(&mut r);let p=xy(&r.shots[0]);
        r.enemies.push(foe(p.0+18.,p.1,0));let x=r.enemies[1].x;
        cast(&mut r,1,0);
        assert!(r.enemies[1].hp<60&&r.enemies[1].hp>0);
        assert!(r.enemies[1].x>x+6.);
        assert!(!r.shots.iter().any(|s|s.motion==Motion::ConNextDrain));
        let mut boss=run(6,Magic::Drain);shoot(&mut boss);let p=xy(&boss.shots[0]);
        boss.enemies.push(foe(p.0+19.,p.1,4));
        cast(&mut boss,1,0);
        assert!(boss.shots.iter().any(|s|s.motion==Motion::ConNextDrain));
    }
    #[test]
    fn next_pull_uses_the_actual_workshop_lens_center_and_charges_once() {
        use crate::delve::masterwork_j::{Cue,Id};
        let mut r=run(3,Magic::Pull);
        r.equip_workshop_j(Some(Id::Lens));
        shoot(&mut r);
        r.step(Input{forge:true,ax:0,ay:1,..Default::default()});
        let Some(Cue::Lens {at,..})=r.workshop_j.cue() else {panic!("actual lens not placed");};
        let shot=xy(&r.shots[0]);
        let paid=r.spell_cost(0).unwrap();
        let expected=r.spell_max_cooldown(0).unwrap();
        r.stamina=0.;
        r.step(Input{ax:1,spell:Some(0),..Default::default()});
        assert!(r.workshop_j.cue().is_some());
        assert_eq!(r.spell_cooldown[0],0);
        // Use the same surviving round after the rejected input. The normal
        // manual cast points right, but the paid lens is down-left of impact.
        let shot_now=xy(&r.shots[0]);
        assert!(shot_now.0>=shot.0);
        hostile(&mut r,(shot_now.0+4., shot_now.1+7.),(1.,0.));
        r.stamina=54.;
        r.stamina_delay=10;
        cast(&mut r,1,0);
        assert!(r.workshop_j.cue().is_none());
        assert!((54.-r.stamina-paid).abs()<0.1);
        assert_eq!(r.spell_cooldown[0],expected);
        let q=r.shots.iter().find(|s|s.hostile).unwrap();
        assert!(at.0<shot_now.0 && q.vx<0. && q.vy>0.);
        assert!(!r.shots.iter().any(|s|s.motion==Motion::ConNextPull));
    }
    #[test]
    fn next_echo_uses_two_natural_live_rounds_and_does_not_react_to_one() {
        let mut one=run(7,Magic::Echo);shoot(&mut one);
        cast(&mut one,1,0);
        assert!(one.shots.iter().any(|s|s.motion==Motion::ConNextEcho));
        assert!(!one.shots.iter().any(|s|s.motion==Motion::ConNextReleased));
        let mut r=run(7,Magic::Echo);shoot(&mut r);
        for _ in 0..13 {r.step(Input::default());} shoot(&mut r);
        assert_eq!(r.shots.iter().filter(|p|p.motion==Motion::ConNextEcho).count(),2);
        cast(&mut r,1,0);
        let rays:Vec<_>=r.shots.iter().filter(|p|p.motion==Motion::ConNextReleased).collect();
        assert_eq!(rays.len(),2);
        assert!(rays[0].vy*rays[1].vy<0.);
        assert!(!r.shots.iter().any(|s|s.motion==Motion::ConNextEcho));
    }
}
