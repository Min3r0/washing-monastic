//! Étourdissement : un ennemi sonné ne bouge plus et n'attaque plus pendant un
//! court instant.
//!
//! Ce sont les ennemis eux-mêmes qui s'arrêtent, en regardant s'ils portent un
//! [`Stunned`]. Le boss, trop fort, n'est jamais étourdi.

use bevy::prelude::*;

use super::CombatSet;

/// Fait reprendre leurs esprits aux ennemis étourdis.
pub(super) struct StunPlugin;

impl Plugin for StunPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, wake_stunned_enemies.in_set(CombatSet::Tick));
    }
}

/// Un ennemi étourdi.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Stunned {
    /// Temps restant avant qu'il reprenne ses esprits, en secondes.
    remaining: f32,
}

impl Stunned {
    /// Étourdi pendant `seconds` secondes.
    pub(crate) fn lasting(seconds: f32) -> Self {
        Self { remaining: seconds }
    }
}

fn wake_stunned_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut enemies: Query<(Entity, &mut Stunned)>,
) {
    for (entity, mut stunned) in &mut enemies {
        stunned.remaining -= time.delta_secs();
        if stunned.remaining <= 0.0 {
            commands.entity(entity).remove::<Stunned>();
        }
    }
}
