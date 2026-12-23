//! Chapelet : il fouette un ennemi, puis rebondit de grain en grain sur ses
//! voisins.
//!
//! Le premier touché est le plus proche devant le moine ; le trajet est calculé
//! dans [`chain`]. Un obstacle haut arrête le chapelet. Le rythme des coups est
//! dans [`swing`](super::swing).

use std::f32::consts::PI;

use bevy::prelude::*;

use super::cone::Cone;
use super::recovery::inflict;
use super::swing::{Blow, SwingTiming};
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, Team, Upgrade, WEAPON_EFFECTS,
    WeaponUpgrades,
};
use crate::obstacles::Obstacles;
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, PROJECTILE_Z, Pivot, SpriteAnimation, one_shot_effect,
};

mod chain;

use chain::{Link, chain};

/// Fait claquer le chapelet et disparaître ses liens.
pub(super) struct RosaryPlugin;

impl Plugin for RosaryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RosaryClips>()
            .init_resource::<Obstacles>()
            .add_systems(
                Update,
                (
                    fade_beads.in_set(CombatSet::Tick),
                    whip_enemies.in_set(CombatSet::ResolveHits),
                ),
            );
    }
}

/// Le rythme des coups : celui de l'animation du moine.
pub(super) const TIMING: SwingTiming = SwingTiming {
    windup: 0.2,
    charge: None,
    follow_through: [0.31, 0.31],
};
/// Points de vie retirés à chaque ennemi touché, à chaque niveau.
pub(super) const ROSARY_DAMAGE: Levels<f32> = [2.0, 2.5, 3.0, 4.0];
/// Nombre d'ennemis que le chapelet peut toucher d'un coup, à chaque niveau.
pub(super) const CHAINED_ENEMIES: Levels<u8> = [3, 4, 5, 7];
/// Portée du premier coup depuis le centre du moine, en pixels.
const WHIP_REACH: f32 = 260.0;
/// Moitié de l'ouverture du cône où il cherche sa première cible, en radians
/// (30 degrés).
const WHIP_HALF_ANGLE: f32 = PI / 6.0;
/// Distance maximale entre deux ennemis pour que le chapelet rebondisse.
const JUMP_DISTANCE: f32 = 170.0;
/// Distance au centre du moine où commence le premier lien, en pixels.
const HAND_OFFSET: f32 = 28.0;
/// Temps pendant lequel on voit les liens, en secondes.
const BEADS_SECONDS: f32 = 0.22;
/// Hauteur de l'image d'un lien, en pixels.
const BEADS_HEIGHT: f32 = 24.0;

/// Des grains tendus entre deux points.
#[derive(Component, Debug)]
#[require(RunScoped)]
struct Beads {
    /// Temps restant avant qu'ils disparaissent, en secondes.
    remaining: f32,
}

/// Les grains et leur éclat, chargés une seule fois.
#[derive(Resource)]
struct RosaryClips {
    beads: Clip,
    impact: Clip,
}

impl FromWorld for RosaryClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self {
            beads: clips.clip("chapelet-lien"),
            impact: clips.clip("chapelet-impact"),
        }
    }
}

fn whip_enemies(
    mut commands: Commands,
    clips: Res<RosaryClips>,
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
    )>,
) {
    let damage = upgrades.pick(Upgrade::RosaryWeight, &ROSARY_DAMAGE);
    let max = usize::from(upgrades.pick(Upgrade::RosaryLength, &CHAINED_ENEMIES));
    for blow in blows
        .read()
        .filter(|blow| blow.weapon == EquippedWeapon::Rosary)
    {
        let enemies = targets
            .iter()
            .filter(|(_, _, _, team, health, _)| **team == Team::Enemies && !health.is_dead())
            .map(|(entity, transform, hitbox, ..)| Link {
                entity,
                position: transform.translation.truncate(),
                hitbox: *hitbox,
            })
            .collect();
        let cone = Cone {
            origin: blow.origin,
            direction: blow.direction,
            reach: WHIP_REACH,
            half_angle: WHIP_HALF_ANGLE,
        };
        let struck = chain(cone, JUMP_DISTANCE, max, enemies, |from, to| {
            !obstacles.hide(from, to)
        });
        let mut from = blow.origin + blow.direction * HAND_OFFSET;
        for link in struck {
            if let Ok((.., mut health, mut recovery)) = targets.get_mut(link.entity) {
                inflict(&mut health, recovery.as_deref_mut(), damage);
            }
            commands.spawn(beads(&clips, from, link.position));
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clips.impact),
                link.position.extend(EFFECT_Z),
            ));
            from = link.position;
        }
    }
}

/// Des grains tendus de `from` à `to`, répétés sur toute la longueur.
fn beads(clips: &RosaryClips, from: Vec2, to: Vec2) -> impl Bundle {
    let path = to - from;
    (
        Beads {
            remaining: BEADS_SECONDS,
        },
        SpriteAnimation::new(&clips.beads),
        Sprite {
            custom_size: Some(Vec2::new(path.length(), BEADS_HEIGHT)),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: false,
                stretch_value: 1.0,
            },
            ..default()
        },
        Transform::from_translation(from.midpoint(to).extend(PROJECTILE_Z))
            .with_rotation(Quat::from_rotation_z(path.to_angle())),
    )
}

fn fade_beads(mut commands: Commands, time: Res<Time>, mut beads: Query<(Entity, &mut Beads)>) {
    for (entity, mut beads) in &mut beads {
        beads.remaining -= time.delta_secs();
        if beads.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests;
