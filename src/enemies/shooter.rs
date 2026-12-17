//! Tireur (hérétique, sorcière) : garde ses distances et tire sur le moine.
//!
//! Il recule si le moine s'approche, avance s'il est trop loin, et lance
//! régulièrement un maléfice : un projectile lent qu'on peut esquiver.

use bevy::prelude::*;

use super::{Enemy, player_position};
use crate::combat::{Health, Hitbox, Projectile, Team};
use crate::player::Player;

/// Prépare l'apparence des tireurs et gère leur déplacement et leurs tirs.
pub(super) struct ShooterPlugin;

impl Plugin for ShooterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_shooter_assets)
            .add_systems(Update, (move_shooters, fire_curses));
    }
}

/// Comportement de tireur.
#[derive(Component, Debug)]
pub struct Shooter {
    /// Temps restant avant le prochain tir, en secondes.
    cooldown: f32,
}

/// Vitesse du tireur, en pixels par seconde : lent, il se fait rattraper.
const SHOOTER_SPEED: f32 = 120.0;
/// Points de vie : deux hosties pour l'abattre.
const SHOOTER_HEALTH: f32 = 2.0;
/// Rayon du triangle qui représente le tireur (et de sa hitbox).
const SHOOTER_RADIUS: f32 = 18.0;
/// Violet sombre du tireur.
const SHOOTER_COLOR: Color = Color::srgb(0.45, 0.2, 0.6);
/// En dessous de cette distance au moine, le tireur recule.
const MIN_DISTANCE: f32 = 220.0;
/// Au-delà de cette distance au moine, le tireur se rapproche.
const MAX_DISTANCE: f32 = 380.0;
/// Le tireur ne tire que si le moine est à moins de cette distance.
const FIRE_RANGE: f32 = 550.0;
/// Temps entre deux tirs, en secondes.
const FIRE_INTERVAL: f32 = 1.5;
/// Délai avant le premier tir : le joueur a le temps de voir le tireur arriver.
const FIRST_FIRE_DELAY: f32 = 1.0;

/// Vitesse du maléfice, en pixels par seconde : assez lent pour l'esquiver.
const CURSE_SPEED: f32 = 320.0;
/// Durée de vol d'un maléfice, en secondes.
const CURSE_LIFETIME: f32 = 2.5;
/// Points de vie retirés par un maléfice (quand le moine aura de la vie).
const CURSE_DAMAGE: f32 = 1.0;
/// Rayon du disque qui représente le maléfice.
const CURSE_RADIUS: f32 = 6.0;
/// Le maléfice part du bord du tireur.
const CURSE_SPAWN_OFFSET: f32 = 22.0;
/// Rouge violacé du maléfice.
const CURSE_COLOR: Color = Color::srgb(0.85, 0.2, 0.55);
/// Les maléfices sont dessinés par-dessus les personnages.
const CURSE_Z: f32 = 1.0;

/// Formes et couleurs partagées par tous les tireurs et leurs maléfices.
#[derive(Resource)]
pub(super) struct ShooterAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
    curse_mesh: Handle<Mesh>,
    curse_material: Handle<ColorMaterial>,
}

fn load_shooter_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(ShooterAssets {
        mesh: meshes.add(RegularPolygon::new(SHOOTER_RADIUS, 3)),
        material: materials.add(SHOOTER_COLOR),
        curse_mesh: meshes.add(Circle::new(CURSE_RADIUS)),
        curse_material: materials.add(CURSE_COLOR),
    });
}

/// Fait apparaître un tireur à `position`.
pub(super) fn spawn_shooter(commands: &mut Commands, assets: &ShooterAssets, position: Vec2) {
    commands.spawn((
        Enemy,
        Shooter {
            cooldown: FIRST_FIRE_DELAY,
        },
        Team::Enemies,
        Hitbox {
            radius: SHOOTER_RADIUS,
        },
        Health::new(SHOOTER_HEALTH),
        Mesh2d(assets.mesh.clone()),
        MeshMaterial2d(assets.material.clone()),
        Transform::from_translation(position.extend(0.0)),
    ));
}

fn move_shooters(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut shooters: Query<&mut Transform, (With<Shooter>, Without<Player>)>,
) {
    let Some(target) = player_position(&players) else {
        return;
    };
    let step = SHOOTER_SPEED * time.delta_secs();
    for mut transform in &mut shooters {
        let position = transform.translation.truncate();
        transform.translation += (keep_distance(target - position) * step).extend(0.0);
    }
}

/// Direction du déplacement (longueur 0 ou 1), selon le vecteur qui va
/// du tireur au moine : reculer s'il est trop près, avancer s'il est trop loin.
fn keep_distance(to_player: Vec2) -> Vec2 {
    let distance = to_player.length();
    let towards = to_player.normalize_or_zero();
    if distance < MIN_DISTANCE {
        -towards
    } else if distance > MAX_DISTANCE {
        towards
    } else {
        Vec2::ZERO
    }
}

fn fire_curses(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<ShooterAssets>>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut shooters: Query<(&mut Shooter, &Transform)>,
) {
    let (Some(assets), Some(target)) = (assets, player_position(&players)) else {
        return;
    };
    for (mut shooter, transform) in &mut shooters {
        shooter.cooldown = (shooter.cooldown - time.delta_secs()).max(0.0);
        let origin = transform.translation.truncate();
        let Some(direction) = (target - origin).try_normalize() else {
            continue;
        };
        if shooter.cooldown > 0.0 || origin.distance(target) > FIRE_RANGE {
            continue;
        }
        shooter.cooldown = FIRE_INTERVAL;
        commands.spawn((
            Projectile {
                velocity: direction * CURSE_SPEED,
                remaining_lifetime: CURSE_LIFETIME,
                damage: CURSE_DAMAGE,
            },
            Team::Enemies,
            Hitbox {
                radius: CURSE_RADIUS,
            },
            Mesh2d(assets.curse_mesh.clone()),
            MeshMaterial2d(assets.curse_material.clone()),
            Transform::from_translation((origin + direction * CURSE_SPAWN_OFFSET).extend(CURSE_Z)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn backs_away_when_the_monk_is_too_close() {
        assert_eq!(keep_distance(Vec2::new(100.0, 0.0)), Vec2::NEG_X);
    }

    #[test]
    fn comes_closer_when_the_monk_is_too_far() {
        assert_eq!(keep_distance(Vec2::new(0.0, 500.0)), Vec2::Y);
    }

    #[test]
    fn holds_position_at_a_good_distance() {
        let middle = f32::midpoint(MIN_DISTANCE, MAX_DISTANCE);
        assert_eq!(keep_distance(Vec2::new(middle, 0.0)), Vec2::ZERO);
    }

    /// App avec un moine en (0, 0) et un tireur à bonne distance, à droite.
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .add_plugins(ShooterPlugin);
        app.world_mut().spawn((Player, Transform::default()));
        app.world_mut().spawn((
            Shooter { cooldown: 0.0 },
            Transform::from_xyz(300.0, 0.0, 0.0),
        ));
        app
    }

    fn curses(app: &mut App) -> Vec<Projectile> {
        let world = app.world_mut();
        world.query::<&Projectile>().iter(world).copied().collect()
    }

    #[test]
    fn fires_one_curse_towards_the_monk() {
        let mut app = test_app();
        app.update();

        let fired = curses(&mut app);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].velocity, Vec2::NEG_X * CURSE_SPEED);
    }

    #[test]
    fn waits_between_two_curses() {
        let mut app = test_app();
        app.update();
        app.update();
        app.update();
        assert_eq!(curses(&mut app).len(), 1);
    }
}
