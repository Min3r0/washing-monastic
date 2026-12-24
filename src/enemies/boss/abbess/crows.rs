//! Les corbeaux de l'Abbesse : ils se rangent autour d'elle, regardent le
//! moine, puis fondent sur lui l'un après l'autre.

use bevy::prelude::*;

use super::AbbessAssets;
use crate::combat::{Hitbox, ImpactClip, Projectile, Team};
use crate::enemies::boss::routine::Phase;
use crate::enemies::steering::Surroundings;
use crate::sprites::{PROJECTILE_Z, SpriteAnimation};

/// Nombre de corbeaux, calme puis énervée.
const COUNT: (u16, u16) = (3, 5);
/// Distance entre un corbeau posé et l'Abbesse, et angle entre deux corbeaux.
const PERCH_DISTANCE: f32 = 95.0;
const PERCH_ANGLE: f32 = 0.62;
/// Temps avant le premier départ, puis entre deux départs, en secondes.
const FIRST_DELAY: f32 = 0.6;
const INTERVAL: f32 = 0.3;
/// Vitesse d'un corbeau qui fond sur le moine, en pixels par seconde.
const DIVE_SPEED: f32 = 460.0;
/// Durée de vie d'un corbeau, attente comprise, en secondes.
const LIFETIME: f32 = 6.0;
/// Points de vie retirés au moine par un corbeau.
const DAMAGE: f32 = 1.0;
/// Rayon de la hitbox d'un corbeau.
const RADIUS: f32 = 13.0;

/// Un corbeau qui attend de s'élancer.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Crow {
    /// Temps restant avant de s'élancer, en secondes.
    wait: f32,
}

/// Range les corbeaux en arc de cercle devant l'Abbesse, côté moine.
pub(super) fn call_crows(
    commands: &mut Commands,
    assets: &AbbessAssets,
    origin: Vec2,
    monk: Vec2,
    phase: Phase,
) {
    let aim = (monk - origin).try_normalize().unwrap_or(Vec2::NEG_Y);
    let count = phase.pick(COUNT.0, COUNT.1);
    for index in 0..count {
        let rank = f32::from(index);
        let angle = PERCH_ANGLE * (rank - f32::from(count - 1) / 2.0);
        let perch = origin + Vec2::from_angle(angle).rotate(aim) * PERCH_DISTANCE;
        commands.spawn((
            Crow {
                wait: FIRST_DELAY + INTERVAL * rank,
            },
            Projectile {
                velocity: Vec2::ZERO,
                remaining_lifetime: LIFETIME,
                damage: DAMAGE,
            },
            Team::Enemies,
            Hitbox { radius: RADIUS },
            SpriteAnimation::new(&assets.crow),
            ImpactClip(assets.feather_impact.clone()),
            Transform::from_translation(perch.extend(PROJECTILE_Z))
                .with_rotation(Quat::from_rotation_z(aim.to_angle())),
        ));
    }
}

/// Tourne les corbeaux vers le moine, et lance ceux dont c'est le tour.
pub(super) fn launch_crows(
    mut commands: Commands,
    around: Surroundings,
    mut crows: Query<(Entity, &mut Crow, &mut Projectile, &mut Transform, &Team), IsCrow>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (entity, mut crow, mut projectile, mut transform, team) in &mut crows {
        if *team != Team::Enemies {
            // Renvoyé par le missel : il suit désormais sa nouvelle route.
            commands.entity(entity).remove::<Crow>();
            continue;
        }
        let aim = (monk - transform.translation.truncate())
            .try_normalize()
            .unwrap_or(Vec2::NEG_Y);
        transform.rotation = Quat::from_rotation_z(aim.to_angle());
        crow.wait -= around.delta_secs();
        if crow.wait <= 0.0 {
            projectile.velocity = aim * DIVE_SPEED;
            commands.entity(entity).remove::<Crow>();
        }
    }
}

type IsCrow = (With<Crow>, Without<crate::player::Player>);
