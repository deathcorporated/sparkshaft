// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::magic_catalog::Effect as Magic;

type XY = (f32, f32);
fn near(a: XY, b: XY) -> f32 { dist2(a.0 - b.0, a.1 - b.1) }
fn head(p: &mut Shot, d: XY) {
    p.heading = d;
    p.vx = d.0 * p.speed;
    p.vy = d.1 * p.speed;
}
impl Shot {
    /// A stable reticle for suspended shots (including reduced effects).
    pub fn conduit_held(&self) -> bool {
        self.motion == Motion::ConduitLatched
    }
}
impl Run {
    pub(super) fn conduit_paid(&mut self, fx: Magic, center: XY, radius: f32) -> bool {
        let motion = match fx {
            Magic::Burst | Magic::Burn => Motion::ConduitFlare,
            Magic::Chill | Magic::Freeze => Motion::ConduitIce,
            Magic::Frenzy => Motion::ConduitCounter,
            Magic::Mark => Motion::ConduitCrook,
            _ => return false,
        };
        // Each purchased spell component can affect one real, existing, non-
        // reflected, non-echo ray. It never creates a projectile from nothing.
        let offer = self.shots.iter().enumerate().rev().find(|(_, p)| {
            !p.hostile && !p.subshot && p.motion == motion && p.age > 1
                && near(center, (p.x, p.y)) < (radius.clamp(18., 104.) + 18.).powi(2)
                && line_clear(&self.layout.cover, center, (p.x, p.y))
        }).map(|(i,p)| (i, (p.x,p.y)));
        let Some((i, xy)) = offer else { return false; };
        let visible_target = |pos: XY| {
            near(center,pos) < radius.clamp(16.,104.).powi(2)
                && line_clear(&self.layout.cover, center, pos)
                && line_clear(&self.layout.cover, xy, pos)
        };
        match motion {
            Motion::ConduitFlare => {
                let d = (center.0-xy.0, center.1-xy.1);
                if near(center, xy) < 16. { return false; }
                let p = &mut self.shots[i];
                head(p, unit(d.0,d.1));
                p.motion = Motion::ConduitReleased;
                self.effect(center.0, center.1, 8., 10, 4);
            }
            Motion::ConduitIce => {
                let Some((n, wait)) = self.enemies.iter().enumerate().filter_map(|(n,e)| {
                    let at = (e.x,e.y);
                    let wait = self.magic.conduit_cold(n);
                    (e.hp>0 && !guardian(e.kind) && wait>0 && visible_target(at)
                       && near(xy,at)<32.*32.).then_some((n,wait))
                }).min_by_key(|&(n,_)| n) else { return false; };
                let p = &mut self.shots[i];
                p.motion = Motion::ConduitLatched;
                p.wave_b_slot = Some((n as u8, 0));
                p.age = (wait + 16).min(180);
                self.effect(xy.0, xy.1, 7., 12, 0);
            }
            Motion::ConduitCounter => {
                let p = &self.shots[i];
                let Some((other,(qx,qy,qvx,qvy))) = self.shots.iter().enumerate().filter(|(_, q)| {
                    if !q.hostile || q.age <= 1 || near(xy, (q.x,q.y)) >= 11.*11. { return false; }
                    let delta=(q.x - p.x,q.y - p.y);
                    (p.vx-q.vx)*delta.0+(p.vy-q.vy)*delta.1>0.
                         && line_clear(&self.layout.cover, xy, (q.x,q.y))
                }).min_by(|(_,a),(_,b)| near(xy,(a.x,a.y)).total_cmp(&near(xy,(b.x,b.y))))
                    .map(|(a,b)|(a,(b.x,b.y,b.vx,b.vy))) else { return false; };
                self.shots[other].age=0;
                let p=&mut self.shots[i];
                head(p,unit(-qvx,-qvy));
                p.motion=Motion::ConduitReleased;
                self.effect(qx,qy,9.,11,5);
            }
            Motion::ConduitCrook => {
                let Some((n,e))=self.enemies.iter().enumerate().find(|(n,e)| {
                    *n < 64 && e.hp>0 && !guardian(e.kind) && e.marked>0 && self.magic.exposed(*n)
                        && visible_target((e.x,e.y)) && near(xy,(e.x,e.y)) < 14.*14.
                }) else { return false; };
                let at=(e.x,e.y);
                self.enemies[n].marked=0;
                self.magic.aux_close_exposure(n);
                let p=&mut self.shots[i];
                p.hit_mask|=hit_bit(n);
                let d=(-p.heading.0,-p.heading.1);
                head(p,d);
                p.motion=Motion::ConduitReleased;
                self.effect(at.0,at.1,9.,11,2);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn conduit_wants_wait(&self, p: &mut Shot) -> bool {
        if p.motion != Motion::ConduitLatched { return false; }
        let Some((n,_))=p.wave_b_slot else { return false; };
        let visible=self.enemies.get(usize::from(n)).filter(|e| {
            e.hp>0 && !guardian(e.kind) && line_clear(&self.layout.cover,(p.x,p.y),(e.x,e.y))
        });
        if let Some(e)=visible {
            if self.magic.conduit_cold(usize::from(n))>0 { return true; }
            head(p,unit(e.x-p.x,e.y-p.y));
        }
        p.wave_b_slot=None;
        p.motion=Motion::ConduitReleased;
        p.age=p.age.min(16);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{magic_catalog::SPELLS, ranged_spell_conduit::FIRST};
    fn foe(x:f32,y:f32,kind:u8)->Enemy {
        Enemy{x,y,hp:60,max_hp:60,kind,windup:0,recovery:450,attack_dir:(1.,0.),
            marked:0,cooldown:450,lunge:0}
    }
    fn run(i:usize,primary:Magic)->Run {
        let mut r=Run::new();
        r.enter(1,0); r.px=180.;r.py=125.;r.auto_aim=false;
        r.layout.cover.clear();r.props.clear();r.enemies=vec![foe(350.,190.,0)];
        r.gun_ids[0]=(FIRST+i) as u16;
        let id=SPELLS.iter().position(|s|s.primary==primary && s.radius>=34.).unwrap() as u16;
        r.set_spellbook([Some(id),None,None,None,None]);
        r
    }
    fn shot(r:&mut Run) {
        r.step(Input {ax:1,fire:true,..Input::default()});
        assert_eq!(r.shots.len(),1);
    }
    fn cast(r:&mut Run,ax:i8,ay:i8) {
        r.step(Input{ax,ay,spell:Some(0),..Input::default()});
    }
    #[test]
    fn conduit_paid_fire_reroutes_existing_ray_but_low_stamina_and_cooldown_do_not() {
        let mut r=run(0,Magic::Burst);shot(&mut r);
        r.stamina=0.;cast(&mut r,0,1);
        assert_eq!(r.shots[0].motion,Motion::ConduitFlare);
        assert_eq!(r.spell_cooldown[0],0);
        r.stamina=90.;cast(&mut r,0,1);
        assert!(r.spell_cooldown[0]>0);
        assert!(r.stamina<90.);
        assert_eq!(r.shots[0].motion,Motion::ConduitReleased);
        assert!(r.shots[0].vy>0.);
        let dir=r.shots[0].heading;
        cast(&mut r,0,-1);assert_eq!(r.shots[0].heading,dir);
        let mut clean=run(0,Magic::Burst);cast(&mut clean,1,0);
        assert!(!clean.shots.iter().any(|p| crate::ranged_spell_conduit::motion(p.motion)));
    }

    #[test]
    fn conduit_frost_waits_for_live_chill_expiry_and_releases_same_round() {
        let mut r=run(1,Magic::Chill);
        r.enemies.push(foe(216.,125.,0));
        shot(&mut r);cast(&mut r,1,0);
        assert_eq!(r.shots[0].motion,Motion::ConduitLatched);
        let xy=(r.shots[0].x,r.shots[0].y); let wait=r.magic.conduit_cold(1);
        assert!(wait>20);
        for _ in 0..wait-1 { r.step(Input::default()); }
        assert_eq!((r.shots[0].x,r.shots[0].y),xy);
        let before=r.enemies[1].hp;
        r.step(Input::default());
        assert_eq!(r.magic.conduit_cold(1),0);
        assert_eq!(r.shots[0].motion,Motion::ConduitReleased);
        assert!(r.shots[0].x>xy.0);
        for _ in 0..12 { r.step(Input::default()); }
        assert!(r.enemies[1].hp < before);
    }

    #[test]
    fn conduit_fury_spends_paid_cast_on_only_actual_approaching_bullet() {
        let mut r=run(2,Magic::Frenzy);shot(&mut r);
        let (x,y)=(r.shots[0].x,r.shots[0].y);
        r.friendly(x+7.,y,(-1.,0.),r.build.stats(),false,false,1);
        r.shots[1].hostile=true;
        r.friendly(x+7.,y+7.,(1.,0.),r.build.stats(),false,false,1);
        r.shots[2].hostile=true;
        cast(&mut r,1,0);
        assert_eq!(r.shots.iter().filter(|s|s.hostile).count(),1);
        let p=r.shots.iter().find(|p|!p.hostile).unwrap();
        assert_eq!(p.motion,Motion::ConduitReleased);
        assert!(p.vx>0.);
        assert!(r.spell_cooldown[0]>0);
    }

    #[test]
    fn conduit_necro_consumes_mark_for_return_without_boss_processing() {
        let mut r=run(3,Magic::Mark);shot(&mut r);
        let (x,y)=(r.shots[0].x,r.shots[0].y);
        r.enemies.push(foe(x+11.,y,0));
        cast(&mut r,1,0);
        assert_eq!(r.enemies[1].marked,0);
        assert!(!r.magic.exposed(1));
        assert_eq!(r.shots[0].motion,Motion::ConduitReleased);
        assert!(r.shots[0].vx<0.);
        assert_ne!(r.shots[0].hit_mask&hit_bit(1),0);
        let mut protected=run(3,Magic::Mark);shot(&mut protected);
        let (x,y)=(protected.shots[0].x,protected.shots[0].y);
        protected.enemies.push(foe(x+13.,y,4));
        assert!(guardian(protected.enemies[1].kind));
        cast(&mut protected,1,0);
        assert!(protected.magic.exposed(1));
        assert_eq!(protected.shots[0].motion,Motion::ConduitCrook);
    }
}
