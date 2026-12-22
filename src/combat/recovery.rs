//! Répit après un coup : une entité blessée devient intouchable un court
//! instant, et clignote pour que le joueur le voie.
//!
//! Sans répit, un fonceur collé au moine le toucherait à chaque image et
//! viderait sa vie en une fraction de seconde.

use bevy::prelude::*;

use super::{CombatSet, Health};

/// Fait avancer les répits et fait clignoter les entités qui en profitent.
pub(super) struct RecoveryPlugin;

impl Plugin for RecoveryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (tick_recoveries, blink_while_recovering)
                .chain()
                .in_set(CombatSet::Tick),
        );
    }
}

/// Une entité qui a droit à un répit après chaque coup reçu.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct HitRecovery {
    /// Durée du répit, en secondes.
    duration: f32,
    /// Temps de répit restant, en secondes (0 : on peut la blesser).
    remaining: f32,
}

/// Durée d'un clignotement (une phase visible + une phase cachée), en secondes.
const BLINK_PERIOD: f32 = 0.2;

impl HitRecovery {
    /// Un répit de `duration` secondes après chaque coup.
    #[must_use]
    pub fn new(duration: f32) -> Self {
        Self {
            duration,
            remaining: 0.0,
        }
    }

    /// Vrai pendant le répit : les coups ne font rien.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.remaining > 0.0
    }

    /// Temps écoulé depuis le dernier coup, en secondes, pendant le répit.
    #[must_use]
    pub fn since_hit(&self) -> Option<f32> {
        self.is_active().then_some(self.duration - self.remaining)
    }

    fn start(&mut self) {
        self.remaining = self.duration;
    }

    fn tick(&mut self, delta_secs: f32) {
        self.remaining = (self.remaining - delta_secs).max(0.0);
    }

    /// Faut-il afficher l'entité à cet instant ? Toujours hors du répit,
    /// une moitié de période sur deux pendant.
    fn is_shown(self) -> bool {
        !self.is_active() || self.remaining.rem_euclid(BLINK_PERIOD) < BLINK_PERIOD / 2.0
    }
}

/// Inflige `damage` points de dégâts, sauf pendant un répit. Un coup qui
/// porte lance le répit de l'entité, si elle en a un.
///
/// Renvoie vrai si le coup a porté.
pub(super) fn inflict(
    health: &mut Health,
    recovery: Option<&mut HitRecovery>,
    damage: f32,
) -> bool {
    if recovery.as_ref().is_some_and(|r| r.is_active()) {
        return false;
    }
    health.take_damage(damage);
    if let Some(recovery) = recovery {
        recovery.start();
    }
    true
}

fn tick_recoveries(time: Res<Time>, mut recoveries: Query<&mut HitRecovery>) {
    for mut recovery in &mut recoveries {
        if recovery.is_active() {
            recovery.tick(time.delta_secs());
        }
    }
}

fn blink_while_recovering(mut entities: Query<(&HitRecovery, Option<&Health>, &mut Visibility)>) {
    for (recovery, health, mut visibility) in &mut entities {
        // Un mort ne clignote plus : on doit voir sa chute.
        let is_dead = health.is_some_and(Health::is_dead);
        let wanted = if is_dead || recovery.is_shown() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_starts_the_recovery() {
        let mut health = Health::new(3.0);
        let mut recovery = HitRecovery::new(1.0);

        assert!(inflict(&mut health, Some(&mut recovery), 1.0));

        assert!((health.current() - 2.0).abs() < 1e-6);
        assert!(recovery.is_active());
    }

    #[test]
    fn hits_during_recovery_do_nothing() {
        let mut health = Health::new(3.0);
        let mut recovery = HitRecovery::new(1.0);
        inflict(&mut health, Some(&mut recovery), 1.0);

        assert!(!inflict(&mut health, Some(&mut recovery), 1.0));

        assert!((health.current() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn recovery_ends_after_its_duration() {
        let mut recovery = HitRecovery::new(1.0);
        recovery.start();
        recovery.tick(0.6);
        assert!(recovery.is_active());
        assert!(recovery.since_hit().is_some_and(|t| (t - 0.6).abs() < 1e-6));
        recovery.tick(0.6);
        assert!(!recovery.is_active());
        assert_eq!(recovery.since_hit(), None);
    }

    #[test]
    fn without_recovery_every_hit_counts() {
        let mut health = Health::new(3.0);
        inflict(&mut health, None, 1.0);
        inflict(&mut health, None, 1.0);
        assert!((health.current() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn blinks_only_while_recovering() {
        let mut recovery = HitRecovery::new(1.0);
        assert!(recovery.is_shown());
        recovery.start();
        let mut shown = 0;
        let mut hidden = 0;
        while recovery.is_active() {
            if recovery.is_shown() {
                shown += 1;
            } else {
                hidden += 1;
            }
            recovery.tick(0.05);
        }
        assert!(
            shown > 0 && hidden > 0,
            "{shown} visibles, {hidden} cachées"
        );
        assert!(recovery.is_shown());
    }
}
