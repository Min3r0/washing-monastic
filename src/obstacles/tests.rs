//! Tests des obstacles : les longer, s'y abriter et les contourner.

use super::*;

const RADIUS: f32 = 18.0;

fn column(center: Vec2) -> Obstacle {
    Obstacle {
        solid: Rect::from_center_size(center, Vec2::new(60.0, 40.0)),
        is_tall: true,
    }
}

fn bench(center: Vec2) -> Obstacle {
    Obstacle {
        is_tall: false,
        ..column(center)
    }
}

#[test]
fn a_body_slides_along_an_obstacle() {
    let obstacles = Obstacles(vec![column(Vec2::ZERO)]);
    let outside = Vec2::new(100.0, 0.0);
    assert_eq!(obstacles.push_out(outside, RADIUS), outside);
    // Il marchait vers la droite, contre le bord gauche.
    let pushed = obstacles.push_out(Vec2::new(-45.0, 5.0), RADIUS);
    assert_eq!(pushed, Vec2::new(-48.0, 5.0));
}

#[test]
fn only_tall_obstacles_stop_shots() {
    let from = Vec2::new(-100.0, 0.0);
    let to = Vec2::new(100.0, 0.0);
    let tall = Obstacles(vec![column(Vec2::ZERO)]);
    assert!(tall.stops_shot(Vec2::ZERO, 0.0));
    assert!(tall.hide(from, to));
    assert!((tall.distance_to_cover(from, Vec2::X) - 70.0).abs() < 1e-3);

    let low = Obstacles(vec![bench(Vec2::ZERO)]);
    assert!(!low.stops_shot(Vec2::ZERO, 0.0));
    assert!(!low.hide(from, to));
    assert!(low.distance_to_cover(from, Vec2::X).is_infinite());
}

#[test]
fn nothing_hides_what_stands_in_front_of_the_column() {
    let obstacles = Obstacles(vec![column(Vec2::ZERO)]);
    assert!(!obstacles.hide(Vec2::new(-100.0, 0.0), Vec2::new(-50.0, 0.0)));
    assert!(!obstacles.hide(Vec2::new(-100.0, 90.0), Vec2::new(100.0, 90.0)));
}

#[test]
fn a_free_path_goes_straight() {
    let obstacles = Obstacles(vec![column(Vec2::ZERO)]);
    let to = Vec2::new(100.0, 90.0);
    assert_eq!(
        obstacles.next_step_towards(Vec2::new(-100.0, 90.0), to, RADIUS),
        to
    );
}

/// Marche de `from` à `to` à petits pas, et renvoie la distance parcourue.
fn walk(obstacles: &Obstacles, from: Vec2, to: Vec2) -> Option<f32> {
    const STEP: f32 = 3.0;
    let mut position = from;
    for count in 0..2000_u16 {
        if position.distance(to) < STEP {
            return Some(f32::from(count) * STEP);
        }
        let next = obstacles.next_step_towards(position, to, RADIUS);
        position += (next - position).clamp_length_max(STEP);
        let pushed = obstacles.push_out(position, RADIUS);
        assert!(pushed.distance(position) < 1.0, "entré dans un obstacle");
        position = pushed;
    }
    None
}

#[test]
fn a_body_walks_around_an_obstacle() {
    let obstacles = Obstacles(vec![column(Vec2::ZERO)]);
    // Pile derrière, de tous les côtés : le pire cas.
    for direction in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y, Vec2::ONE] {
        let length = walk(&obstacles, direction * -150.0, direction * 150.0);
        let straight = direction.length() * 300.0;
        assert!(
            length.is_some_and(|length| length < straight * 1.4),
            "{direction} : {length:?}"
        );
    }
}

#[test]
fn a_body_finds_its_way_through_several_obstacles() {
    // Une rangée serrée : il faut passer entre deux obstacles.
    let obstacles = Obstacles(
        (-3_i8..=3)
            .map(|i| bench(Vec2::new(f32::from(i) * 110.0, 0.0)))
            .chain([column(Vec2::new(55.0, -90.0))])
            .collect(),
    );
    for x in [-200.0, -30.0, 0.0, 55.0, 170.0] {
        let from = Vec2::new(x, 200.0);
        assert!(walk(&obstacles, from, Vec2::new(55.0, -200.0)).is_some());
    }
}

#[test]
fn a_goal_inside_an_obstacle_is_reached_at_its_edge() {
    let obstacles = Obstacles(vec![column(Vec2::ZERO)]);
    let next = obstacles.next_step_towards(Vec2::new(-200.0, 0.0), Vec2::new(-20.0, 0.0), RADIUS);
    assert_eq!(next, Vec2::new(-48.0, 0.0));
}
