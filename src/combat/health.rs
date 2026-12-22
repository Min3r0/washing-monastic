//! Points de vie : une entité dont la vie tombe à zéro disparaît, sauf si
//! sa mort est gérée ailleurs ([`KeepWhenDead`], comme le moine).

use bevy::prelude::*;

use super::CombatSet;
use crate::sprites::{Clip, SpriteAnimation, one_shot_effect};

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
    max: f32,
    /// Par combien sont multipliés les dégâts reçus.
    damage_factor: f32,
}

/// Une entité qui reste en jeu quand sa vie tombe à zéro, parce qu'un autre
/// module s'occupe de sa mort (le moine : l'écran de fin de run).
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct KeepWhenDead;

/// L'animation de chute d'une entité, jouée à sa place quand elle disparaît.
///
/// L'entité est retirée tout de suite, seule son image reste : une salle est
/// purifiée dès que le dernier ennemi tombe, sans attendre la fin de sa chute.
#[derive(Component, Debug, Clone)]
pub struct DeathClip(pub Clip);

impl Health {
    /// Une entité en pleine forme avec `max` points de vie.
    #[must_use]
    pub fn new(max: f32) -> Self {
        Self {
            current: max,
            max,
            damage_factor: 1.0,
        }
    }

    /// Points de vie quand l'entité est en pleine forme.
    #[must_use]
    pub fn max(&self) -> f32 {
        self.max
    }

    /// Part de la vie restante, de 0 (mort) à 1 (pleine forme).
    #[must_use]
    pub fn fraction(&self) -> f32 {
        if self.max > 0.0 {
            self.current / self.max
        } else {
            0.0
        }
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

    /// Retire `amount` points de vie, sans descendre sous zéro. Une entité
    /// fragilisée en perd davantage.
    pub fn take_damage(&mut self, amount: f32) {
        self.current = (self.current - amount * self.damage_factor).max(0.0);
    }

    /// Multiplie par `factor` tous les dégâts reçus à partir de maintenant
    /// (1 : dégâts normaux).
    pub(super) fn set_damage_factor(&mut self, factor: f32) {
        self.damage_factor = factor;
    }
}

/// Ce qu'il faut savoir d'une entité pour jouer sa chute à sa place.
type FallingLook = (
    &'static DeathClip,
    &'static Transform,
    &'static SpriteAnimation,
);

fn despawn_dead(
    mut commands: Commands,
    entities: Query<(Entity, &Health, Option<FallingLook>), Without<KeepWhenDead>>,
) {
    for (entity, health, look) in &entities {
        if !health.is_dead() {
            continue;
        }
        commands.entity(entity).despawn();
        if let Some((DeathClip(clip), transform, animation)) = look {
            // Il tombe du côté où il regardait.
            let fall = SpriteAnimation::new(clip).mirrored(animation.is_mirrored());
            commands.spawn(one_shot_effect(fall, transform.translation));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::OneShotEffect;

    #[test]
    fn damage_lowers_health() {
        let mut health = Health::new(3.0);
        health.take_damage(1.0);
        assert!((health.current() - 2.0).abs() < 1e-6);
        assert!(!health.is_dead());
    }

    #[test]
    fn a_weakened_entity_loses_more_health() {
        let mut health = Health::new(5.0);
        health.set_damage_factor(1.5);
        health.take_damage(2.0);
        assert!((health.current() - 2.0).abs() < 1e-6);
        health.set_damage_factor(1.0);
        health.take_damage(1.0);
        assert!((health.current() - 1.0).abs() < 1e-6);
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

    #[test]
    fn a_dead_entity_leaves_its_fall_behind() {
        let mut app = App::new();
        app.add_plugins(HealthPlugin);
        let mut health = Health::new(1.0);
        health.take_damage(1.0);
        let place = Transform::from_xyz(10.0, 20.0, 0.0);
        app.world_mut().spawn((
            health,
            DeathClip(Clip::default()),
            SpriteAnimation::default().mirrored(true),
            place,
        ));

        app.update();

        let world = app.world_mut();
        let falls: Vec<(Vec3, bool)> = world
            .query_filtered::<(&Transform, &SpriteAnimation), With<OneShotEffect>>()
            .iter(world)
            .map(|(transform, animation)| (transform.translation, animation.is_mirrored()))
            .collect();
        assert_eq!(falls, vec![(place.translation, true)]);
    }

    #[test]
    fn fraction_follows_damage() {
        let mut health = Health::new(4.0);
        health.take_damage(1.0);
        assert!((health.fraction() - 0.75).abs() < 1e-6);
        assert!((health.max() - 4.0).abs() < 1e-6);
    }

    #[test]
    fn entities_kept_when_dead_stay() {
        let mut app = App::new();
        app.add_plugins(HealthPlugin);
        let mut health = Health::new(1.0);
        health.take_damage(1.0);
        let kept = app.world_mut().spawn((health, KeepWhenDead)).id();

        app.update();

        assert!(app.world().get_entity(kept).is_ok());
    }
}
