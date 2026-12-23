//! Les grades et les stats du moine : ce qui le rend plus fort de run en run.
//!
//! Chaque monstre vaincu et chaque run jouée font avancer sa carrière. Quand
//! il monte en grade, il reçoit des points, qu'il répartit entre ses cinq
//! stats au monastère. Il peut les reprendre et les replacer à volonté.
//!
//! - `career` : les grades, et ce qu'il faut pour y monter (logique pure) ;
//! - `stats` : les cinq stats et ce qu'elles changent (logique pure) ;
//! - `luck` : les tirages au sort de la stat « Grâce » ;
//! - `display` : le grade à l'écran, au monastère.
//!
//! La vie, la foi, les prières et les deniers lisent eux-mêmes les stats dont
//! ils ont besoin. Ici, on applique celles qui changent les coups.

use bevy::prelude::*;

use crate::combat::{AttackSpeed, CombatSet, Health};
use crate::enemies::Enemy;
use crate::run::RunState;

mod career;
mod display;
mod luck;
mod stats;

pub use career::{Career, Rank};
pub use display::{PromotionBanner, RankPanel};
pub use luck::Luck;
pub use stats::{MAX_LEVEL, MonkStats, Stat};

/// Fait avancer la carrière du moine et applique ses stats au combat.
pub struct RanksPlugin;

impl Plugin for RanksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Career>()
            .init_resource::<MonkStats>()
            .init_resource::<Luck>()
            .init_resource::<AttackSpeed>()
            .add_plugins(display::DisplayPlugin)
            .add_systems(OnExit(RunState::Playing), count_run)
            .add_systems(
                Update,
                (
                    (
                        set_attack_speed.run_if(resource_changed::<MonkStats>),
                        prepare_blows,
                    )
                        .in_set(CombatSet::Tick),
                    count_defeated_monsters
                        // Entre les coups et le retrait des morts : on voit
                        // encore qui tombe, et une seule fois.
                        .after(CombatSet::ResolveHits)
                        .before(CombatSet::Cleanup),
                ),
            );
    }
}

fn count_run(mut career: ResMut<Career>) {
    career.finish_run();
}

fn count_defeated_monsters(
    mut career: ResMut<Career>,
    monsters: Query<&Health, (With<Enemy>, Changed<Health>)>,
) {
    for _ in monsters.iter().filter(|health| health.is_dead()) {
        career.defeat_monster();
    }
}

fn set_attack_speed(stats: Res<MonkStats>, mut speed: ResMut<AttackSpeed>) {
    speed.0 = stats.attack_speed();
}

/// Règle la force des coups que chaque ennemi recevra à cette image, et tire
/// au sort s'ils seront critiques.
///
/// Un nouveau tirage à chaque image donne à chaque coup la même chance, sans
/// que les armes aient à s'en occuper.
fn prepare_blows(
    stats: Res<MonkStats>,
    mut luck: ResMut<Luck>,
    mut enemies: Query<&mut Health, With<Enemy>>,
) {
    for mut health in &mut enemies {
        let critical = luck.smiles(stats.critical_chance());
        // Sans le signaler à Bevy : une vie « changée » veut dire « blessée ».
        health
            .bypass_change_detection()
            .face_blows(stats.might(), critical);
    }
}

#[cfg(test)]
mod tests;
