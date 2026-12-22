//! Salves du boss : des maléfices en éventail vers le moine, ou en cercle
//! tout autour de lui.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::BossAssets;
use super::brain::{Attack, Phase};
use crate::combat::{Hitbox, ImpactClip, Projectile, Team};
use crate::sprites::{PROJECTILE_Z, SpriteAnimation};

/// Vitesse d'un maléfice du boss, en pixels par seconde.
const CURSE_SPEED: f32 = 280.0;
/// Durée de vol d'un maléfice, en secondes : assez pour traverser la salle.
const CURSE_LIFETIME: f32 = 4.0;
/// Points de vie retirés au moine par un maléfice.
const CURSE_DAMAGE: f32 = 1.0;
/// Rayon de la hitbox d'un maléfice du boss.
const CURSE_RADIUS: f32 = 9.0;
/// Les maléfices partent du bord du boss.
const CURSE_SPAWN_OFFSET: f32 = 50.0;

/// Nombre de maléfices et ouverture de l'éventail (en radians), par phase.
const CALM_FAN: (u16, f32) = (5, 0.9);
const ENRAGED_FAN: (u16, f32) = (7, 1.2);
/// Nombre de maléfices du cercle, par phase.
const CALM_RING: u16 = 12;
const ENRAGED_RING: u16 = 18;

/// Tire la salve `attack` depuis `origin`, en visant `target` pour l'éventail.
pub(super) fn fire_volley(
    commands: &mut Commands,
    assets: &BossAssets,
    attack: Attack,
    phase: Phase,
    origin: Vec2,
    target: Vec2,
) {
    let directions = match (attack, phase) {
        (Attack::Fan, Phase::Calm) => fan_directions(target - origin, CALM_FAN.0, CALM_FAN.1),
        (Attack::Fan, Phase::Enraged) => {
            fan_directions(target - origin, ENRAGED_FAN.0, ENRAGED_FAN.1)
        }
        (Attack::Ring, Phase::Calm) => ring_directions(CALM_RING),
        (Attack::Ring, Phase::Enraged) => ring_directions(ENRAGED_RING),
        (Attack::Charge, _) => Vec::new(),
    };
    for direction in directions {
        commands.spawn((
            Projectile {
                velocity: direction * CURSE_SPEED,
                remaining_lifetime: CURSE_LIFETIME,
                damage: CURSE_DAMAGE,
            },
            Team::Enemies,
            Hitbox {
                radius: CURSE_RADIUS,
            },
            SpriteAnimation::new(&assets.curse),
            ImpactClip(assets.curse_impact.clone()),
            // L'image du maléfice pointe vers la droite : on la tourne vers sa cible.
            Transform::from_translation(
                (origin + direction * CURSE_SPAWN_OFFSET).extend(PROJECTILE_Z),
            )
            .with_rotation(Quat::from_rotation_z(direction.to_angle())),
        ));
    }
}

/// `count` directions (longueur 1) réparties sur un angle `spread`, centrées
/// sur `aim`. Si `aim` est nul (moine pile sur le boss), on vise vers le bas.
fn fan_directions(aim: Vec2, count: u16, spread: f32) -> Vec<Vec2> {
    let center = aim.try_normalize().unwrap_or(Vec2::NEG_Y);
    if count <= 1 {
        return vec![center];
    }
    let step = spread / f32::from(count - 1);
    (0..count)
        .map(|index| {
            let angle = -spread / 2.0 + step * f32::from(index);
            Vec2::from_angle(angle).rotate(center)
        })
        .collect()
}

/// `count` directions (longueur 1) régulièrement réparties sur un tour complet.
fn ring_directions(count: u16) -> Vec<Vec2> {
    (0..count)
        .map(|index| Vec2::from_angle(TAU * f32::from(index) / f32::from(count)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        a.distance(b) < 1e-4
    }

    #[test]
    fn fan_is_centered_on_the_monk() {
        let directions = fan_directions(Vec2::new(10.0, 0.0), 5, 1.0);
        assert_eq!(directions.len(), 5);
        assert!(close(directions[2], Vec2::X));
        // Symétrique de part et d'autre de la visée.
        assert!((directions[0].y + directions[4].y).abs() < 1e-4);
    }

    #[test]
    fn fan_spans_the_requested_angle() {
        let directions = fan_directions(Vec2::Y, 3, 1.0);
        assert!((directions[0].angle_to(directions[2]).abs() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn ring_covers_every_side() {
        let directions = ring_directions(4);
        for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            assert!(directions.iter().any(|d| close(*d, side)));
        }
    }

    #[test]
    fn all_directions_have_length_one() {
        let fan = fan_directions(Vec2::new(3.0, -4.0), 7, 1.2);
        for direction in fan.into_iter().chain(ring_directions(18)) {
            assert!((direction.length() - 1.0).abs() < 1e-4);
        }
    }
}
