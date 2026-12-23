//! Prières : 1 et 2 au clavier, LB et RB à la manette, pour les réciter ;
//! 3 et 4, ou la croix directionnelle, pour en changer.
//!
//! Changer de prière en pleine run est provisoire : plus tard, elles se
//! choisiront au monastère, avant la run.

use bevy::prelude::*;

/// Nombre de prières que le moine emporte.
pub const PRAYER_SLOTS: usize = 2;

/// Ce que le joueur demande pour chacune des prières emportées.
///
/// Vrai uniquement à l'image où la touche vient d'être enfoncée.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PrayerIntent {
    /// Réciter la prière de cette case.
    pub recite: [bool; PRAYER_SLOTS],
    /// Mettre une autre prière dans cette case.
    pub change: [bool; PRAYER_SLOTS],
}

// Les chiffres de la rangée du haut, repérés par leur position : « & » et
// « é » sur un clavier AZERTY, sans avoir à tenir Maj.
const RECITE_KEYS: [KeyCode; PRAYER_SLOTS] = [KeyCode::Digit1, KeyCode::Digit2];
const CHANGE_KEYS: [KeyCode; PRAYER_SLOTS] = [KeyCode::Digit3, KeyCode::Digit4];
/// LB et RB, les gâchettes du haut : les pouces restent sur les sticks.
const RECITE_BUTTONS: [GamepadButton; PRAYER_SLOTS] =
    [GamepadButton::LeftTrigger, GamepadButton::RightTrigger];
const CHANGE_BUTTONS: [GamepadButton; PRAYER_SLOTS] =
    [GamepadButton::DPadLeft, GamepadButton::DPadRight];

pub(super) fn read_prayer_intent(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut intent: ResMut<PrayerIntent>,
) {
    let pressed = |key: KeyCode, button: GamepadButton| {
        keyboard.just_pressed(key) || gamepads.iter().any(|gamepad| gamepad.just_pressed(button))
    };
    for slot in 0..PRAYER_SLOTS {
        intent.recite[slot] = pressed(RECITE_KEYS[slot], RECITE_BUTTONS[slot]);
        intent.change[slot] = pressed(CHANGE_KEYS[slot], CHANGE_BUTTONS[slot]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn intent_after(keyboard: ButtonInput<KeyCode>) -> PrayerIntent {
        let mut app = App::new();
        app.insert_resource(keyboard)
            .init_resource::<PrayerIntent>()
            .add_systems(Update, read_prayer_intent);
        app.update();
        *app.world().resource::<PrayerIntent>()
    }

    #[test]
    fn each_slot_has_its_own_keys() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::Digit2);
        keyboard.press(KeyCode::Digit3);
        let intent = intent_after(keyboard);
        assert_eq!(intent.recite, [false, true]);
        assert_eq!(intent.change, [true, false]);
    }

    #[test]
    fn holding_a_key_does_not_recite_again() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::Digit1);
        keyboard.clear(); // La touche reste enfoncée, mais n'est plus « nouvelle ».
        assert_eq!(intent_after(keyboard), PrayerIntent::default());
    }
}
