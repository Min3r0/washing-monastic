//! Apparence du moine : quelle animation jouer, et de quel côté le tourner.
//!
//! On le voit de face quand il va vers le bas ou sur les côtés, de dos quand
//! il va vers le haut. Quand il lance des hosties ou la patène, qu'il lève
//! l'ostensoir, qu'il arrose avec le goupillon ou qu'il frappe avec la crosse, il
//! regarde où il vise ; quand il fait tourner l'encensoir, il regarde où il va.

use bevy::prelude::*;

use super::Player;
use super::clips::MonkClips;
use super::gesture::{Gesture, Weapons};
use super::pose::{Facing, Orders, Pose, living_pose};
use crate::combat::{AttackSpeed, EquippedWeapon, Health, HitRecovery};
use crate::controls::{AimIntent, MovementIntent};
use crate::sprites::{Clip, DepthSorted, EFFECT_Z, PlaysWhilePaused, SpriteAnimation};

/// Ce que le moine est en train de faire, et vers où il regarde.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct MonkLook {
    pub(super) weapon: EquippedWeapon,
    pub(super) pose: Pose,
    pub(super) facing: Facing,
    /// Son arme vole : il a les mains vides.
    pub(super) empty_handed: bool,
}

/// Choisit l'animation du moine selon ce qu'il fait.
pub(super) fn animate_monk(
    mut commands: Commands,
    clips: Res<MonkClips>,
    weapon: Res<EquippedWeapon>,
    attack_speed: Res<AttackSpeed>,
    movement: Res<MovementIntent>,
    aim: Res<AimIntent>,
    mut monks: Query<
        (
            Entity,
            &mut Transform,
            &Health,
            &HitRecovery,
            Weapons,
            &mut MonkLook,
            &mut SpriteAnimation,
        ),
        With<Player>,
    >,
) {
    let clips = clips.with(*weapon);
    for (entity, mut transform, health, recovery, mut weapons, mut look, mut animation) in
        &mut monks
    {
        let gesture = weapons.gesture(*weapon);
        let wincing = recovery
            .since_hit()
            .is_some_and(|elapsed| elapsed < clips.wince_seconds());
        let reaction = if wincing {
            Some(Pose::Hurt)
        } else if clips.is_arriving(&animation) {
            Some(Pose::Arriving)
        } else {
            None
        };
        let orders = Orders {
            action: gesture.map(Gesture::action),
            walking: movement.0 != Vec2::ZERO,
        };
        let pose = if health.is_dead() {
            Pose::Falling
        } else {
            living_pose(orders, reaction)
        };
        let direction = match (pose, *weapon) {
            (Pose::Falling | Pose::Arriving, _) => Vec2::ZERO,
            (
                Pose::Attacking { .. },
                EquippedWeapon::Hosts | EquippedWeapon::Paten | EquippedWeapon::Aspergillum,
            )
            | (Pose::Attacking { .. } | Pose::Charging { .. }, EquippedWeapon::Crosier)
            | (
                Pose::Raising { .. } | Pose::Attacking { .. } | Pose::Lowering { .. },
                EquippedWeapon::Monstrance,
            ) => aim
                .direction_from(transform.translation.truncate())
                .unwrap_or(Vec2::ZERO),
            _ => movement.0,
        };
        let wanted = MonkLook {
            weapon: *weapon,
            pose,
            facing: look.facing.towards(direction),
            empty_handed: weapons.is_empty_handed(),
        };
        if wanted == *look {
            continue;
        }
        let clip = clips.for_look(wanted);
        if wanted.continues(*look) {
            continue_gesture(&mut animation, clip);
        } else if let Some(gesture) = gesture.filter(|_| pose.is_gesture()) {
            animation.play_from(clip, gesture.progress(clip));
        } else {
            animation.restart(clip);
        }
        // Ses gestes d'attaque suivent la vitesse de son arme.
        animation.set_speed(if pose.is_gesture() {
            attack_speed.0
        } else {
            1.0
        });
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
        weapons.censer.face(wanted.facing.right, wanted.facing.back);
        weapons
            .monstrance
            .face(wanted.facing.right, wanted.facing.back);
        *look = wanted;
    }
}

impl MonkLook {
    /// Vrai si le moine poursuit le même geste que dans `before` : il s'est
    /// retourné, ou il s'est mis à marcher en attaquant.
    fn continues(self, before: Self) -> bool {
        let same_gesture = matches!(
            (before.pose, self.pose),
            (Pose::Attacking { .. }, Pose::Attacking { .. })
                | (Pose::Charging { .. }, Pose::Charging { .. })
                | (Pose::Raising { .. }, Pose::Raising { .. })
                | (Pose::Lowering { .. }, Pose::Lowering { .. })
                | (Pose::Catching { .. }, Pose::Catching { .. })
        );
        self.weapon == before.weapon && (same_gesture || self.pose == before.pose)
    }
}

/// Passe à `clip` sans revenir au début du mouvement.
fn continue_gesture(animation: &mut SpriteAnimation, clip: &Clip) {
    let elapsed = animation.elapsed();
    animation.play_from(clip, elapsed);
}
