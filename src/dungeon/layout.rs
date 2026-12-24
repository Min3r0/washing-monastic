//! Plan d'un étage : quelles salles, de quelle taille, reliées comment.
//!
//! C'est de la logique pure (aucun système Bevy) : à partir d'une graine, on
//! obtient toujours exactement le même plan. Les salles sont posées sur une
//! grille (comme des cases), chaque nouvelle salle se colle à une salle déjà
//! posée : on obtient un arbre, sans boucle, où tout est accessible.
//!
//! La salle de départ est au centre du monde (là où apparaît le moine), la
//! salle du boss est la plus éloignée du départ.

use bevy::prelude::*;

use super::encounters::{EnemySpawn, add_random_enemy, draw_boss, plan_encounter};
use super::furnishing::{Arrangement, ObstacleSpot, draw_arrangement, solids};
use crate::rng::SeededRng;

/// Nombre de salles d'un étage, départ et boss compris.
const MIN_ROOMS: u32 = 5;
const MAX_ROOMS: u32 = 8;

/// Écart entre les centres de deux cases voisines de la grille, en pixels.
/// Plus grand que la plus grande salle : deux salles ne se touchent jamais.
const CELL_SPACING: Vec2 = Vec2::new(1530.0, 1090.0);
/// Les tailles de salle sont des multiples de ce pas, en pixels.
const SIZE_STEP: f32 = 40.0;
/// Taille minimale et maximale du sol d'une salle normale, en pas de [`SIZE_STEP`].
const MIN_ROOM_STEPS: UVec2 = UVec2::new(14, 10);
const MAX_ROOM_STEPS: UVec2 = UVec2::new(26, 19);
/// Agrandissement d'une salle qui a des obstacles, en pas de [`SIZE_STEP`] :
/// il reste de la place pour se battre autour.
const FURNISHED_EXTRA_STEPS: UVec2 = UVec2::new(4, 2);
/// Taille du sol de la salle du boss : la plus grande de l'étage.
const BOSS_ROOM_SIZE: Vec2 = Vec2::new(1240.0, 880.0);

/// Épaisseur des murs, en pixels.
pub(super) const WALL_THICKNESS: f32 = 24.0;
/// Largeur du sol d'un couloir (et donc d'une porte), en pixels.
const CORRIDOR_WIDTH: f32 = 120.0;

/// Mélangé à la graine de l'étage pour obtenir celle des obstacles.
const OBSTACLES_SALT: u64 = 0x0B57_AC1E;

/// Mélangé à la graine de l'étage pour obtenir celle des renforts.
const REINFORCEMENTS_SALT: u64 = 0x1E61_0A5B;

/// Les quatre voisins d'une case de la grille.
const NEIGHBOURS: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

/// Rôle d'une salle dans l'étage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    /// Salle d'arrivée du moine : vide et déjà purifiée.
    Start,
    /// Salle normale : les portes se ferment et des ennemis apparaissent.
    Combat,
    /// Grande salle au bout de l'étage (le boss viendra à l'étape suivante).
    Boss,
}

/// Une salle du plan.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomLayout {
    /// Rôle de la salle.
    pub kind: RoomKind,
    /// Le sol de la salle (sans les murs), en pixels.
    pub floor: Rect,
    /// Les obstacles au milieu de la salle (aucun dans certaines).
    pub obstacles: Vec<ObstacleSpot>,
    /// Les ennemis qui apparaissent quand le moine entre.
    pub encounter: Vec<EnemySpawn>,
}

/// Un couloir entre deux salles voisines, avec une porte à chaque bout.
#[derive(Debug, Clone, PartialEq)]
pub struct Corridor {
    /// Le sol du couloir, d'un mur de salle à l'autre.
    pub floor: Rect,
    /// Les deux portes : index de la salle et emplacement dans son mur.
    /// D'abord celle de gauche (ou du bas), puis celle de droite (ou du haut).
    pub doors: [(usize, Rect); 2],
    /// Vrai si le couloir va de gauche à droite, faux s'il va de bas en haut.
    pub horizontal: bool,
}

/// Le plan complet d'un étage.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorLayout {
    /// Les salles. La première est toujours la salle de départ.
    pub rooms: Vec<RoomLayout>,
    /// Les couloirs qui relient les salles.
    pub corridors: Vec<Corridor>,
}

impl FloorLayout {
    /// Génère le plan de l'étage correspondant à `seed`.
    #[must_use]
    pub fn generate(seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let room_count = rng.range(MIN_ROOMS, MAX_ROOMS);
        let tree = RoomTree::grow(&mut rng, room_count);
        let boss = tree.farthest_from_start();

        let arrangements = draw_arrangements(seed, tree.cells.len(), boss);
        let floors: Vec<Rect> = (0..tree.cells.len())
            .map(|index| {
                let size = if index == boss {
                    BOSS_ROOM_SIZE
                } else {
                    random_room_size(&mut rng, arrangements[index].is_some())
                };
                Rect::from_center_size(tree.cells[index].as_vec2() * CELL_SPACING, size)
            })
            .collect();

        let corridors: Vec<Corridor> = tree
            .links
            .iter()
            .map(|&(a, b)| connect(&floors, &tree.cells, a, b))
            .collect();

        let boss_kind = draw_boss(seed);
        let rooms = floors
            .iter()
            .enumerate()
            .map(|(index, &floor)| {
                let kind = match index {
                    0 => RoomKind::Start,
                    _ if index == boss => RoomKind::Boss,
                    _ => RoomKind::Combat,
                };
                let doors: Vec<Vec2> = doors_of(&corridors, index)
                    .map(|door| door.center())
                    .collect();
                let obstacles =
                    arrangements[index].map_or_default(|arrangement| arrangement.place_in(floor));
                RoomLayout {
                    kind,
                    floor,
                    encounter: plan_encounter(
                        &mut rng,
                        (kind, boss_kind),
                        floor,
                        &doors,
                        &solids(&obstacles),
                    ),
                    obstacles,
                }
            })
            .collect();

        Self { rooms, corridors }
    }

    /// Ajoute `extra` ennemis à chaque salle de combat.
    ///
    /// Tirés avec leur propre générateur, un par salle à chaque tour : les
    /// ennemis habituels de la graine ne changent pas, et un renfort de plus
    /// laisse les précédents à leur place.
    pub(super) fn reinforce(&mut self, seed: u64, extra: u8) {
        let mut rng = SeededRng::new(seed ^ REINFORCEMENTS_SALT);
        for _ in 0..extra {
            for (index, room) in self.rooms.iter_mut().enumerate() {
                if room.kind != RoomKind::Combat {
                    continue;
                }
                let doors: Vec<Vec2> = doors_of(&self.corridors, index)
                    .map(|door| door.center())
                    .collect();
                let obstacles = solids(&room.obstacles);
                add_random_enemy(
                    &mut room.encounter,
                    &mut rng,
                    room.floor,
                    &doors,
                    &obstacles,
                );
            }
        }
    }
}

/// Emplacements des portes de la salle `room`.
pub(super) fn doors_of(corridors: &[Corridor], room: usize) -> impl Iterator<Item = Rect> + '_ {
    corridors
        .iter()
        .flat_map(|corridor| corridor.doors)
        .filter(move |&(index, _)| index == room)
        .map(|(_, rect)| rect)
}

/// Les salles posées sur la grille et les liens entre elles.
struct RoomTree {
    /// Case de chaque salle. La salle 0 (départ) est en (0, 0).
    cells: Vec<IVec2>,
    /// Paires de salles voisines reliées par un couloir (parent, enfant).
    links: Vec<(usize, usize)>,
}

impl RoomTree {
    /// Ajoute des salles une à une, chacune collée à une salle déjà posée.
    fn grow(rng: &mut SeededRng, room_count: u32) -> Self {
        let mut tree = Self {
            cells: vec![IVec2::ZERO],
            links: Vec::new(),
        };
        let target = usize::try_from(room_count).unwrap_or(1);
        while tree.cells.len() < target {
            let parent = rng.index(tree.cells.len());
            let cell = tree.cells[parent] + NEIGHBOURS[rng.index(NEIGHBOURS.len())];
            if tree.cells.contains(&cell) {
                continue;
            }
            tree.links.push((parent, tree.cells.len()));
            tree.cells.push(cell);
        }
        tree
    }

    /// La salle qui demande de traverser le plus de salles depuis le départ.
    fn farthest_from_start(&self) -> usize {
        // Un parent est toujours posé avant ses enfants : un seul passage suffit.
        let mut depth = vec![0_u32; self.cells.len()];
        for &(parent, child) in &self.links {
            depth[child] = depth[parent] + 1;
        }
        // En cas d'égalité, la dernière salle posée l'emporte.
        depth
            .iter()
            .enumerate()
            .max_by_key(|&(index, depth)| (*depth, index))
            .map_or(0, |(index, _)| index)
    }
}

/// La disposition des obstacles de chaque salle. Seules les salles de combat
/// en ont : le départ est calme, et le boss a besoin de place pour charger.
///
/// Tirées avec leur propre générateur : le plan de l'étage n'en dépend pas.
fn draw_arrangements(seed: u64, room_count: usize, boss: usize) -> Vec<Option<Arrangement>> {
    let mut rng = SeededRng::new(seed ^ OBSTACLES_SALT);
    (0..room_count)
        .map(|index| draw_arrangement(&mut rng).filter(|_| index != 0 && index != boss))
        .collect()
}

/// Une taille de salle normale au hasard, plus grande si elle a des obstacles.
fn random_room_size(rng: &mut SeededRng, has_obstacles: bool) -> Vec2 {
    let extra = if has_obstacles {
        FURNISHED_EXTRA_STEPS
    } else {
        UVec2::ZERO
    };
    let steps = extra
        + UVec2::new(
            rng.range(MIN_ROOM_STEPS.x, MAX_ROOM_STEPS.x),
            rng.range(MIN_ROOM_STEPS.y, MAX_ROOM_STEPS.y),
        );
    steps.as_vec2() * SIZE_STEP
}

/// Le couloir qui relie les salles voisines `a` et `b`.
fn connect(floors: &[Rect], cells: &[IVec2], a: usize, b: usize) -> Corridor {
    let horizontal = cells[a].y == cells[b].y;
    // On range les deux salles : `low` à gauche (ou en bas), `high` à droite (ou en haut).
    let a_first = if horizontal {
        cells[a].x < cells[b].x
    } else {
        cells[a].y < cells[b].y
    };
    let (low, high) = if a_first { (a, b) } else { (b, a) };
    let (low_floor, high_floor) = (floors[low], floors[high]);
    let half = CORRIDOR_WIDTH / 2.0;

    if horizontal {
        let y = low_floor.center().y;
        let (start, end) = (low_floor.max.x, high_floor.min.x);
        Corridor {
            floor: Rect::new(start, y - half, end, y + half),
            doors: [
                (
                    low,
                    Rect::new(start, y - half, start + WALL_THICKNESS, y + half),
                ),
                (
                    high,
                    Rect::new(end - WALL_THICKNESS, y - half, end, y + half),
                ),
            ],
            horizontal,
        }
    } else {
        let x = low_floor.center().x;
        let (start, end) = (low_floor.max.y, high_floor.min.y);
        Corridor {
            floor: Rect::new(x - half, start, x + half, end),
            doors: [
                (
                    low,
                    Rect::new(x - half, start, x + half, start + WALL_THICKNESS),
                ),
                (
                    high,
                    Rect::new(x - half, end - WALL_THICKNESS, x + half, end),
                ),
            ],
            horizontal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Assez de graines pour couvrir beaucoup de formes d'étage.
    const SEEDS: std::ops::Range<u64> = 0..300;

    #[test]
    fn reinforcements_add_to_the_usual_enemies() {
        for seed in 0..50 {
            let usual = FloorLayout::generate(seed);
            let mut one = usual.clone();
            one.reinforce(seed, 1);
            let mut two = usual.clone();
            two.reinforce(seed, 2);
            for ((usual, one), two) in usual.rooms.iter().zip(&one.rooms).zip(&two.rooms) {
                // Au moins un de plus : les diablotins viennent en bande.
                let added = usize::from(usual.kind == RoomKind::Combat);
                assert!(one.encounter.len() >= usual.encounter.len() + added);
                assert!(two.encounter.len() >= one.encounter.len() + added);
                assert!(one.encounter.starts_with(&usual.encounter));
                assert!(two.encounter.starts_with(&one.encounter));
                for enemy in &two.encounter {
                    assert!(usual.floor.contains(enemy.position), "graine {seed}");
                }
            }
        }
    }

    #[test]
    fn same_seed_gives_same_floor() {
        assert_eq!(FloorLayout::generate(1234), FloorLayout::generate(1234));
        assert_ne!(FloorLayout::generate(1234), FloorLayout::generate(4321));
    }

    #[test]
    fn floor_has_five_to_eight_rooms() {
        for seed in SEEDS {
            let count = FloorLayout::generate(seed).rooms.len();
            assert!((5..=8).contains(&count), "graine {seed} : {count} salles");
        }
    }

    #[test]
    fn floor_starts_at_the_origin_and_has_one_boss() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            assert_eq!(floor.rooms[0].kind, RoomKind::Start);
            assert!(floor.rooms[0].floor.contains(Vec2::ZERO));
            let bosses = floor.rooms.iter().filter(|r| r.kind == RoomKind::Boss);
            assert_eq!(bosses.count(), 1, "graine {seed}");
        }
    }

    #[test]
    fn boss_room_is_the_largest() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            let largest = floor
                .rooms
                .iter()
                .max_by(|a, b| a.floor.area().total_cmp(&b.floor.area()));
            assert_eq!(largest.map(|r| r.kind), Some(RoomKind::Boss));
        }
    }

    #[test]
    fn every_room_can_be_reached() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            // Un arbre de n salles a exactement n - 1 couloirs ; on vérifie en
            // plus que chaque salle est atteinte en suivant les couloirs.
            assert_eq!(floor.corridors.len(), floor.rooms.len() - 1);
            let mut reached = vec![false; floor.rooms.len()];
            reached[0] = true;
            for _ in 0..floor.rooms.len() {
                for corridor in &floor.corridors {
                    let [(a, _), (b, _)] = corridor.doors;
                    if reached[a] || reached[b] {
                        reached[a] = true;
                        reached[b] = true;
                    }
                }
            }
            assert!(reached.iter().all(|&r| r), "graine {seed}");
        }
    }

    #[test]
    fn rooms_never_overlap() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            for (i, a) in floor.rooms.iter().enumerate() {
                for b in &floor.rooms[i + 1..] {
                    let walls_a = a.floor.inflate(WALL_THICKNESS);
                    assert!(
                        walls_a
                            .intersect(b.floor.inflate(WALL_THICKNESS))
                            .is_empty()
                    );
                }
            }
        }
    }

    #[test]
    fn corridors_leave_room_for_the_boss_door() {
        for seed in SEEDS {
            for corridor in FloorLayout::generate(seed).corridors {
                let length = corridor.floor.size().max_element();
                assert!(length >= 230.0, "graine {seed} : couloir de {length}");
            }
        }
    }

    #[test]
    fn doors_sit_in_the_wall_of_their_room() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            for corridor in &floor.corridors {
                for (room, door) in corridor.doors {
                    let walls = floor.rooms[room].floor.inflate(WALL_THICKNESS + 1.0);
                    assert!(walls.contains(door.center()), "graine {seed}");
                    assert!(!floor.rooms[room].floor.contains(door.center()));
                }
            }
        }
    }
}
