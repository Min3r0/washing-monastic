//! Le trajet du chapelet (logique pure) : un premier ennemi devant le moine,
//! puis de voisin en voisin.

use bevy::prelude::*;

use crate::combat::Hitbox;
use crate::combat::cone::Cone;

/// Un ennemi que le chapelet peut toucher.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Link {
    pub(super) entity: Entity,
    pub(super) position: Vec2,
    pub(super) hitbox: Hitbox,
}

/// Les ennemis touchés, dans l'ordre : le plus proche dans `cone`, puis chaque
/// fois le voisin le plus proche à moins de `jump` pixels, sans repasser par
/// le même. Il y en a `max` au plus.
///
/// `is_clear` dit si rien ne sépare deux points.
pub(super) fn chain(
    cone: Cone,
    jump: f32,
    max: usize,
    mut candidates: Vec<Link>,
    is_clear: impl Fn(Vec2, Vec2) -> bool,
) -> Vec<Link> {
    let mut struck: Vec<Link> = Vec::new();
    while struck.len() < max {
        let from = struck.last().map_or(cone.origin, |link| link.position);
        let is_first = struck.is_empty();
        let next = candidates
            .iter()
            .enumerate()
            .filter(|(_, link)| {
                let in_reach = if is_first {
                    cone.reaches(link.position, link.hitbox)
                } else {
                    from.distance(link.position) <= jump + link.hitbox.radius
                };
                in_reach && is_clear(from, link.position)
            })
            .min_by(|(_, a), (_, b)| {
                from.distance(a.position)
                    .total_cmp(&from.distance(b.position))
            })
            .map(|(index, _)| index);
        let Some(index) = next else {
            break;
        };
        struck.push(candidates.swap_remove(index));
    }
    struck
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    const CONE: Cone = Cone {
        origin: Vec2::ZERO,
        direction: Vec2::X,
        reach: 200.0,
        half_angle: PI / 6.0,
    };
    const JUMP: f32 = 100.0;

    fn links(positions: &[(f32, f32)]) -> Vec<Link> {
        let mut world = World::new();
        positions
            .iter()
            .map(|&(x, y)| Link {
                entity: world.spawn_empty().id(),
                position: Vec2::new(x, y),
                hitbox: Hitbox { radius: 18.0 },
            })
            .collect()
    }

    fn path(max: usize, positions: &[(f32, f32)]) -> Vec<(f32, f32)> {
        chain(CONE, JUMP, max, links(positions), |_, _| true)
            .into_iter()
            .map(|link| link.position.into())
            .collect()
    }

    #[test]
    fn it_goes_from_neighbour_to_neighbour() {
        let first = (100.0, 0.0);
        let second = (100.0, 90.0);
        let third = (20.0, 100.0);
        assert_eq!(path(5, &[third, second, first]), [first, second, third]);
    }

    #[test]
    fn it_stops_after_its_last_bead() {
        let row = [(100.0, 0.0), (150.0, 0.0), (200.0, 0.0), (250.0, 0.0)];
        assert_eq!(path(3, &row), row[..3]);
    }

    #[test]
    fn it_needs_someone_in_front_to_start() {
        assert_eq!(path(3, &[(-60.0, 0.0), (0.0, 80.0)]), vec![]);
    }

    #[test]
    fn it_does_not_jump_too_far() {
        assert_eq!(path(3, &[(100.0, 0.0), (300.0, 0.0)]), [(100.0, 0.0)]);
    }

    #[test]
    fn it_does_not_go_through_a_column() {
        let enemies = links(&[(100.0, 0.0), (100.0, 90.0)]);
        let struck = chain(CONE, JUMP, 3, enemies, |_, to| to.y < 50.0);
        assert_eq!(struck.len(), 1);
    }
}
