//! Minicarte : le plan de l'étage, révélé salle par salle.
//!
//! - une salle où le moine est entré est dessinée en entier, avec son état
//!   (souillée, purifiée, salle du boss) ;
//! - ses voisines apparaissent en sombre : on sait qu'elles sont là, sans
//!   savoir ce qu'elles cachent ;
//! - le reste de l'étage reste invisible.
//!
//! - `plan` décide de ce qui est révélé et de l'échelle (logique pure) ;
//! - `display` dessine la minicarte en haut à droite de l'écran ;
//! - `icons` y pose les icônes.

use bevy::prelude::*;

use crate::dungeon::CurrentFloor;
use crate::player::Player;

mod display;
mod icons;
mod plan;

pub use display::Minimap;

/// Affiche la minicarte de l'étage en cours et la révèle au fil de l'exploration.
pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ExploredRooms>()
            .init_resource::<icons::MinimapImages>()
            .add_systems(
                Update,
                (
                    display::spawn_minimap.run_if(resource_exists_and_changed::<CurrentFloor>),
                    explore_current_room,
                    (
                        display::update_minimap_rooms,
                        icons::update_minimap_icons,
                        display::update_minimap_corridors,
                        display::move_minimap_marker,
                    ),
                )
                    .chain()
                    .run_if(resource_exists::<CurrentFloor>),
            );
    }
}

/// Les salles de l'étage où le moine est déjà entré, par index de salle.
///
/// Remise à zéro à chaque nouvel étage.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct ExploredRooms(pub Vec<bool>);

/// Marque comme explorée la salle où se trouve le moine.
fn explore_current_room(
    floor: Res<CurrentFloor>,
    players: Query<&Transform, With<Player>>,
    mut explored: ResMut<ExploredRooms>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let Some(index) = plan::room_at(&floor.0, player.translation.truncate()) else {
        return;
    };
    // On ne touche à la ressource que si elle change vraiment.
    if explored.0.get(index) == Some(&false) {
        explored.0[index] = true;
    }
}

#[cfg(test)]
mod tests;
