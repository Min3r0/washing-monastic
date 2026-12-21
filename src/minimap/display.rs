//! Dessin de la minicarte, en haut à droite de l'écran : un rectangle par
//! salle et par couloir révélés, un cadre doré autour de la salle du moine,
//! et un point blanc pour le moine lui-même.

use bevy::prelude::*;

use super::ExploredRooms;
use super::plan::{MinimapProjection, RoomReveal, corridor_revealed, reveal_rooms, room_at};
use crate::dungeon::{CurrentFloor, Room, RoomKind, RoomStatus};
use crate::player::Player;
use crate::run::RunScoped;

/// Taille de la zone où l'étage est dessiné, en pixels d'écran.
const FRAME_SIZE: Vec2 = Vec2::new(220.0, 160.0);
/// Marge entre le bord du cadre et l'étage dessiné.
const FRAME_PADDING: f32 = 8.0;
/// Marge entre le cadre et le bord de la fenêtre (comme la graine).
const SCREEN_MARGIN: f32 = 12.0;
/// Échelle maximale : un petit étage ne remplit pas tout le cadre avec
/// des salles énormes.
const MAX_SCALE: f32 = 0.05;
/// Côté du point qui représente le moine.
const MARKER_SIZE: f32 = 6.0;
/// Épaisseur du cadre doré autour de la salle du moine.
const CURRENT_ROOM_BORDER: f32 = 2.0;

/// Fond translucide du cadre : on devine le jeu derrière.
const BACKGROUND_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
/// Salle devinée, jamais visitée.
const GLIMPSED_COLOR: Color = Color::srgb(0.30, 0.29, 0.33);
/// Salle du boss devinée : on la reconnaît à sa teinte.
const GLIMPSED_BOSS_COLOR: Color = Color::srgb(0.42, 0.16, 0.17);
/// Salle visitée mais encore souillée.
const SOILED_COLOR: Color = Color::srgb(0.45, 0.43, 0.50);
/// Salle du boss visitée.
const BOSS_COLOR: Color = Color::srgb(0.70, 0.22, 0.22);
/// Salle purifiée : claire, comme son sol en jeu.
const PURIFIED_COLOR: Color = Color::srgb(0.82, 0.79, 0.70);
/// Couloir révélé.
const CORRIDOR_COLOR: Color = Color::srgb(0.55, 0.53, 0.50);
/// Cadre de la salle où se trouve le moine.
const CURRENT_ROOM_COLOR: Color = Color::srgb(0.95, 0.85, 0.45);
/// Le point du moine.
const MARKER_COLOR: Color = Color::WHITE;

/// Le cadre de la minicarte, qui garde la façon de placer l'étage dedans.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct Minimap {
    projection: MinimapProjection,
}

/// La salle `index` dessinée sur la minicarte.
#[derive(Component, Debug)]
pub(super) struct MinimapRoom {
    /// Index de la salle dans le plan de l'étage.
    pub(super) index: usize,
}

/// Le couloir `index` dessiné sur la minicarte.
#[derive(Component, Debug)]
pub(super) struct MinimapCorridor {
    index: usize,
}

/// Le point qui montre où est le moine.
#[derive(Component, Debug)]
pub(super) struct MinimapMarker;

/// Dessine la minicarte d'un nouvel étage, entièrement cachée : elle se
/// révèle au fil de l'exploration.
pub(super) fn spawn_minimap(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    mut explored: ResMut<ExploredRooms>,
) {
    let floor = &floor.0;
    explored.0 = vec![false; floor.rooms.len()];
    let projection = MinimapProjection::fit(floor, FRAME_SIZE, MAX_SCALE);
    let frame = Vec2::splat(FRAME_PADDING * 2.0) + FRAME_SIZE;

    commands
        .spawn((
            Minimap { projection },
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(SCREEN_MARGIN),
                right: Val::Px(SCREEN_MARGIN),
                width: Val::Px(frame.x),
                height: Val::Px(frame.y),
                ..default()
            },
            BackgroundColor(BACKGROUND_COLOR),
        ))
        .with_children(|parent| {
            // Les couloirs d'abord : les salles se dessinent par-dessus.
            for (index, corridor) in floor.corridors.iter().enumerate() {
                parent.spawn((
                    MinimapCorridor { index },
                    placed_node(projection.rect(corridor.floor)),
                    BackgroundColor(CORRIDOR_COLOR),
                    Visibility::Hidden,
                ));
            }
            for (index, room) in floor.rooms.iter().enumerate() {
                let mut node = placed_node(projection.rect(room.floor));
                node.border = UiRect::all(Val::Px(CURRENT_ROOM_BORDER));
                parent.spawn((
                    MinimapRoom { index },
                    node,
                    BackgroundColor(GLIMPSED_COLOR),
                    BorderColor::all(Color::NONE),
                    Visibility::Hidden,
                ));
            }
            parent.spawn((
                MinimapMarker,
                placed_node(Rect::from_center_size(Vec2::ZERO, Vec2::splat(MARKER_SIZE))),
                BackgroundColor(MARKER_COLOR),
            ));
        });
}

/// Un nœud d'interface posé à `rect`, en pixels depuis le coin haut gauche
/// de la zone de dessin.
fn placed_node(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(rect.min.x + FRAME_PADDING),
        top: Val::Px(rect.min.y + FRAME_PADDING),
        width: Val::Px(rect.width()),
        height: Val::Px(rect.height()),
        ..default()
    }
}

/// Montre les salles révélées, avec leur état, et encadre celle du moine.
pub(super) fn update_minimap_rooms(
    floor: Res<CurrentFloor>,
    explored: Res<ExploredRooms>,
    players: Query<&Transform, With<Player>>,
    rooms: Query<(&Room, &RoomStatus)>,
    mut cells: Query<(
        &MinimapRoom,
        &mut Visibility,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    let floor = &floor.0;
    let reveals = reveal_rooms(floor, &explored.0);
    let current = players
        .single()
        .ok()
        .and_then(|player| room_at(floor, player.translation.truncate()));

    for (cell, mut visibility, mut background, mut border) in &mut cells {
        let (Some(&reveal), Some(layout)) = (reveals.get(cell.index), floor.rooms.get(cell.index))
        else {
            continue;
        };
        let purified = rooms
            .iter()
            .any(|(room, status)| room.index == cell.index && *status == RoomStatus::Purified);
        visibility.set_if_neq(if reveal == RoomReveal::Hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        background.set_if_neq(BackgroundColor(room_color(reveal, layout.kind, purified)));
        border.set_if_neq(BorderColor::all(if current == Some(cell.index) {
            CURRENT_ROOM_COLOR
        } else {
            Color::NONE
        }));
    }
}

/// Couleur d'une salle sur la minicarte.
fn room_color(reveal: RoomReveal, kind: RoomKind, purified: bool) -> Color {
    match (reveal, kind) {
        (RoomReveal::Hidden | RoomReveal::Glimpsed, RoomKind::Boss) => GLIMPSED_BOSS_COLOR,
        (RoomReveal::Hidden | RoomReveal::Glimpsed, _) => GLIMPSED_COLOR,
        (RoomReveal::Explored, _) if purified => PURIFIED_COLOR,
        (RoomReveal::Explored, RoomKind::Boss) => BOSS_COLOR,
        (RoomReveal::Explored, _) => SOILED_COLOR,
    }
}

/// Montre les couloirs qui partent des salles explorées.
pub(super) fn update_minimap_corridors(
    floor: Res<CurrentFloor>,
    explored: Res<ExploredRooms>,
    mut cells: Query<(&MinimapCorridor, &mut Visibility)>,
) {
    for (cell, mut visibility) in &mut cells {
        let Some(corridor) = floor.0.corridors.get(cell.index) else {
            continue;
        };
        visibility.set_if_neq(if corridor_revealed(corridor, &explored.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Place le point du moine sur la minicarte.
pub(super) fn move_minimap_marker(
    players: Query<&Transform, With<Player>>,
    minimaps: Query<&Minimap>,
    mut markers: Query<&mut Node, With<MinimapMarker>>,
) {
    let (Ok(player), Ok(minimap)) = (players.single(), minimaps.single()) else {
        return;
    };
    let center = minimap.projection.point(player.translation.truncate());
    let corner = center + Vec2::splat(FRAME_PADDING - MARKER_SIZE / 2.0);
    let (left, top) = (Val::Px(corner.x), Val::Px(corner.y));
    for mut node in &mut markers {
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_boss_room_is_recognisable_once_glimpsed() {
        assert_eq!(
            room_color(RoomReveal::Glimpsed, RoomKind::Boss, false),
            GLIMPSED_BOSS_COLOR
        );
        assert_eq!(
            room_color(RoomReveal::Glimpsed, RoomKind::Combat, false),
            GLIMPSED_COLOR
        );
    }

    #[test]
    fn explored_rooms_brighten_once_purified() {
        assert_eq!(
            room_color(RoomReveal::Explored, RoomKind::Combat, false),
            SOILED_COLOR
        );
        assert_eq!(
            room_color(RoomReveal::Explored, RoomKind::Boss, false),
            BOSS_COLOR
        );
        assert_eq!(
            room_color(RoomReveal::Explored, RoomKind::Boss, true),
            PURIFIED_COLOR
        );
    }
}
