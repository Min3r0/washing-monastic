//! Hosties : l'arme de départ du moine.
//!
//! Lancées en rafale comme des disques, rapides mais faibles. Tant que le
//! joueur demande à tirer, chaque lanceur envoie une hostie vers la visée,
//! au rythme de sa cadence. Améliorées, elles partent parfois en éventail et
//! traversent des ennemis.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::hits::Piercing;
use super::upgrades::Levels;
use super::{
    EquippedWeapon, Health, Hitbox, ImpactClip, Projectile, Team, Upgrade, WeaponUpgrades,
};
use crate::controls::{AimIntent, ControlsSet, FireIntent};
use crate::sprites::{Clip, ClipLoader, EFFECTS, PROJECTILE_Z, Pivot, SpriteAnimation};

/// Prépare l'apparence des hosties et gère le tir.
pub(super) struct HostsPlugin;

impl Plugin for HostsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HostClips>()
            .add_systems(Update, fire_hosts.after(ControlsSet));
    }
}

/// Permet à une entité (le moine) de lancer des hosties.
#[derive(Component, Debug, Default)]
pub struct HostLauncher {
    /// Temps restant avant de pouvoir relancer, en secondes.
    cooldown: f32,
    /// Lancers depuis le dernier éventail.
    throws_since_fan: u8,
}

/// Hosties lancées par seconde, avant la stat « Cadence ».
const HOSTS_PER_SECOND: f32 = 5.0;
/// Vitesse d'une hostie, en pixels par seconde : bien plus vite que le moine.
const HOST_SPEED: f32 = 750.0;
/// Durée de vol d'une hostie avant de disparaître, en secondes.
const HOST_LIFETIME: f32 = 0.8;
/// Points de vie retirés par une hostie : faible, mais elles partent en rafale.
const HOST_DAMAGE: f32 = 1.0;
/// Rayon de l'hostie (et de sa hitbox).
const HOST_RADIUS: f32 = 7.0;
/// Distance au centre du lanceur où l'hostie apparaît (au bord du moine).
const HOST_SPAWN_OFFSET: f32 = 24.0;
/// Un lancer sur combien part en éventail de trois hosties, à chaque niveau.
pub(super) const FAN_EVERY: Levels<Option<u8>> = [None, Some(4), Some(3), Some(2)];
/// Angle entre deux hosties d'un éventail, en radians (12 degrés).
const FAN_ANGLE: f32 = PI / 15.0;
/// Nombre d'ennemis qu'une hostie traverse, à chaque niveau.
pub(super) const PIERCED_ENEMIES: Levels<u8> = [0, 1, 2, 3];

/// L'hostie qui tournoie et son éclat à l'impact, chargés une seule fois.
#[derive(Resource)]
struct HostClips {
    flight: Clip,
    impact: Clip,
}

impl FromWorld for HostClips {
    fn from_world(world: &mut World) -> Self {
        let effects = ClipLoader::new(world).load(EFFECTS, Pivot::Center);
        Self {
            flight: effects.clip("hostie"),
            impact: effects.clip("impact-hostie"),
        }
    }
}

fn fire_hosts(
    mut commands: Commands,
    clock: AttackClock,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    weapon: Res<EquippedWeapon>,
    upgrades: Res<WeaponUpgrades>,
    clips: Res<HostClips>,
    mut launchers: Query<(&mut HostLauncher, &Transform, Option<&Health>)>,
) {
    let wanted = fire.0 && *weapon == EquippedWeapon::Hosts;
    for (mut launcher, transform, health) in &mut launchers {
        // Un moine tombé ne tire plus.
        if health.is_some_and(Health::is_dead) {
            continue;
        }
        let origin = transform.translation.truncate();
        let Some(direction) = aim.direction_from(origin).filter(|_| wanted) else {
            launcher.rest(clock.delta_secs());
            continue;
        };
        if !launcher.try_fire(clock.delta_secs()) {
            continue;
        }
        let fan_every = upgrades.pick(Upgrade::HostFan, &FAN_EVERY);
        let pierced = upgrades.pick(Upgrade::HostPierce, &PIERCED_ENEMIES);
        let angles: &[f32] = if launcher.is_fan(fan_every) {
            &[-FAN_ANGLE, 0.0, FAN_ANGLE]
        } else {
            &[0.0]
        };
        for angle in angles {
            let direction = Vec2::from_angle(*angle).rotate(direction);
            commands.spawn(host(&clips, origin, direction, pierced));
        }
    }
}

/// Une hostie lancée de `origin` vers `direction` (de longueur 1), qui
/// traverse `pierced` ennemis.
fn host(clips: &HostClips, origin: Vec2, direction: Vec2, pierced: u8) -> impl Bundle {
    (
        Projectile {
            velocity: direction * HOST_SPEED,
            remaining_lifetime: HOST_LIFETIME,
            damage: HOST_DAMAGE,
        },
        Piercing::new(pierced),
        Team::Monk,
        Hitbox {
            radius: HOST_RADIUS,
        },
        SpriteAnimation::new(&clips.flight),
        ImpactClip(clips.impact.clone()),
        Transform::from_translation((origin + direction * HOST_SPAWN_OFFSET).extend(PROJECTILE_Z)),
    )
}

impl HostLauncher {
    /// Temps restant avant la prochaine hostie, en secondes, ou `None` si le
    /// moine ne lance plus rien.
    #[must_use]
    pub fn next_throw_in(&self) -> Option<f32> {
        (self.cooldown > 0.0).then_some(self.cooldown)
    }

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

    /// Compte un lancer, et dit s'il part en éventail : un sur `every`.
    fn is_fan(&mut self, every: Option<u8>) -> bool {
        self.throws_since_fan = self.throws_since_fan.saturating_add(1);
        let is_fan = every.is_some_and(|every| self.throws_since_fan >= every);
        if is_fan {
            self.throws_since_fan = 0;
        }
        is_fan
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::combat::{CombatPlugin, MAX_LEVEL, upgraded};
    use crate::sprites::init_sprite_assets;

    /// Durée simulée d'une image : plus courte que l'intervalle entre deux tirs.
    const FRAME: Duration = Duration::from_millis(50);

    /// App minimale avec le combat, un lanceur en (0, 0) qui vise à droite.
    fn test_app(firing: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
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
    fn does_not_fire_with_another_weapon() {
        let mut app = test_app(true);
        app.insert_resource(EquippedWeapon::Censer);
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
    fn every_other_throw_is_a_fan_at_the_last_level() {
        let mut app = test_app(true);
        app.insert_resource(upgraded(Upgrade::HostFan, MAX_LEVEL));
        let mut counts = Vec::new();
        while counts.len() < 3 {
            app.update();
            let thrown = projectiles(&mut app).len();
            if counts.last() != Some(&thrown) {
                counts.push(thrown);
            }
        }
        assert_eq!(counts, vec![1, 4, 5]);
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
