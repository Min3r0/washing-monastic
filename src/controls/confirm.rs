//! Validation (dans les menus et l'écran de fin) : Entrée ou Espace au
//! clavier, (A) ou Start à la manette.

use bevy::prelude::*;

use super::InputDevice;

/// Vrai uniquement à l'image où le joueur valide (la touche vient d'être
/// enfoncée) : garder la touche appuyée ne valide pas en boucle.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ConfirmIntent(pub bool);

const CONFIRM_KEYS: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space];
/// `South` est le bouton du bas : (A) sur une manette Xbox, (X) sur une manette Sony.
const CONFIRM_BUTTONS: [GamepadButton; 2] = [GamepadButton::South, GamepadButton::Start];

impl InputDevice {
    /// La touche de validation à écrire à l'écran.
    #[must_use]
    pub const fn confirm_key(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Espace",
            Self::Gamepad => "(A)",
        }
    }
}

pub(super) fn read_confirm_intent(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut confirm: ResMut<ConfirmIntent>,
) {
    confirm.0 = keyboard.any_just_pressed(CONFIRM_KEYS)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.any_just_pressed(CONFIRM_BUTTONS));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn confirm_after(keyboard: ButtonInput<KeyCode>) -> bool {
        let mut app = App::new();
        app.insert_resource(keyboard)
            .init_resource::<ConfirmIntent>()
            .add_systems(Update, read_confirm_intent);
        app.update();
        app.world().resource::<ConfirmIntent>().0
    }

    #[test]
    fn pressing_enter_confirms() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::Enter);
        assert!(confirm_after(keyboard));
    }

    #[test]
    fn holding_a_key_does_not_confirm_again() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::Space);
        keyboard.clear(); // La touche reste enfoncée, mais n'est plus « nouvelle ».
        assert!(!confirm_after(keyboard));
    }

    #[test]
    fn other_keys_do_not_confirm() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::KeyW);
        assert!(!confirm_after(keyboard));
    }
}
