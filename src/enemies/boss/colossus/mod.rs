//! Le Colosse des ossuaires : un géant d'os et de pierres tombales.
//!
//! Lent et très résistant, il vient au contact et frappe le sol. Chaque coup
//! est annoncé par un cercle, et il enchaîne toujours les mêmes :
//!
//! 1. **frappe** : ses deux poings s'abattent, tout autour de lui ;
//! 2. **pics** : des os jaillissent du sol, en ligne vers le moine ;
//! 3. **pluie** : des crânes en feu tombent sur le moine et autour de lui.
//!
//! À mi-vie, il s'embrase : il marche et frappe plus vite, sa frappe projette
//! des os, et il y a plus de pics et plus de crânes.

use bevy::prelude::*;

use super::hazard::hazard;
use super::routine::{Attack, Phase, Routine, Step, ring_directions};
use super::{Boss, has_lost_half};
use crate::combat::{Blast, ContactDamage, Health, Hitbox, ImpactClip, Projectile, Team};
use crate::enemies::body::{Traits, carried_ring};
use crate::enemies::steering::{Awake, Surroundings};
use crate::player::PLAYER_BODY_HEIGHT;
use crate::sprites::{GROUND_EFFECT_Z, PROJECTILE_Z, SpriteAnimation, one_shot_effect};

mod look;
mod pattern;

pub(super) use look::ColossusAssets;

/// Prépare l'apparence du Colosse et le fait agir.
pub(super) struct ColossusPlugin;

impl Plugin for ColossusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ColossusAssets>().add_systems(
            Update,
            (
                enrage_colossi,
                run_colossi,
                walk_colossi,
                look::animate_colossi,
            )
                .chain(),
        );
    }
}

/// Le Colosse et l'enchaînement de ses attaques.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(super) struct Colossus {
    routine: Routine<Blow>,
    /// Vers où partiront les pics, choisi quand il lève le poing.
    aim: Vec2,
}

/// Les attaques du Colosse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Blow {
    /// Les deux poings au sol.
    Slam,
    /// Des os jaillissent en ligne vers le moine.
    Spikes,
    /// Des crânes tombent autour du moine.
    Skulls,
}

impl Attack for Blow {
    const CYCLE: &'static [Self] = &[Self::Slam, Self::Spikes, Self::Skulls];

    fn preparation(self, phase: Phase) -> f32 {
        match self {
            Self::Slam => phase.pick(1.0, 0.75),
            Self::Spikes => phase.pick(0.6, 0.45),
            Self::Skulls => phase.pick(0.5, 0.4),
        }
    }

    fn strike(self, _: Phase) -> f32 {
        match self {
            Self::Slam => 0.8,
            Self::Spikes => 0.6,
            Self::Skulls => 0.55,
        }
    }

    fn rest(phase: Phase) -> f32 {
        phase.pick(1.5, 0.9)
    }
}

/// Nom affiché au-dessus de sa barre de vie.
const BOSS_NAME: &str = "Le Colosse des ossuaires";
const TRAITS: Traits = Traits {
    health: 60.0,
    faith: 50,
    coins: 20,
    radius: 48.0,
    body_height: 78.0,
    shadow_scale: 2.6,
};
/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Points de vie retirés au moine au contact.
const CONTACT_DAMAGE: f32 = 1.0;
/// Vitesse, en pixels par seconde (le moine va à 300), calme puis embrasé.
const SPEED: (f32, f32) = (90.0, 130.0);
/// Il s'arrête à cette distance du moine.
const STOP_DISTANCE: f32 = 90.0;
/// La frappe des deux poings. Le rayon est celui du cercle dessiné au sol.
const SLAM: Blast = Blast {
    radius: 150.0,
    damage: 2.0,
};
/// Un pic d'os. Le rayon est celui du cercle dessiné au sol.
const SPIKE: Blast = Blast {
    radius: 40.0,
    damage: 1.0,
};
/// Un crâne qui tombe. Le rayon est celui du cercle dessiné au sol.
const SKULL: Blast = Blast {
    radius: 56.0,
    damage: 1.0,
};
/// Temps que met un crâne à traverser l'image avant de toucher le sol.
const SKULL_FALL_SECONDS: f32 = 0.36;
/// Les os projetés par la frappe quand il est embrasé.
const SHARD_COUNT: u16 = 12;
const SHARD_SPEED: f32 = 260.0;
const SHARD_LIFETIME: f32 = 4.0;
const SHARD_DAMAGE: f32 = 1.0;
const SHARD_RADIUS: f32 = 10.0;

/// Fait apparaître le Colosse à `position`.
pub(super) fn spawn_colossus(commands: &mut Commands, assets: &ColossusAssets, position: Vec2) {
    commands.spawn((
        Boss { name: BOSS_NAME },
        Colossus::default(),
        ContactDamage {
            damage: CONTACT_DAMAGE,
        },
        TRAITS.body(&assets.body, position),
    ));
}

fn enrage_colossi(
    mut commands: Commands,
    assets: Res<ColossusAssets>,
    mut colossi: Query<(Entity, &mut Colossus, &Health), Awake<Colossus>>,
) {
    for (entity, mut colossus, health) in &mut colossi {
        if has_lost_half(health) && colossus.routine.enrage(assets.roar_seconds()) {
            info!("Le Colosse s'embrase !");
            commands.entity(entity).with_child(assets.enraged_aura());
        }
    }
}

/// Fait avancer la routine du Colosse et exécute ses attaques.
fn run_colossi(
    mut commands: Commands,
    around: Surroundings,
    assets: Res<ColossusAssets>,
    mut colossi: Query<(Entity, &mut Colossus, &Transform), Awake<Colossus>>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (entity, mut colossus, transform) in &mut colossi {
        let position = transform.translation.truncate();
        let started = colossus.routine.tick(around.delta_secs());
        let phase = colossus.routine.phase();
        match started {
            Some(Step::Preparing(Blow::Slam)) => {
                let ring = carried_ring(&assets.slam_ring, Blow::Slam.preparation(phase));
                commands.entity(entity).with_child(ring);
            }
            Some(Step::Preparing(Blow::Spikes)) => {
                colossus.aim = (monk - position).try_normalize().unwrap_or(Vec2::NEG_Y);
            }
            Some(Step::Striking(Blow::Slam)) => slam(&mut commands, &assets, position, phase),
            Some(Step::Striking(Blow::Spikes)) => {
                for (spot, seconds) in pattern::spikes(position, colossus.aim, phase) {
                    let clip = (&assets.spike, 0.0);
                    commands.spawn(hazard((SPIKE, spot), seconds, &assets.spike_ring, clip));
                }
            }
            Some(Step::Striking(Blow::Skulls)) => {
                for (spot, seconds) in pattern::skulls(monk, phase) {
                    let clip = (&assets.skull, SKULL_FALL_SECONDS);
                    commands.spawn(hazard((SKULL, spot), seconds, &assets.skull_ring, clip));
                }
            }
            Some(Step::Preparing(Blow::Skulls) | Step::Resting | Step::Roaring) | None => {}
        }
    }
}

/// Ses poings touchent le sol. Embrasé, il projette aussi des os partout.
fn slam(commands: &mut Commands, assets: &ColossusAssets, position: Vec2, phase: Phase) {
    commands.spawn((
        SLAM,
        Team::Enemies,
        Transform::from_translation(position.extend(0.0)),
    ));
    let ground = position - Vec2::Y * PLAYER_BODY_HEIGHT;
    commands.spawn(one_shot_effect(
        SpriteAnimation::new(&assets.shock),
        ground.extend(GROUND_EFFECT_Z),
    ));
    if phase == Phase::Calm {
        return;
    }
    for direction in ring_directions(SHARD_COUNT) {
        commands.spawn((
            Projectile {
                velocity: direction * SHARD_SPEED,
                remaining_lifetime: SHARD_LIFETIME,
                damage: SHARD_DAMAGE,
            },
            Team::Enemies,
            Hitbox {
                radius: SHARD_RADIUS,
            },
            SpriteAnimation::new(&assets.shard),
            ImpactClip(assets.shard_impact.clone()),
            // Ils partent du bord de la frappe, qui a déjà touché l'intérieur.
            Transform::from_translation((position + direction * SLAM.radius).extend(PROJECTILE_Z)),
        ));
    }
}

/// Entre deux attaques, il marche sur le moine.
fn walk_colossi(
    around: Surroundings,
    mut colossi: Query<(&Colossus, &mut Transform), Awake<Colossus>>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (colossus, mut transform) in &mut colossi {
        let position = transform.translation.truncate();
        if colossus.is_walking(position, monk) {
            let speed = colossus.routine.phase().pick(SPEED.0, SPEED.1);
            let stride = around.stride(speed, false);
            let step = around.step_towards(position, monk, TRAITS.radius, stride);
            transform.translation += step.extend(0.0);
        }
    }
}

impl Colossus {
    fn is_walking(&self, position: Vec2, monk: Vec2) -> bool {
        self.routine.step() == Step::Resting && position.distance(monk) > STOP_DISTANCE
    }
}
