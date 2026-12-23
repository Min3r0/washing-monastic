//! Diablotin : petit, rapide et fragile, il arrive en bande.
//!
//! Il court vers le moine en zigzag, donne un coup de griffe, puis s'enfuit
//! avant de revenir. Seul il ne fait pas peur ; à trois, il en arrive toujours
//! un pendant qu'on s'occupe des autres.

use bevy::prelude::*;

use super::body::{BodyClips, Traits, play_lasting};
use super::faces_right;
use super::steering::{Awake, Surroundings, retreat_from};
use crate::combat::{ContactDamage, Incensed, Knockback, Stunned};
use crate::sprites::{Clip, ClipLoader, Pivot, SheetSource, SpriteAnimation, sheet_source};

/// Prépare l'apparence des diablotins et les fait agir.
pub(super) struct ImpPlugin;

impl Plugin for ImpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ImpAssets>()
            .add_systems(Update, (run_imps, animate_imps).chain());
    }
}

/// Comportement de diablotin.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Imp {
    mood: Mood,
    /// Temps passé à courir, en secondes : il décide du zigzag.
    age: f32,
}

/// Ce que fait un diablotin.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Mood {
    /// Il court vers le moine.
    Rushing,
    /// Il griffe, encore pour ce nombre de secondes.
    Clawing(f32),
    /// Il s'enfuit, encore pour ce nombre de secondes.
    Fleeing(f32),
}

const TRAITS: Traits = Traits {
    health: 1.0,
    faith: 4,
    coins: 1,
    radius: 13.0,
    body_height: 30.0,
    shadow_scale: 0.6,
};
/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Vitesse, en pixels par seconde (le moine va à 300).
const SPEED: f32 = 240.0;
/// Points de vie retirés au moine par un coup de griffe.
const CLAW_DAMAGE: f32 = 1.0;
/// Il griffe à cette distance du centre du moine.
const CLAW_DISTANCE: f32 = 33.0;
/// Durée du coup de griffe, puis de la fuite, en secondes.
const CLAW_SECONDS: f32 = 0.25;
const FLEE_SECONDS: f32 = 0.9;
/// À plus de cette distance du moine, il zigzague ; plus près, il fonce.
const WEAVE_DISTANCE: f32 = 90.0;
/// Angle le plus grand du zigzag, en radians, et sa rapidité.
const WEAVE_ANGLE: f32 = 0.8;
const WEAVE_RATE: f32 = 6.0;

const SHEETS: SheetSource = sheet_source!("personnages/diablotin", "diablotin.json");

/// Les animations partagées par tous les diablotins.
#[derive(Resource)]
pub(super) struct ImpAssets {
    body: BodyClips,
    run: Clip,
    claw: Clip,
}

impl FromWorld for ImpAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        Self {
            body: BodyClips::new(&loader, &clips),
            run: clips.clip("course"),
            claw: clips.clip("attaque"),
        }
    }
}

/// Fait apparaître un diablotin à `position`.
pub(super) fn spawn_imp(commands: &mut Commands, assets: &ImpAssets, position: Vec2) {
    commands.spawn((
        Imp {
            mood: Mood::Rushing,
            // Selon sa place, pour qu'une bande ne zigzague pas d'un seul pas.
            age: position.x.abs() % 1.0 + position.y.abs() / 50.0 % 1.0,
        },
        Knockback::default(),
        ContactDamage {
            damage: CLAW_DAMAGE,
        },
        TRAITS.body(&assets.body, position),
    ));
}

impl Mood {
    /// Son humeur après `delta_secs` secondes, à `distance` pixels du moine.
    fn next(self, delta_secs: f32, distance: f32) -> Self {
        match self {
            Self::Rushing if distance <= CLAW_DISTANCE => Self::Clawing(CLAW_SECONDS),
            Self::Clawing(left) if left > delta_secs => Self::Clawing(left - delta_secs),
            Self::Clawing(_) => Self::Fleeing(FLEE_SECONDS),
            Self::Fleeing(left) if left > delta_secs => Self::Fleeing(left - delta_secs),
            Self::Rushing | Self::Fleeing(_) => Self::Rushing,
        }
    }
}

/// Le pas `step` dévié par le zigzag, à `distance` pixels du moine.
fn weave(step: Vec2, age: f32, distance: f32) -> Vec2 {
    if distance <= WEAVE_DISTANCE {
        return step;
    }
    Vec2::from_angle((age * WEAVE_RATE).sin() * WEAVE_ANGLE).rotate(step)
}

fn run_imps(
    around: Surroundings,
    mut imps: Query<(&mut Imp, &mut Transform, Has<Incensed>), (Awake<Imp>, Without<Stunned>)>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (mut imp, mut transform, is_incensed) in &mut imps {
        let position = transform.translation.truncate();
        let distance = position.distance(monk);
        imp.age += around.delta_secs();
        imp.mood = imp.mood.next(around.delta_secs(), distance);
        let goal = match imp.mood {
            Mood::Rushing => monk,
            Mood::Clawing(_) => continue,
            Mood::Fleeing(_) => retreat_from(position, monk),
        };
        let stride = around.stride(SPEED, is_incensed);
        let step = around.step_towards(position, goal, TRAITS.radius, stride);
        transform.translation += weave(step, imp.age, distance).extend(0.0);
    }
}

fn animate_imps(
    around: Surroundings,
    assets: Res<ImpAssets>,
    mut imps: Query<(&Imp, &Transform, Has<Stunned>, &mut SpriteAnimation), Awake<Imp>>,
) {
    for (imp, transform, is_stunned, mut animation) in &mut imps {
        let Some(monk) = around.monk().filter(|_| !is_stunned) else {
            animation.play(&assets.body.idle);
            continue;
        };
        let to_monk = monk - transform.translation.truncate();
        match imp.mood {
            Mood::Clawing(_) => play_lasting(&mut animation, &assets.claw, CLAW_SECONDS),
            Mood::Rushing | Mood::Fleeing(_) => animation.play(&assets.run),
        }
        // Il tourne le dos au moine quand il s'enfuit.
        let is_fleeing = matches!(imp.mood, Mood::Fleeing(_));
        animation.set_mirrored(faces_right(to_monk) != is_fleeing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claws_then_flees_then_comes_back() {
        let far = CLAW_DISTANCE + 100.0;
        let clawing = Mood::Rushing.next(0.1, CLAW_DISTANCE);
        assert_eq!(clawing, Mood::Clawing(CLAW_SECONDS));
        let fleeing = clawing.next(CLAW_SECONDS, CLAW_DISTANCE);
        assert_eq!(fleeing, Mood::Fleeing(FLEE_SECONDS));
        assert_eq!(fleeing.next(FLEE_SECONDS, far), Mood::Rushing);
        assert_eq!(Mood::Rushing.next(0.1, far), Mood::Rushing);
    }

    #[test]
    fn weaves_from_afar_and_goes_straight_up_close() {
        let step = Vec2::X * 4.0;
        let quarter = std::f32::consts::FRAC_PI_2 / WEAVE_RATE;
        let woven = weave(step, quarter, WEAVE_DISTANCE + 1.0);
        assert!((woven.angle_to(step).abs() - WEAVE_ANGLE).abs() < 1e-4);
        assert!((woven.length() - step.length()).abs() < 1e-4);
        assert_eq!(weave(step, quarter, WEAVE_DISTANCE), step);
    }
}
