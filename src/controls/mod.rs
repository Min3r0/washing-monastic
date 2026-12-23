//! Contrôles : traduit le clavier, la souris et la manette en intentions de jeu.
//!
//! Les autres modules ne lisent jamais les touches directement : ils lisent
//! les ressources [`MovementIntent`], [`AimIntent`], [`FireIntent`],
//! [`SwitchWeaponIntent`], [`PrayerIntent`] et [`ConfirmIntent`]. On peut ainsi
//! changer les touches, ou ajouter un autre périphérique, sans toucher au code
//! du moine ni à celui du combat.

use bevy::prelude::*;

mod aim;
mod confirm;
mod movement;
mod prayers;
mod switch_weapon;

pub use aim::{AimIntent, FireIntent};
pub use confirm::ConfirmIntent;
pub use movement::MovementIntent;
pub use prayers::{PRAYER_SLOTS, PrayerIntent};
pub use switch_weapon::SwitchWeaponIntent;

/// Lit les périphériques à chaque image et remplit les intentions.
pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MovementIntent>()
            .init_resource::<AimIntent>()
            .init_resource::<FireIntent>()
            .init_resource::<SwitchWeaponIntent>()
            .init_resource::<PrayerIntent>()
            .init_resource::<ConfirmIntent>()
            .add_systems(
                Update,
                (
                    movement::read_movement_intent,
                    aim::read_aim_intent,
                    aim::read_fire_intent,
                    switch_weapon::read_switch_weapon_intent,
                    prayers::read_prayer_intent,
                    confirm::read_confirm_intent,
                )
                    .in_set(ControlsSet),
            );
    }
}

/// Groupe des systèmes qui lisent les contrôles.
///
/// Les systèmes qui utilisent les intentions se placent `.after(ControlsSet)`
/// pour toujours lire les valeurs de l'image en cours.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ControlsSet;
