//! Déroulement d'une run : on joue jusqu'à la mort du moine, puis l'écran
//! de fin propose de recommencer.
//!
//! Tout ce qui appartient à la run en cours (moine, ennemis, projectiles,
//! salles…) porte le marqueur [`RunScoped`]. Quand le joueur relance, ces
//! entités disparaissent et chaque module refait apparaître les siennes en
//! réagissant à `OnEnter(RunState::Playing)`.

use bevy::prelude::*;

mod game_over;

pub use game_over::GameOverScreen;

/// Gère l'état de la run, l'écran de fin et la relance.
pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<RunState>()
            .add_systems(OnExit(RunState::GameOver), clear_previous_run)
            .add_plugins(game_over::GameOverPlugin);
    }
}

/// Où en est la run.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RunState {
    /// Le moine est en vie : on joue.
    #[default]
    Playing,
    /// Le moine est tombé : le jeu est figé, l'écran de fin est affiché.
    GameOver,
}

/// Marqueur des entités qui appartiennent à la run en cours : elles sont
/// retirées quand on recommence.
///
/// Les composants comme `Player`, `Enemy` ou `Projectile` l'ajoutent
/// d'eux-mêmes (`#[require(RunScoped)]`) : impossible de l'oublier.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RunScoped;

/// Retire tout ce qui restait de la run précédente, juste avant d'en relancer une.
fn clear_previous_run(mut commands: Commands, entities: Query<Entity, With<RunScoped>>) {
    for entity in &entities {
        // Un effet attaché au moine disparaît déjà avec lui.
        commands.entity(entity).try_despawn();
    }
}

#[cfg(test)]
mod tests;
