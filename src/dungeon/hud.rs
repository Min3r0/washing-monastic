//! La graine de l'étage, affichée à l'écran pour pouvoir la partager.

use bevy::prelude::*;

use super::FloorSeed;
use crate::run::RunScoped;

/// Marge entre les textes et le bord de la fenêtre, en pixels.
const SCREEN_MARGIN: f32 = 12.0;
/// Taille du texte de la graine.
const SEED_FONT_SIZE: f32 = 20.0;

/// Texte qui affiche la graine de l'étage.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct SeedLabel;

/// Affiche la graine en haut à gauche de l'écran.
pub(super) fn spawn_seed_label(mut commands: Commands, seed: Res<FloorSeed>) {
    commands.spawn((
        SeedLabel,
        Text::new(format!("Graine : {}", seed.0)),
        TextFont::from_font_size(SEED_FONT_SIZE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(SCREEN_MARGIN),
            left: Val::Px(SCREEN_MARGIN),
            ..default()
        },
    ));
}
