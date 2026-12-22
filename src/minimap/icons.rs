//! Les icônes de la minicarte : ce qu'on sait de chaque salle, d'un coup d'œil.

use bevy::image::TRANSPARENT_IMAGE_HANDLE;
use bevy::prelude::*;

use super::ExploredRooms;
use super::plan::{RoomReveal, reveal_rooms};
use crate::dungeon::{CurrentFloor, Room, RoomKind, RoomStatus};
use crate::sprites::ClipLoader;

/// L'icône au milieu d'une salle, enfant de son `MinimapRoom`.
#[derive(Component, Debug)]
pub(super) struct MinimapIcon {
    /// Index de la salle dans le plan de l'étage.
    pub(super) index: usize,
}

/// Le cadre et les icônes de la minicarte.
#[derive(Resource)]
pub(super) struct MinimapImages {
    pub(super) frame: Handle<Image>,
    pub(super) monk: Handle<Image>,
    boss: Handle<Image>,
    purified: Handle<Image>,
    unknown: Handle<Image>,
}

impl FromWorld for MinimapImages {
    fn from_world(world: &mut World) -> Self {
        let loader = ClipLoader::new(world);
        let image = |name: &str| loader.image(&format!("ath/{name}.png"));
        Self {
            frame: image("cadre-minicarte"),
            monk: image("icone-moine"),
            boss: image("icone-boss"),
            purified: image("icone-purifiee"),
            unknown: image("icone-inconnue"),
        }
    }
}

/// Ce qu'une icône dit d'une salle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoomIcon {
    /// La salle du boss, dès qu'on la devine.
    Boss,
    /// Une salle devinée : on ne sait pas ce qu'elle cache.
    Unknown,
    Purified,
}

/// L'icône d'une salle sur la minicarte, s'il en faut une.
fn room_icon(reveal: RoomReveal, kind: RoomKind, purified: bool) -> Option<RoomIcon> {
    match (reveal, kind) {
        (RoomReveal::Hidden, _) => None,
        (RoomReveal::Explored, _) if purified => Some(RoomIcon::Purified),
        (_, RoomKind::Boss) => Some(RoomIcon::Boss),
        (RoomReveal::Glimpsed, _) => Some(RoomIcon::Unknown),
        (RoomReveal::Explored, _) => None,
    }
}

/// Met à jour l'icône de chaque salle révélée.
pub(super) fn update_minimap_icons(
    floor: Res<CurrentFloor>,
    explored: Res<ExploredRooms>,
    images: Res<MinimapImages>,
    rooms: Query<(&Room, &RoomStatus)>,
    mut icons: Query<(&MinimapIcon, &mut ImageNode)>,
) {
    let reveals = reveal_rooms(&floor.0, &explored.0);
    for (icon, mut image) in &mut icons {
        let (Some(&reveal), Some(layout)) =
            (reveals.get(icon.index), floor.0.rooms.get(icon.index))
        else {
            continue;
        };
        let wanted = match room_icon(reveal, layout.kind, is_purified(&rooms, icon.index)) {
            Some(RoomIcon::Boss) => &images.boss,
            Some(RoomIcon::Unknown) => &images.unknown,
            Some(RoomIcon::Purified) => &images.purified,
            None => &TRANSPARENT_IMAGE_HANDLE,
        };
        if image.image != *wanted {
            image.image = wanted.clone();
        }
    }
}

/// Vrai si la salle `index` est purifiée.
pub(super) fn is_purified(rooms: &Query<(&Room, &RoomStatus)>, index: usize) -> bool {
    rooms
        .iter()
        .any(|(room, status)| room.index == index && *status == RoomStatus::Purified)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_tell_what_is_known_of_a_room() {
        let icon = |reveal, kind, purified| room_icon(reveal, kind, purified);
        assert_eq!(icon(RoomReveal::Hidden, RoomKind::Boss, false), None);
        assert_eq!(
            icon(RoomReveal::Glimpsed, RoomKind::Boss, false),
            Some(RoomIcon::Boss)
        );
        assert_eq!(
            icon(RoomReveal::Glimpsed, RoomKind::Combat, false),
            Some(RoomIcon::Unknown)
        );
        assert_eq!(icon(RoomReveal::Explored, RoomKind::Combat, false), None);
        assert_eq!(
            icon(RoomReveal::Explored, RoomKind::Boss, true),
            Some(RoomIcon::Purified)
        );
    }
}
