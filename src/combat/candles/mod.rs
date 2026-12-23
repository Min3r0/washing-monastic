//! Cierges : le moine les pose au sol, et leur flamme tire toute seule sur
//! l'ennemi le plus proche.
//!
//! Il ne peut en laisser brûler que quelques-uns : en poser un de trop éteint
//! le plus ancien. Un cierge finit aussi par fondre. Un obstacle haut cache les
//! ennemis à sa flamme. Le rythme de la pose est dans [`swing`](super::swing).

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::swing::{Blow, SwingTiming};
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, Hitbox, ImpactClip, Projectile, Team, Upgrade,
    WEAPON_EFFECTS, WeaponUpgrades,
};
use crate::obstacles::Obstacles;
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, DepthSorted, PROJECTILE_Z, Pivot, SpriteAnimation, one_shot_effect,
};

/// Fait poser, brûler et s'éteindre les cierges.
pub(super) struct CandlesPlugin;

impl Plugin for CandlesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CandleClips>()
            .init_resource::<Obstacles>()
            .add_systems(
                Update,
                (
                    (burn_candles, shoot_flames).chain().in_set(CombatSet::Tick),
                    place_candles.in_set(CombatSet::ResolveHits),
                    snuff_extra_candles.in_set(CombatSet::Cleanup),
                ),
            );
    }
}

/// Le rythme de la pose : celui de l'animation du moine.
pub(super) const TIMING: SwingTiming = SwingTiming {
    windup: 0.25,
    charge: None,
    follow_through: [0.44, 0.44],
};
/// Nombre de cierges qui peuvent brûler en même temps, à chaque niveau.
pub(super) const MAX_CANDLES: Levels<usize> = [3, 4, 5, 6];
/// Temps entre deux flammes d'un cierge, en secondes, à chaque niveau.
pub(super) const FLAME_INTERVAL: Levels<f32> = [0.9, 0.75, 0.6, 0.45];
/// Temps avant la première flammèche : celui de l'allumage.
const LIGHTING_SECONDS: f32 = 0.4;
/// Temps que met un cierge à fondre, en secondes.
const BURNING_SECONDS: f32 = 15.0;
/// Distance au centre du moine où il pose le cierge, en pixels.
const PLACE_DISTANCE: f32 = 34.0;
/// Rayon du pied d'un cierge, en pixels : il garde le cierge sur le sol.
const CANDLE_RADIUS: f32 = 12.0;
/// Un cierge voit les ennemis jusqu'à cette distance, en pixels.
const FLAME_RANGE: f32 = 320.0;
/// Vitesse d'une flamme, en pixels par seconde.
const FLAME_SPEED: f32 = 520.0;
/// Durée de vol d'une flamme, en secondes : un peu plus que sa portée.
const FLAME_LIFETIME: f32 = 0.8;
/// Points de vie retirés par une flamme.
const FLAME_DAMAGE: f32 = 1.0;
/// Rayon de la hitbox d'une flamme.
const FLAME_RADIUS: f32 = 8.0;
/// Hauteur du milieu d'un cierge au-dessus de son pied, en pixels : la même
/// que celle des personnages, pour que ses flammes volent à leur hauteur.
const BODY_HEIGHT: f32 = 45.0;
/// Le pixel du cierge posé à cette hauteur : son pied est en (36, 82).
const CANDLE_PIVOT: Vec2 = Vec2::new(36.0, 82.0 - BODY_HEIGHT);

/// Un cierge posé au sol.
///
/// Il n'a pas de [`Team`] : les tirs des ennemis le traversent.
#[derive(Component, Debug)]
#[require(RunScoped)]
struct Candle {
    /// Temps depuis lequel il brûle, en secondes.
    age: f32,
    /// Temps restant avant sa prochaine flamme, en secondes.
    until_next_flame: f32,
}

/// Les cierges et leurs flammes, chargés une seule fois.
#[derive(Resource)]
struct CandleClips {
    lighting: Clip,
    burning: Clip,
    shooting: Clip,
    dying: Clip,
    flame: Clip,
    impact: Clip,
}

impl FromWorld for CandleClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        let candle = |name| clips.clip(name).with_pivot(CANDLE_PIVOT);
        Self {
            lighting: candle("cierge-pose"),
            burning: candle("cierge-boucle"),
            shooting: candle("cierge-tir"),
            dying: candle("cierge-extinction"),
            flame: clips.clip("cierge-flamme"),
            impact: clips.clip("impact-flamme"),
        }
    }
}

/// Pose un cierge à chaque geste du moine.
fn place_candles(mut commands: Commands, clips: Res<CandleClips>, mut blows: MessageReader<Blow>) {
    for blow in blows
        .read()
        .filter(|blow| blow.weapon == EquippedWeapon::Candles)
    {
        let position = blow.origin + blow.direction * PLACE_DISTANCE;
        commands.spawn((
            Candle {
                age: 0.0,
                until_next_flame: LIGHTING_SECONDS,
            },
            // Posé contre un mur, il est ramené sur le sol comme les corps.
            Hitbox {
                radius: CANDLE_RADIUS,
            },
            SpriteAnimation::new(&clips.lighting),
            DepthSorted {
                body_height: BODY_HEIGHT,
            },
            Transform::from_translation(position.extend(0.0)),
        ));
    }
}

/// Fait fondre les cierges, et éteint ceux qui ont fini de brûler ou que le
/// moine a laissés pour une autre arme.
fn burn_candles(
    mut commands: Commands,
    time: Res<Time>,
    weapon: Res<EquippedWeapon>,
    clips: Res<CandleClips>,
    mut candles: Query<(Entity, &mut Candle, &mut SpriteAnimation, &Transform)>,
) {
    for (entity, mut candle, mut animation, transform) in &mut candles {
        candle.age += time.delta_secs();
        if candle.age >= BURNING_SECONDS || *weapon != EquippedWeapon::Candles {
            snuff(&mut commands, &clips, entity, transform);
        } else if animation.is_finished() {
            animation.play(&clips.burning);
        }
    }
}

/// Éteint les cierges les plus anciens quand il y en a trop.
fn snuff_extra_candles(
    mut commands: Commands,
    clips: Res<CandleClips>,
    upgrades: Res<WeaponUpgrades>,
    candles: Query<(Entity, &Candle, &Transform)>,
) {
    let max = upgrades.pick(Upgrade::CandleCount, &MAX_CANDLES);
    let mut lit: Vec<_> = candles.iter().collect();
    lit.sort_by(|(_, a, _), (_, b, _)| a.age.total_cmp(&b.age));
    for (entity, _, transform) in lit.into_iter().skip(max) {
        snuff(&mut commands, &clips, entity, transform);
    }
}

/// Retire un cierge et montre sa flamme qui meurt.
fn snuff(commands: &mut Commands, clips: &CandleClips, candle: Entity, transform: &Transform) {
    commands.entity(candle).despawn();
    commands.spawn(one_shot_effect(
        SpriteAnimation::new(&clips.dying),
        transform.translation,
    ));
}

/// Fait tirer chaque cierge sur l'ennemi le plus proche qu'il voit.
fn shoot_flames(
    mut commands: Commands,
    clock: AttackClock,
    clips: Res<CandleClips>,
    obstacles: Res<Obstacles>,
    upgrades: Res<WeaponUpgrades>,
    mut candles: Query<(&mut Candle, &mut SpriteAnimation, &Transform)>,
    enemies: Query<(&Transform, &Team, &Health), Without<Candle>>,
) {
    let interval = upgrades.pick(Upgrade::CandleFlame, &FLAME_INTERVAL);
    for (mut candle, mut animation, transform) in &mut candles {
        candle.until_next_flame = (candle.until_next_flame - clock.delta_secs()).max(0.0);
        if candle.until_next_flame > 0.0 {
            continue;
        }
        let origin = transform.translation.truncate();
        let nearest = enemies
            .iter()
            .filter(|(_, team, health)| **team == Team::Enemies && !health.is_dead())
            .map(|(enemy, ..)| enemy.translation.truncate())
            .filter(|enemy| origin.distance(*enemy) <= FLAME_RANGE)
            .filter(|enemy| !obstacles.hide(origin, *enemy))
            .min_by(|a, b| origin.distance(*a).total_cmp(&origin.distance(*b)));
        let Some(target) = nearest else {
            continue;
        };
        candle.until_next_flame = interval;
        animation.restart(&clips.shooting);
        let direction = (target - origin).normalize_or(Vec2::X);
        commands.spawn((
            Projectile {
                velocity: direction * FLAME_SPEED,
                remaining_lifetime: FLAME_LIFETIME,
                damage: FLAME_DAMAGE,
            },
            Team::Monk,
            Hitbox {
                radius: FLAME_RADIUS,
            },
            SpriteAnimation::new(&clips.flame),
            ImpactClip(clips.impact.clone()),
            // L'image de la flamme pointe vers la droite : on la tourne.
            Transform::from_translation(origin.extend(PROJECTILE_Z))
                .with_rotation(Quat::from_rotation_z(direction.to_angle())),
        ));
    }
}

#[cfg(test)]
mod tests;
