//! Fonceur (goule, possédé) : court droit sur le moine, en contournant les
//! obstacles.
//!
//! Plus lent que le moine, pour qu'on puisse le distancer en tirant. Au
//! contact, il le frappe.

use bevy::prelude::*;

use super::steering::step_up_to;
use super::{Emerging, Enemy, emerging_body, faces_right, player_position};
use crate::coins::CoinReward;
use crate::combat::{ContactDamage, DeathClip, Health, Hitbox, Incensed, Knockback, Stunned, Team};
use crate::faith::FaithReward;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::player::Player;
use crate::sprites::{
    Clip, ClipLoader, Pivot, SHADOW_IMAGE, SheetSource, SpriteAnimation, sheet_source,
};

/// Prépare l'apparence des fonceurs et les fait courir.
pub(super) struct ChargerPlugin;

impl Plugin for ChargerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ChargerAssets>()
            .add_systems(Update, (move_chargers, animate_chargers).chain());
    }
}

/// Comportement de fonceur.
#[derive(Component, Debug)]
pub struct Charger;

/// Vitesse du fonceur, en pixels par seconde (le moine va à 300).
const CHARGER_SPEED: f32 = 170.0;
/// Points de vie : trois hosties pour l'abattre.
const CHARGER_HEALTH: f32 = 3.0;
/// Foi gagnée par le moine à la mort du fonceur.
const CHARGER_FAITH: u32 = 10;
/// Deniers que laisse tomber un fonceur.
const CHARGER_COINS: u32 = 1;
/// Points de vie retirés au moine à chaque coup au contact.
const CHARGER_CONTACT_DAMAGE: f32 = 1.0;
/// Rayon de la hitbox du fonceur.
const CHARGER_RADIUS: f32 = 18.0;
/// Le fonceur s'arrête à cette distance du centre du moine : au contact,
/// sans lui passer dessus.
const CONTACT_DISTANCE: f32 = 38.0;
/// Il griffe dès qu'il est à cette distance : un peu avant le contact.
const CLAW_DISTANCE: f32 = CONTACT_DISTANCE + 6.0;
/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = 45.0;
/// Taille de l'ombre par rapport à celle du moine.
const SHADOW_SCALE: f32 = 1.0;

const SHEETS: SheetSource = sheet_source!("personnages/fonceur", "fonceur.json");

/// Les animations partagées par tous les fonceurs.
#[derive(Resource)]
pub(super) struct ChargerAssets {
    arrival: Clip,
    idle: Clip,
    run: Clip,
    claw: Clip,
    hurt: Clip,
    death: Clip,
    shadow: Handle<Image>,
}

impl FromWorld for ChargerAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        Self {
            arrival: clips.clip("apparition"),
            idle: clips.clip("idle"),
            run: clips.clip("course"),
            claw: clips.clip("attaque"),
            hurt: clips.clip("degats"),
            death: clips.clip("mort"),
            shadow: loader.image(SHADOW_IMAGE),
        }
    }
}

/// Fait apparaître un fonceur à `position`.
pub(super) fn spawn_charger(
    commands: &mut Commands,
    assets: &ChargerAssets,
    position: Vec2,
) -> Entity {
    commands
        .spawn((
            Enemy,
            Charger,
            Team::Enemies,
            Hitbox {
                radius: CHARGER_RADIUS,
            },
            Health::new(CHARGER_HEALTH),
            Knockback::default(),
            FaithReward(CHARGER_FAITH),
            CoinReward(CHARGER_COINS),
            ContactDamage {
                damage: CHARGER_CONTACT_DAMAGE,
            },
            DeathClip(assets.death.clone()),
            emerging_body(
                &assets.arrival,
                &assets.shadow,
                position,
                BODY_HEIGHT,
                SHADOW_SCALE,
            ),
        ))
        .id()
}

fn move_chargers(
    time: Res<Time>,
    obstacles: Res<Obstacles>,
    penances: Res<Penances>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut chargers: Query<
        (&mut Transform, Has<Incensed>),
        (
            With<Charger>,
            Without<Player>,
            Without<Emerging>,
            Without<Stunned>,
        ),
    >,
) {
    let Some(target) = player_position(&players) else {
        return;
    };
    let max_step = CHARGER_SPEED * penances.enemy_speed_factor() * time.delta_secs();
    for (mut transform, is_incensed) in &mut chargers {
        let max_step = max_step * Incensed::speed_factor(is_incensed);
        let position = transform.translation.truncate();
        let waypoint = obstacles.next_step_towards(position, target, CHARGER_RADIUS);
        let step = if waypoint == target {
            step_up_to(position, target, CONTACT_DISTANCE, max_step)
        } else {
            (waypoint - position).clamp_length_max(max_step)
        };
        transform.translation += step.extend(0.0);
    }
}

/// Choisit l'animation de chaque fonceur : il court, griffe au contact et
/// recule la tête quand il est blessé.
fn animate_chargers(
    assets: Res<ChargerAssets>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut chargers: Query<
        (&Transform, Ref<Health>, Has<Stunned>, &mut SpriteAnimation),
        (With<Charger>, Without<Emerging>),
    >,
) {
    let target = player_position(&players);
    for (transform, health, is_stunned, mut animation) in &mut chargers {
        if health.is_changed() && health.fraction() < 1.0 {
            animation.restart(&assets.hurt);
        }
        let Some(to_player) = target.map(|t| t - transform.translation.truncate()) else {
            animation.play(&assets.idle);
            continue;
        };
        animation.set_mirrored(faces_right(to_player));
        if animation.is_busy_with(&assets.hurt) {
            continue;
        }
        if is_stunned {
            animation.play(&assets.idle);
        } else if to_player.length() <= CLAW_DISTANCE {
            animation.repeat(&assets.claw);
        } else if !animation.is_busy_with(&assets.claw) {
            animation.play(&assets.run);
        }
    }
}
