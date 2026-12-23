//! Le dernier périphérique utilisé : clavier et souris, ou manette. Les
//! consignes à l'écran montrent ses touches.

use bevy::prelude::*;
use bevy::window::CursorMoved;

use super::aim::STICK_DEADZONE;

/// Ce que le joueur a utilisé en dernier.
///
/// Les touches à afficher se demandent avec `confirm_key` et `prayer_key`,
/// écrites à côté des vraies touches dans `confirm` et `prayers`.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum InputDevice {
    /// Clavier et souris.
    #[default]
    KeyboardMouse,
    /// Manette.
    Gamepad,
}

/// Déplacement du curseur en une image, en pixels, en dessous duquel on l'ignore :
/// une table qui vibre ne doit pas changer les touches affichées.
const MOUSE_JITTER: f32 = 3.0;

pub(super) fn detect_input_device(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursor_moves: MessageReader<CursorMoved>,
    gamepads: Query<&Gamepad>,
    mut device: ResMut<InputDevice>,
) {
    let cursor_motion: Vec2 = cursor_moves.read().filter_map(|moved| moved.delta).sum();
    // La manette d'abord : un stick tenu ne clignote pas avec la souris.
    if gamepads.iter().any(is_used) {
        device.set_if_neq(InputDevice::Gamepad);
    } else if keyboard.get_just_pressed().next().is_some()
        || mouse.get_just_pressed().next().is_some()
        || cursor_motion.length() >= MOUSE_JITTER
    {
        device.set_if_neq(InputDevice::KeyboardMouse);
    }
}

/// Vrai si le joueur vient d'appuyer sur un bouton ou incline un stick.
fn is_used(gamepad: &Gamepad) -> bool {
    gamepad.get_just_pressed().next().is_some()
        || [gamepad.left_stick(), gamepad.right_stick()]
            .iter()
            .any(|stick| stick.length() >= STICK_DEADZONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_app(device: InputDevice) -> App {
        let mut app = App::new();
        app.insert_resource(device)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<CursorMoved>()
            .add_systems(Update, detect_input_device);
        app
    }

    fn device_after(mut app: App) -> InputDevice {
        app.update();
        *app.world().resource::<InputDevice>()
    }

    fn move_cursor(app: &mut App, distance: f32) {
        app.world_mut().write_message(CursorMoved {
            window: Entity::PLACEHOLDER,
            position: Vec2::ZERO,
            delta: Some(Vec2::X * distance),
        });
    }

    fn gamepad_with_left_stick(tilt: f32) -> Gamepad {
        let mut gamepad = Gamepad::default();
        gamepad.analog_mut().set(GamepadAxis::LeftStickX, tilt);
        gamepad
    }

    #[test]
    fn a_gamepad_button_switches_to_the_gamepad() {
        let mut app = test_app(InputDevice::KeyboardMouse);
        let mut gamepad = Gamepad::default();
        gamepad.digital_mut().press(GamepadButton::South);
        app.world_mut().spawn(gamepad);
        assert_eq!(device_after(app), InputDevice::Gamepad);
    }

    #[test]
    fn a_tilted_stick_switches_but_a_resting_one_does_not() {
        for (tilt, expected) in [
            (0.1, InputDevice::KeyboardMouse),
            (0.8, InputDevice::Gamepad),
        ] {
            let mut app = test_app(InputDevice::KeyboardMouse);
            app.world_mut().spawn(gamepad_with_left_stick(tilt));
            assert_eq!(device_after(app), expected, "stick à {tilt}");
        }
    }

    #[test]
    fn a_key_or_a_click_switches_back_to_the_keyboard() {
        let mut app = test_app(InputDevice::Gamepad);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        assert_eq!(device_after(app), InputDevice::KeyboardMouse);

        let mut app = test_app(InputDevice::Gamepad);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        assert_eq!(device_after(app), InputDevice::KeyboardMouse);
    }

    #[test]
    fn only_a_real_mouse_move_switches_back() {
        for (distance, expected) in [
            (1.0, InputDevice::Gamepad),
            (20.0, InputDevice::KeyboardMouse),
        ] {
            let mut app = test_app(InputDevice::Gamepad);
            move_cursor(&mut app, distance);
            assert_eq!(device_after(app), expected, "souris de {distance}");
        }
    }

    #[test]
    fn a_held_stick_wins_over_the_mouse() {
        let mut app = test_app(InputDevice::Gamepad);
        app.world_mut().spawn(gamepad_with_left_stick(1.0));
        move_cursor(&mut app, 20.0);
        assert_eq!(device_after(app), InputDevice::Gamepad);
    }

    #[test]
    fn nothing_used_changes_nothing() {
        assert_eq!(
            device_after(test_app(InputDevice::Gamepad)),
            InputDevice::Gamepad
        );
    }
}
