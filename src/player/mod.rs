//! Le moine joué : apparition, déplacement, vie et mort. Il peut
//! lancer des hosties, faire tourner un encensoir, lancer une patène ou
//! arroser avec un goupillon. L'ostensoir, qu'il peut brandir, le ralentit.
//!
//! Il apparaît au monastère, puis au début de chaque run. Les ennemis le blessent ; après
//! chaque coup, il a un court répit (il clignote). Quand sa vie tombe à
//! zéro, la run se termine.

use bevy::prelude::*;

use crate::combat::{
    AspergillumSwing, AttackSpeed, CenserSwing, CombatSet, EquippedWeapon, Health, HitRecovery,
    Hitbox, HostLauncher, KeepWhenDead, MonstranceBeam, PatenThrower, Team,
};
use crate::controls::{ControlsSet, MovementIntent};
use crate::faith::Faith;
use crate::penances::Penances;
use crate::ranks::MonkStats;
use crate::run::{RunScoped, RunState};
use crate::sprites::{DepthSorted, SpriteAnimation, body_shadow};

mod clips;
mod gesture;
mod health_bar;
mod look;
mod pose;

pub use clips::BODY_HEIGHT as PLAYER_BODY_HEIGHT;
use clips::{BODY_HEIGHT, MonkClips};
pub use health_bar::HealthBar;
use look::MonkLook;

/// Fait apparaître le moine, le déplace selon les contrôles et termine la
/// run à sa mort.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MonkClips>()
            .init_resource::<MonkStats>()
            .init_resource::<AttackSpeed>()
            .init_resource::<health_bar::HealthGauge>()
            .init_resource::<Penances>()
            .add_systems(Startup, health_bar::spawn_health_bar)
            .add_systems(OnEnter(RunState::Monastery), spawn_player)
            .add_systems(OnEnter(RunState::Playing), spawn_player)
            .add_systems(
                Update,
                (
                    move_player.after(ControlsSet),
                    end_run_when_monk_falls
                        .after(CombatSet::ResolveHits)
                        .run_if(in_state(RunState::Playing)),
                    health_bar::update_health_bar,
                    // Après les coups et les lancers : il réagit à l'image même.
                    look::animate_monk.after(CombatSet::Cleanup),
                ),
            );
    }
}

/// Marqueur du moine joué par le joueur.
#[derive(Component)]
#[require(RunScoped)]
pub struct Player;

/// Vitesse maximale du moine, en pixels par seconde.
const PLAYER_SPEED: f32 = 300.0;
/// Part de sa vitesse que garde le moine quand il brandit l'ostensoir.
const BEAM_PACE: f32 = 0.5;
/// Rayon de la hitbox du moine.
const PLAYER_RADIUS: f32 = 20.0;
/// Les ennemis collés au moine, même un peu plus bas que lui, sont dessinés
/// derrière lui sur cette distance, en pixels : on ne le perd jamais de vue.
const FRONT_LEAD: f32 = 45.0;
/// Taille de l'ombre du moine par rapport à son image.
const SHADOW_SCALE: f32 = 1.0;
/// Points de vie du moine avant la stat « Vie » : six coups pour le tuer.
const PLAYER_HEALTH: f32 = 6.0;
/// Foi que le moine peut garder en réserve, avant la stat « Ferveur ».
const PLAYER_MAX_FAITH: u32 = 100;
/// Durée du répit après un coup, en secondes.
const HIT_RECOVERY_SECONDS: f32 = 1.0;

fn spawn_player(
    mut commands: Commands,
    clips: Res<MonkClips>,
    weapon: Res<EquippedWeapon>,
    penances: Res<Penances>,
    stats: Res<MonkStats>,
) {
    let mut health = Health::new(PLAYER_HEALTH + stats.extra_health())
        .with_healing_factor(penances.healing_factor());
    health.set_fragility(penances.damage_taken_factor());
    commands.spawn((
        Player,
        // Ses armes, groupées : Bevy n'accepte pas plus de 15 éléments à la suite.
        (
            HostLauncher::default(),
            CenserSwing::default(),
            PatenThrower::default(),
            MonstranceBeam::default(),
            AspergillumSwing::default(),
        ),
        Team::Monk,
        Hitbox {
            radius: PLAYER_RADIUS,
        },
        health,
        Faith::new(PLAYER_MAX_FAITH + stats.extra_faith()),
        // À zéro PV, le moine reste à l'écran sous l'écran de fin de run.
        KeepWhenDead,
        HitRecovery::new(HIT_RECOVERY_SECONDS),
        MonkLook::default(),
        SpriteAnimation::new(&clips.with(*weapon).arrival),
        DepthSorted {
            body_height: BODY_HEIGHT + FRONT_LEAD,
        },
        Transform::default(),
        children![body_shadow(clips.shadow.clone(), BODY_HEIGHT, SHADOW_SCALE)],
    ));
}

fn move_player(
    intent: Res<MovementIntent>,
    time: Res<Time>,
    mut players: Query<(&mut Transform, &MonstranceBeam), With<Player>>,
) {
    // Multiplier par le temps écoulé rend la vitesse indépendante des FPS.
    let step = intent.0 * PLAYER_SPEED * time.delta_secs();
    for (mut transform, beam) in &mut players {
        let pace = if beam.weighs_down() { BEAM_PACE } else { 1.0 };
        transform.translation += (step * pace).extend(0.0);
    }
}

/// Termine la run dès que le moine n'a plus de vie.
fn end_run_when_monk_falls(
    players: Query<&Health, With<Player>>,
    mut next_state: ResMut<NextState<RunState>>,
) {
    if players.iter().any(Health::is_dead) {
        next_state.set(RunState::GameOver);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::combat::CombatPlugin;
    use crate::controls::{AimIntent, ConfirmIntent, FireIntent};
    use crate::run::{RunPlugin, start_in_run};
    use crate::sprites::{SpritesPlugin, init_sprite_assets};

    /// Durée simulée d'une image dans les tests (sous 250 ms, le maximum
    /// que Bevy accepte pour une image).
    const FRAME: Duration = Duration::from_millis(100);

    /// App minimale : le plugin du moine, sans fenêtre ni rendu,
    /// où chaque `app.update()` fait avancer le temps de [`FRAME`].
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .init_resource::<MovementIntent>()
            .init_resource::<AimIntent>()
            .init_resource::<EquippedWeapon>()
            .init_resource::<ConfirmIntent>()
            .add_plugins((StatesPlugin, RunPlugin, PlayerPlugin));
        start_in_run(&mut app);
        app
    }

    fn player_position(app: &mut App) -> Vec3 {
        let world = app.world_mut();
        let mut query = world.query_filtered::<&Transform, With<Player>>();
        let positions: Vec<Vec3> = query.iter(world).map(|t| t.translation).collect();
        assert_eq!(positions.len(), 1, "il doit y avoir exactement un moine");
        positions[0]
    }

    #[test]
    fn spawns_one_player_at_the_center() {
        let mut app = test_app();
        app.update();
        assert_eq!(player_position(&mut app), Vec3::ZERO);
    }

    #[test]
    fn moves_in_the_intended_direction_at_player_speed() {
        let mut app = test_app();
        app.update(); // 1re image : le moine apparaît, le temps démarre.
        app.update(); // 2e image : le temps avance de FRAME.
        let start = player_position(&mut app);

        app.insert_resource(MovementIntent(Vec2::X));
        app.update();

        let moved = player_position(&mut app) - start;
        let expected = PLAYER_SPEED * FRAME.as_secs_f32();
        assert!((moved.x - expected).abs() < 1e-3, "déplacé de {moved}");
        assert!(moved.y.abs() < 1e-6);
    }

    #[test]
    fn stays_still_without_intent() {
        let mut app = test_app();
        app.update();
        app.update();
        assert_eq!(player_position(&mut app), Vec3::ZERO);
    }

    #[test]
    fn the_shining_monstrance_slows_him_down() {
        let mut app = test_app();
        app.init_resource::<FireIntent>()
            .insert_resource(EquippedWeapon::Monstrance)
            .insert_resource(AimIntent::Direction(Vec2::Y))
            .add_plugins(CombatPlugin);
        for _ in 0..3 {
            app.update();
        }
        app.insert_resource(FireIntent(true));
        for _ in 0..5 {
            app.update();
        }
        let start = player_position(&mut app);

        app.insert_resource(MovementIntent(Vec2::X));
        app.update();

        let moved = player_position(&mut app) - start;
        let expected = PLAYER_SPEED * BEAM_PACE * FRAME.as_secs_f32();
        assert!((moved.x - expected).abs() < 1e-3, "déplacé de {moved}");
    }

    fn hurt_player(app: &mut App, damage: f32) {
        let world = app.world_mut();
        for mut health in world
            .query_filtered::<&mut Health, With<Player>>()
            .iter_mut(world)
        {
            health.take_damage(damage);
        }
    }

    fn run_state(app: &App) -> RunState {
        *app.world().resource::<State<RunState>>().get()
    }

    #[test]
    fn the_run_goes_on_while_the_monk_lives() {
        let mut app = test_app();
        app.update();
        hurt_player(&mut app, PLAYER_HEALTH - 1.0);
        app.update();
        app.update();
        assert_eq!(run_state(&app), RunState::Playing);
    }

    #[test]
    fn the_run_ends_when_the_monk_falls() {
        let mut app = test_app();
        app.update();
        hurt_player(&mut app, PLAYER_HEALTH);
        app.update(); // La mort est repérée…
        app.update(); // … et l'état change au début de l'image suivante.
        assert_eq!(run_state(&app), RunState::GameOver);
        // Le moine reste à l'écran, sous l'écran de fin.
        player_position(&mut app);
    }

    #[test]
    fn the_monk_keeps_falling_while_the_game_is_frozen() {
        let mut app = test_app();
        app.add_plugins(SpritesPlugin);
        app.update();
        hurt_player(&mut app, PLAYER_HEALTH);
        app.update();
        app.update();
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        let has_fallen = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&SpriteAnimation, With<Player>>()
                .iter(world)
                .all(SpriteAnimation::is_finished)
        };
        assert!(!has_fallen(&mut app));

        for _ in 0..30 {
            app.update();
        }

        assert!(has_fallen(&mut app));
    }
}
