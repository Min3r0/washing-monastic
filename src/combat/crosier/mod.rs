//! Crosse épiscopale : elle attrape les ennemis de loin et les fauche tous.
//!
//! Le coup rapide balaie devant le moine : le crochet blesse, étourdit et
//! ramène vers lui les ennemis touchés. Le coup chargé fait un tour complet et
//! frappe tout le monde autour. Un ennemi caché derrière un obstacle haut est
//! épargné. Le rythme des coups est dans [`swing`](super::swing).

use std::f32::consts::PI;

use bevy::prelude::*;

use super::cone::Cone;
use super::recovery::inflict;
use super::swing::{Blow, BlowKind, SwingTiming};
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, Knockback, Stunned, Team, Upgrade,
    WEAPON_EFFECTS, WeaponUpgrades,
};
use crate::obstacles::Obstacles;
use crate::sprites::{Clip, ClipLoader, EFFECT_Z, Pivot, SpriteAnimation, one_shot_effect};

/// Fait frapper la crosse.
pub(super) struct CrosierPlugin;

impl Plugin for CrosierPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HookClip>()
            .init_resource::<Obstacles>()
            .add_systems(Update, hit_with_crosiers.in_set(CombatSet::ResolveHits));
    }
}

/// Le rythme des coups : celui des animations du moine.
pub(super) const TIMING: SwingTiming = SwingTiming {
    windup: 0.2,
    charge: Some(0.4),
    follow_through: [0.35, 0.5],
};
/// Points de vie retirés par un coup rapide, à chaque niveau.
pub(super) const CROSIER_DAMAGE: Levels<f32> = [2.0, 2.5, 3.0, 4.0];
/// Par combien un coup chargé multiplie ces dégâts.
const CHARGED_FACTOR: f32 = 2.0;
/// Durée de l'étourdissement, en secondes, à chaque niveau.
pub(super) const STUN_SECONDS: Levels<f32> = [0.8, 1.0, 1.25, 1.6];
/// Portée de la crosse depuis le centre du moine, en pixels.
const CROSIER_REACH: f32 = 110.0;
/// Moitié de l'arc du coup rapide, en radians (65 degrés).
const ARC_HALF_ANGLE: f32 = PI * 65.0 / 180.0;
/// Le crochet ramène les ennemis à cette distance du centre du moine, en
/// pixels : tout près, mais sans qu'ils le touchent.
const HOOKED_DISTANCE: f32 = 58.0;

/// L'éclat du crochet sur un ennemi attrapé.
#[derive(Resource)]
struct HookClip(Clip);

impl FromWorld for HookClip {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self(clips.clip("crosse-accroche"))
    }
}

/// Le chemin que le crochet fait faire à un ennemi en `target` vers `origin`.
fn pull_towards(origin: Vec2, target: Vec2) -> Vec2 {
    let offset = origin - target;
    offset.normalize_or_zero() * (offset.length() - HOOKED_DISTANCE).max(0.0)
}

/// Blesse et étourdit les ennemis à portée, et ramène ceux qu'un coup rapide
/// attrape.
fn hit_with_crosiers(
    mut commands: Commands,
    clip: Res<HookClip>,
    obstacles: Res<Obstacles>,
    upgrades: Res<WeaponUpgrades>,
    mut blows: MessageReader<Blow>,
    mut targets: Query<(
        Entity,
        &Transform,
        &Hitbox,
        &Team,
        &mut Health,
        Option<&mut HitRecovery>,
        Option<&mut Knockback>,
    )>,
) {
    let quick_damage = upgrades.pick(Upgrade::CrosierWeight, &CROSIER_DAMAGE);
    let stun = upgrades.pick(Upgrade::CrosierStun, &STUN_SECONDS);
    for blow in blows.read() {
        if blow.weapon != EquippedWeapon::Crosier {
            continue;
        }
        let (half_angle, damage) = match blow.kind {
            BlowKind::Quick => (ARC_HALF_ANGLE, quick_damage),
            BlowKind::Charged => (PI, quick_damage * CHARGED_FACTOR),
        };
        let arc = Cone {
            origin: blow.origin,
            direction: blow.direction,
            reach: CROSIER_REACH,
            half_angle,
        };
        for (target, transform, hitbox, team, mut health, mut recovery, knockback) in &mut targets {
            let position = transform.translation.truncate();
            let is_struck =
                arc.reaches(position, *hitbox) && !obstacles.hide(blow.origin, position);
            if *team != Team::Enemies || health.is_dead() || !is_struck {
                continue;
            }
            inflict(&mut health, recovery.as_deref_mut(), damage);
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clip.0),
                position.extend(EFFECT_Z),
            ));
            // Le boss, trop lourd, n'est ni ramené ni étourdi.
            let Some(mut knockback) = knockback.filter(|_| !health.is_dead()) else {
                continue;
            };
            if blow.kind == BlowKind::Quick {
                knockback.start(pull_towards(blow.origin, position));
            }
            commands.entity(target).insert(Stunned::lasting(stun));
        }
    }
}

#[cfg(test)]
mod tests;
