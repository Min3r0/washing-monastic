//! La consigne « pour rentrer au monastère », sous l'annonce de victoire et
//! sur l'écran de fin. Elle suit le périphérique du joueur.

use bevy::prelude::*;

use crate::controls::InputDevice;

/// La consigne, écrite par [`write_return_hints`].
#[derive(Component, Debug)]
pub struct ReturnHint;

const FONT_SIZE: f32 = 24.0;

/// La consigne à poser sous le titre d'une fin de run.
#[must_use]
pub fn return_hint() -> impl Bundle {
    (
        ReturnHint,
        Text::default(),
        TextFont::from_font_size(FONT_SIZE),
    )
}

pub(super) fn write_return_hints(
    device: Res<InputDevice>,
    mut hints: Query<&mut Text, With<ReturnHint>>,
) {
    for mut text in &mut hints {
        // Sans accent : la police par défaut de Bevy ne les a pas.
        text.set_if_neq(Text(format!(
            "{} pour rentrer au monastere",
            device.confirm_key()
        )));
    }
}
