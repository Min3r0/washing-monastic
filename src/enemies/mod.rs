//! Ennemis du MVP : le fonceur, le tireur et le boss de l'étage.
//!
//! Chaque type a son module (apparence, comportement). Tous partagent le
//! marqueur [`Enemy`], le camp [`Team::Enemies`](crate::combat::Team) et des
//! points de vie : les hosties du moine les blessent et les tuent.
//!
//! Ce module ne décide pas où ni quand les ennemis apparaissent : ce sont
//! les salles du donjon qui les appellent avec [`EnemyAssets::spawn`].

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::player::Player;
use crate::run::RunScoped;

mod boss;
mod charger;
mod shooter;

pub use boss::{Boss, BossHealthBar, BossHealthBarFill};
use boss::{BossAssets, spawn_boss};
use charger::{ChargerAssets, spawn_charger};
use shooter::{ShooterAssets, spawn_shooter};

/// Fait apparaître les ennemis et les fait agir.
pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            boss::BossPlugin,
            charger::ChargerPlugin,
            shooter::ShooterPlugin,
        ));
    }
}

/// Marqueur commun à tous les ennemis.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct Enemy;

/// Les types d'ennemis du MVP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    /// Court droit sur le moine.
    Charger,
    /// Garde ses distances et lance des malédictions.
    Shooter,
    /// Le boss de l'étage, seul dans sa grande salle.
    Boss,
}

/// Apparence de tous les ennemis, pour les faire apparaître depuis un
/// système d'un autre module.
#[derive(SystemParam)]
pub struct EnemyAssets<'w> {
    charger: Option<Res<'w, ChargerAssets>>,
    shooter: Option<Res<'w, ShooterAssets>>,
    boss: Option<Res<'w, BossAssets>>,
}

impl EnemyAssets<'_> {
    /// Vrai quand l'apparence des ennemis est prête (elle est créée au
    /// tout premier instant du jeu).
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.charger.is_some() && self.shooter.is_some() && self.boss.is_some()
    }

    /// Fait apparaître un ennemi de type `kind` à `position`.
    ///
    /// Ne fait rien si l'apparence n'est pas prête : vérifier [`Self::is_ready`] avant.
    pub fn spawn(&self, commands: &mut Commands, kind: EnemyKind, position: Vec2) {
        let spawned = match kind {
            EnemyKind::Charger => self
                .charger
                .as_ref()
                .map(|assets| spawn_charger(commands, assets, position)),
            EnemyKind::Shooter => self
                .shooter
                .as_ref()
                .map(|assets| spawn_shooter(commands, assets, position)),
            EnemyKind::Boss => self
                .boss
                .as_ref()
                .map(|assets| spawn_boss(commands, assets, position)),
        };
        if spawned.is_none() {
            warn!("Apparence des ennemis pas encore prête : {kind:?} ignoré");
        }
    }
}

/// Position du moine, s'il est en jeu.
fn player_position(players: &Query<&Transform, (With<Player>, Without<Enemy>)>) -> Option<Vec2> {
    players
        .single()
        .ok()
        .map(|transform| transform.translation.truncate())
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .add_plugins(EnemiesPlugin);
        app.update();
        app
    }

    fn spawn_one_of_each(mut commands: Commands, assets: EnemyAssets) -> bool {
        assets.spawn(&mut commands, EnemyKind::Charger, Vec2::new(100.0, 0.0));
        assets.spawn(&mut commands, EnemyKind::Shooter, Vec2::new(-100.0, 0.0));
        assets.spawn(&mut commands, EnemyKind::Boss, Vec2::new(0.0, 300.0));
        assets.is_ready()
    }

    #[test]
    fn spawns_the_requested_enemies() {
        let mut app = test_app();
        let ready = app.world_mut().run_system_once(spawn_one_of_each);
        assert!(matches!(ready, Ok(true)));

        let world = app.world_mut();
        assert_eq!(world.query::<&Enemy>().iter(world).count(), 3);
        assert_eq!(world.query::<&charger::Charger>().iter(world).count(), 1);
        assert_eq!(world.query::<&shooter::Shooter>().iter(world).count(), 1);
        assert_eq!(world.query::<&Boss>().iter(world).count(), 1);
    }
}
