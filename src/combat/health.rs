//! Points de vie : une entité dont la vie tombe à zéro disparaît.

use bevy::prelude::*;

use super::CombatSet;

/// Retire du jeu les entités qui n'ont plus de vie.
pub(super) struct HealthPlugin;

impl Plugin for HealthPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, despawn_dead.in_set(CombatSet::Cleanup));
    }
}

/// Points de vie d'une entité qui peut être blessée.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Health {
    current: f32,
}

impl Health {
    /// Une entité en pleine forme avec `max` points de vie.
    #[must_use]
    pub fn new(max: f32) -> Self {
        Self { current: max }
    }

    /// Points de vie restants (jamais négatifs).
    #[must_use]
    pub fn current(&self) -> f32 {
        self.current
    }

    /// Vrai quand il ne reste plus de vie.
    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.current <= 0.0
    }

    /// Retire `amount` points de vie, sans descendre sous zéro.
    pub fn take_damage(&mut self, amount: f32) {
        self.current = (self.current - amount).max(0.0);
    }
}

fn despawn_dead(mut commands: Commands, entities: Query<(Entity, &Health)>) {
    for (entity, health) in &entities {
        if health.is_dead() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_lowers_health() {
        let mut health = Health::new(3.0);
        health.take_damage(1.0);
        assert!((health.current() - 2.0).abs() < 1e-6);
        assert!(!health.is_dead());
    }

    #[test]
    fn health_never_goes_below_zero() {
        let mut health = Health::new(1.0);
        health.take_damage(5.0);
        assert!(health.current().abs() < 1e-6);
        assert!(health.is_dead());
    }

    #[test]
    fn dead_entities_disappear() {
        let mut app = App::new();
        app.add_plugins(HealthPlugin);
        let mut health = Health::new(1.0);
        health.take_damage(1.0);
        let dead = app.world_mut().spawn(health).id();
        let alive = app.world_mut().spawn(Health::new(1.0)).id();

        app.update();

        assert!(app.world().get_entity(dead).is_err());
        assert!(app.world().get_entity(alive).is_ok());
    }
}
