//! Tireur (hérétique, sorcière) : garde ses distances et tire sur le moine.
//!
//! Il recule si le moine s'approche, avance s'il est trop loin, et lance
//! régulièrement un maléfice : un projectile lent qu'on peut esquiver. Quand
//! un obstacle lui cache le moine, il le contourne avant de tirer.

use bevy::prelude::*;

use super::{Emerging, Enemy, emerging_body, player_position};
use crate::coins::CoinReward;
use crate::combat::{
    DeathClip, Health, Hitbox, ImpactClip, Incensed, Knockback, Projectile, Stunned, Team,
};
use crate::faith::FaithReward;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::player::Player;
use crate::sprites::{PROJECTILE_Z, SpriteAnimation};

mod look;

pub(super) use look::ShooterAssets;

/// Prépare l'apparence des tireurs et gère leur déplacement et leurs tirs.
pub(super) struct ShooterPlugin;

impl Plugin for ShooterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShooterAssets>()
            .init_resource::<Obstacles>()
            .init_resource::<Penances>()
            .add_systems(
                Update,
                (move_shooters, fire_curses, look::animate_shooters).chain(),
            );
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
/// Foi gagnée par le moine à la mort du tireur : plus que le fonceur, il faut aller le chercher.
const SHOOTER_FAITH: u32 = 15;
/// Deniers que laisse tomber un tireur.
const SHOOTER_COINS: u32 = 2;
/// Rayon de la hitbox du tireur.
const SHOOTER_RADIUS: f32 = 18.0;
/// En dessous de cette distance au moine, le tireur recule.
const MIN_DISTANCE: f32 = 220.0;
/// Au-delà de cette distance au moine, le tireur se rapproche.
const MAX_DISTANCE: f32 = 380.0;
/// Quand il recule, le tireur vise un point à cette distance derrière lui :
/// assez loin pour contourner l'obstacle auquel il serait adossé.
const RETREAT_LOOKAHEAD: f32 = 150.0;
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
/// Points de vie retirés au moine par un maléfice.
const CURSE_DAMAGE: f32 = 1.0;
/// Rayon de la hitbox du maléfice.
const CURSE_RADIUS: f32 = 6.0;
/// Le maléfice part du bord du tireur.
const CURSE_SPAWN_OFFSET: f32 = 22.0;

/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = 45.0;
/// Taille de l'ombre par rapport à celle du moine.
const SHADOW_SCALE: f32 = 0.9;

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
        Knockback::default(),
        FaithReward(SHOOTER_FAITH),
        CoinReward(SHOOTER_COINS),
        DeathClip(assets.death.clone()),
        emerging_body(
            &assets.arrival,
            &assets.shadow,
            position,
            BODY_HEIGHT,
            SHADOW_SCALE,
        ),
    ));
}

fn move_shooters(
    time: Res<Time>,
    obstacles: Res<Obstacles>,
    penances: Res<Penances>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut shooters: Query<
        (&mut Transform, Has<Incensed>),
        (
            With<Shooter>,
            Without<Player>,
            Without<Emerging>,
            Without<Stunned>,
        ),
    >,
) {
    let Some(target) = player_position(&players) else {
        return;
    };
    let step = SHOOTER_SPEED * penances.enemy_speed_factor() * time.delta_secs();
    for (mut transform, is_incensed) in &mut shooters {
        let step = step * Incensed::speed_factor(is_incensed);
        let position = transform.translation.truncate();
        if let Some(goal) = destination(position, target, &obstacles) {
            let waypoint = obstacles.next_step_towards(position, goal, SHOOTER_RADIUS);
            transform.translation += (waypoint - position).clamp_length_max(step).extend(0.0);
        }
    }
}

/// Où veut aller un tireur en `position` : reculer si le moine, en `target`,
/// est trop près, le rejoindre s'il est trop loin ou caché, et sinon rester là.
fn destination(position: Vec2, target: Vec2, obstacles: &Obstacles) -> Option<Vec2> {
    let to_player = target - position;
    let distance = to_player.length();
    if distance < MIN_DISTANCE {
        Some(position - to_player.normalize_or_zero() * RETREAT_LOOKAHEAD)
    } else if distance > MAX_DISTANCE || obstacles.hide(position, target) {
        Some(target)
    } else {
        None
    }
}

/// Vrai si un tireur en `position` peut atteindre le moine, en `target` : il
/// est à portée, et rien ne le cache.
fn has_clear_shot(position: Vec2, target: Vec2, obstacles: &Obstacles) -> bool {
    position.distance(target) <= FIRE_RANGE && !obstacles.hide(position, target)
}

fn fire_curses(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<ShooterAssets>,
    obstacles: Res<Obstacles>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut shooters: Query<(&mut Shooter, &Transform), (Without<Emerging>, Without<Stunned>)>,
) {
    let Some(target) = player_position(&players) else {
        return;
    };
    for (mut shooter, transform) in &mut shooters {
        shooter.cooldown = (shooter.cooldown - time.delta_secs()).max(0.0);
        let origin = transform.translation.truncate();
        let Some(direction) = (target - origin).try_normalize() else {
            continue;
        };
        if shooter.cooldown > 0.0 || !has_clear_shot(origin, target, &obstacles) {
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
            SpriteAnimation::new(&assets.curse),
            ImpactClip(assets.curse_impact.clone()),
            // L'image du maléfice pointe vers la droite : on la tourne vers sa cible.
            Transform::from_translation(
                (origin + direction * CURSE_SPAWN_OFFSET).extend(PROJECTILE_Z),
            )
            .with_rotation(Quat::from_rotation_z(direction.to_angle())),
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::obstacles::Obstacle;
    use crate::sprites::init_sprite_assets;

    #[test]
    fn backs_away_when_the_monk_is_too_close() {
        let goal = destination(Vec2::ZERO, Vec2::new(100.0, 0.0), &Obstacles::default());
        assert_eq!(goal, Some(Vec2::NEG_X * RETREAT_LOOKAHEAD));
    }

    #[test]
    fn comes_closer_when_the_monk_is_too_far() {
        let monk = Vec2::new(0.0, 500.0);
        let goal = destination(Vec2::ZERO, monk, &Obstacles::default());
        assert_eq!(goal, Some(monk));
    }

    #[test]
    fn holds_position_at_a_good_distance() {
        let middle = f32::midpoint(MIN_DISTANCE, MAX_DISTANCE);
        let monk = Vec2::new(middle, 0.0);
        assert_eq!(destination(Vec2::ZERO, monk, &Obstacles::default()), None);
    }

    /// Une colonne entre le moine et le tireur de [`test_app`].
    fn column_between() -> Obstacles {
        Obstacles(vec![Obstacle {
            solid: Rect::from_center_size(Vec2::new(150.0, 0.0), Vec2::new(56.0, 36.0)),
            is_tall: true,
        }])
    }

    #[test]
    fn walks_around_a_column_before_firing() {
        let mut app = test_app();
        app.insert_resource(column_between());
        app.update();
        app.update();
        assert_eq!(curses(&mut app).len(), 0, "la colonne cache le moine");

        for _ in 0..30 {
            app.update();
        }
        assert_ne!(curses(&mut app).len(), 0, "il a contourné la colonne");
    }

    /// App avec un moine en (0, 0) et un tireur à bonne distance, à droite.
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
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
