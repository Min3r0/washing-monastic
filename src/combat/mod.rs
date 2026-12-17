//! Combat : armes du moine et projectiles.
//!
//! Pour le MVP, une seule arme : les hosties, lancées vers la visée.

use bevy::prelude::*;

mod hosts;
mod projectile;

pub use hosts::HostLauncher;
pub use projectile::Projectile;

/// Gère le tir des armes et la vie des projectiles.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((hosts::HostsPlugin, projectile::ProjectilePlugin));
    }
}
