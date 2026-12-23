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

use crate::combat::Health;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::player::Player;
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, DepthSorted, EFFECTS, GROUND_EFFECT_Z, Pivot, SpriteAnimation, body_shadow,
    one_shot_effect,
};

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
        app.init_resource::<ArrivalSeal>()
            .init_resource::<Obstacles>()
            .init_resource::<Penances>()
            .add_plugins((
                boss::BossPlugin,
                charger::ChargerPlugin,
                shooter::ShooterPlugin,
            ))
            .add_systems(Update, (finish_emerging, toughen_new_enemies));
    }
}

/// Marqueur commun à tous les ennemis.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct Enemy;

/// Un ennemi qui sort de terre : il ne bouge pas et n'attaque pas encore.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Emerging {
    /// Temps restant avant qu'il se mette en marche, en secondes.
    remaining: f32,
}

/// Le sceau qui brille au sol là où un ennemi va apparaître.
#[derive(Resource)]
struct ArrivalSeal(Clip);

impl FromWorld for ArrivalSeal {
    fn from_world(world: &mut World) -> Self {
        let effects = ClipLoader::new(world).load(EFFECTS, Pivot::Center);
        Self(effects.clip("sceau-arrivee"))
    }
}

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

impl EnemyKind {
    /// Hauteur du centre du corps au-dessus des pieds, en pixels.
    fn body_height(self) -> f32 {
        match self {
            Self::Charger => charger::BODY_HEIGHT,
            Self::Shooter => shooter::BODY_HEIGHT,
            Self::Boss => boss::BODY_HEIGHT,
        }
    }
}

/// Apparence de tous les ennemis, pour les faire apparaître depuis un
/// système d'un autre module.
#[derive(SystemParam)]
pub struct EnemyAssets<'w> {
    charger: Res<'w, ChargerAssets>,
    shooter: Res<'w, ShooterAssets>,
    boss: Res<'w, BossAssets>,
    seal: Res<'w, ArrivalSeal>,
}

impl EnemyAssets<'_> {
    /// Fait briller un sceau au sol, pendant `seconds` secondes, là où un
    /// ennemi de type `kind` va apparaître : le joueur sait où ne pas rester.
    pub fn announce(&self, commands: &mut Commands, kind: EnemyKind, position: Vec2, seconds: f32) {
        let ground = position - Vec2::new(0.0, kind.body_height());
        commands.spawn(one_shot_effect(
            SpriteAnimation::new(&self.seal.0).lasting(seconds),
            ground.extend(GROUND_EFFECT_Z),
        ));
    }

    /// Fait apparaître un ennemi de type `kind` à `position`.
    pub fn spawn(&self, commands: &mut Commands, kind: EnemyKind, position: Vec2) {
        match kind {
            EnemyKind::Charger => spawn_charger(commands, &self.charger, position),
            EnemyKind::Shooter => spawn_shooter(commands, &self.shooter, position),
            EnemyKind::Boss => spawn_boss(commands, &self.boss, position),
        }
    }
}

/// Ce que tous les ennemis ont en commun à l'écran : ils sortent de terre,
/// ont une ombre et sont rangés en profondeur.
fn emerging_body(
    arrival: &Clip,
    shadow: &Handle<Image>,
    position: Vec2,
    body_height: f32,
    shadow_scale: f32,
) -> impl Bundle {
    (
        Emerging {
            remaining: arrival.duration(),
        },
        SpriteAnimation::new(arrival),
        DepthSorted { body_height },
        Transform::from_translation(position.extend(0.0)),
        children![body_shadow(shadow.clone(), body_height, shadow_scale)],
    )
}

/// Laisse agir les ennemis qui ont fini de sortir de terre.
fn finish_emerging(
    mut commands: Commands,
    time: Res<Time>,
    mut enemies: Query<(Entity, &mut Emerging)>,
) {
    for (entity, mut emerging) in &mut enemies {
        emerging.remaining -= time.delta_secs();
        if emerging.remaining <= 0.0 {
            commands.entity(entity).remove::<Emerging>();
        }
    }
}

/// Donne aux ennemis qui arrivent la vie en plus due aux pénitences, y
/// compris à ceux que le boss appelle.
fn toughen_new_enemies(
    penances: Res<Penances>,
    mut newcomers: Query<&mut Health, (With<Enemy>, Added<Health>)>,
) {
    for mut health in &mut newcomers {
        health.toughen(penances.enemy_health_factor());
    }
}

/// Les ennemis sont dessinés tournés vers la gauche : faut-il retourner
/// l'image pour regarder dans la direction `towards` ?
fn faces_right(towards: Vec2) -> bool {
    towards.x > 0.0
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
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::penances::Penance;
    use crate::sprites::init_sprite_assets;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_plugins(EnemiesPlugin);
        app.update();
        app
    }

    fn spawn_one_of_each(mut commands: Commands, assets: EnemyAssets) {
        assets.spawn(&mut commands, EnemyKind::Charger, Vec2::new(100.0, 0.0));
        assets.spawn(&mut commands, EnemyKind::Shooter, Vec2::new(-100.0, 0.0));
        assets.spawn(&mut commands, EnemyKind::Boss, Vec2::new(0.0, 300.0));
    }

    #[test]
    fn spawns_the_requested_enemies() {
        let mut app = test_app();
        app.world_mut()
            .run_system_once(spawn_one_of_each)
            .expect("l'apparence des ennemis est prête dès le départ");

        let world = app.world_mut();
        assert_eq!(world.query::<&Enemy>().iter(world).count(), 3);
        assert_eq!(world.query::<&charger::Charger>().iter(world).count(), 1);
        assert_eq!(world.query::<&shooter::Shooter>().iter(world).count(), 1);
        assert_eq!(world.query::<&Boss>().iter(world).count(), 1);
    }

    fn total_health(app: &mut App) -> f32 {
        let world = app.world_mut();
        let mut enemies = world.query_filtered::<&Health, With<Enemy>>();
        enemies.iter(world).map(Health::max).sum()
    }

    #[test]
    fn endurance_toughens_enemies_once() {
        let mut penances = Penances::default();
        penances.light(Penance::Endurance);
        let mut app = test_app();
        app.insert_resource(penances);
        app.world_mut()
            .run_system_once(spawn_one_of_each)
            .expect("l'apparence des ennemis est prête dès le départ");
        let usual = total_health(&mut app);

        app.update();
        app.update();

        let expected = usual * penances.enemy_health_factor();
        assert!((total_health(&mut app) - expected).abs() < 1e-3);
    }

    #[test]
    fn enemies_wait_until_they_are_out_of_the_ground() {
        let mut app = test_app();
        app.world_mut()
            .run_system_once(spawn_one_of_each)
            .expect("l'apparence des ennemis est prête dès le départ");
        let count_emerging = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&Emerging>().iter(world).count()
        };
        assert_eq!(count_emerging(&mut app), 3);

        for _ in 0..20 {
            app.update();
        }

        assert_eq!(count_emerging(&mut app), 0);
    }
}
