//! Prières : A et E au clavier, LB et RB à la manette. En pleine run, ces
//! touches les récitent ; au monastère, elles y mettent une autre prière,
//! améliorent une arme, ou éteignent et allument les cierges des pénitences.

use bevy::prelude::*;

use super::InputDevice;

/// Nombre de prières que le moine emporte.
pub const PRAYER_SLOTS: usize = 2;

/// Ce que le joueur demande pour chacune des prières emportées.
///
/// Vrai uniquement à l'image où la touche vient d'être enfoncée.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PrayerIntent {
    /// Réciter la prière de cette case (en choisir une autre ou acheter la
    /// branche de ce numéro, au monastère).
    pub recite: [bool; PRAYER_SLOTS],
}

// A et E sur un clavier AZERTY, de part et d'autre du Z qui fait avancer.
// Bevy nomme les touches selon leur position sur un clavier QWERTY : `KeyQ`
// est la touche A, alors que `KeyA` est la touche Q, qui va à gauche.
const RECITE_KEYS: [KeyCode; PRAYER_SLOTS] = [KeyCode::KeyQ, KeyCode::KeyE];
/// LB et RB, les gâchettes du haut : les pouces restent sur les sticks.
const RECITE_BUTTONS: [GamepadButton; PRAYER_SLOTS] =
    [GamepadButton::LeftTrigger, GamepadButton::RightTrigger];

impl InputDevice {
    /// La touche de la case `slot` (à partir de 0) à écrire à l'écran.
    #[must_use]
    pub const fn prayer_key(self, slot: usize) -> &'static str {
        let [first, second] = match self {
            Self::KeyboardMouse => ["A", "E"],
            Self::Gamepad => ["LB", "RB"],
        };
        if slot == 0 { first } else { second }
    }
}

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
        keyboard.press(KeyCode::KeyE);
        let intent = intent_after(keyboard);
        assert_eq!(intent.recite, [false, true]);
    }

    #[test]
    fn holding_a_key_does_not_recite_again() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::KeyQ);
        keyboard.clear(); // La touche reste enfoncée, mais n'est plus « nouvelle ».
        assert_eq!(intent_after(keyboard), PrayerIntent::default());
    }
}
