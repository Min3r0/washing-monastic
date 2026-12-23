//! Férule papale : lente et lourde, elle frappe le sol et la lumière jaillit.
//!
//! Le coup rapide envoie une onde droit devant le moine : elle traverse tous
//! les ennemis et s'arrête au premier mur ou obstacle haut. Le coup chargé
//! fait partir l'onde en cercle, qui blesse et repousse tout autour. Le rythme
//! des coups est dans [`swing`](super::swing).

use std::f32::consts::PI;

use bevy::prelude::*;

use super::cone::Cone;
use super::hits::Piercing;
use super::recovery::inflict;
use super::swing::{Blow, BlowKind, SwingTiming};
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, ImpactClip, Knockback, Projectile,
    Team, Upgrade, WEAPON_EFFECTS, WeaponUpgrades,
};
use crate::obstacles::Obstacles;
use crate::sprites::{
    Clip, ClipLoader, DepthSorted, GROUND_EFFECT_Z, Pivot, SpriteAnimation, one_shot_effect,
};

/// Fait frapper la férule.
pub(super) struct FerulaPlugin;

impl Plugin for FerulaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FerulaClips>()
            .init_resource::<Obstacles>()
            .add_systems(
                Update,
                (send_waves, burst_all_around).in_set(CombatSet::ResolveHits),
            );
    }
}

/// Le rythme des coups : celui des animations du moine.
pub(super) const TIMING: SwingTiming = SwingTiming {
    windup: 0.35,
    charge: Some(0.65),
    follow_through: [0.5, 0.52],
};
/// Points de vie retirés par l'onde du coup rapide, à chaque niveau.
pub(super) const FERULA_DAMAGE: Levels<f32> = [3.0, 3.5, 4.25, 5.5];
/// Par combien un coup chargé multiplie ces dégâts.
const CHARGED_FACTOR: f32 = 1.5;
/// Distance parcourue par l'onde du coup rapide, en pixels, à chaque niveau.
pub(super) const WAVE_RANGE: Levels<f32> = [300.0, 380.0, 460.0, 600.0];
/// Longueur d'un pas, en pixels, pour dire la portée de l'onde au joueur.
pub(super) const PIXELS_PER_STEP: f32 = 20.0;
/// Vitesse de l'onde, en pixels par seconde.
const WAVE_SPEED: f32 = 520.0;
/// Demi-largeur de l'onde, en pixels.
const WAVE_RADIUS: f32 = 28.0;
/// Distance au centre du moine où l'onde jaillit, en pixels.
const WAVE_OFFSET: f32 = 40.0;
/// Rayon du cercle du coup chargé, en pixels : celui du dessin.
const BURST_REACH: f32 = 150.0;
/// Distance dont recule un ennemi pris dans le cercle, en pixels.
const PUSH_DISTANCE: f32 = 130.0;
/// Hauteur du centre du corps du moine au-dessus du sol, en pixels.
const BODY_HEIGHT: f32 = 45.0;
/// Le pixel de l'onde posé à la hauteur du corps : elle court sur le sol, qui
/// est à 60 pixels du haut de l'image.
const WAVE_PIVOT: Vec2 = Vec2::new(34.0, 60.0 - BODY_HEIGHT);

/// La lumière de la férule, chargée une seule fois.
#[derive(Resource)]
struct FerulaClips {
    wave: Clip,
    wave_end: Clip,
    burst: Clip,
}

impl FromWorld for FerulaClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self {
            wave: clips.clip("ferule-onde").with_pivot(WAVE_PIVOT),
            wave_end: clips.clip("ferule-onde-fin").with_pivot(WAVE_PIVOT),
            burst: clips.clip("ferule-cercle"),
        }
    }
}

/// Les coups de férule de cette image, de la sorte `kind`.
fn ferula_blows(
    blows: &mut MessageReader<Blow>,
    kind: BlowKind,
) -> impl Iterator<Item = Blow> + use<> {
    let blows: Vec<Blow> = blows
        .read()
        .filter(|blow| blow.weapon == EquippedWeapon::Ferula && blow.kind == kind)
        .copied()
        .collect();
    blows.into_iter()
}

/// Lance l'onde de chaque coup rapide.
fn send_waves(
    mut commands: Commands,
    clips: Res<FerulaClips>,
    upgrades: Res<WeaponUpgrades>,
    mut blows: MessageReader<Blow>,
) {
    let damage = upgrades.pick(Upgrade::FerulaMight, &FERULA_DAMAGE);
    let range = upgrades.pick(Upgrade::FerulaWave, &WAVE_RANGE);
    for Blow {
        origin, direction, ..
    } in ferula_blows(&mut blows, BlowKind::Quick)
    {
        commands.spawn((
            Projectile {
                velocity: direction * WAVE_SPEED,
                remaining_lifetime: range / WAVE_SPEED,
                damage,
            },
            // Rien ne l'arrête, sauf un mur.
            Piercing::new(u8::MAX),
            Team::Monk,
            Hitbox {
                radius: WAVE_RADIUS,
            },
            // Elle reste debout sur le sol : on la retourne sans la tourner.
            SpriteAnimation::new(&clips.wave).mirrored(direction.x < 0.0),
            ImpactClip(clips.wave_end.clone()),
            DepthSorted {
                body_height: BODY_HEIGHT,
            },
            Transform::from_translation((origin + direction * WAVE_OFFSET).extend(0.0)),
        ));
    }
}

/// Fait partir le cercle de chaque coup chargé : il blesse et repousse.
fn burst_all_around(
    mut commands: Commands,
    clips: Res<FerulaClips>,
    obstacles: Res<Obstacles>,
    upgrades: Res<WeaponUpgrades>,
    mut blows: MessageReader<Blow>,
    mut targets: Query<(
        &Transform,
        &Hitbox,
        &Team,
        &mut Health,
        Option<&mut HitRecovery>,
        Option<&mut Knockback>,
    )>,
) {
    let damage = upgrades.pick(Upgrade::FerulaMight, &FERULA_DAMAGE) * CHARGED_FACTOR;
    for Blow {
        origin, direction, ..
    } in ferula_blows(&mut blows, BlowKind::Charged)
    {
        let ground = origin - Vec2::new(0.0, BODY_HEIGHT);
        commands.spawn(one_shot_effect(
            SpriteAnimation::new(&clips.burst),
            ground.extend(GROUND_EFFECT_Z),
        ));
        let circle = Cone {
            origin,
            direction,
            reach: BURST_REACH,
            half_angle: PI,
        };
        for (transform, hitbox, team, mut health, mut recovery, knockback) in &mut targets {
            let position = transform.translation.truncate();
            let is_struck = circle.reaches(position, *hitbox) && !obstacles.hide(origin, position);
            if *team != Team::Enemies || health.is_dead() || !is_struck {
                continue;
            }
            inflict(&mut health, recovery.as_deref_mut(), damage);
            if let Some(mut knockback) = knockback {
                knockback.start(circle.push_direction(position) * PUSH_DISTANCE);
            }
        }
    }
}

#[cfg(test)]
mod tests;
