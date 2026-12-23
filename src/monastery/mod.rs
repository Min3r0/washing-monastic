//! Le monastère : le moine s'y prépare entre deux runs.
//!
//! Il s'y promène librement. Devant un socle il prend une arme ou l'améliore,
//! devant un lutrin il choisit une prière, devant une herse il allume les
//! cierges d'une pénitence pour une run plus dure, devant un autel il renforce
//! une stat, et par la porte scellée il part en run. Ce
//! qu'il emporte est gardé d'une run à l'autre.
//!
//! - `stations` : les endroits où il peut faire quelque chose (logique pure) ;
//! - `choices` applique ce que le joueur demande devant eux ;
//! - `hall` dessine la salle, les socles, les lutrins et les autels ;
//! - `upgrades` vend les améliorations de l'arme du socle ;
//! - `tree_panel` montre son arbre d'amélioration ;
//! - `candles` dessine les herses des pénitences et leurs cierges ;
//! - `gauge` montre le niveau de difficulté ;
//! - `panel` explique à l'écran l'endroit où se trouve le moine.

use bevy::prelude::*;

use crate::combat::CombatSet;
use crate::controls::{ControlsSet, InputDevice};
use crate::penances::Penances;
use crate::ranks::{Career, MonkStats};
use crate::run::RunState;

mod candles;
mod choices;
mod gauge;
mod hall;
mod panel;
mod stations;
mod tree_panel;
mod upgrades;

pub use gauge::DifficultyGauge;
pub use panel::StationPanel;
pub use stations::{NearbyStation, Station};

/// Fait vivre le monastère.
pub struct MonasteryPlugin;

impl Plugin for MonasteryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NearbyStation>()
            .init_resource::<Penances>()
            .init_resource::<Career>()
            .init_resource::<MonkStats>()
            .init_resource::<InputDevice>()
            .init_resource::<hall::HallLook>()
            .init_resource::<candles::CandleLook>()
            .add_systems(
                OnEnter(RunState::Monastery),
                (
                    hall::open_hall,
                    candles::spawn_racks,
                    gauge::spawn_gauge,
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
                        choices::choose_penances,
                        choices::train_stats,
                        choices::leave_for_a_run,
                        upgrades::buy_upgrades,
                    ),
                    (
                        hall::fade_what_is_carried,
                        hall::float_nearby_offering,
                        hall::light_nearby_station,
                        candles::light_candles,
                        gauge::show_level,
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
