//! Les endroits du monastère où le moine peut faire quelque chose. Le long du
//! mur du fond : les armes à gauche, la porte au milieu, les prières à droite.
//! Les armes qui n'y tiennent pas sont sur une seconde rangée, devant.
//! Près du mur du bas : les pénitences à gauche, les autels des stats à droite
//! (logique pure).

use bevy::prelude::*;

use crate::combat::EquippedWeapon;
use crate::penances::Penance;
use crate::prayers::Prayer;
use crate::ranks::Stat;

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
/// Nombre d'armes le long du mur du fond.
const WEAPONS_PER_ROW: usize = 5;
/// Ordonnée du pied des socles de la seconde rangée d'armes.
const SECOND_ROW_Y: f32 = -10.0;
/// Milieu du pied des herses des pénitences, dans la moitié gauche de la salle.
const PENANCES_MIDDLE: Vec2 = Vec2::new(-330.0, -190.0);
/// Milieu du pied des autels des stats, dans la moitié droite.
const ALTARS_MIDDLE: Vec2 = Vec2::new(320.0, -190.0);
/// Distance entre deux herses ou deux autels voisins.
const FRONT_SPACING: f32 = 120.0;
/// Le moine peut se servir de ce qui est à cette distance de lui, en pixels.
const REACH: f32 = 90.0;

/// Un endroit où le moine peut faire quelque chose.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    /// Un socle où prendre une arme.
    Weapon(EquippedWeapon),
    /// Un lutrin où choisir une prière.
    Prayer(Prayer),
    /// Une herse où allumer les cierges d'une pénitence.
    Penance(Penance),
    /// Un autel où renforcer une stat.
    Stat(Stat),
    /// La porte par où partir en run.
    Door,
}

/// L'endroit devant lequel se trouve le moine, s'il y en a un.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NearbyStation(pub Option<Station>);

/// Tous les endroits du monastère, avec le milieu de leur pied.
pub(super) fn all_stations() -> impl Iterator<Item = (Station, Vec2)> {
    let foot = |x: f32| Vec2::new(x, HALL_FLOOR.max.y - WALL_GAP);
    let weapons = EquippedWeapon::ALL.map(Station::Weapon);
    let (back_weapons, front_weapons) = weapons.split_at(WEAPONS_PER_ROW);
    let second_row = spread(-GROUP_OFFSET, SPACING, front_weapons)
        .into_iter()
        .map(|(station, x)| (station, Vec2::new(x, SECOND_ROW_Y)));
    let back_weapons = spread(-GROUP_OFFSET, SPACING, back_weapons);
    let prayers = spread(GROUP_OFFSET, SPACING, &Prayer::ALL.map(Station::Prayer));
    let penances = front_row(PENANCES_MIDDLE, &Penance::ALL.map(Station::Penance));
    let altars = front_row(ALTARS_MIDDLE, &Stat::ALL.map(Station::Stat));
    back_weapons
        .into_iter()
        .chain(prayers)
        .chain([(Station::Door, 0.0)])
        .map(move |(station, x)| (station, foot(x)))
        .chain(second_row)
        .chain(penances)
        .chain(altars)
}

/// Range `stations` près du mur du bas, autour du point `middle`.
fn front_row(middle: Vec2, stations: &[Station]) -> impl Iterator<Item = (Station, Vec2)> + use<> {
    spread(middle.x, FRONT_SPACING, stations)
        .into_iter()
        .map(move |(station, x)| (station, Vec2::new(x, middle.y)))
}

/// Range `stations` côte à côte, tous les `spacing` pixels, autour de
/// l'abscisse `middle`.
fn spread(middle: f32, spacing: f32, stations: &[Station]) -> Vec<(Station, f32)> {
    let gaps = stations.len().saturating_sub(1);
    let first = middle - spacing * as_float(gaps) / 2.0;
    stations
        .iter()
        .enumerate()
        .map(|(index, station)| (*station, first + spacing * as_float(index)))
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
    fn everything_has_its_own_place_in_the_hall() {
        let stations: Vec<_> = all_stations().collect();
        assert_eq!(
            stations.len(),
            EquippedWeapon::ALL.len()
                + Prayer::ALL.len()
                + Penance::ALL.len()
                + Stat::ALL.len()
                + 1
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
            // Devant le mur du fond, ou derrière les autels.
            let side = if foot.y > 0.0 { -30.0 } else { 30.0 };
            assert_eq!(station_near(foot + Vec2::new(0.0, side)), Some(station));
        }
    }

    #[test]
    fn nothing_is_in_reach_where_the_monk_arrives() {
        assert_eq!(station_near(Vec2::ZERO), None);
    }
}
