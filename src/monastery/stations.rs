//! Les endroits du monastère où le moine peut faire quelque chose, tous le
//! long du mur du fond : les armes à gauche, la porte au milieu, les prières
//! à droite (logique pure).

use bevy::prelude::*;

use crate::combat::EquippedWeapon;
use crate::prayers::Prayer;

/// Le sol de la salle. Le moine arrive en (0, 0).
pub(super) const HALL_FLOOR: Rect = Rect {
    min: Vec2::new(-600.0, -230.0),
    max: Vec2::new(600.0, 170.0),
};
/// Distance entre le mur du fond et le pied des meubles, en pixels.
pub(super) const WALL_GAP: f32 = 14.0;
/// Distance entre la porte et le milieu des armes, ou celui des prières.
const GROUP_OFFSET: f32 = 345.0;
/// Distance entre deux socles ou deux lutrins voisins.
const SPACING: f32 = 90.0;
/// Le moine peut se servir de ce qui est à cette distance de lui, en pixels.
const REACH: f32 = 90.0;

/// Un endroit où le moine peut faire quelque chose.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    /// Un socle où prendre une arme.
    Weapon(EquippedWeapon),
    /// Un lutrin où choisir une prière.
    Prayer(Prayer),
    /// La porte par où partir en run.
    Door,
}

/// L'endroit devant lequel se trouve le moine, s'il y en a un.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NearbyStation(pub Option<Station>);

/// Tous les endroits du monastère, avec le milieu de leur pied.
pub(super) fn all_stations() -> impl Iterator<Item = (Station, Vec2)> {
    let foot = |x: f32| Vec2::new(x, HALL_FLOOR.max.y - WALL_GAP);
    let weapons = spread(-GROUP_OFFSET, &EquippedWeapon::ALL.map(Station::Weapon));
    let prayers = spread(GROUP_OFFSET, &Prayer::ALL.map(Station::Prayer));
    weapons
        .into_iter()
        .chain(prayers)
        .chain([(Station::Door, 0.0)])
        .map(move |(station, x)| (station, foot(x)))
}

/// Range `stations` côte à côte autour de l'abscisse `middle`.
fn spread(middle: f32, stations: &[Station]) -> Vec<(Station, f32)> {
    let gaps = stations.len().saturating_sub(1);
    let first = middle - SPACING * as_float(gaps) / 2.0;
    stations
        .iter()
        .enumerate()
        .map(|(index, station)| (*station, first + SPACING * as_float(index)))
        .collect()
}

fn as_float(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

/// L'endroit le plus proche de `monk`, s'il est à sa portée.
pub(super) fn station_near(monk: Vec2) -> Option<Station> {
    all_stations()
        .map(|(station, foot)| (station, foot.distance(monk)))
        .filter(|(_, distance)| *distance <= REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(station, _)| station)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_weapon_and_prayer_has_its_own_place_in_the_hall() {
        let stations: Vec<_> = all_stations().collect();
        assert_eq!(
            stations.len(),
            EquippedWeapon::ALL.len() + Prayer::ALL.len() + 1
        );
        for (index, (station, foot)) in stations.iter().enumerate() {
            assert!(HALL_FLOOR.contains(*foot), "{station:?} dans un mur");
            for (other, other_foot) in &stations[index + 1..] {
                assert!(
                    foot.distance(*other_foot) >= SPACING,
                    "{station:?} et {other:?} se touchent"
                );
            }
        }
    }

    #[test]
    fn the_monk_in_front_of_a_station_reaches_that_one() {
        for (station, foot) in all_stations() {
            assert_eq!(station_near(foot - Vec2::new(0.0, 30.0)), Some(station));
        }
    }

    #[test]
    fn nothing_is_in_reach_where_the_monk_arrives() {
        assert_eq!(station_near(Vec2::ZERO), None);
    }
}
