//! Souffle : un coup qui touche d'un seul coup tout ce qui se trouve dans un
//! cercle (explosion, atterrissage, cri, coup d'épée).
//!
//! On le fait apparaître à l'endroit voulu avec une [`Team`] et un
//! `Transform` : il frappe une fois, puis disparaît.

use bevy::prelude::*;

use super::recovery::inflict;
use super::{CombatSet, Health, HitRecovery, Hitbox, MissalGuard, Team};
use crate::run::RunScoped;

/// Applique les dégâts des souffles.
pub(super) struct BlastPlugin;

impl Plugin for BlastPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, resolve_blasts.in_set(CombatSet::ResolveHits));
    }
}

/// Un coup en cercle, centré sur l'entité, contre le camp adverse.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(RunScoped, Transform)]
pub struct Blast {
    /// Rayon du cercle, en pixels.
    pub radius: f32,
    /// Points de vie retirés à chaque cible.
    pub damage: f32,
}

fn resolve_blasts(
    mut commands: Commands,
    blasts: Query<(Entity, &Blast, &Team, &Transform)>,
    mut targets: Query<(
        &Transform,
        &Hitbox,
        &Team,
        &mut Health,
        Option<&mut HitRecovery>,
        Option<&MissalGuard>,
    )>,
) {
    for (entity, blast, blast_team, blast_transform) in &blasts {
        let center = blast_transform.translation.truncate();
        let circle = Hitbox {
            radius: blast.radius,
        };
        for (transform, hitbox, team, mut health, mut recovery, guard) in &mut targets {
            let position = transform.translation.truncate();
            let is_blocked = guard.is_some_and(|guard| guard.covers(position, center));
            if team != blast_team
                && !health.is_dead()
                && !is_blocked
                && circle.overlaps(center, *hitbox, position)
            {
                inflict(&mut health, recovery.as_deref_mut(), blast.damage);
            }
        }
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLAST: Blast = Blast {
        radius: 50.0,
        damage: 2.0,
    };

    /// La vie qui reste à une cible de 5 points après un souffle au centre.
    fn health_after_blast(team: Team, distance: f32) -> f32 {
        let mut app = App::new();
        app.add_plugins(BlastPlugin);
        app.world_mut().spawn((BLAST, Team::Enemies));
        let target = app
            .world_mut()
            .spawn((
                team,
                Hitbox { radius: 20.0 },
                Health::new(5.0),
                Transform::from_xyz(distance, 0.0, 0.0),
            ))
            .id();
        // Deux images : le souffle ne doit frapper qu'une fois.
        app.update();
        app.update();
        app.world()
            .get::<Health>(target)
            .map_or(f32::NAN, Health::current)
    }

    #[test]
    fn it_strikes_once_whoever_stands_in_the_circle() {
        assert!((health_after_blast(Team::Monk, 65.0) - 3.0).abs() < 1e-6);
    }

    #[test]
    fn it_spares_those_outside_and_its_own_side() {
        assert!((health_after_blast(Team::Monk, 75.0) - 5.0).abs() < 1e-6);
        assert!((health_after_blast(Team::Enemies, 0.0) - 5.0).abs() < 1e-6);
    }
}
