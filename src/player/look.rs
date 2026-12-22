//! Apparence du moine : quelle animation jouer, et de quel côté le tourner.
//!
//! On le voit de face quand il va vers le bas ou sur les côtés, de dos quand
//! il va vers le haut. Quand il lance des hosties, il regarde où il vise.

use bevy::prelude::*;

use super::Player;
use super::pose::{Facing, Orders, Pose, living_pose};
use crate::combat::{Health, HitRecovery, HostLauncher};
use crate::controls::{AimIntent, MovementIntent};
use crate::sprites::{
    Clip, ClipLoader, ClipSet, DepthSorted, EFFECT_Z, Pivot, PlaysWhilePaused, SHADOW_IMAGE,
    SheetSource, SpriteAnimation, sheet_source,
};

const SHEETS: SheetSource = sheet_source!("personnages/moine/hosties", "moine-hosties.json");

/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = 45.0;
/// L'image des animations de lancer où l'hostie quitte la main.
const RELEASE_FRAME: usize = 2;

/// Une animation vue de face et la même vue de dos.
struct TwoSided {
    front: Clip,
    back: Clip,
}

impl TwoSided {
    fn new(clips: &ClipSet, name: &str) -> Self {
        Self {
            front: clips.clip(name),
            back: clips.clip(&format!("{name}-dos")),
        }
    }

    fn facing(&self, facing: Facing) -> &Clip {
        if facing.back { &self.back } else { &self.front }
    }
}

/// Toutes les animations du moine armé de ses hosties.
#[derive(Resource)]
pub(super) struct MonkClips {
    pub(super) arrival: Clip,
    pub(super) shadow: Handle<Image>,
    fall: Clip,
    idle: TwoSided,
    walk: TwoSided,
    throw: TwoSided,
    walk_and_throw: TwoSided,
    hurt: TwoSided,
}

impl FromWorld for MonkClips {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        Self {
            arrival: clips.clip("apparition"),
            shadow: loader.image(SHADOW_IMAGE),
            fall: clips.clip("mort"),
            idle: TwoSided::new(&clips, "idle"),
            walk: TwoSided::new(&clips, "marche"),
            throw: TwoSided::new(&clips, "rafale"),
            walk_and_throw: TwoSided::new(&clips, "marche-rafale"),
            hurt: TwoSided::new(&clips, "degats"),
        }
    }
}

/// Ce que le moine est en train de faire, et vers où il regarde.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct MonkLook {
    pose: Pose,
    facing: Facing,
}
/// Choisit l'animation du moine selon ce qu'il fait.
pub(super) fn animate_monk(
    mut commands: Commands,
    clips: Res<MonkClips>,
    movement: Res<MovementIntent>,
    aim: Res<AimIntent>,
    mut monks: Query<
        (
            Entity,
            &mut Transform,
            &Health,
            &HitRecovery,
            &HostLauncher,
            &mut MonkLook,
            &mut SpriteAnimation,
        ),
        With<Player>,
    >,
) {
    for (entity, mut transform, health, recovery, launcher, mut look, mut animation) in &mut monks {
        let next_throw_in = launcher.next_throw_in();
        let wincing = recovery
            .since_hit()
            .is_some_and(|elapsed| elapsed < clips.hurt.front.duration());
        let reaction = if wincing {
            Some(Pose::Hurt)
        } else if animation.is_busy_with(&clips.arrival) {
            Some(Pose::Arriving)
        } else {
            None
        };
        let orders = Orders {
            throwing: next_throw_in.is_some(),
            walking: movement.0 != Vec2::ZERO,
        };
        let pose = if health.is_dead() {
            Pose::Falling
        } else {
            living_pose(orders, reaction)
        };
        let direction = match pose {
            Pose::Falling | Pose::Arriving => Vec2::ZERO,
            Pose::Throwing { .. } => aim
                .direction_from(transform.translation.truncate())
                .unwrap_or(Vec2::ZERO),
            Pose::Idle | Pose::Walking | Pose::Hurt => movement.0,
        };
        let wanted = MonkLook {
            pose,
            facing: look.facing.towards(direction),
        };
        if wanted == *look {
            continue;
        }
        let clip = clips.for_look(wanted);
        match (look.pose, pose) {
            // Il se retourne, ou il se met à marcher en lançant : le geste continue.
            (Pose::Throwing { .. }, Pose::Throwing { .. }) => {
                continue_gesture(&mut animation, clip);
            }
            (before, after) if before == after => continue_gesture(&mut animation, clip),
            (_, Pose::Throwing { .. }) => {
                animation.play_from(clip, throw_progress(clip, next_throw_in.unwrap_or(0.0)));
            }
            _ => animation.restart(clip),
        }
        if pose == Pose::Falling {
            // Le jeu se fige à la mort du moine, sauf sa chute, qu'on voit
            // devant les ennemis qui l'entourent.
            commands
                .entity(entity)
                .insert(PlaysWhilePaused)
                .remove::<DepthSorted>();
            transform.translation.z = EFFECT_Z;
        }
        animation.set_mirrored(match pose {
            // Ces deux-là n'existent que de face.
            Pose::Falling | Pose::Arriving => !wanted.facing.right,
            _ => wanted.facing.is_mirrored(),
        });
        *look = wanted;
    }
}

impl MonkClips {
    fn for_look(&self, look: MonkLook) -> &Clip {
        match look.pose {
            Pose::Arriving => &self.arrival,
            Pose::Falling => &self.fall,
            Pose::Idle => self.idle.facing(look.facing),
            Pose::Walking => self.walk.facing(look.facing),
            Pose::Throwing { walking: false } => self.throw.facing(look.facing),
            Pose::Throwing { walking: true } => self.walk_and_throw.facing(look.facing),
            Pose::Hurt => self.hurt.facing(look.facing),
        }
    }
}

/// Passe à `clip` sans revenir au début du mouvement.
fn continue_gesture(animation: &mut SpriteAnimation, clip: &Clip) {
    let elapsed = animation.elapsed();
    animation.play_from(clip, elapsed);
}

/// Où commencer l'animation de lancer, en secondes, pour que la prochaine
/// hostie (dans `next_throw_in` secondes) parte quand la main se tend.
fn throw_progress(clip: &Clip, next_throw_in: f32) -> f32 {
    let duration = clip.duration();
    if duration <= 0.0 {
        return 0.0;
    }
    (clip.start_of(RELEASE_FRAME) - next_throw_in).rem_euclid(duration)
}
