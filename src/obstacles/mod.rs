//! Obstacles posés au milieu des salles : colonnes, bancs, statues.
//!
//! Ce module ne connaît que leur géométrie. Le donjon choisit où les poser et
//! remplit la ressource [`Obstacles`] ; les ennemis s'en servent pour les
//! contourner, et les armes pour savoir qui est à l'abri.
//!
//! Aucun corps ne traverse un obstacle. Les obstacles hauts arrêtent aussi
//! les tirs ; les obstacles bas (un banc) les laissent passer par-dessus.

use bevy::prelude::*;

/// Marge qui permet de longer un obstacle sans être jugé dedans, en pixels.
const TOUCH_TOLERANCE: f32 = 0.5;
/// Un détour ne tient compte que des obstacles à moins de cette distance du
/// trajet, en pixels : ceux des autres salles ne comptent pas.
const DETOUR_MARGIN: f32 = 200.0;

/// Un obstacle : un rectangle où aucun corps ne peut entrer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obstacle {
    /// La place occupée, à la hauteur du centre des corps.
    pub solid: Rect,
    /// Vrai s'il arrête aussi les tirs.
    pub is_tall: bool,
}

impl Obstacle {
    /// La zone interdite au centre d'un cercle de rayon `radius`.
    fn around(&self, radius: f32) -> Rect {
        self.solid.inflate(radius)
    }

    /// Vrai si un cercle ne peut pas aller tout droit de `from` à `to`.
    fn is_in_the_way(&self, from: Vec2, to: Vec2, radius: f32) -> bool {
        let Some(direction) = (to - from).try_normalize() else {
            return false;
        };
        crossing(self.around(radius - TOUCH_TOLERANCE), from, direction)
            .is_some_and(|(entry, _)| entry < from.distance(to))
    }
}

/// Un corps qui passe au-dessus des obstacles, ou au travers : il vole, il
/// bondit, ou c'est un spectre. Les murs l'arrêtent quand même.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Flying;

/// Tous les obstacles de l'étage en cours.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Obstacles(pub Vec<Obstacle>);

impl Obstacles {
    /// Le point le plus proche de `point` où un cercle de rayon `radius` ne
    /// chevauche aucun obstacle. Renvoie `point` s'il convient déjà.
    #[must_use]
    pub fn push_out(&self, point: Vec2, radius: f32) -> Vec2 {
        self.0.iter().fold(point, |point, obstacle| {
            leave(obstacle.around(radius), point)
        })
    }

    /// Vrai si un tir de rayon `radius` en `point` heurte un obstacle haut.
    #[must_use]
    pub fn stops_shot(&self, point: Vec2, radius: f32) -> bool {
        self.tall()
            .any(|obstacle| leave(obstacle.around(radius), point) != point)
    }

    /// Distance, depuis `origin` dans la `direction` donnée (de longueur 1),
    /// du premier obstacle haut. Infinie s'il n'y en a pas.
    #[must_use]
    pub fn distance_to_cover(&self, origin: Vec2, direction: Vec2) -> f32 {
        self.tall()
            .filter_map(|obstacle| crossing(obstacle.solid, origin, direction))
            .map(|(entry, _)| entry)
            .fold(f32::INFINITY, f32::min)
    }

    /// Vrai si un obstacle haut se dresse entre `from` et `to`.
    #[must_use]
    pub fn hide(&self, from: Vec2, to: Vec2) -> bool {
        (to - from)
            .try_normalize()
            .is_some_and(|direction| self.distance_to_cover(from, direction) < from.distance(to))
    }

    /// Où doit aller tout de suite un cercle de rayon `radius` pour rejoindre
    /// `to` par le chemin le plus court : `to` si la voie est libre, sinon le
    /// prochain angle d'obstacle à contourner.
    #[must_use]
    pub fn next_step_towards(&self, from: Vec2, to: Vec2, radius: f32) -> Vec2 {
        let goal = self.push_out(to, radius);
        let nearby = self.near_path(from, goal);
        let is_clear = |a: Vec2, b: Vec2| {
            !nearby
                .iter()
                .any(|obstacle| obstacle.is_in_the_way(a, b, radius))
        };
        if is_clear(from, goal) {
            return goal;
        }
        let corners: Vec<Vec2> = nearby
            .iter()
            .flat_map(|obstacle| corners_of(obstacle.around(radius)))
            .collect();
        let to_goal = path_lengths(&corners, goal, is_clear);
        corners
            .into_iter()
            .zip(to_goal)
            // L'angle où l'on se trouve déjà ne fait pas avancer.
            .filter(|(corner, _)| from.distance(*corner) > TOUCH_TOLERANCE)
            .filter(|(corner, _)| is_clear(from, *corner))
            .map(|(corner, rest)| (corner, from.distance(corner) + rest))
            .filter(|(_, length)| length.is_finite())
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map_or(goal, |(corner, _)| corner)
    }

    fn tall(&self) -> impl Iterator<Item = &Obstacle> {
        self.0.iter().filter(|obstacle| obstacle.is_tall)
    }

    /// Les obstacles qui peuvent compter pour aller de `from` à `to`.
    fn near_path(&self, from: Vec2, to: Vec2) -> Vec<Obstacle> {
        let zone = Rect::from_corners(from, to).inflate(DETOUR_MARGIN);
        self.0
            .iter()
            .filter(|obstacle| !zone.intersect(obstacle.solid).is_empty())
            .copied()
            .collect()
    }
}

/// `point` ramené sur le bord le plus proche de `zone` s'il est dedans.
fn leave(zone: Rect, point: Vec2) -> Vec2 {
    let is_inside = point.cmpgt(zone.min).all() && point.cmplt(zone.max).all();
    if !is_inside {
        return point;
    }
    [
        Vec2::new(zone.min.x, point.y),
        Vec2::new(zone.max.x, point.y),
        Vec2::new(point.x, zone.min.y),
        Vec2::new(point.x, zone.max.y),
    ]
    .into_iter()
    .min_by(|a, b| a.distance(point).total_cmp(&b.distance(point)))
    .unwrap_or(point)
}

fn corners_of(rect: Rect) -> [Vec2; 4] {
    let Rect { min, max } = rect;
    [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)]
}

/// Longueur du plus court chemin de chaque angle jusqu'à `goal`, en passant
/// d'angle en angle (algorithme de Dijkstra, en partant de l'arrivée).
/// Infinie pour un angle d'où l'on ne peut pas rejoindre `goal`.
fn path_lengths(corners: &[Vec2], goal: Vec2, is_clear: impl Fn(Vec2, Vec2) -> bool) -> Vec<f32> {
    let mut lengths: Vec<f32> = corners
        .iter()
        .map(|&corner| {
            if is_clear(corner, goal) {
                corner.distance(goal)
            } else {
                f32::INFINITY
            }
        })
        .collect();
    let mut remaining: Vec<usize> = (0..corners.len()).collect();
    while let Some(position) = (0..remaining.len())
        .min_by(|&a, &b| lengths[remaining[a]].total_cmp(&lengths[remaining[b]]))
    {
        let nearest = remaining.swap_remove(position);
        for &other in &remaining {
            let length = lengths[nearest] + corners[nearest].distance(corners[other]);
            if length < lengths[other] && is_clear(corners[nearest], corners[other]) {
                lengths[other] = length;
            }
        }
    }
    lengths
}

/// Les distances où la demi-droite partie de `origin` entre dans `rect` et en
/// sort, ou `None` si elle ne le traverse pas.
#[must_use]
pub fn crossing(rect: Rect, origin: Vec2, direction: Vec2) -> Option<(f32, f32)> {
    let (mut entry, mut exit) = (0.0_f32, f32::INFINITY);
    for axis in 0..2 {
        let (from, step) = (origin[axis], direction[axis]);
        let (low, high) = (rect.min[axis], rect.max[axis]);
        if step == 0.0 {
            if from < low || from > high {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - from) / step, (high - from) / step);
        entry = entry.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    (entry < exit).then_some((entry, exit))
}

#[cfg(test)]
mod tests;
