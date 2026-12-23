//! Fossoyeur : il garde ses distances et déterre des goules.
//!
//! Il n'attaque pas lui-même : il creuse, et un fonceur sort de terre près de
//! lui. Tant qu'il est debout, la salle ne se vide pas. Il n'a que quelques
//! tombes à ouvrir ; ensuite, il attaque à coups de pelle.

use bevy::prelude::*;

use super::body::{BodyClips, Traits, play_lasting};
use super::charger::{self, ChargerAssets, spawn_charger};
use super::steering::{Awake, Surroundings, keep_distance};
use super::{ArrivalSeal, faces_right};
use crate::coins::CoinReward;
use crate::combat::{ContactDamage, Incensed, Knockback, Stunned};
use crate::faith::FaithReward;
use crate::sprites::{
    Clip, ClipLoader, GROUND_EFFECT_Z, Pivot, SheetSource, SpriteAnimation, one_shot_effect,
    sheet_source,
};

/// Prépare l'apparence des fossoyeurs et les fait agir.
pub(super) struct GravediggerPlugin;

impl Plugin for GravediggerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GravediggerAssets>().add_systems(
            Update,
            (dig_graves, walk_gravediggers, animate_gravediggers).chain(),
        );
    }
}

/// Comportement de fossoyeur.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Gravedigger {
    task: Task,
    /// Nombre de goules qu'il peut encore déterrer.
    graves_left: u8,
}

/// Ce que fait un fossoyeur.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Task {
    /// Il se déplace. Il creusera dans ce nombre de secondes, au plus tôt.
    Roaming(f32),
    /// Il creuse une tombe à cet endroit, encore pour ce nombre de secondes.
    Digging { grave: Vec2, left: f32 },
}

/// Une goule déterrée par ce fossoyeur.
#[derive(Component, Debug, Clone, Copy)]
struct RaisedBy(Entity);

const TRAITS: Traits = Traits {
    health: 3.0,
    faith: 20,
    coins: 3,
    radius: 18.0,
    body_height: 45.0,
    shadow_scale: 1.0,
};
/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Vitesse, en pixels par seconde (le moine va à 300).
const SPEED: f32 = 110.0;
/// Il reste entre ces deux distances du moine tant qu'il a des tombes à ouvrir.
const DISTANCE_RANGE: (f32, f32) = (240.0, 420.0);
/// Temps avant la première tombe, puis entre deux tombes, en secondes.
const FIRST_DIG_DELAY: f32 = 1.0;
const DIG_INTERVAL: f32 = 3.0;
/// Temps qu'il met à creuser, en secondes.
const DIG_SECONDS: f32 = 1.2;
/// Goules qu'il peut déterrer en tout, et goules debout en même temps.
const GRAVES: u8 = 4;
const MAX_GHOULS: usize = 2;
/// Distance entre lui et la tombe, du côté du moine.
const GRAVE_DISTANCE: f32 = 62.0;
/// Points de vie retirés au moine par un coup de pelle.
const SHOVEL_DAMAGE: f32 = 1.0;
/// Il s'arrête à cette distance du centre du moine : au contact.
const CONTACT_DISTANCE: f32 = 38.0;

const SHEETS: SheetSource = sheet_source!("personnages/fossoyeur", "fossoyeur.json");

/// Les animations partagées par tous les fossoyeurs.
#[derive(Resource)]
pub(super) struct GravediggerAssets {
    body: BodyClips,
    walk: Clip,
    dig: Clip,
}

impl FromWorld for GravediggerAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        Self {
            body: BodyClips::new(&loader, &clips),
            walk: clips.clip("marche"),
            dig: clips.clip("creuse"),
        }
    }
}

/// Fait apparaître un fossoyeur à `position`.
pub(super) fn spawn_gravedigger(
    commands: &mut Commands,
    assets: &GravediggerAssets,
    position: Vec2,
) {
    commands.spawn((
        Gravedigger {
            task: Task::Roaming(FIRST_DIG_DELAY),
            graves_left: GRAVES,
        },
        Knockback::default(),
        ContactDamage {
            damage: SHOVEL_DAMAGE,
        },
        TRAITS.body(&assets.body, position),
    ));
}

/// Fait creuser les fossoyeurs, et sortir les goules de leurs tombes.
fn dig_graves(
    mut commands: Commands,
    around: Surroundings,
    ghoul_assets: Res<ChargerAssets>,
    seal: Res<ArrivalSeal>,
    ghouls: Query<&RaisedBy>,
    mut diggers: Query<(Entity, &mut Gravedigger, &Transform, Has<Stunned>), Awake<Gravedigger>>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    let delta = around.delta_secs();
    for (entity, mut digger, transform, is_stunned) in &mut diggers {
        if is_stunned {
            // La tombe commencée est perdue, mais il pourra en creuser une autre.
            digger.task = Task::Roaming(DIG_INTERVAL);
            continue;
        }
        let position = transform.translation.truncate();
        digger.task = match digger.task {
            Task::Roaming(left) if left > delta => Task::Roaming(left - delta),
            Task::Roaming(_) => {
                let standing = ghouls.iter().filter(|raised| raised.0 == entity).count();
                if digger.graves_left == 0 || standing >= MAX_GHOULS {
                    continue;
                }
                let grave = around.obstacles().push_out(
                    position + (monk - position).clamp_length(GRAVE_DISTANCE, GRAVE_DISTANCE),
                    TRAITS.radius,
                );
                let ground = grave - Vec2::Y * charger::BODY_HEIGHT;
                commands.spawn(one_shot_effect(
                    SpriteAnimation::new(&seal.0).lasting(DIG_SECONDS),
                    ground.extend(GROUND_EFFECT_Z),
                ));
                Task::Digging {
                    grave,
                    left: DIG_SECONDS,
                }
            }
            Task::Digging { grave, left } if left > delta => Task::Digging {
                grave,
                left: left - delta,
            },
            Task::Digging { grave, .. } => {
                digger.graves_left -= 1;
                let ghoul = spawn_charger(&mut commands, &ghoul_assets, grave);
                // Sans récompense : le laisser creuser ne doit rien rapporter.
                commands
                    .entity(ghoul)
                    .insert(RaisedBy(entity))
                    .remove::<(FaithReward, CoinReward)>();
                Task::Roaming(DIG_INTERVAL)
            }
        };
    }
}

fn walk_gravediggers(
    around: Surroundings,
    mut diggers: Query<
        (&Gravedigger, &mut Transform, Has<Incensed>),
        (Awake<Gravedigger>, Without<Stunned>),
    >,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (digger, mut transform, is_incensed) in &mut diggers {
        let position = transform.translation.truncate();
        if let Some(goal) = digger.destination(position, monk, &around) {
            let stride = around.stride(SPEED, is_incensed);
            let step = around.step_towards(position, goal, TRAITS.radius, stride);
            transform.translation += step.extend(0.0);
        }
    }
}

impl Gravedigger {
    /// Où il veut aller : loin du moine tant qu'il a des tombes à ouvrir, puis
    /// droit sur lui. `None` s'il est bien où il est.
    fn destination(&self, position: Vec2, monk: Vec2, around: &Surroundings) -> Option<Vec2> {
        match self.task {
            Task::Digging { .. } => None,
            Task::Roaming(_) if self.graves_left > 0 => {
                keep_distance(position, monk, DISTANCE_RANGE, around.obstacles())
            }
            Task::Roaming(_) => (position.distance(monk) > CONTACT_DISTANCE).then_some(monk),
        }
    }
}

fn animate_gravediggers(
    around: Surroundings,
    assets: Res<GravediggerAssets>,
    mut diggers: Query<
        (&Gravedigger, &Transform, Has<Stunned>, &mut SpriteAnimation),
        Awake<Gravedigger>,
    >,
) {
    for (digger, transform, is_stunned, mut animation) in &mut diggers {
        let Some(monk) = around.monk().filter(|_| !is_stunned) else {
            animation.play(&assets.body.idle);
            continue;
        };
        let position = transform.translation.truncate();
        animation.set_mirrored(faces_right(monk - position));
        if matches!(digger.task, Task::Digging { .. }) {
            play_lasting(&mut animation, &assets.dig, DIG_SECONDS);
        } else if digger.destination(position, monk, &around).is_some() {
            animation.play(&assets.walk);
        } else {
            animation.play(&assets.body.idle);
        }
    }
}
