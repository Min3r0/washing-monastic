//! Projectiles : avancent en ligne droite puis disparaissent au bout d'un moment.

use bevy::prelude::*;

use super::CombatSet;
use crate::run::RunScoped;

/// Fait avancer les projectiles et supprime ceux qui ont fini leur course.
pub(super) struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                move_projectiles.in_set(CombatSet::MoveProjectiles),
                despawn_expired_projectiles.in_set(CombatSet::Cleanup),
            ),
        );
    }
}

/// Un objet lancé qui avance tout droit.
///
/// Pour savoir qui il peut toucher, on lui ajoute aussi une [`Team`](super::Team)
/// et une [`Hitbox`](super::Hitbox).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(RunScoped)]
pub struct Projectile {
    /// Vitesse et direction, en pixels par seconde.
    pub velocity: Vec2,
    /// Temps restant avant de disparaître, en secondes.
    pub remaining_lifetime: f32,
    /// Points de vie retirés à ce qu'il touche.
    pub damage: f32,
}

impl Projectile {
    /// Vrai quand le projectile a fini sa course (temps écoulé ou cible touchée).
    #[must_use]
    pub fn is_spent(&self) -> bool {
        self.remaining_lifetime <= 0.0
    }

    /// Arrête le projectile : il disparaîtra à la fin de l'image.
    pub fn spend(&mut self) {
        self.remaining_lifetime = 0.0;
    }
}

fn move_projectiles(time: Res<Time>, mut projectiles: Query<(&mut Transform, &mut Projectile)>) {
    let delta = time.delta_secs();
    for (mut transform, mut projectile) in &mut projectiles {
        transform.translation += (projectile.velocity * delta).extend(0.0);
        projectile.remaining_lifetime -= delta;
    }
}

fn despawn_expired_projectiles(mut commands: Commands, projectiles: Query<(Entity, &Projectile)>) {
    for (entity, projectile) in &projectiles {
        if projectile.is_spent() {
            commands.entity(entity).despawn();
        }
    }
}
