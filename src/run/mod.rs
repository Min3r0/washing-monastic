//! Déroulement du jeu : le moine se prépare au monastère, part en run, et
//! rentre au monastère quand il tombe ou quand l'étage est purifié.
//!
//! Tout ce qui appartient au lieu en cours (moine, ennemis, projectiles,
//! salles…) porte le marqueur [`RunScoped`]. Quand le moine part en run ou
//! rentre au monastère, ces entités disparaissent et chaque module fait
//! apparaître les siennes en réagissant à `OnEnter(RunState::Playing)` ou à
//! `OnEnter(RunState::Monastery)`.

use bevy::prelude::*;

use crate::controls::{ControlsSet, InputDevice};

mod game_over;
mod return_hint;

pub use game_over::GameOverScreen;
pub use return_hint::{ReturnHint, return_hint};

/// Gère l'état de la run, l'écran de fin et le retour au monastère.
pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<RunState>()
            .init_resource::<InputDevice>()
            .add_systems(OnExit(RunState::Monastery), clear_previous_place)
            .add_systems(OnExit(RunState::GameOver), clear_previous_place)
            // La run gagnée : sans passer par l'écran de fin.
            .add_systems(
                OnTransition {
                    exited: RunState::Playing,
                    entered: RunState::Monastery,
                },
                clear_previous_place,
            )
            .add_systems(Update, return_hint::write_return_hints.after(ControlsSet))
            .add_plugins(game_over::GameOverPlugin);
    }
}

/// Où en est le joueur.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RunState {
    /// Entre deux runs : le moine choisit ce qu'il emporte.
    #[default]
    Monastery,
    /// Le moine purifie un étage.
    Playing,
    /// Le moine est tombé : le jeu est figé, l'écran de fin est affiché.
    GameOver,
}

/// Marqueur des entités qui appartiennent au lieu en cours (l'étage de la run
/// ou le monastère) : elles sont retirées quand le moine en part.
///
/// Les composants comme `Player`, `Enemy` ou `Projectile` l'ajoutent
/// d'eux-mêmes (`#[require(RunScoped)]`) : impossible de l'oublier.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RunScoped;

/// Retire tout ce qui restait du lieu que le moine quitte.
fn clear_previous_place(mut commands: Commands, entities: Query<Entity, With<RunScoped>>) {
    for entity in &entities {
        // Un effet attaché au moine disparaît déjà avec lui.
        commands.entity(entity).try_despawn();
    }
}

/// Fait démarrer une app de test en pleine run, sans passer par le
/// monastère. À appeler après avoir ajouté [`RunPlugin`].
#[cfg(test)]
pub(crate) fn start_in_run(app: &mut App) {
    app.insert_state(RunState::Playing);
}

#[cfg(test)]
mod tests;
