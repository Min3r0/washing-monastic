//! Hosties : l'arme de départ du moine.
//!
//! Lancées en rafale comme des disques, rapides mais faibles. Tant que le
//! joueur demande à tirer, chaque lanceur envoie une hostie vers la visée,
//! au rythme de sa cadence.

use bevy::prelude::*;

use super::{Health, Hitbox, Projectile, Team};
use crate::controls::{AimIntent, ControlsSet, FireIntent};

/// Prépare l'apparence des hosties et gère le tir.
pub(super) struct HostsPlugin;

impl Plugin for HostsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_host_assets)
            .add_systems(Update, fire_hosts.after(ControlsSet));
    }
}

/// Permet à une entité (le moine) de lancer des hosties.
#[derive(Component, Debug, Default)]
pub struct HostLauncher {
    /// Temps restant avant de pouvoir relancer, en secondes.
    cooldown: f32,
}

/// Hosties lancées par seconde (la future stat « Cadence »).
const HOSTS_PER_SECOND: f32 = 5.0;
/// Vitesse d'une hostie, en pixels par seconde : bien plus vite que le moine.
const HOST_SPEED: f32 = 750.0;
/// Durée de vol d'une hostie avant de disparaître, en secondes.
const HOST_LIFETIME: f32 = 0.8;
/// Points de vie retirés par une hostie : faible, mais elles partent en rafale.
const HOST_DAMAGE: f32 = 1.0;
/// Rayon du disque qui représente l'hostie.
const HOST_RADIUS: f32 = 7.0;
/// Distance au centre du lanceur où l'hostie apparaît (au bord du moine).
const HOST_SPAWN_OFFSET: f32 = 24.0;
/// Couleur blanc crème de l'hostie.
const HOST_COLOR: Color = Color::srgb(0.97, 0.94, 0.82);
/// Les hosties sont dessinées par-dessus le moine.
const HOST_Z: f32 = 1.0;

/// Forme et couleur partagées par toutes les hosties : créées une seule fois
/// au démarrage plutôt qu'à chaque tir.
#[derive(Resource)]
struct HostAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

fn load_host_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(HostAssets {
        mesh: meshes.add(Circle::new(HOST_RADIUS)),
        material: materials.add(HOST_COLOR),
    });
}

fn fire_hosts(
    mut commands: Commands,
    time: Res<Time>,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    assets: Option<Res<HostAssets>>,
    mut launchers: Query<(&mut HostLauncher, &Transform, Option<&Health>)>,
) {
    let Some(assets) = assets else {
        return;
    };
    for (mut launcher, transform, health) in &mut launchers {
        // Un moine tombé ne tire plus.
        if health.is_some_and(Health::is_dead) {
            continue;
        }
        let origin = transform.translation.truncate();
        let Some(direction) = aim.direction_from(origin).filter(|_| fire.0) else {
            launcher.rest(time.delta_secs());
            continue;
        };
        if !launcher.try_fire(time.delta_secs()) {
            continue;
        }
        commands.spawn((
            Projectile {
                velocity: direction * HOST_SPEED,
                remaining_lifetime: HOST_LIFETIME,
                damage: HOST_DAMAGE,
            },
            Team::Monk,
            Hitbox {
                radius: HOST_RADIUS,
            },
            Mesh2d(assets.mesh.clone()),
            MeshMaterial2d(assets.material.clone()),
            Transform::from_translation((origin + direction * HOST_SPAWN_OFFSET).extend(HOST_Z)),
        ));
    }
}

impl HostLauncher {
    /// Recharge sans tirer. On ne cumule pas d'avance : la rafale suivante
    /// partira tout de suite, mais jamais plus vite que la cadence.
    fn rest(&mut self, delta_secs: f32) {
        self.cooldown = (self.cooldown - delta_secs).max(0.0);
    }

    /// Recharge pendant que le joueur tire, et dit si une hostie part à cette image.
    fn try_fire(&mut self, delta_secs: f32) -> bool {
        self.cooldown -= delta_secs;
        if self.cooldown > 0.0 {
            return false;
        }
        // On ajoute l'intervalle au lieu de le remplacer : le petit retard dû à
        // la durée des images est rattrapé, la cadence reste exacte en moyenne.
        self.cooldown += 1.0 / HOSTS_PER_SECOND;
        true
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::combat::CombatPlugin;

    /// Durée simulée d'une image : plus courte que l'intervalle entre deux tirs.
    const FRAME: Duration = Duration::from_millis(50);

    /// App minimale avec le combat, un lanceur en (0, 0) qui vise à droite.
    fn test_app(firing: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .insert_resource(FireIntent(firing))
            .insert_resource(AimIntent::Direction(Vec2::X))
            .add_plugins(CombatPlugin);
        app.world_mut()
            .spawn((HostLauncher::default(), Transform::default()));
        app
    }

    fn projectiles(app: &mut App) -> Vec<(Transform, Projectile)> {
        let world = app.world_mut();
        world
            .query::<(&Transform, &Projectile)>()
            .iter(world)
            .map(|(transform, projectile)| (*transform, *projectile))
            .collect()
    }

    #[test]
    fn fires_one_host_towards_the_aim() {
        let mut app = test_app(true);
        app.update();

        let hosts = projectiles(&mut app);
        assert_eq!(hosts.len(), 1);
        let (transform, projectile) = hosts[0];
        assert_eq!(projectile.velocity, Vec2::X * HOST_SPEED);
        assert!(
            transform.translation.x > 0.0,
            "l'hostie part devant le moine"
        );
    }

    #[test]
    fn does_not_fire_without_fire_intent() {
        let mut app = test_app(false);
        app.update();
        app.update();
        assert_eq!(projectiles(&mut app).len(), 0);
    }

    #[test]
    fn does_not_fire_without_aim() {
        let mut app = test_app(true);
        app.insert_resource(AimIntent::None);
        app.update();
        assert_eq!(projectiles(&mut app).len(), 0);
    }

    #[test]
    fn a_dead_launcher_does_not_fire() {
        let mut app = test_app(true);
        let mut health = Health::new(1.0);
        health.take_damage(1.0);
        let world = app.world_mut();
        let launchers: Vec<Entity> = world
            .query_filtered::<Entity, With<HostLauncher>>()
            .iter(world)
            .collect();
        for launcher in launchers {
            world.entity_mut(launcher).insert(health);
        }

        app.update();

        assert_eq!(projectiles(&mut app).len(), 0);
    }

    #[test]
    fn fire_rate_follows_hosts_per_second() {
        // Durée simulée plus courte que la vie d'une hostie : aucune n'a
        // encore disparu quand on les compte.
        let duration = Duration::from_millis(600);
        assert!(duration.as_secs_f32() < HOST_LIFETIME);

        let mut app = test_app(true);
        app.update(); // Image de démarrage : le temps n'avance pas encore.
        let mut elapsed = Duration::ZERO;
        while elapsed < duration {
            app.update();
            elapsed += FRAME;
        }

        // Le premier tir part tout de suite, puis un tous les 1 / HOSTS_PER_SECOND.
        // On tolère une hostie d'écart à cause des arrondis des nombres à virgule.
        let expected = 1.0 + duration.as_secs_f32() * HOSTS_PER_SECOND;
        let fired = f32::from(u16::try_from(projectiles(&mut app).len()).unwrap_or(u16::MAX));
        assert!((fired - expected).abs() <= 1.0, "{fired} hosties lancées");
    }

    #[test]
    fn hosts_fly_then_disappear() {
        let mut app = test_app(true);
        app.update();
        app.insert_resource(FireIntent(false));
        app.update();
        let start = projectiles(&mut app)[0].0.translation.x;
        app.update();
        assert!(projectiles(&mut app)[0].0.translation.x > start);

        let mut elapsed = Duration::ZERO;
        while elapsed.as_secs_f32() <= HOST_LIFETIME {
            app.update();
            elapsed += FRAME;
        }
        assert_eq!(projectiles(&mut app).len(), 0);
    }
}
