//! La fin de l'étage : une annonce, puis le retour au monastère quand le
//! joueur valide.
//!
//! Les textes n'ont pas d'accents : la police par défaut de Bevy ne les a pas.

use bevy::prelude::*;

use super::rooms::{RoomStatus, floor_purified};
use crate::controls::ConfirmIntent;
use crate::run::{RunScoped, RunState};

/// Annonce affichée quand tout l'étage est purifié.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct FloorPurifiedBanner;

const TITLE_FONT_SIZE: f32 = 48.0;
const HINT_FONT_SIZE: f32 = 24.0;
/// Hauteur de l'annonce, en pourcentage de la fenêtre depuis le haut.
const TOP_PERCENT: f32 = 20.0;
/// Espace entre l'annonce et la consigne, en pixels.
const TEXT_GAP: f32 = 12.0;
/// Doré de l'annonce.
const TITLE_COLOR: Color = Color::srgb(0.95, 0.85, 0.45);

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
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(TOP_PERCENT),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(TEXT_GAP),
            ..default()
        },
        children![
            (
                Text::new("Etage purifie !"),
                TextFont::from_font_size(TITLE_FONT_SIZE),
                TextColor(TITLE_COLOR),
            ),
            (
                Text::new("Espace ou (A) pour rentrer au monastere"),
                TextFont::from_font_size(HINT_FONT_SIZE),
            ),
        ],
    ));
}

/// Ramène le moine au monastère quand le joueur valide sous l'annonce.
pub(super) fn leave_purified_floor(
    confirm: Res<ConfirmIntent>,
    banners: Query<(), With<FloorPurifiedBanner>>,
    mut next_state: ResMut<NextState<RunState>>,
) {
    if confirm.0 && !banners.is_empty() {
        next_state.set(RunState::Monastery);
    }
}
