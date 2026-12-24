//! Tests des murs : rester sur le sol, s'y arrêter ou y ricocher.

use super::*;
use crate::combat::WeaponUpgrades;
use crate::obstacles::Obstacle;

fn two_rooms_and_a_corridor() -> WalkableArea {
    WalkableArea {
        rects: vec![
            Rect::new(-500.0, -300.0, -100.0, 300.0),
            Rect::new(100.0, -300.0, 500.0, 300.0),
            // Couloir horizontal de x = -100 à 100, débordant dans les salles.
            Rect::new(-180.0, -60.0, 180.0, 60.0),
        ],
    }
}

#[test]
fn a_body_on_the_floor_stays_put() {
    let area = two_rooms_and_a_corridor();
    let point = Vec2::new(-300.0, 100.0);
    assert_eq!(area.nearest_standing_point(point, 20.0), point);
}

#[test]
fn a_body_in_a_wall_slides_along_it() {
    let area = two_rooms_and_a_corridor();
    let pushed = area.nearest_standing_point(Vec2::new(-300.0, 295.0), 20.0);
    assert_eq!(pushed, Vec2::new(-300.0, 280.0));
}

#[test]
fn a_body_can_walk_through_the_corridor() {
    let area = two_rooms_and_a_corridor();
    // Pas à pas d'une salle à l'autre, en restant au milieu du couloir.
    let mut position = Vec2::new(-300.0, 0.0);
    while position.x < 300.0 {
        let next = position + Vec2::new(5.0, 0.0);
        position = area.nearest_standing_point(next, 20.0);
        assert_eq!(position, next, "bloqué en {position}");
    }
}

#[test]
fn projectiles_stop_outside_the_floor() {
    let area = two_rooms_and_a_corridor();
    assert!(area.contains(Vec2::new(0.0, 0.0)));
    assert!(!area.contains(Vec2::new(0.0, 200.0)));
}

#[test]
fn a_disc_bounces_like_a_ball() {
    let area = two_rooms_and_a_corridor();
    let radius = 10.0;
    let bounce = |direction: Vec2, from: Vec2| {
        super::bounce(direction, from, from + direction * 20.0, |point| {
            area.fits(point, radius)
        })
    };
    let up_left = Vec2::new(-0.6, 0.8);
    // Mur de gauche, mur du haut, puis coin en haut à gauche.
    assert_eq!(bounce(up_left, Vec2::new(-485.0, 0.0)), Vec2::new(0.6, 0.8));
    assert_eq!(
        bounce(up_left, Vec2::new(-300.0, 285.0)),
        Vec2::new(-0.6, -0.8)
    );
    assert_eq!(bounce(up_left, Vec2::new(-485.0, 285.0)), -up_left);
}

/// Une colonne dans la salle de droite, de x = 370 à 430.
fn one_column() -> Obstacles {
    Obstacles(vec![Obstacle {
        solid: Rect::new(370.0, -120.0, 430.0, -80.0),
        is_tall: true,
    }])
}

/// Une patène lancée vers la droite depuis `previous`, un pas plus loin.
fn paten_after_one_step(previous: Vec2) -> (Vec2, Paten) {
    let mut app = App::new();
    app.insert_resource(two_rooms_and_a_corridor())
        .insert_resource(one_column())
        .add_systems(Update, bounce_patens_off_walls);
    let paten = app
        .world_mut()
        .spawn((
            Paten::thrown_from(previous, Vec2::X, &WeaponUpgrades::default()),
            Transform::from_translation((previous + Vec2::X * 15.0).extend(0.0)),
        ))
        .id();
    app.update();
    let entity = app.world().entity(paten);
    let position = entity.get::<Transform>().unwrap().translation.truncate();
    (position, entity.get::<Paten>().unwrap().clone())
}

#[test]
fn a_paten_ricochets_only_on_walls() {
    let (position, paten) = paten_after_one_step(Vec2::new(200.0, 200.0));
    assert_eq!(position, Vec2::new(215.0, 200.0));
    assert_eq!(paten.direction(), Vec2::X);

    let (position, paten) = paten_after_one_step(Vec2::new(480.0, 200.0));
    assert_eq!(position, Vec2::new(480.0, 200.0));
    assert_eq!(paten.direction(), Vec2::NEG_X);
    assert!(!paten.is_returning());
}

#[test]
fn a_paten_ricochets_on_a_column() {
    let (position, paten) = paten_after_one_step(Vec2::new(345.0, -100.0));
    assert_eq!(position, Vec2::new(345.0, -100.0));
    assert_eq!(paten.direction(), Vec2::NEG_X);
}

/// Ce que deviennent un projectile et un corps posés en `position`.
fn after_one_frame_at(position: Vec2) -> (bool, Vec2) {
    let mut app = App::new();
    app.insert_resource(two_rooms_and_a_corridor())
        .insert_resource(one_column())
        .add_systems(Update, (stop_projectiles_at_walls, keep_bodies_on_floor));
    let place = Transform::from_translation(position.extend(0.0));
    let shot = Projectile {
        velocity: Vec2::X,
        remaining_lifetime: 1.0,
        damage: 1.0,
    };
    let shot = app.world_mut().spawn((shot, place)).id();
    let body = app.world_mut().spawn((Hitbox { radius: 20.0 }, place)).id();
    app.update();
    let world = app.world();
    (
        world.get::<Projectile>(shot).unwrap().is_spent(),
        world.get::<Transform>(body).unwrap().translation.truncate(),
    )
}

#[test]
fn a_column_stops_shots_and_bodies() {
    let free = Vec2::new(300.0, -100.0);
    assert_eq!(after_one_frame_at(free), (false, free));
    let (is_spent, body) = after_one_frame_at(Vec2::new(375.0, -100.0));
    assert!(is_spent);
    assert_eq!(body, Vec2::new(350.0, -100.0));
}

#[test]
fn a_paten_left_behind_closed_doors_comes_back() {
    let (_, paten) = paten_after_one_step(Vec2::new(900.0, 0.0));
    assert!(paten.is_returning());
}

#[test]
fn a_closed_room_has_no_way_out() {
    let layout = FloorLayout::generate(5);
    let room = WalkableArea::single_room(&layout, 0);
    for corridor in &layout.corridors {
        assert!(!room.contains(corridor.floor.center()));
    }
    let whole = WalkableArea::whole_floor(&layout);
    for corridor in &layout.corridors {
        assert!(whole.contains(corridor.floor.center()));
    }
}

#[test]
fn a_sealed_room_blocks_only_its_own_doors() {
    // Plusieurs graines : la salle du boss est tour à tour de chaque côté.
    for seed in 0..50 {
        let layout = FloorLayout::generate(seed);
        for sealed in 0..layout.rooms.len() {
            let area = WalkableArea::floor_without_room(&layout, sealed);
            assert!(!area.contains(layout.rooms[sealed].floor.center()));
            for corridor in &layout.corridors {
                for (room, door) in corridor.doors {
                    assert_eq!(
                        area.contains(door.center()),
                        room != sealed,
                        "graine {seed}, salle {sealed} scellée, porte de {room}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_ray_stops_at_the_first_wall() {
    let area = two_rooms_and_a_corridor();
    let from = Vec2::new(-300.0, 0.0);
    let distance = |direction| area.distance_to_wall(from, direction);
    assert!((distance(Vec2::NEG_X) - 200.0).abs() < 1e-3);
    assert!((distance(Vec2::Y) - 300.0).abs() < 1e-3);
    // En face, il traverse le couloir jusqu'au fond de l'autre salle.
    assert!((distance(Vec2::X) - 800.0).abs() < 1e-3);
    // En biais, il sort par le mur du haut.
    let slanted = Vec2::new(-0.6, 0.8);
    assert!((distance(slanted) - 200.0 / 0.6).abs() < 1e-3);
}

#[test]
fn a_ray_does_not_jump_over_a_wall_to_the_next_room() {
    let area = two_rooms_and_a_corridor();
    let from = Vec2::new(-300.0, 200.0);
    assert!((area.distance_to_wall(from, Vec2::X) - 200.0).abs() < 1e-3);
}

#[test]
fn hazards_never_strike_in_a_wall() {
    let mut app = App::new();
    app.insert_resource(two_rooms_and_a_corridor())
        .add_systems(PostUpdate, remove_hazards_in_walls);
    let [inside, at_the_edge, in_the_wall] = [250.0, 295.0, 400.0].map(|y| {
        app.world_mut()
            .spawn((Hazard::for_tests(), Transform::from_xyz(-300.0, y, 0.0)))
            .id()
    });
    app.update();
    assert!(app.world().get_entity(inside).is_ok());
    assert!(app.world().get_entity(at_the_edge).is_err());
    assert!(app.world().get_entity(in_the_wall).is_err());
}
