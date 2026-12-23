//! La salle du monastère : ses murs, ses meubles, et ce qui est exposé sur
//! les socles et les lutrins.
//!
//! Ce que le moine emporte n'est plus qu'une ombre à sa place habituelle. Ce
//! qui est à sa portée flotte dans un halo doré.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::candles::FRONT_LEAD;
use super::stations::{HALL_FLOOR, NearbyStation, Station, WALL_GAP, all_stations};
use crate::combat::EquippedWeapon;
use crate::dungeon::{
    DecorKind, DecorSpot, DungeonLook, FACE_HEIGHT, TORCH_Z, WalkableArea, spawn_carpet,
    spawn_decor_spot, spawn_hall,
};
use crate::prayers::{EquippedPrayers, Prayer};
use crate::ranks::Stat;
use crate::run::RunScoped;
use crate::sprites::{ClipLoader, SpriteAnimation, depth_of_ground};

/// Abscisses des torches, de chaque côté de la porte.
const TORCHES: [f32; 2] = [-88.0, 88.0];
/// Abscisses des candélabres, dans les coins.
const CANDELABRAS: [f32; 2] = [-574.0, 574.0];
/// Hauteur du dessus d'un socle, où l'arme est posée, en pixels.
const PEDESTAL_TOP: f32 = 40.0;
/// Hauteur du dessus d'un autel, où brille l'emblème de la stat.
const ALTAR_TOP: f32 = 34.0;
/// Hauteur à laquelle flotte l'icône d'une prière, au-dessus du livre.
const LECTERN_TOP: f32 = 62.0;
/// Hauteur du milieu de ce qui est exposé, au-dessus de son support.
const OFFERING_MIDDLE: f32 = 26.0;
/// Taille d'une icône de prière dans sa planche.
const PRAYER_ICON_SIZE: Vec2 = Vec2::splat(40.0);
/// Le halo passe devant le support, et ce qui est exposé devant le halo,
/// mais les deux restent derrière le moine.
const HALO_DEPTH: f32 = 0.000_02;
const OFFERING_DEPTH: f32 = 0.000_04;
/// Transparence de ce que le moine emporte déjà.
const CARRIED_ALPHA: f32 = 0.25;
/// Hauteur du flottement, en pixels, et sa vitesse, en radians par seconde.
const FLOAT_HEIGHT: f32 = 4.0;
const FLOAT_SPEED: f32 = 4.0;

/// Les images propres au monastère, chargées une seule fois.
#[derive(Resource)]
pub(super) struct HallLook {
    pedestal: Handle<Image>,
    lectern: Handle<Image>,
    altar: Handle<Image>,
    halo: Handle<Image>,
    weapons: [(EquippedWeapon, Handle<Image>); EquippedWeapon::ALL.len()],
    prayers: [(Prayer, Handle<Image>); Prayer::ALL.len()],
    stats: [(Stat, Handle<Image>); Stat::ALL.len()],
}

impl FromWorld for HallLook {
    fn from_world(world: &mut World) -> Self {
        let loader = ClipLoader::new(world);
        Self {
            pedestal: loader.image("monastere/socle.png"),
            lectern: loader.image("monastere/lutrin.png"),
            altar: loader.image("monastere/autel.png"),
            halo: loader.image("monastere/halo.png"),
            weapons: EquippedWeapon::ALL
                .map(|weapon| (weapon, loader.image(weapon_image_path(weapon)))),
            prayers: Prayer::ALL.map(|prayer| (prayer, loader.image(&prayer_image_path(prayer)))),
            stats: Stat::ALL.map(|stat| (stat, loader.image(stat_image_path(stat)))),
        }
    }
}

fn weapon_image_path(weapon: EquippedWeapon) -> &'static str {
    match weapon {
        EquippedWeapon::Hosts => "monastere/arme-hosties.png",
        EquippedWeapon::Censer => "monastere/arme-encensoir.png",
        EquippedWeapon::Paten => "monastere/arme-patene.png",
        EquippedWeapon::Monstrance => "monastere/arme-ostensoir.png",
        EquippedWeapon::Aspergillum => "monastere/arme-goupillon.png",
        EquippedWeapon::Crosier => "monastere/arme-crosse.png",
        EquippedWeapon::Ferula => "monastere/arme-ferule.png",
        EquippedWeapon::Rosary => "monastere/arme-chapelet.png",
        EquippedWeapon::Candles => "monastere/arme-cierges.png",
        EquippedWeapon::Missal => "monastere/arme-missel.png",
    }
}

fn stat_image_path(stat: Stat) -> &'static str {
    match stat {
        Stat::Vitality => "monastere/stat-vie.png",
        Stat::Might => "monastere/stat-force.png",
        Stat::Fervor => "monastere/stat-ferveur.png",
        Stat::Grace => "monastere/stat-grace.png",
        Stat::Tempo => "monastere/stat-cadence.png",
    }
}

fn prayer_image_path(prayer: Prayer) -> String {
    format!("prieres/prieres-{}.png", prayer.icon_name())
}

impl HallLook {
    /// Le support de `station`, ce qui y est exposé et à quelle hauteur.
    /// Rien pour la porte, ni pour les herses (voir `candles`).
    fn display_of(&self, station: Station) -> Option<(&Handle<Image>, Sprite, f32)> {
        match station {
            Station::Weapon(weapon) => {
                let (_, image) = self.weapons.iter().find(|(other, _)| *other == weapon)?;
                let sprite = Sprite::from_image(image.clone());
                Some((&self.pedestal, sprite, PEDESTAL_TOP))
            }
            Station::Prayer(prayer) => {
                let (_, image) = self.prayers.iter().find(|(other, _)| *other == prayer)?;
                let sprite = Sprite {
                    image: image.clone(),
                    // La première image de la planche : l'icône en couleur.
                    rect: Some(Rect::from_corners(Vec2::ZERO, PRAYER_ICON_SIZE)),
                    ..default()
                };
                Some((&self.lectern, sprite, LECTERN_TOP))
            }
            Station::Stat(stat) => {
                let (_, image) = self.stats.iter().find(|(other, _)| *other == stat)?;
                let sprite = Sprite::from_image(image.clone());
                Some((&self.altar, sprite, ALTAR_TOP))
            }
            Station::Penance(_) | Station::Door => None,
        }
    }
}

/// L'arme, la prière ou l'emblème exposé à cet endroit.
#[derive(Component, Debug)]
pub(super) struct Offering {
    station: Station,
    /// Sa position quand elle ne flotte pas.
    rest: Vec3,
}

/// Ce que le halo éclaire quand c'est à la portée du moine.
#[derive(Component, Debug)]
pub(super) struct Highlight {
    pub(super) station: Station,
    /// Le milieu du halo, à la profondeur du support.
    pub(super) center: Vec3,
}

/// La lumière derrière ce que le moine peut prendre.
#[derive(Component, Debug)]
pub(super) struct Halo;

/// Dessine la salle, la meuble et y enferme le moine.
pub(super) fn open_hall(
    mut commands: Commands,
    mut area: ResMut<WalkableArea>,
    stones: Res<DungeonLook>,
    look: Res<HallLook>,
) {
    *area = WalkableArea::hall(HALL_FLOOR);
    spawn_hall(&mut commands, &stones, HALL_FLOOR, &TORCHES);
    let back = HALL_FLOOR.max.y;
    spawn_carpet(&mut commands, &stones, Vec2::new(0.0, back));
    for x in CANDELABRAS {
        let spot = DecorSpot {
            kind: DecorKind::Candelabra,
            base: Vec2::new(x, back - WALL_GAP),
        };
        spawn_decor_spot(&mut commands, &stones, spot);
    }
    commands.spawn((
        RunScoped,
        SpriteAnimation::new(&stones.sealed_door),
        Transform::from_xyz(0.0, back + FACE_HEIGHT / 2.0, TORCH_Z),
    ));
    commands.spawn((
        RunScoped,
        Halo,
        Sprite::from_image(look.halo.clone()),
        Visibility::Hidden,
    ));
    for (station, foot) in all_stations() {
        spawn_display(&mut commands, &look, station, foot);
    }
}

/// Pose au point `foot` le support de `station` et ce qui y est exposé.
fn spawn_display(commands: &mut Commands, look: &HallLook, station: Station, foot: Vec2) {
    let Some((support, offering, height)) = look.display_of(station) else {
        return;
    };
    let ground = depth_of_ground(foot.y);
    let depth = match station {
        Station::Stat(_) => depth_of_ground(foot.y - FRONT_LEAD),
        _ => ground,
    };
    commands.spawn((
        RunScoped,
        Sprite::from_image(support.clone()),
        Anchor::BOTTOM_CENTER,
        Transform::from_translation(foot.extend(depth)),
    ));
    let rest = (foot + Vec2::new(0.0, height)).extend(depth + OFFERING_DEPTH);
    commands.spawn((
        RunScoped,
        Offering { station, rest },
        Highlight {
            station,
            center: (rest + Vec3::Y * OFFERING_MIDDLE).with_z(ground),
        },
        offering,
        Anchor::BOTTOM_CENTER,
        Transform::from_translation(rest),
    ));
}

/// Montre en transparence l'arme et les prières que le moine emporte.
pub(super) fn fade_what_is_carried(
    weapon: Res<EquippedWeapon>,
    prayers: Res<EquippedPrayers>,
    mut offerings: Query<(&Offering, &mut Sprite)>,
) {
    for (offering, mut sprite) in &mut offerings {
        let carried = match offering.station {
            Station::Weapon(offered) => offered == *weapon,
            Station::Prayer(offered) => prayers.iter().any(|prayer| prayer == offered),
            Station::Penance(_) | Station::Stat(_) | Station::Door => false,
        };
        let color = Color::WHITE.with_alpha(if carried { CARRIED_ALPHA } else { 1.0 });
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

/// Fait flotter ce qui est à la portée du moine.
pub(super) fn float_nearby_offering(
    time: Res<Time>,
    nearby: Res<NearbyStation>,
    mut offerings: Query<(&Offering, &mut Transform)>,
) {
    for (offering, mut transform) in &mut offerings {
        let lift = if nearby.0 == Some(offering.station) {
            let wave = (time.elapsed_secs() * FLOAT_SPEED).sin();
            // Au pixel près, pour que le dessin reste net.
            (FLOAT_HEIGHT * (1.0 + wave) / 2.0).round()
        } else {
            0.0
        };
        transform.set_if_neq(Transform::from_translation(offering.rest + Vec3::Y * lift));
    }
}

/// Place le halo derrière ce qui est à la portée du moine.
pub(super) fn light_nearby_station(
    nearby: Res<NearbyStation>,
    highlights: Query<&Highlight>,
    mut halos: Query<(&mut Transform, &mut Visibility), With<Halo>>,
) {
    let lit = highlights
        .iter()
        .find(|highlight| nearby.0 == Some(highlight.station));
    for (mut transform, mut visibility) in &mut halos {
        let Some(highlight) = lit else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        transform.translation = highlight.center + Vec3::Z * HALO_DEPTH;
        visibility.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn every_image_of_the_hall_exists() {
        let sprites = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sprites");
        let weapons = EquippedWeapon::ALL.map(|weapon| weapon_image_path(weapon).to_owned());
        let prayers = Prayer::ALL.map(prayer_image_path);
        let stats = Stat::ALL.map(|stat| stat_image_path(stat).to_owned());
        for path in weapons.into_iter().chain(prayers).chain(stats) {
            assert!(sprites.join(&path).is_file(), "{path} manque");
        }
    }
}
