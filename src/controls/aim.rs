//! Visée et tir : souris (viser au curseur, clic gauche pour tirer)
//! ou manette en « twin-stick » (le stick droit vise et tire en même temps).

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::MainCamera;

/// Où le joueur vise.
///
/// La souris donne un point du monde (le curseur), la manette une direction
/// (le stick droit) : la conversion en direction se fait avec
/// [`AimIntent::direction_from`], qui connaît la position du tireur.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub enum AimIntent {
    /// Aucune visée (curseur hors de la fenêtre, stick au repos).
    #[default]
    None,
    /// Viser un point du monde, en pixels (le curseur de la souris).
    AtPoint(Vec2),
    /// Viser dans une direction (le stick droit), longueur quelconque.
    Direction(Vec2),
}

impl AimIntent {
    /// Direction de tir normalisée (longueur 1) pour un tireur placé en `origin`.
    ///
    /// Renvoie `None` s'il n'y a pas de visée, ou si le curseur est
    /// exactement sur le tireur (aucune direction possible).
    #[must_use]
    pub fn direction_from(self, origin: Vec2) -> Option<Vec2> {
        match self {
            Self::None => None,
            Self::AtPoint(target) => (target - origin).try_normalize(),
            Self::Direction(direction) => direction.try_normalize(),
        }
    }
}

/// Vrai tant que le joueur demande à tirer.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FireIntent(pub bool);

/// Inclinaison minimale d'un stick pour viser, tirer ou compter comme
/// utilisé : en dessous, on ignore le léger jeu mécanique d'un stick au repos.
pub(super) const STICK_DEADZONE: f32 = 0.3;

/// Bouton de souris qui tire.
const FIRE_MOUSE_BUTTON: MouseButton = MouseButton::Left;

pub(super) fn read_aim_intent(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    gamepads: Query<&Gamepad>,
    mut aim: ResMut<AimIntent>,
) {
    // La manette a la priorité : si le stick droit est incliné, c'est lui qui vise.
    if let Some(direction) = gamepads.iter().find_map(|g| stick_aim(g.right_stick())) {
        *aim = AimIntent::Direction(direction);
        return;
    }

    *aim = cursor_world_position(&windows, &cameras).map_or(AimIntent::None, AimIntent::AtPoint);
}

pub(super) fn read_fire_intent(
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    mut fire: ResMut<FireIntent>,
) {
    let stick_fires = gamepads
        .iter()
        .any(|g| stick_aim(g.right_stick()).is_some());
    fire.0 = mouse.pressed(FIRE_MOUSE_BUTTON) || stick_fires;
}

/// Direction du stick s'il est assez incliné, sinon `None`.
fn stick_aim(stick: Vec2) -> Option<Vec2> {
    (stick.length() >= STICK_DEADZONE).then_some(stick)
}

/// Position du curseur dans le monde du jeu, s'il est dans la fenêtre.
///
/// Le curseur est donné en pixels de la fenêtre (origine en haut à gauche) :
/// la caméra sait le convertir en coordonnées du monde.
fn cursor_world_position(
    windows: &Query<&Window, With<PrimaryWindow>>,
    cameras: &Query<(&Camera, &GlobalTransform), With<MainCamera>>,
) -> Option<Vec2> {
    let cursor = windows.single().ok()?.cursor_position()?;
    let (camera, camera_transform) = cameras.single().ok()?;
    camera.viewport_to_world_2d(camera_transform, cursor).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_aim_gives_no_direction() {
        assert_eq!(AimIntent::None.direction_from(Vec2::ZERO), None);
    }

    #[test]
    fn aiming_at_a_point_gives_a_unit_direction_towards_it() {
        let aim = AimIntent::AtPoint(Vec2::new(10.0, 50.0));
        assert_eq!(aim.direction_from(Vec2::new(10.0, 0.0)), Some(Vec2::Y));
    }

    #[test]
    fn aiming_at_the_shooter_gives_no_direction() {
        let aim = AimIntent::AtPoint(Vec2::ONE);
        assert_eq!(aim.direction_from(Vec2::ONE), None);
    }

    #[test]
    fn stick_direction_is_normalized() {
        let aim = AimIntent::Direction(Vec2::new(0.0, -0.5));
        assert_eq!(aim.direction_from(Vec2::ZERO), Some(Vec2::NEG_Y));
    }

    #[test]
    fn resting_stick_does_not_aim() {
        assert_eq!(stick_aim(Vec2::new(0.1, 0.1)), None);
    }

    #[test]
    fn tilted_stick_aims() {
        assert_eq!(stick_aim(Vec2::X), Some(Vec2::X));
    }
}
