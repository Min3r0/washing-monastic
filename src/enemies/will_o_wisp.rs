//! Feu follet : une âme perdue qui flotte vers le moine et explose.
//!
//! Il passe au-dessus des obstacles en ondulant. Tout près du moine, il
//! s'arrête et s'embrase : un cercle au sol montre jusqu'où il va exploser.
//! Éteint avant, il n'explose pas et rapporte sa récompense ; s'il explose, il
//! ne laisse rien.

use bevy::prelude::*;

use super::body::{BodyClips, Traits, carried_ring, load_effects, play_lasting};
use super::faces_right;
use super::steering::{Awake, Surroundings};
use crate::combat::{Blast, Incensed, Knockback, Stunned, Team};
use crate::obstacles::Flying;
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, Pivot, SheetSource, SpriteAnimation, one_shot_effect, sheet_source,
};

/// Prépare l'apparence des feux follets et les fait agir.
pub(super) struct WillOWispPlugin;

impl Plugin for WillOWispPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WillOWispAssets>()
            .add_systems(Update, (run_wisps, animate_wisps).chain());
    }
}

/// Comportement de feu follet.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct WillOWisp {
    /// Temps avant l'explosion, en secondes, s'il s'est embrasé.
    fuse: Option<f32>,
    /// Temps passé à flotter, en secondes : il décide de l'ondulation.
    age: f32,
}

const TRAITS: Traits = Traits {
    health: 2.0,
    faith: 10,
    coins: 2,
    radius: 15.0,
    body_height: 45.0,
    shadow_scale: 0.6,
};
/// Hauteur du centre du corps au-dessus du sol, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Vitesse, en pixels par seconde (le moine va à 300).
const SPEED: f32 = 150.0;
/// Angle le plus grand de l'ondulation, en radians, et sa rapidité.
const SWAY_ANGLE: f32 = 0.6;
const SWAY_RATE: f32 = 3.0;
/// Il s'embrase à cette distance du moine.
const IGNITE_DISTANCE: f32 = 60.0;
/// Temps entre l'embrasement et l'explosion, en secondes.
const FUSE_SECONDS: f32 = 0.7;
/// L'explosion. Le rayon est celui du cercle dessiné au sol.
const EXPLOSION: Blast = Blast {
    radius: 88.0,
    damage: 2.0,
};

const SHEETS: SheetSource = sheet_source!("personnages/feu-follet", "feu-follet.json");

/// Les animations partagées par tous les feux follets.
#[derive(Resource)]
pub(super) struct WillOWispAssets {
    body: BodyClips,
    burn: Clip,
    ring: Clip,
    explosion: Clip,
}

impl FromWorld for WillOWispAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = load_effects(&mut loader);
        Self {
            body: BodyClips::new(&loader, &clips),
            burn: clips.clip("embrasement"),
            ring: effects.clip("danger-feu-follet"),
            explosion: effects.clip("explosion-feu-follet"),
        }
    }
}

/// Fait apparaître un feu follet à `position`.
pub(super) fn spawn_will_o_wisp(commands: &mut Commands, assets: &WillOWispAssets, position: Vec2) {
    commands.spawn((
        WillOWisp {
            fuse: None,
            age: 0.0,
        },
        Flying,
        Knockback::default(),
        TRAITS.body(&assets.body, position),
    ));
}

/// Fait flotter les feux follets, puis les embrase et les fait exploser.
fn run_wisps(
    mut commands: Commands,
    around: Surroundings,
    assets: Res<WillOWispAssets>,
    mut wisps: Query<
        (
            Entity,
            &mut WillOWisp,
            &mut Transform,
            Has<Incensed>,
            Has<Stunned>,
        ),
        Awake<WillOWisp>,
    >,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (entity, mut wisp, mut transform, is_incensed, is_stunned) in &mut wisps {
        if is_stunned {
            // Sonné, il s'apaise.
            wisp.fuse = None;
            continue;
        }
        let position = transform.translation.truncate();
        if let Some(fuse) = wisp.fuse {
            let left = fuse - around.delta_secs();
            wisp.fuse = Some(left);
            if left <= 0.0 {
                explode(&mut commands, &assets, position);
                commands.entity(entity).despawn();
            }
        } else if position.distance(monk) <= IGNITE_DISTANCE {
            wisp.fuse = Some(FUSE_SECONDS);
            commands
                .entity(entity)
                .with_child(carried_ring(&assets.ring, FUSE_SECONDS));
        } else {
            wisp.age += around.delta_secs();
            let sway = Vec2::from_angle((wisp.age * SWAY_RATE).sin() * SWAY_ANGLE);
            let step = (monk - position).clamp_length_max(around.stride(SPEED, is_incensed));
            transform.translation += sway.rotate(step).extend(0.0);
        }
    }
}

fn explode(commands: &mut Commands, assets: &WillOWispAssets, position: Vec2) {
    commands.spawn((
        EXPLOSION,
        Team::Enemies,
        Transform::from_translation(position.extend(0.0)),
    ));
    commands.spawn(one_shot_effect(
        SpriteAnimation::new(&assets.explosion),
        position.extend(EFFECT_Z),
    ));
}

fn animate_wisps(
    around: Surroundings,
    assets: Res<WillOWispAssets>,
    mut wisps: Query<(&WillOWisp, &Transform, &mut SpriteAnimation), Awake<WillOWisp>>,
) {
    for (wisp, transform, mut animation) in &mut wisps {
        if let Some(monk) = around.monk() {
            animation.set_mirrored(faces_right(monk - transform.translation.truncate()));
        }
        if wisp.fuse.is_some() {
            play_lasting(&mut animation, &assets.burn, FUSE_SECONDS);
        } else {
            animation.play(&assets.body.idle);
        }
    }
}
