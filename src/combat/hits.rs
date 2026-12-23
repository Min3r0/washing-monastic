//! Touches : un projectile qui chevauche une entité du camp adverse lui
//! retire des points de vie (sauf pendant son répit), puis disparaît.
//!
//! Les formes de collision sont des cercles : simple, rapide, et suffisant
//! pour des personnages vus du dessus.

use bevy::prelude::*;

use super::recovery::inflict;
use super::{CombatSet, Health, HitRecovery, Projectile};

/// Applique les dégâts des projectiles qui touchent leur cible.
pub(super) struct HitsPlugin;

impl Plugin for HitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            resolve_projectile_hits.in_set(CombatSet::ResolveHits),
        );
    }
}

/// Camp d'une entité : un projectile ne touche que le camp adverse.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Team {
    /// Le moine et ses hosties.
    Monk,
    /// Les ennemis et leurs tirs.
    Enemies,
}

/// Un projectile qui traverse des ennemis avant de s'arrêter.
#[derive(Component, Debug, Default, Clone)]
pub(super) struct Piercing {
    /// Nombre d'ennemis qu'il peut encore traverser.
    left: u8,
    /// Ceux qu'il a déjà blessés : il ne les touche qu'une fois.
    struck: Vec<Entity>,
}

impl Piercing {
    /// Traverse `enemies` ennemis ; le suivant l'arrête.
    pub(super) fn new(enemies: u8) -> Self {
        Self {
            left: enemies,
            struck: Vec::new(),
        }
    }

    fn has_struck(&self, target: Entity) -> bool {
        self.struck.contains(&target)
    }

    /// Dit s'il traverse `target`, qu'il vient de blesser.
    fn goes_through(&mut self, target: Entity) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        self.struck.push(target);
        true
    }
}

/// Cercle de collision d'une entité, centré sur sa position.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Hitbox {
    /// Rayon du cercle, en pixels.
    pub radius: f32,
}

impl Hitbox {
    /// Vrai si les deux cercles se chevauchent.
    #[must_use]
    pub fn overlaps(self, position: Vec2, other: Self, other_position: Vec2) -> bool {
        let reach = self.radius + other.radius;
        position.distance_squared(other_position) < reach * reach
    }
}

/// Une cible possible : sa position, sa forme, son camp, sa vie et son
/// répit (si elle en a).
///
/// Une cible sans [`Health`] arrête les projectiles sans être blessée.
type TargetQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static Hitbox,
        &'static Team,
        Option<&'static mut Health>,
        Option<&'static mut HitRecovery>,
    ),
    Without<Projectile>,
>;

fn resolve_projectile_hits(
    mut projectiles: Query<(
        &Transform,
        &Hitbox,
        &Team,
        &mut Projectile,
        Option<&mut Piercing>,
    )>,
    mut targets: TargetQuery,
) {
    for (shot_transform, shot_hitbox, shot_team, mut projectile, mut piercing) in &mut projectiles {
        if projectile.is_spent() {
            continue;
        }
        let shot_position = shot_transform.translation.truncate();
        for (target, target_transform, target_hitbox, target_team, health, mut recovery) in
            &mut targets
        {
            let already_dead = health.as_ref().is_some_and(|h| h.is_dead());
            let touches = shot_hitbox.overlaps(
                shot_position,
                *target_hitbox,
                target_transform.translation.truncate(),
            );
            let already_struck = piercing.as_ref().is_some_and(|p| p.has_struck(target));
            if target_team == shot_team || already_dead || already_struck || !touches {
                continue;
            }
            let is_alive = health.is_some();
            if let Some(mut health) = health {
                inflict(&mut health, recovery.as_deref_mut(), projectile.damage);
            }
            let goes_on = is_alive && piercing.as_mut().is_some_and(|p| p.goes_through(target));
            // Sauf s'il la traverse, un projectile s'arrête à la première
            // cible. Pendant un répit, il s'écrase sur elle sans la blesser.
            if !goes_on {
                projectile.spend();
            }
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::health::HealthPlugin;
    use crate::combat::order_combat_sets;
    use crate::combat::projectile::ProjectilePlugin;

    const SHOT_HITBOX: Hitbox = Hitbox { radius: 5.0 };
    const TARGET_HITBOX: Hitbox = Hitbox { radius: 20.0 };

    /// App avec les touches, les dégâts et la disparition des projectiles,
    /// mais sans le tir des hosties.
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((HitsPlugin, HealthPlugin, ProjectilePlugin));
        order_combat_sets(&mut app);
        app
    }

    fn spawn_shot(app: &mut App, team: Team, position: Vec2) -> Entity {
        app.world_mut()
            .spawn((
                Projectile {
                    velocity: Vec2::ZERO,
                    remaining_lifetime: 1.0,
                    damage: 1.0,
                },
                SHOT_HITBOX,
                team,
                Transform::from_translation(position.extend(0.0)),
            ))
            .id()
    }

    fn spawn_target(app: &mut App, team: Team, health: f32) -> Entity {
        app.world_mut()
            .spawn((
                TARGET_HITBOX,
                team,
                Health::new(health),
                Transform::default(),
            ))
            .id()
    }

    fn health_of(app: &App, entity: Entity) -> Option<f32> {
        app.world().get::<Health>(entity).map(Health::current)
    }

    #[test]
    fn overlapping_circles_touch() {
        assert!(SHOT_HITBOX.overlaps(Vec2::ZERO, TARGET_HITBOX, Vec2::new(24.0, 0.0)));
        assert!(!SHOT_HITBOX.overlaps(Vec2::ZERO, TARGET_HITBOX, Vec2::new(26.0, 0.0)));
    }

    #[test]
    fn shot_damages_an_enemy_and_disappears() {
        let mut app = test_app();
        let target = spawn_target(&mut app, Team::Enemies, 3.0);
        let shot = spawn_shot(&mut app, Team::Monk, Vec2::new(10.0, 0.0));

        app.update();

        assert_eq!(health_of(&app, target), Some(2.0));
        assert!(app.world().get_entity(shot).is_err());
    }

    #[test]
    fn shot_ignores_its_own_team() {
        let mut app = test_app();
        let target = spawn_target(&mut app, Team::Monk, 3.0);
        let shot = spawn_shot(&mut app, Team::Monk, Vec2::ZERO);

        app.update();

        assert_eq!(health_of(&app, target), Some(3.0));
        assert!(app.world().get_entity(shot).is_ok());
    }

    #[test]
    fn shot_misses_a_distant_target() {
        let mut app = test_app();
        let target = spawn_target(&mut app, Team::Enemies, 3.0);
        spawn_shot(&mut app, Team::Monk, Vec2::new(100.0, 0.0));

        app.update();

        assert_eq!(health_of(&app, target), Some(3.0));
    }

    #[test]
    fn a_piercing_shot_hits_each_enemy_once_then_stops() {
        let mut app = test_app();
        let targets = [(); 3].map(|()| spawn_target(&mut app, Team::Enemies, 3.0));
        let shot = spawn_shot(&mut app, Team::Monk, Vec2::ZERO);
        app.world_mut().entity_mut(shot).insert(Piercing::new(1));

        for _ in 0..5 {
            app.update();
        }

        let hurt = targets.map(|target| health_of(&app, target));
        assert_eq!(hurt.iter().filter(|h| **h == Some(2.0)).count(), 2);
        assert!(app.world().get_entity(shot).is_err());
    }

    #[test]
    fn one_shot_hits_only_one_target() {
        let mut app = test_app();
        let first = spawn_target(&mut app, Team::Enemies, 3.0);
        let second = spawn_target(&mut app, Team::Enemies, 3.0);
        spawn_shot(&mut app, Team::Monk, Vec2::ZERO);

        app.update();

        let total = health_of(&app, first).unwrap_or(0.0) + health_of(&app, second).unwrap_or(0.0);
        assert!((total - 5.0).abs() < 1e-6);
    }

    #[test]
    fn killed_target_disappears() {
        let mut app = test_app();
        let target = spawn_target(&mut app, Team::Enemies, 1.0);
        spawn_shot(&mut app, Team::Monk, Vec2::ZERO);

        app.update();

        assert!(app.world().get_entity(target).is_err());
    }

    #[test]
    fn target_without_health_stops_the_shot() {
        let mut app = test_app();
        app.world_mut()
            .spawn((TARGET_HITBOX, Team::Monk, Transform::default()));
        let shot = spawn_shot(&mut app, Team::Enemies, Vec2::ZERO);

        app.update();

        assert!(app.world().get_entity(shot).is_err());
    }

    #[test]
    fn shots_during_recovery_do_no_damage() {
        let mut app = test_app();
        let monk = app
            .world_mut()
            .spawn((
                TARGET_HITBOX,
                Team::Monk,
                Health::new(3.0),
                HitRecovery::new(1.0),
                Transform::default(),
            ))
            .id();
        spawn_shot(&mut app, Team::Enemies, Vec2::ZERO);
        app.update();
        let second = spawn_shot(&mut app, Team::Enemies, Vec2::ZERO);

        app.update();

        assert_eq!(health_of(&app, monk), Some(2.0));
        assert!(app.world().get_entity(second).is_err());
    }
}
