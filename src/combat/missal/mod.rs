//! Missel : un bouclier de lumière devant le moine.
//!
//! Tant que le joueur attaque, le moine tient le missel ouvert vers la visée :
//! rien ne passe de ce côté, ni maléfice ni griffe, mais il marche moins vite.
//!
//! Juste après l'avoir levé, il peut parer : les maléfices qui touchent le
//! bouclier repartent vers la visée et blessent les ennemis, et ceux qui sont
//! devant lui sont frappés et repoussés. C'est sa façon d'attaquer.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::cone::Cone;
use super::recovery::inflict;
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, ImpactClip, Knockback, Projectile,
    Team, Upgrade, WEAPON_EFFECTS, WeaponUpgrades,
};
use crate::controls::{AimIntent, ControlsSet, FireIntent};
use crate::obstacles::Obstacles;
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, EFFECTS, Pivot, SpriteAnimation, one_shot_effect,
};

mod display;
mod guard;

pub use guard::MissalGesture;
#[cfg(test)]
pub(crate) use guard::{LOWER_SECONDS, PARRY_SECONDS, RAISE_SECONDS};

/// Fait lever le missel, bloquer et parer.
pub(super) struct MissalPlugin;

impl Plugin for MissalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ParryClips>()
            .init_resource::<Obstacles>()
            .add_plugins(display::ShieldDisplayPlugin)
            .add_systems(
                Update,
                (
                    raise_missals.in_set(CombatSet::Tick).after(ControlsSet),
                    // Avant de regarder ce que touchent les maléfices.
                    stop_shots.in_set(CombatSet::MoveProjectiles),
                    strike_with_missals.in_set(CombatSet::ResolveHits),
                ),
            );
    }
}

/// Temps, après avoir levé le missel, pendant lequel il pare, en secondes, à
/// chaque niveau.
pub(super) const PARRY_WINDOW: Levels<f32> = [0.25, 0.3, 0.36, 0.45];
/// Points de vie retirés par un maléfice renvoyé ou un coup de missel, à
/// chaque niveau.
pub(super) const PARRY_DAMAGE: Levels<f32> = [3.0, 4.0, 5.0, 7.0];
/// Temps avant de pouvoir relever le missel, en secondes : pour bien parer, il
/// faut choisir son moment.
const REST_SECONDS: f32 = 0.25;
/// Part de sa vitesse que garde le moine en garde.
const GUARD_PACE: f32 = 0.6;
/// Moitié de l'angle couvert par le bouclier, en radians (60 degrés).
const SHIELD_HALF_ANGLE: f32 = PI / 3.0;
/// Distance entre le centre du moine et le bouclier, en pixels.
const SHIELD_DISTANCE: f32 = 40.0;
/// Portée d'un coup de missel depuis le centre du moine, en pixels.
const STRIKE_REACH: f32 = 65.0;
/// Distance dont recule un ennemi frappé, en pixels.
const PUSH_DISTANCE: f32 = 100.0;
/// Vitesse d'un maléfice renvoyé, en pixels par seconde.
const RETURNED_SPEED: f32 = 650.0;
/// Durée de vol d'un maléfice renvoyé, en secondes.
const RETURNED_LIFETIME: f32 = 1.5;

/// Permet à une entité (le moine) de se protéger avec un missel.
#[derive(Component, Debug)]
pub struct MissalGuard {
    gesture: Option<MissalGesture>,
    /// Vers où il est tourné (longueur 1).
    direction: Vec2,
    /// Temps de parade restant, en secondes.
    parry_left: f32,
    /// Temps restant avant de pouvoir le relever, en secondes.
    rest: f32,
    /// Les ennemis déjà frappés depuis qu'il l'a levé.
    struck: Vec<Entity>,
}

impl Default for MissalGuard {
    fn default() -> Self {
        Self {
            gesture: None,
            direction: Vec2::X,
            parry_left: 0.0,
            rest: 0.0,
            struck: Vec::new(),
        }
    }
}

impl MissalGuard {
    /// Le geste en cours, pour accorder l'animation du moine.
    #[must_use]
    pub fn gesture(&self) -> Option<MissalGesture> {
        self.gesture
    }

    /// Part de sa vitesse que garde le moine.
    #[must_use]
    pub fn pace(&self) -> f32 {
        if self.is_up() { GUARD_PACE } else { 1.0 }
    }

    /// Vers où il est tourné (longueur 1).
    fn direction(&self) -> Vec2 {
        self.direction
    }

    fn is_up(&self) -> bool {
        self.gesture.is_some_and(MissalGesture::is_up)
    }

    fn is_parrying(&self) -> bool {
        self.is_up() && self.parry_left > 0.0
    }

    /// Vrai si le bouclier d'un moine en `origin` arrête ce qui vient de
    /// `from`.
    pub(super) fn covers(&self, origin: Vec2, from: Vec2) -> bool {
        let offset = from - origin;
        self.is_up()
            && offset != Vec2::ZERO
            && self.direction.angle_to(offset).abs() <= SHIELD_HALF_ANGLE
    }

    /// Avance de `delta_secs` secondes. `wanted` dit si le joueur attaque,
    /// `window` combien de temps il peut parer.
    fn advance(&mut self, delta_secs: f32, wanted: bool, window: f32) {
        self.parry_left = (self.parry_left - delta_secs).max(0.0);
        let Some(gesture) = self.gesture else {
            self.rest = (self.rest - delta_secs).max(0.0);
            if wanted && self.rest <= 0.0 {
                self.gesture = Some(MissalGesture::Raising(0.0));
                self.parry_left = window;
                self.struck.clear();
            }
            return;
        };
        self.gesture = gesture.next(delta_secs, wanted);
        if self.gesture.is_none() {
            self.rest = REST_SECONDS;
        }
    }
}

/// Ce qu'on voit quand le missel pare, chargé une seule fois.
#[derive(Resource)]
struct ParryClips {
    flash: Clip,
    returned_shot: Clip,
    returned_impact: Clip,
}

impl FromWorld for ParryClips {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let weapons = loader.load(WEAPON_EFFECTS, Pivot::Center);
        let common = loader.load(EFFECTS, Pivot::Center);
        Self {
            flash: weapons.clip("missel-parade"),
            returned_shot: weapons.clip("tir-renvoye"),
            returned_impact: common.clip("impact-hostie"),
        }
    }
}

/// Lève ou baisse le missel, et le tourne vers la visée.
fn raise_missals(
    clock: AttackClock,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    weapon: Res<EquippedWeapon>,
    upgrades: Res<WeaponUpgrades>,
    mut guards: Query<(&mut MissalGuard, &Transform, Option<&Health>)>,
) {
    let window = upgrades.pick(Upgrade::MissalParry, &PARRY_WINDOW);
    for (mut guard, transform, health) in &mut guards {
        if *weapon != EquippedWeapon::Missal || health.is_some_and(Health::is_dead) {
            guard.gesture = None;
            continue;
        }
        let aimed = aim.direction_from(transform.translation.truncate());
        guard.direction = aimed.unwrap_or(guard.direction);
        // Sans visée, il ne sait pas de quel côté se protéger : il ne commence pas.
        let wanted = fire.0 && (aimed.is_some() || guard.gesture.is_some());
        guard.advance(clock.delta_secs(), wanted, window);
    }
}

/// Arrête les maléfices sur le bouclier, ou les renvoie vers la visée si le
/// moine pare.
fn stop_shots(
    mut commands: Commands,
    clips: Res<ParryClips>,
    upgrades: Res<WeaponUpgrades>,
    mut guards: Query<(&mut MissalGuard, &Transform), Without<Projectile>>,
    mut shots: Query<(
        Entity,
        &mut Projectile,
        &mut Transform,
        &Hitbox,
        &mut Team,
        &mut SpriteAnimation,
    )>,
) {
    let damage = upgrades.pick(Upgrade::MissalVerse, &PARRY_DAMAGE);
    for (mut guard, guard_transform) in &mut guards {
        let origin = guard_transform.translation.truncate();
        for (entity, mut shot, mut transform, hitbox, mut team, mut animation) in &mut shots {
            let position = transform.translation.truncate();
            let touches = position.distance(origin) <= SHIELD_DISTANCE + hitbox.radius;
            if *team != Team::Enemies
                || shot.is_spent()
                || !touches
                || !guard.covers(origin, position)
            {
                continue;
            }
            if !guard.is_parrying() {
                shot.spend();
                continue;
            }
            guard.gesture = Some(MissalGesture::Parrying(0.0));
            *team = Team::Monk;
            *shot = Projectile {
                velocity: guard.direction * RETURNED_SPEED,
                remaining_lifetime: RETURNED_LIFETIME,
                damage,
            };
            transform.rotation = Quat::from_rotation_z(guard.direction.to_angle());
            animation.restart(&clips.returned_shot);
            commands
                .entity(entity)
                .insert(ImpactClip(clips.returned_impact.clone()));
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clips.flash),
                position.extend(EFFECT_Z),
            ));
        }
    }
}

/// Frappe et repousse les ennemis devant le moine pendant qu'il pare, une
/// seule fois chacun.
fn strike_with_missals(
    mut commands: Commands,
    clips: Res<ParryClips>,
    obstacles: Res<Obstacles>,
    upgrades: Res<WeaponUpgrades>,
    mut guards: Query<(&mut MissalGuard, &Transform)>,
    mut targets: Query<
        (
            Entity,
            &Transform,
            &Hitbox,
            &Team,
            &mut Health,
            Option<&mut HitRecovery>,
            Option<&mut Knockback>,
        ),
        Without<MissalGuard>,
    >,
) {
    let damage = upgrades.pick(Upgrade::MissalVerse, &PARRY_DAMAGE);
    for (mut guard, guard_transform) in &mut guards {
        if !guard.is_parrying() {
            continue;
        }
        let origin = guard_transform.translation.truncate();
        let cone = Cone {
            origin,
            direction: guard.direction,
            reach: STRIKE_REACH,
            half_angle: SHIELD_HALF_ANGLE,
        };
        for (target, transform, hitbox, team, mut health, mut recovery, knockback) in &mut targets {
            let position = transform.translation.truncate();
            let is_struck = cone.reaches(position, *hitbox) && !obstacles.hide(origin, position);
            if *team != Team::Enemies
                || health.is_dead()
                || !is_struck
                || guard.struck.contains(&target)
            {
                continue;
            }
            guard.struck.push(target);
            guard.gesture = Some(MissalGesture::Parrying(0.0));
            inflict(&mut health, recovery.as_deref_mut(), damage);
            if let Some(mut knockback) = knockback {
                knockback.start(cone.push_direction(position) * PUSH_DISTANCE);
            }
            let contact = origin + cone.push_direction(position) * SHIELD_DISTANCE;
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clips.flash),
                contact.extend(EFFECT_Z),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
