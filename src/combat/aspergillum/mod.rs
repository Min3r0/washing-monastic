//! Goupillon : arrose d'eau bénite tout ce qui est devant le moine.
//!
//! Chaque coup (voir [`swing`]) touche d'un seul coup tous les ennemis dans un
//! [`Cone`] : il les blesse, les repousse et les « lave » (voir [`washed`]),
//! ce qui les rend plus fragiles pendant quelques secondes. Un ennemi caché
//! derrière un obstacle haut reste au sec.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::cone::Cone;
use super::recovery::inflict;
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, Knockback, Team, Upgrade,
    WEAPON_EFFECTS, WeaponUpgrades,
};
use crate::controls::{AimIntent, ControlsSet, FireIntent};
use crate::obstacles::Obstacles;
use crate::sprites::{Clip, ClipLoader, EFFECT_Z, Pivot, SpriteAnimation, one_shot_effect};

mod swing;
mod washed;

pub use swing::AspergillumSwing;
pub(super) use washed::WASHED_DAMAGE_FACTOR;
use washed::{Washed, set_washed_factor, wash};

/// Fait donner les coups de goupillon et sécher les ennemis lavés.
pub(super) struct AspergillumPlugin;

impl Plugin for AspergillumPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AspergillumClips>()
            .init_resource::<Obstacles>()
            .add_message::<Splash>()
            .add_plugins(washed::WashedPlugin)
            .add_systems(
                Update,
                (
                    swing_aspergillums
                        .in_set(CombatSet::Tick)
                        .after(ControlsSet),
                    (show_splashes, hit_with_splashes).in_set(CombatSet::ResolveHits),
                ),
            );
    }
}

/// Points de vie retirés à chaque ennemi arrosé, à chaque niveau.
pub(super) const SPLASH_DAMAGE: Levels<f32> = [2.0, 2.5, 3.0, 4.0];
/// Portée de l'eau depuis le centre du moine, en pixels : celle du dessin.
const SPLASH_REACH: f32 = 185.0;
/// Moitié de l'ouverture du cône d'eau, en radians (30 degrés).
const SPLASH_HALF_ANGLE: f32 = PI / 6.0;
/// Distance dont recule un ennemi arrosé, en pixels.
const PUSH_DISTANCE: f32 = 80.0;
/// Distance au centre du moine où commence le dessin de l'eau, en pixels :
/// au bout du goupillon.
const SPLASH_OFFSET: f32 = 34.0;
/// Le pixel du dessin de l'eau d'où elle jaillit : au milieu du bord gauche.
const SPLASH_PIVOT: Vec2 = Vec2::new(0.0, 100.0);

/// De l'eau vient de quitter le goupillon.
#[derive(Message, Debug, Clone, Copy)]
struct Splash(Cone);

/// L'eau du goupillon, chargée une seule fois.
#[derive(Resource)]
struct AspergillumClips {
    splash: Clip,
    impact: Clip,
    drops: Clip,
}

impl FromWorld for AspergillumClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self {
            splash: clips.clip("goupillon-gerbe").with_pivot(SPLASH_PIVOT),
            impact: clips.clip("impact-eau"),
            drops: clips.clip("etat-lave"),
        }
    }
}

fn swing_aspergillums(
    clock: AttackClock,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    weapon: Res<EquippedWeapon>,
    mut splashes: MessageWriter<Splash>,
    mut swings: Query<(&mut AspergillumSwing, &Transform, Option<&Health>)>,
) {
    let is_equipped = *weapon == EquippedWeapon::Aspergillum;
    for (mut swing, transform, health) in &mut swings {
        let can_swing = is_equipped && !health.is_some_and(Health::is_dead);
        if !can_swing {
            swing.cancel();
        }
        let origin = transform.translation.truncate();
        let aimed = aim.direction_from(origin);
        // Le bras se repose même si le moine a changé d'arme : en changer
        // deux fois ne fait pas gagner de coup.
        if let Some(direction) = swing.advance(clock.delta_secs(), fire.0 && can_swing, aimed) {
            splashes.write(Splash(Cone {
                origin,
                direction,
                reach: SPLASH_REACH,
                half_angle: SPLASH_HALF_ANGLE,
            }));
        }
    }
}

/// Dessine l'eau qui jaillit.
fn show_splashes(
    mut commands: Commands,
    clips: Res<AspergillumClips>,
    mut splashes: MessageReader<Splash>,
) {
    for Splash(Cone {
        origin, direction, ..
    }) in splashes.read()
    {
        let start = origin + direction * SPLASH_OFFSET;
        // L'image pointe vers la droite : on la tourne vers la visée.
        commands
            .spawn(one_shot_effect(
                SpriteAnimation::new(&clips.splash),
                start.extend(EFFECT_Z),
            ))
            .insert(
                Transform::from_translation(start.extend(EFFECT_Z))
                    .with_rotation(Quat::from_rotation_z(direction.to_angle())),
            );
    }
}

/// Blesse, repousse et lave les ennemis arrosés.
fn hit_with_splashes(
    mut commands: Commands,
    clips: Res<AspergillumClips>,
    obstacles: Res<Obstacles>,
    upgrades: Res<WeaponUpgrades>,
    mut splashes: MessageReader<Splash>,
    mut targets: Query<(
        Entity,
        &Transform,
        &Hitbox,
        &Team,
        &mut Health,
        Option<&mut HitRecovery>,
        Option<&mut Knockback>,
        Option<&mut Washed>,
    )>,
) {
    let damage = upgrades.pick(Upgrade::AspergillumStrength, &SPLASH_DAMAGE);
    let fragility = upgrades.pick(Upgrade::AspergillumWash, &WASHED_DAMAGE_FACTOR);
    for Splash(cone) in splashes.read() {
        for (target, transform, hitbox, team, mut health, mut recovery, knockback, washed) in
            &mut targets
        {
            let position = transform.translation.truncate();
            let is_splashed =
                cone.reaches(position, *hitbox) && !obstacles.hide(cone.origin, position);
            if *team != Team::Enemies || health.is_dead() || !is_splashed {
                continue;
            }
            inflict(&mut health, recovery.as_deref_mut(), damage);
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clips.impact),
                position.extend(EFFECT_Z),
            ));
            if health.is_dead() {
                continue;
            }
            if let Some(mut knockback) = knockback {
                knockback.start(cone.push_direction(position) * PUSH_DISTANCE);
            }
            set_washed_factor(&mut health, fragility);
            wash(&mut commands, &clips, target, *hitbox, washed);
        }
    }
}

#[cfg(test)]
mod tests;
