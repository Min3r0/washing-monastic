//! Le monastère : le moine s'y prépare entre deux runs.
//!
//! Il s'y promène librement. Devant un socle il prend une arme ou l'améliore, devant un
//! lutrin il choisit une prière, et par la porte scellée il part en run. Ce
//! qu'il emporte est gardé d'une run à l'autre.
//!
//! - `stations` : les endroits où il peut faire quelque chose (logique pure) ;
//! - `choices` applique ce que le joueur demande devant eux ;
//! - `hall` dessine la salle, les socles et les lutrins ;
//! - `upgrades` vend les améliorations de l'arme du socle ;
//! - `tree_panel` montre son arbre d'amélioration ;
//! - `panel` explique à l'écran l'endroit où se trouve le moine.

use bevy::prelude::*;

use crate::combat::CombatSet;
use crate::controls::ControlsSet;
use crate::run::RunState;

mod choices;
mod hall;
mod panel;
mod stations;
mod tree_panel;
mod upgrades;

pub use panel::StationPanel;
pub use stations::{NearbyStation, Station};

/// Fait vivre le monastère.
pub struct MonasteryPlugin;

impl Plugin for MonasteryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NearbyStation>()
            .init_resource::<hall::HallLook>()
            .add_systems(
                OnEnter(RunState::Monastery),
                (
                    hall::open_hall,
                    panel::spawn_panel,
                    tree_panel::spawn_tree_panel,
                ),
            )
            .add_systems(
                Update,
                (
                    choices::find_nearby_station,
                    (
                        choices::take_weapon,
                        choices::choose_prayers,
                        choices::leave_for_a_run,
                        upgrades::buy_upgrades,
                    ),
                    (
                        hall::fade_what_is_carried,
                        hall::float_nearby_offering,
                        hall::light_nearby_station,
                        panel::describe_station,
                        tree_panel::show_nearby_tree,
                        tree_panel::light_bought_levels,
                        tree_panel::describe_branches,
                    ),
                )
                    .chain()
                    .after(ControlsSet)
                    // L'arme prise sert dès cette image.
                    .before(CombatSet::Tick)
                    .run_if(in_state(RunState::Monastery)),
            );
    }
}

#[cfg(test)]
mod tests;
