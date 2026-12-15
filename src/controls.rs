//! Contrôles : traduit le clavier et la manette en intentions de jeu.
//!
//! Les autres modules ne lisent jamais les touches directement : ils lisent
//! la ressource [`MovementIntent`]. On peut ainsi changer les touches, ou ajouter
//! un autre périphérique, sans toucher au code du moine.

use bevy::prelude::*;

/// Lit le clavier et la manette à chaque image et remplit [`MovementIntent`].
pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MovementIntent>()
            .add_systems(Update, read_movement_intent.in_set(ControlsSet));
    }
}

/// Groupe des systèmes qui lisent les contrôles.
///
/// Les systèmes qui utilisent les intentions se placent `.after(ControlsSet)`
/// pour toujours lire les valeurs de l'image en cours.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ControlsSet;

/// Direction dans laquelle le joueur veut se déplacer.
///
/// Longueur entre 0 (immobile) et 1 (vitesse maximale) : un stick à moitié
/// incliné donne une longueur de 0,5, donc un moine deux fois plus lent.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct MovementIntent(pub Vec2);

// Bevy nomme les touches selon leur position sur un clavier QWERTY.
// `KeyW` est donc la touche Z sur un clavier AZERTY : on obtient ZQSD
// en France et WASD ailleurs, sans rien configurer.
const UP_KEYS: [KeyCode; 2] = [KeyCode::KeyW, KeyCode::ArrowUp];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::KeyS, KeyCode::ArrowDown];
const LEFT_KEYS: [KeyCode; 2] = [KeyCode::KeyA, KeyCode::ArrowLeft];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::KeyD, KeyCode::ArrowRight];

fn read_movement_intent(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut intent: ResMut<MovementIntent>,
) {
    let stick = gamepads
        .iter()
        .map(Gamepad::left_stick)
        .find(|direction| *direction != Vec2::ZERO)
        .unwrap_or(Vec2::ZERO);

    intent.0 = combine_directions(keyboard_direction(&keyboard), stick);
}

/// Direction donnée par les touches enfoncées (longueur 0 ou 1).
fn keyboard_direction(keyboard: &ButtonInput<KeyCode>) -> Vec2 {
    let axis = |negative: [KeyCode; 2], positive: [KeyCode; 2]| {
        let mut value = 0.0;
        if keyboard.any_pressed(negative) {
            value -= 1.0;
        }
        if keyboard.any_pressed(positive) {
            value += 1.0;
        }
        value
    };

    // `normalize_or_zero` : en diagonale, on ne va pas plus vite qu'en ligne droite.
    Vec2::new(axis(LEFT_KEYS, RIGHT_KEYS), axis(DOWN_KEYS, UP_KEYS)).normalize_or_zero()
}

/// Additionne clavier et manette, sans jamais dépasser la vitesse maximale.
fn combine_directions(keyboard: Vec2, stick: Vec2) -> Vec2 {
    (keyboard + stick).clamp_length_max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard_with(keys: &[KeyCode]) -> ButtonInput<KeyCode> {
        let mut keyboard = ButtonInput::default();
        for key in keys {
            keyboard.press(*key);
        }
        keyboard
    }

    #[test]
    fn no_key_means_no_movement() {
        assert_eq!(keyboard_direction(&keyboard_with(&[])), Vec2::ZERO);
    }

    #[test]
    fn up_key_moves_up() {
        assert_eq!(
            keyboard_direction(&keyboard_with(&[KeyCode::KeyW])),
            Vec2::Y
        );
        assert_eq!(
            keyboard_direction(&keyboard_with(&[KeyCode::ArrowUp])),
            Vec2::Y
        );
    }

    #[test]
    fn opposite_keys_cancel_out() {
        let keyboard = keyboard_with(&[KeyCode::KeyA, KeyCode::KeyD]);
        assert_eq!(keyboard_direction(&keyboard), Vec2::ZERO);
    }

    #[test]
    fn diagonal_is_not_faster() {
        let keyboard = keyboard_with(&[KeyCode::KeyW, KeyCode::KeyD]);
        let length = keyboard_direction(&keyboard).length();
        assert!((length - 1.0).abs() < 1e-6);
    }

    #[test]
    fn half_tilted_stick_gives_half_speed() {
        assert_eq!(
            combine_directions(Vec2::ZERO, Vec2::new(0.5, 0.0)),
            Vec2::new(0.5, 0.0)
        );
    }

    #[test]
    fn keyboard_plus_stick_never_exceeds_full_speed() {
        let combined = combine_directions(Vec2::X, Vec2::X);
        assert!((combined.length() - 1.0).abs() < 1e-6);
    }
}
