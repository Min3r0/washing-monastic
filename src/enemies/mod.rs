//! Ennemis du MVP : le fonceur et le tireur.
//!
//! Chaque type a son module (apparence, comportement). Tous partagent le
//! marqueur [`Enemy`], le camp [`Team::Enemies`](crate::combat::Team) et des
//! points de vie : les hosties du moine les blessent et les tuent.
//!
//! En attendant les salles, une vague d'ennemis apparaît autour du moine,
//! puis une nouvelle dès que la précédente est vaincue (voir `wave`).

use bevy::prelude::*;

use crate::player::Player;

mod charger;
mod shooter;
mod wave;

/// Fait apparaître les ennemis et les fait agir.
pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            charger::ChargerPlugin,
            shooter::ShooterPlugin,
            wave::WavePlugin,
        ));
    }
}

/// Marqueur commun à tous les ennemis.
#[derive(Component, Debug)]
pub struct Enemy;

/// Position du moine, s'il est en jeu.
fn player_position(players: &Query<&Transform, (With<Player>, Without<Enemy>)>) -> Option<Vec2> {
    players
        .single()
        .ok()
        .map(|transform| transform.translation.truncate())
}
