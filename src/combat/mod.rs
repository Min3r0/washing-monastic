//! Combat : armes du moine, projectiles, points de vie et touches.
//!
//! Pour le MVP, une seule arme : les hosties, lancées vers la visée.
//! Les projectiles sont génériques : les ennemis tireurs s'en servent aussi.

use bevy::prelude::*;

mod health;
mod hits;
mod hosts;
mod projectile;

pub use health::Health;
pub use hits::{Hitbox, Team};
pub use hosts::HostLauncher;
pub use projectile::Projectile;

/// Gère le tir des armes, la vie des projectiles et les dégâts.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            hosts::HostsPlugin,
            projectile::ProjectilePlugin,
            hits::HitsPlugin,
            health::HealthPlugin,
        ));
        order_combat_sets(app);
    }
}

/// Range les étapes du combat dans l'ordre de [`CombatSet`].
fn order_combat_sets(app: &mut App) {
    app.configure_sets(
        Update,
        (
            CombatSet::MoveProjectiles,
            CombatSet::ResolveHits,
            CombatSet::Cleanup,
        )
            .chain(),
    );
}

/// Étapes du combat à chaque image, toujours dans cet ordre :
/// les projectiles avancent, on regarde ce qu'ils touchent, puis on retire
/// les projectiles finis et les entités mortes.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    /// Les projectiles avancent.
    MoveProjectiles,
    /// Les projectiles infligent leurs dégâts à ce qu'ils touchent.
    ResolveHits,
    /// Les projectiles finis et les entités sans vie disparaissent.
    Cleanup,
}
