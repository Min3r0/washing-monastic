//! La graine de l'étage et la difficulté de la run, affichées à l'écran : il
//! faut les deux pour partager une run.

use bevy::prelude::*;

use super::FloorSeed;
use crate::penances::Penances;
use crate::run::RunScoped;

/// Marge entre les textes et le bord de la fenêtre, en pixels.
const SCREEN_MARGIN: f32 = 12.0;
/// Taille du texte de la graine.
const SEED_FONT_SIZE: f32 = 20.0;

/// Texte qui affiche la graine de l'étage et la difficulté.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct SeedLabel;

/// Affiche la graine et la difficulté en haut à gauche de l'écran.
pub(super) fn spawn_seed_label(
    mut commands: Commands,
    seed: Res<FloorSeed>,
    penances: Res<Penances>,
) {
    commands.spawn((
        SeedLabel,
        Text::new(format!(
            "Graine : {} - Difficulté : {}",
            seed.0,
            penances.level()
        )),
        TextFont::from_font_size(SEED_FONT_SIZE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(SCREEN_MARGIN),
            left: Val::Px(SCREEN_MARGIN),
            ..default()
        },
    ));
}
