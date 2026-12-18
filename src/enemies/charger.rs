//! Fonceur (goule, possédé) : court droit sur le moine.
//!
//! Plus lent que le moine, pour qu'on puisse le distancer en tirant. Au
//! contact, il le frappe.

use bevy::prelude::*;

use super::{Enemy, player_position};
use crate::combat::{ContactDamage, Health, Hitbox, Team};
use crate::player::Player;

/// Prépare l'apparence des fonceurs et les fait courir.
pub(super) struct ChargerPlugin;

impl Plugin for ChargerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_charger_assets)
            .add_systems(Update, move_chargers);
    }
}

/// Comportement de fonceur.
#[derive(Component, Debug)]
pub struct Charger;

/// Vitesse du fonceur, en pixels par seconde (le moine va à 300).
const CHARGER_SPEED: f32 = 170.0;
/// Points de vie : trois hosties pour l'abattre.
const CHARGER_HEALTH: f32 = 3.0;
/// Points de vie retirés au moine à chaque coup au contact.
const CHARGER_CONTACT_DAMAGE: f32 = 1.0;
/// Demi-côté du carré qui représente le fonceur (et rayon de sa hitbox).
const CHARGER_HALF_SIZE: f32 = 18.0;
/// Rouge sang du fonceur.
const CHARGER_COLOR: Color = Color::srgb(0.75, 0.15, 0.15);
/// Le fonceur s'arrête à cette distance du centre du moine : au contact,
/// sans lui passer dessus.
const CONTACT_DISTANCE: f32 = 38.0;

/// Forme et couleur partagées par tous les fonceurs.
#[derive(Resource)]
pub(super) struct ChargerAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

fn load_charger_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(ChargerAssets {
        mesh: meshes.add(Rectangle::from_length(CHARGER_HALF_SIZE * 2.0)),
        material: materials.add(CHARGER_COLOR),
    });
}

/// Fait apparaître un fonceur à `position`.
pub(super) fn spawn_charger(commands: &mut Commands, assets: &ChargerAssets, position: Vec2) {
    commands.spawn((
        Enemy,
        Charger,
        Team::Enemies,
        Hitbox {
            radius: CHARGER_HALF_SIZE,
        },
        Health::new(CHARGER_HEALTH),
        ContactDamage {
            damage: CHARGER_CONTACT_DAMAGE,
        },
        Mesh2d(assets.mesh.clone()),
        MeshMaterial2d(assets.material.clone()),
        Transform::from_translation(position.extend(0.0)),
    ));
}

fn move_chargers(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut chargers: Query<&mut Transform, (With<Charger>, Without<Player>)>,
) {
    let Some(target) = player_position(&players) else {
        return;
    };
    let max_step = CHARGER_SPEED * time.delta_secs();
    for mut transform in &mut chargers {
        let position = transform.translation.truncate();
        transform.translation += charge_step(position, target, max_step).extend(0.0);
    }
}

/// Déplacement du fonceur vers `target`, sans dépasser `max_step` pixels
/// et sans entrer dans le moine.
fn charge_step(position: Vec2, target: Vec2, max_step: f32) -> Vec2 {
    let offset = target - position;
    let room_left = (offset.length() - CONTACT_DISTANCE).max(0.0);
    offset.normalize_or_zero() * max_step.min(room_left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_towards_the_target_at_full_speed() {
        let step = charge_step(Vec2::ZERO, Vec2::new(500.0, 0.0), 10.0);
        assert_eq!(step, Vec2::new(10.0, 0.0));
    }

    #[test]
    fn stops_at_contact_distance() {
        let start = Vec2::new(CONTACT_DISTANCE + 4.0, 0.0);
        let step = charge_step(start, Vec2::ZERO, 10.0);
        assert!(((start + step).length() - CONTACT_DISTANCE).abs() < 1e-4);
    }

    #[test]
    fn does_not_move_when_already_in_contact() {
        let step = charge_step(Vec2::new(10.0, 0.0), Vec2::ZERO, 10.0);
        assert_eq!(step, Vec2::ZERO);
    }
}
