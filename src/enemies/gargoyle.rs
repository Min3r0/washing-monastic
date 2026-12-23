//! Gargouille : immobile comme une statue, elle bondit sur le moine.
//!
//! Elle ne marche jamais. Elle se ramasse, saute par-dessus les obstacles vers
//! l'endroit où se trouvait le moine, et tout tremble là où elle retombe. Un
//! cercle au sol montre où. En l'air, rien ne la touche ; une fois retombée,
//! elle met du temps à repartir : c'est le moment de frapper.

use bevy::prelude::*;

use super::body::{BodyClips, Traits, ground_ring, load_effects, play_lasting};
use super::faces_right;
use super::steering::{Awake, Surroundings};
use crate::combat::{Blast, Stunned, Team};
use crate::obstacles::Flying;
use crate::player::PLAYER_BODY_HEIGHT;
use crate::sprites::{
    Clip, ClipLoader, GROUND_EFFECT_Z, Pivot, SheetSource, SpriteAnimation, one_shot_effect,
    sheet_source,
};

/// Prépare l'apparence des gargouilles et les fait agir.
pub(super) struct GargoylePlugin;

impl Plugin for GargoylePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GargoyleAssets>()
            .add_systems(Update, (run_gargoyles, animate_gargoyles).chain());
    }
}

/// Comportement de gargouille.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Gargoyle(Pose);

/// Ce que fait une gargouille, et pour combien de secondes encore.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pose {
    /// Elle guette, posée au sol.
    Perched(f32),
    /// Elle se ramasse avant de bondir.
    Crouching(f32),
    /// Elle est en l'air, à cette vitesse en pixels par seconde.
    Leaping { velocity: Vec2, left: f32 },
}

/// Ce qui arrive à une gargouille quand elle change de pose.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Turn {
    /// Elle décolle.
    TakeOff,
    /// Elle retombe.
    Land,
}

const TRAITS: Traits = Traits {
    health: 5.0,
    faith: 20,
    coins: 3,
    radius: 22.0,
    body_height: 42.0,
    shadow_scale: 1.3,
};
/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Temps passé au sol entre deux bonds, en secondes.
const PERCH_SECONDS: f32 = 1.6;
/// Temps passé à se ramasser, en secondes.
const CROUCH_SECONDS: f32 = 0.4;
/// Durée d'un bond, en secondes, et sa longueur la plus grande, en pixels.
const LEAP_SECONDS: f32 = 0.75;
const LEAP_REACH: f32 = 360.0;
/// Le choc de l'atterrissage. Le rayon est celui du cercle dessiné au sol.
const LANDING: Blast = Blast {
    radius: 64.0,
    damage: 2.0,
};

const SHEETS: SheetSource = sheet_source!("personnages/gargouille", "gargouille.json");

/// Les animations partagées par toutes les gargouilles.
#[derive(Resource)]
pub(super) struct GargoyleAssets {
    body: BodyClips,
    crouch: Clip,
    /// Le bond : l'image elle-même monte puis redescend.
    leap: Clip,
    ring: Clip,
    shock: Clip,
}

impl FromWorld for GargoyleAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = load_effects(&mut loader);
        Self {
            body: BodyClips::new(&loader, &clips),
            crouch: clips.clip("preparation"),
            leap: clips.clip("bond"),
            ring: effects.clip("danger-gargouille"),
            shock: effects.clip("choc-gargouille"),
        }
    }
}

/// Fait apparaître une gargouille à `position`. Trop lourde pour reculer, elle
/// n'a pas de recul.
pub(super) fn spawn_gargoyle(commands: &mut Commands, assets: &GargoyleAssets, position: Vec2) {
    commands.spawn((
        Gargoyle(Pose::Perched(PERCH_SECONDS / 2.0)),
        TRAITS.body(&assets.body, position),
    ));
}

impl Pose {
    /// Sa pose après `delta_secs` secondes, si le moine est à `to_monk`
    /// d'elle, et ce qui vient de lui arriver.
    fn next(self, delta_secs: f32, to_monk: Vec2) -> (Self, Option<Turn>) {
        match self {
            Self::Perched(left) if left > delta_secs => (Self::Perched(left - delta_secs), None),
            Self::Perched(_) => (Self::Crouching(CROUCH_SECONDS), None),
            Self::Crouching(left) if left > delta_secs => {
                (Self::Crouching(left - delta_secs), None)
            }
            Self::Crouching(_) => {
                let leaping = Self::Leaping {
                    velocity: to_monk.clamp_length_max(LEAP_REACH) / LEAP_SECONDS,
                    left: LEAP_SECONDS,
                };
                (leaping, Some(Turn::TakeOff))
            }
            Self::Leaping { velocity, left } if left > delta_secs => {
                let left = left - delta_secs;
                (Self::Leaping { velocity, left }, None)
            }
            Self::Leaping { .. } => (Self::Perched(PERCH_SECONDS), Some(Turn::Land)),
        }
    }

    /// Le déplacement qu'il lui reste à faire en l'air, en `delta_secs`
    /// secondes au plus.
    fn flight(self, delta_secs: f32) -> Vec2 {
        match self {
            Self::Leaping { velocity, left } => velocity * delta_secs.min(left),
            Self::Perched(_) | Self::Crouching(_) => Vec2::ZERO,
        }
    }
}

fn run_gargoyles(
    mut commands: Commands,
    around: Surroundings,
    assets: Res<GargoyleAssets>,
    mut gargoyles: Query<(Entity, &mut Gargoyle, &mut Transform, Has<Stunned>), Awake<Gargoyle>>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    let delta = around.delta_secs();
    for (entity, mut gargoyle, mut transform, is_stunned) in &mut gargoyles {
        let is_leaping = matches!(gargoyle.0, Pose::Leaping { .. });
        if is_stunned && !is_leaping {
            gargoyle.0 = Pose::Perched(PERCH_SECONDS);
            continue;
        }
        let flight = gargoyle.0.flight(delta);
        if flight != Vec2::ZERO {
            transform.translation += flight.extend(0.0);
        }
        let position = transform.translation.truncate();
        let (pose, turn) = gargoyle.0.next(delta, monk - position);
        gargoyle.0 = pose;
        match turn {
            Some(Turn::TakeOff) => {
                // Sans camp, aucune arme ne la touche.
                commands.entity(entity).insert(Flying).remove::<Team>();
                let landing = position + pose.flight(LEAP_SECONDS);
                commands.spawn(ground_ring(&assets.ring, landing, LEAP_SECONDS));
            }
            Some(Turn::Land) => {
                commands
                    .entity(entity)
                    .insert(Team::Enemies)
                    .remove::<Flying>();
                commands.spawn((
                    LANDING,
                    Team::Enemies,
                    Transform::from_translation(position.extend(0.0)),
                ));
                let ground = position - Vec2::Y * PLAYER_BODY_HEIGHT;
                commands.spawn(one_shot_effect(
                    SpriteAnimation::new(&assets.shock),
                    ground.extend(GROUND_EFFECT_Z),
                ));
            }
            None => {}
        }
    }
}

fn animate_gargoyles(
    around: Surroundings,
    assets: Res<GargoyleAssets>,
    mut gargoyles: Query<(&Gargoyle, &Transform, &mut SpriteAnimation), Awake<Gargoyle>>,
) {
    for (gargoyle, transform, mut animation) in &mut gargoyles {
        match gargoyle.0 {
            Pose::Perched(_) => {
                if let Some(monk) = around.monk() {
                    animation.set_mirrored(faces_right(monk - transform.translation.truncate()));
                }
                animation.play(&assets.body.idle);
            }
            Pose::Crouching(_) => play_lasting(&mut animation, &assets.crouch, CROUCH_SECONDS),
            Pose::Leaping { velocity, .. } => {
                animation.set_mirrored(faces_right(velocity));
                play_lasting(&mut animation, &assets.leap, LEAP_SECONDS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La pose d'une gargouille qui vient de décoller vers `to_monk`.
    fn take_off(to_monk: Vec2) -> Pose {
        let (pose, turn) = Pose::Crouching(0.0).next(0.1, to_monk);
        assert_eq!(turn, Some(Turn::TakeOff));
        pose
    }

    #[test]
    fn lands_where_the_monk_was_whatever_the_frame_rate() {
        let monk = Vec2::new(200.0, -100.0);
        for frame in [0.016, 0.07, 0.5] {
            let mut pose = take_off(monk);
            let mut position = Vec2::ZERO;
            loop {
                position += pose.flight(frame);
                // Le moine s'est enfui : elle ne change pas de cap.
                let (next, turn) = pose.next(frame, Vec2::NEG_Y * 900.0);
                pose = next;
                if turn == Some(Turn::Land) {
                    break;
                }
            }
            assert!(position.distance(monk) < 1e-2, "{position}");
        }
    }

    #[test]
    fn does_not_leap_further_than_its_reach() {
        let pose = take_off(Vec2::X * 5000.0);
        assert!((pose.flight(LEAP_SECONDS).length() - LEAP_REACH).abs() < 1e-2);
    }
}
