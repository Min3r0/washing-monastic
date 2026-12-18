//! Textes à l'écran : la graine de l'étage (pour la partager) et l'annonce
//! de l'étage purifié.

use bevy::prelude::*;

use super::FloorSeed;
use super::rooms::{RoomStatus, floor_purified};
use crate::run::RunScoped;

/// Marge entre les textes et le bord de la fenêtre, en pixels.
const SCREEN_MARGIN: f32 = 12.0;
/// Taille du texte de la graine.
const SEED_FONT_SIZE: f32 = 20.0;
/// Taille de l'annonce de fin d'étage.
const ANNOUNCE_FONT_SIZE: f32 = 48.0;
/// Hauteur de l'annonce, en pourcentage de la fenêtre depuis le haut.
const ANNOUNCE_TOP_PERCENT: f32 = 20.0;
/// Doré de l'annonce de fin d'étage.
const ANNOUNCE_COLOR: Color = Color::srgb(0.95, 0.85, 0.45);

/// Texte qui affiche la graine de l'étage.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct SeedLabel;

/// Annonce affichée quand tout l'étage est purifié.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct FloorPurifiedBanner;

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

/// Annonce la fin de l'étage dès que la dernière salle est purifiée.
pub(super) fn announce_floor_purified(
    mut commands: Commands,
    changed: Query<(), Changed<RoomStatus>>,
    rooms: Query<&RoomStatus>,
    banners: Query<(), With<FloorPurifiedBanner>>,
) {
    if changed.is_empty() || !banners.is_empty() || !floor_purified(&rooms) {
        return;
    }
    info!("Étage purifié !");
    commands.spawn((
        FloorPurifiedBanner,
        Text::new("Étage purifié !"),
        TextFont::from_font_size(ANNOUNCE_FONT_SIZE),
        TextColor(ANNOUNCE_COLOR),
        TextLayout::justify(Justify::Center),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(ANNOUNCE_TOP_PERCENT),
            width: Val::Percent(100.0),
            ..default()
        },
    ));
}
