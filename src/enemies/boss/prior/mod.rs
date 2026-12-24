//! Le Prieur maudit.
//!
//! Il enchaîne trois attaques dans un ordre fixe (voir [`brain`]) : une
//! salve en éventail vers le moine, un cercle de maléfices, puis une charge
//! annoncée (il se ramasse avant de foncer). Entre deux attaques, il se
//! rapproche lentement.
//!
//! À mi-vie, il s'énerve : une aura de flammes l'entoure, il attaque plus
//! vite, tire plus de maléfices et appelle deux fonceurs à l'aide.
//!
//! - `brain` décide des attaques ;
//! - `volleys` tire les salves ;
//! - `look` choisit les animations.

use bevy::prelude::*;

use super::{Boss, has_lost_half};
use crate::coins::CoinReward;
use crate::combat::{ContactDamage, DeathClip, Health, Hitbox, HurtFlash, Team};
use crate::enemies::charger::{self, ChargerAssets, spawn_charger};
use crate::enemies::{Emerging, Enemy, emerging_body, player_position};
use crate::faith::FaithReward;
use crate::penances::Penances;
use crate::player::Player;
use crate::sprites::{GROUND_EFFECT_Z, SpriteAnimation, one_shot_effect};

mod brain;
mod look;
mod volleys;

use brain::{Action, Brain, Order};
pub(super) use look::PriorAssets;
use volleys::fire_volley;

/// Prépare l'apparence du Prieur et le fait agir.
pub(super) struct PriorPlugin;

impl Plugin for PriorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PriorAssets>().add_systems(
            Update,
            (run_brains, move_priors, enrage_priors, look::animate_priors).chain(),
        );
    }
}

/// Le Prieur et son cerveau.
#[derive(Component, Debug, Default)]
pub(super) struct Prior {
    brain: Brain,
    /// Direction de la charge, choisie au début de la préparation : le
    /// joueur qui s'écarte à temps l'esquive.
    charge_direction: Vec2,
}

/// Nom affiché au-dessus de sa barre de vie.
const BOSS_NAME: &str = "Le Prieur maudit";
/// Points de vie : une quarantaine d'hosties.
const BOSS_HEALTH: f32 = 40.0;
/// Foi gagnée par le moine à la mort du boss.
const BOSS_FAITH: u32 = 50;
/// Deniers que laisse tomber le boss.
const BOSS_COINS: u32 = 20;
/// Rayon de la hitbox du boss.
const BOSS_RADIUS: f32 = 44.0;
/// Points de vie retirés au moine au contact.
const BOSS_CONTACT_DAMAGE: f32 = 1.0;
/// Vitesse quand il se rapproche entre deux attaques (le moine va à 300).
const DRIFT_SPEED: f32 = 80.0;
/// Il ne se rapproche pas plus près que cette distance du moine.
const DRIFT_STOP_DISTANCE: f32 = 160.0;
/// Vitesse de la charge, en pixels par seconde.
const CHARGE_SPEED: f32 = 700.0;
/// Distance d'apparition des deux fonceurs appelés à mi-vie, de chaque côté.
const SUMMON_OFFSET: f32 = 110.0;

/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = 70.0;
/// Taille de l'ombre par rapport à celle du moine.
const SHADOW_SCALE: f32 = 2.0;

/// Fait apparaître le Prieur à `position`.
pub(super) fn spawn_prior(commands: &mut Commands, assets: &PriorAssets, position: Vec2) {
    commands.spawn((
        Enemy,
        Boss { name: BOSS_NAME },
        Prior::default(),
        Team::Enemies,
        Hitbox {
            radius: BOSS_RADIUS,
        },
        Health::new(BOSS_HEALTH),
        FaithReward(BOSS_FAITH),
        CoinReward(BOSS_COINS),
        ContactDamage {
            damage: BOSS_CONTACT_DAMAGE,
        },
        HurtFlash::default(),
        DeathClip(assets.death.clone()),
        emerging_body(
            &assets.arrival,
            &assets.shadow,
            position,
            BODY_HEIGHT,
            SHADOW_SCALE,
        ),
    ));
}

/// Fait réfléchir le boss et exécute ses ordres : tirer ou viser.
fn run_brains(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<PriorAssets>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut bosses: Query<(&mut Prior, &Transform), Without<Emerging>>,
) {
    let Some(target) = player_position(&players) else {
        return;
    };
    for (mut boss, transform) in &mut bosses {
        let origin = transform.translation.truncate();
        match boss.brain.tick(time.delta_secs()) {
            Some(Order::Volley(attack)) => {
                let phase = boss.brain.phase();
                fire_volley(&mut commands, &assets, attack, phase, origin, target);
            }
            Some(Order::WindUp) => {
                boss.charge_direction = (target - origin).try_normalize().unwrap_or(Vec2::NEG_Y);
            }
            // La direction a déjà été choisie pendant la préparation.
            Some(Order::Charge) | None => {}
        }
    }
}

/// Déplace le boss selon ce qu'il fait : il approche, attend ou fonce.
fn move_priors(
    time: Res<Time>,
    penances: Res<Penances>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut bosses: Query<(&Prior, &mut Transform), (Without<Player>, Without<Emerging>)>,
) {
    let target = player_position(&players);
    let delta = time.delta_secs();
    let drift_speed = DRIFT_SPEED * penances.enemy_speed_factor();
    for (boss, mut transform) in &mut bosses {
        let position = transform.translation.truncate();
        let step = match (boss.brain.action(), target) {
            (Action::Resting, Some(target)) => drift_step(position, target, drift_speed * delta),
            (Action::Charging, _) => boss.charge_direction * CHARGE_SPEED * delta,
            (Action::Resting, None) | (Action::WindingUp, _) => Vec2::ZERO,
        };
        if step != Vec2::ZERO {
            transform.translation += step.extend(0.0);
        }
    }
}

/// Pas vers `target`, sans dépasser `max_step` et sans s'approcher à moins
/// de [`DRIFT_STOP_DISTANCE`].
fn drift_step(position: Vec2, target: Vec2, max_step: f32) -> Vec2 {
    let offset = target - position;
    let room_left = (offset.length() - DRIFT_STOP_DISTANCE).max(0.0);
    offset.normalize_or_zero() * max_step.min(room_left)
}

/// Passe le boss en seconde phase à mi-vie, et appelle deux fonceurs.
fn enrage_priors(
    mut commands: Commands,
    assets: Res<PriorAssets>,
    charger_assets: Res<ChargerAssets>,
    mut bosses: Query<
        (
            Entity,
            &mut Prior,
            &Health,
            &Transform,
            &mut SpriteAnimation,
        ),
        Changed<Health>,
    >,
) {
    for (entity, mut boss, health, transform, mut animation) in &mut bosses {
        if !has_lost_half(health) || !boss.brain.enrage() {
            continue;
        }
        info!("Le boss s'énerve !");
        animation.restart(&assets.enrage);
        commands
            .entity(entity)
            .with_child(look::enraged_aura(&assets));
        let origin = transform.translation.truncate();
        for side in [Vec2::X, Vec2::NEG_X] {
            let position = origin + side * SUMMON_OFFSET;
            spawn_charger(&mut commands, &charger_assets, position);
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&assets.summoning_seal),
                (position - Vec2::new(0.0, charger::BODY_HEIGHT)).extend(GROUND_EFFECT_Z),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
