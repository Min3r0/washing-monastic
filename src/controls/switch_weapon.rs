//! Changer d'arme : Tab au clavier, (Y) à la manette.
//!
//! Provisoire : plus tard, l'arme se choisira au monastère, avant la run.

use bevy::prelude::*;

/// Vrai uniquement à l'image où le joueur demande à changer d'arme.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SwitchWeaponIntent(pub bool);

const SWITCH_KEY: KeyCode = KeyCode::Tab;
/// `North` est le bouton du haut : (Y) sur une manette Xbox, triangle sur une manette Sony.
const SWITCH_BUTTON: GamepadButton = GamepadButton::North;

pub(super) fn read_switch_weapon_intent(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut switch: ResMut<SwitchWeaponIntent>,
) {
    switch.0 = keyboard.just_pressed(SWITCH_KEY)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(SWITCH_BUTTON));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn switch_after(keyboard: ButtonInput<KeyCode>) -> bool {
        let mut app = App::new();
        app.insert_resource(keyboard)
            .init_resource::<SwitchWeaponIntent>()
            .add_systems(Update, read_switch_weapon_intent);
        app.update();
        app.world().resource::<SwitchWeaponIntent>().0
    }

    #[test]
    fn pressing_tab_switches() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::Tab);
        assert!(switch_after(keyboard));
    }

    #[test]
    fn holding_tab_does_not_switch_again() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::Tab);
        keyboard.clear(); // La touche reste enfoncée, mais n'est plus « nouvelle ».
        assert!(!switch_after(keyboard));
    }
}
