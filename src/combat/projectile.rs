//! Projectiles : avancent en ligne droite puis disparaissent au bout d'un moment.

use bevy::prelude::*;

/// Fait avancer les projectiles et supprime ceux qui ont fini leur course.
pub(super) struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (move_projectiles, despawn_expired_projectiles).chain(),
        );
    }
}

/// Un objet lancé qui avance tout droit.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Projectile {
    /// Vitesse et direction, en pixels par seconde.
    pub velocity: Vec2,
    /// Temps restant avant de disparaître, en secondes.
    pub remaining_lifetime: f32,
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
        if projectile.remaining_lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
