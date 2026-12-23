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
    /// Par combien les dégâts reçus sont multipliés (1 : dégâts normaux).
    fragility: f32,
    /// Nombre de coups que le bouclier peut encore arrêter.
    shield: u8,
    /// Par combien ils le sont encore si elle est lavée (1 : elle est sèche).
    /// À part, car la bénédiction règle `fragility` à chaque image.
    washed_factor: f32,
    /// Par combien les soins reçus sont multipliés (1 : soins normaux).
    healing_factor: f32,
    /// Par combien ils le sont encore selon la force de l'attaquant.
    might: f32,
    /// Le prochain coup reçu sera critique.
    is_exposed: bool,
    /// Un coup critique vient de porter, et il reste à le montrer.
    was_struck_critically: bool,
}

/// Par combien un coup critique multiplie les dégâts.
const CRITICAL_FACTOR: f32 = 2.0;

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
            fragility: 1.0,
            shield: 0,
            washed_factor: 1.0,
            healing_factor: 1.0,
            might: 1.0,
            is_exposed: false,
            was_struck_critically: false,
        }
    }

    /// Multiplie les soins à venir par `factor`.
    #[must_use]
    pub fn with_healing_factor(mut self, factor: f32) -> Self {
        self.healing_factor = factor;
        self
    }

    /// Multiplie par `factor` sa vie, actuelle et maximale.
    pub fn toughen(&mut self, factor: f32) {
        self.current *= factor;
        self.max *= factor;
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

    /// Subit un coup de `amount` points, sans descendre sous zéro. S'il
    /// reste du bouclier, il arrête le coup en entier.
    pub fn take_damage(&mut self, amount: f32) {
        if self.shield > 0 {
            self.shield -= 1;
            return;
        }
        let mut damage = amount * self.fragility * self.washed_factor * self.might;
        if self.is_exposed {
            damage *= CRITICAL_FACTOR;
            self.was_struck_critically = true;
        }
        self.current = (self.current - damage).max(0.0);
    }

    /// Rend `amount` points de vie (plus ou moins, selon son facteur de
    /// soins), sans dépasser le maximum.
    pub fn heal(&mut self, amount: f32) {
        self.current = (self.current + amount * self.healing_factor).min(self.max);
    }

    /// Multiplie par `fragility` les dégâts des prochains coups reçus.
    ///
    /// Régler les dégâts du côté de la cible vaut pour toutes les armes à la
    /// fois, sans que chacune ait à connaître les bonus du moine.
    pub fn set_fragility(&mut self, fragility: f32) {
        self.fragility = fragility;
    }

    /// Multiplie par `factor` les dégâts des prochains coups reçus, en plus
    /// de la fragilité : une cible lavée face à un moine béni cumule les deux.
    pub(super) fn set_washed_factor(&mut self, factor: f32) {
        self.washed_factor = factor;
    }

    /// Prépare les coups de cette image : leur force, et s'ils sont critiques.
    ///
    /// Comme la fragilité, c'est réglé du côté de la cible : cela vaut pour
    /// toutes les armes et toutes les prières.
    pub fn face_blows(&mut self, might: f32, critical: bool) {
        self.might = might;
        self.is_exposed = critical;
    }

    /// Dit si un coup critique a porté depuis la dernière fois.
    pub(super) fn take_critical_strike(&mut self) -> bool {
        std::mem::take(&mut self.was_struck_critically)
    }

    /// Nombre de coups que le bouclier peut encore arrêter.
    #[must_use]
    pub fn shield(&self) -> u8 {
        self.shield
    }

    /// Protège des `hits` prochains coups.
    pub fn raise_shield(&mut self, hits: u8) {
        self.shield = hits;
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
    fn being_washed_adds_to_fragility() {
        let mut health = Health::new(10.0);
        health.set_washed_factor(1.5);
        health.set_fragility(2.0);
        health.take_damage(1.0);
        assert!((health.current() - 7.0).abs() < 1e-6);
        // La fin de la bénédiction ne sèche pas la cible.
        health.set_fragility(1.0);
        health.take_damage(2.0);
        assert!((health.current() - 4.0).abs() < 1e-6);
    }

    #[test]
    fn health_never_goes_below_zero() {
        let mut health = Health::new(1.0);
        health.take_damage(5.0);
        assert!(health.current().abs() < 1e-6);
        assert!(health.is_dead());
    }

    #[test]
    fn healing_stops_at_full_health() {
        let mut health = Health::new(6.0);
        health.take_damage(3.0);
        health.heal(2.0);
        assert!((health.current() - 5.0).abs() < 1e-6);
        health.heal(2.0);
        assert!((health.current() - 6.0).abs() < 1e-6);
    }

    #[test]
    fn a_healing_factor_changes_what_is_healed() {
        let mut health = Health::new(6.0).with_healing_factor(0.5);
        health.take_damage(4.0);
        health.heal(2.0);
        assert!((health.current() - 3.0).abs() < 1e-6);
    }

    #[test]
    fn toughening_keeps_the_same_share_of_health() {
        let mut health = Health::new(4.0);
        health.take_damage(1.0);
        health.toughen(2.0);
        assert!((health.current() - 6.0).abs() < 1e-6);
        assert!((health.fraction() - 0.75).abs() < 1e-6);
    }

    #[test]
    fn a_shield_stops_whole_hits_then_runs_out() {
        let mut health = Health::new(3.0);
        health.raise_shield(1);
        health.take_damage(2.0);
        assert!((health.current() - 3.0).abs() < 1e-6);
        assert_eq!(health.shield(), 0);
        health.take_damage(2.0);
        assert!((health.current() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fragile_targets_take_more_damage() {
        let mut health = Health::new(3.0);
        health.set_fragility(1.5);
        health.take_damage(1.0);
        assert!((health.current() - 1.5).abs() < 1e-6);
    }

    #[test]
    fn might_and_critical_hits_multiply_the_damage() {
        let mut health = Health::new(10.0);
        health.face_blows(1.5, false);
        health.take_damage(1.0);
        assert!((health.current() - 8.5).abs() < 1e-6);
        assert!(!health.take_critical_strike());

        health.face_blows(1.5, true);
        health.take_damage(1.0);
        assert!((health.current() - 5.5).abs() < 1e-6);
        assert!(health.take_critical_strike());
        assert!(!health.take_critical_strike(), "montré une seule fois");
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
