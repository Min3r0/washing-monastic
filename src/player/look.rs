//! Apparence du moine : quelle animation jouer, et de quel côté le tourner.
//!
//! On le voit de face quand il va vers le bas ou sur les côtés, de dos quand
//! il va vers le haut. Quand il lance des hosties, il regarde où il vise ;
//! quand il fait tourner l'encensoir, il regarde où il va.

use bevy::prelude::*;

use super::Player;
use super::pose::{Facing, Orders, Pose, living_pose};
use crate::combat::{CenserSwing, EquippedWeapon, Health, HitRecovery, HostLauncher};
use crate::controls::{AimIntent, MovementIntent};
use crate::sprites::{
    Clip, ClipLoader, ClipSet, DepthSorted, EFFECT_Z, Pivot, PlaysWhilePaused, SHADOW_IMAGE,
    SheetSource, SpriteAnimation, sheet_source,
};

const HOSTS_SHEETS: SheetSource = sheet_source!("personnages/moine/hosties", "moine-hosties.json");
const CENSER_SHEETS: SheetSource =
    sheet_source!("personnages/moine/encensoir", "moine-encensoir.json");

/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = 45.0;
/// L'image des animations de lancer où l'hostie quitte la main.
const RELEASE_FRAME: usize = 2;

/// Une animation vue de face et la même vue de dos.
struct TwoSided {
    front: Clip,
    back: Clip,
}

impl TwoSided {
    fn new(clips: &ClipSet, name: &str) -> Self {
        Self {
            front: clips.clip(name),
            back: clips.clip(&format!("{name}-dos")),
        }
    }

    fn facing(&self, facing: Facing) -> &Clip {
        if facing.back { &self.back } else { &self.front }
    }
}

/// Toutes les animations du moine, une série par arme.
#[derive(Resource)]
pub(super) struct MonkClips {
    pub(super) shadow: Handle<Image>,
    hosts: ArmedClips,
    censer: ArmedClips,
}

/// Les animations du moine avec une arme en main.
pub(super) struct ArmedClips {
    pub(super) arrival: Clip,
    fall: Clip,
    idle: TwoSided,
    walk: TwoSided,
    attack: TwoSided,
    walk_and_attack: TwoSided,
    hurt: TwoSided,
}

impl FromWorld for MonkClips {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let mut load = |sheets| loader.load(sheets, Pivot::AboveGround(BODY_HEIGHT));
        let hosts = ArmedClips::new(&load(HOSTS_SHEETS), "rafale", "marche-rafale");
        let censer = ArmedClips::new(&load(CENSER_SHEETS), "attaque", "marche-attaque");
        Self {
            shadow: loader.image(SHADOW_IMAGE),
            hosts,
            censer,
        }
    }
}

/// Ce que le moine est en train de faire, et vers où il regarde.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct MonkLook {
    weapon: EquippedWeapon,
    pose: Pose,
    facing: Facing,
}

/// Choisit l'animation du moine selon ce qu'il fait.
pub(super) fn animate_monk(
    mut commands: Commands,
    clips: Res<MonkClips>,
    weapon: Res<EquippedWeapon>,
    movement: Res<MovementIntent>,
    aim: Res<AimIntent>,
    mut monks: Query<
        (
            Entity,
            &mut Transform,
            &Health,
            &HitRecovery,
            &HostLauncher,
            &mut CenserSwing,
            &mut MonkLook,
            &mut SpriteAnimation,
        ),
        With<Player>,
    >,
) {
    let clips = clips.with(*weapon);
    for (entity, mut transform, health, recovery, launcher, mut censer, mut look, mut animation) in
        &mut monks
    {
        let gesture = Gesture::in_progress(*weapon, launcher, &censer);
        let wincing = recovery
            .since_hit()
            .is_some_and(|elapsed| elapsed < clips.hurt.front.duration());
        let reaction = if wincing {
            Some(Pose::Hurt)
        } else if animation.is_busy_with(&clips.arrival) {
            Some(Pose::Arriving)
        } else {
            None
        };
        let orders = Orders {
            attacking: gesture.is_some(),
            walking: movement.0 != Vec2::ZERO,
        };
        let pose = if health.is_dead() {
            Pose::Falling
        } else {
            living_pose(orders, reaction)
        };
        let direction = match (pose, *weapon) {
            (Pose::Falling | Pose::Arriving, _) => Vec2::ZERO,
            (Pose::Attacking { .. }, EquippedWeapon::Hosts) => aim
                .direction_from(transform.translation.truncate())
                .unwrap_or(Vec2::ZERO),
            _ => movement.0,
        };
        let wanted = MonkLook {
            weapon: *weapon,
            pose,
            facing: look.facing.towards(direction),
        };
        if wanted == *look {
            continue;
        }
        let clip = clips.for_look(wanted);
        if wanted.continues(*look) {
            continue_gesture(&mut animation, clip);
        } else if let (Pose::Attacking { .. }, Some(gesture)) = (pose, gesture) {
            animation.play_from(clip, gesture.progress(clip));
        } else {
            animation.restart(clip);
        }
        if pose == Pose::Falling {
            // Le jeu se fige à la mort du moine, sauf sa chute, qu'on voit
            // devant les ennemis qui l'entourent.
            commands
                .entity(entity)
                .insert(PlaysWhilePaused)
                .remove::<DepthSorted>();
            transform.translation.z = EFFECT_Z;
        }
        animation.set_mirrored(match pose {
            // Ces deux-là n'existent que de face.
            Pose::Falling | Pose::Arriving => !wanted.facing.right,
            _ => wanted.facing.is_mirrored(),
        });
        censer.face(wanted.facing.right, wanted.facing.back);
        *look = wanted;
    }
}

impl MonkLook {
    /// Vrai si le moine poursuit le même geste que dans `before` : il s'est
    /// retourné, ou il s'est mis à marcher en attaquant.
    fn continues(self, before: Self) -> bool {
        let both_attack = matches!(
            (before.pose, self.pose),
            (Pose::Attacking { .. }, Pose::Attacking { .. })
        );
        self.weapon == before.weapon && (both_attack || self.pose == before.pose)
    }
}

/// Où en est l'attaque du moine, pour accorder l'animation aux coups.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Gesture {
    /// La prochaine hostie part dans ce nombre de secondes.
    NextThrowIn(f32),
    /// L'encensoir tourne depuis ce nombre de secondes.
    TurningFor(f32),
}

impl Gesture {
    fn in_progress(
        weapon: EquippedWeapon,
        launcher: &HostLauncher,
        censer: &CenserSwing,
    ) -> Option<Self> {
        match weapon {
            EquippedWeapon::Hosts => launcher.next_throw_in().map(Self::NextThrowIn),
            EquippedWeapon::Censer => censer.turn_elapsed().map(Self::TurningFor),
        }
    }

    /// Où commencer l'animation d'attaque `clip`, en secondes.
    fn progress(self, clip: &Clip) -> f32 {
        match self {
            Self::NextThrowIn(seconds) => throw_progress(clip, seconds),
            Self::TurningFor(seconds) => seconds,
        }
    }
}

impl MonkClips {
    /// Les animations du moine qui porte `weapon`.
    pub(super) fn with(&self, weapon: EquippedWeapon) -> &ArmedClips {
        match weapon {
            EquippedWeapon::Hosts => &self.hosts,
            EquippedWeapon::Censer => &self.censer,
        }
    }
}

impl ArmedClips {
    /// Les animations de `clips`, dont celles d'attaque s'appellent `attack`
    /// et `walk_and_attack`.
    fn new(clips: &ClipSet, attack: &str, walk_and_attack: &str) -> Self {
        Self {
            arrival: clips.clip("apparition"),
            fall: clips.clip("mort"),
            idle: TwoSided::new(clips, "idle"),
            walk: TwoSided::new(clips, "marche"),
            attack: TwoSided::new(clips, attack),
            walk_and_attack: TwoSided::new(clips, walk_and_attack),
            hurt: TwoSided::new(clips, "degats"),
        }
    }

    fn for_look(&self, look: MonkLook) -> &Clip {
        match look.pose {
            Pose::Arriving => &self.arrival,
            Pose::Falling => &self.fall,
            Pose::Idle => self.idle.facing(look.facing),
            Pose::Walking => self.walk.facing(look.facing),
            Pose::Attacking { walking: false } => self.attack.facing(look.facing),
            Pose::Attacking { walking: true } => self.walk_and_attack.facing(look.facing),
            Pose::Hurt => self.hurt.facing(look.facing),
        }
    }
}

/// Passe à `clip` sans revenir au début du mouvement.
fn continue_gesture(animation: &mut SpriteAnimation, clip: &Clip) {
    let elapsed = animation.elapsed();
    animation.play_from(clip, elapsed);
}

/// Où commencer l'animation de lancer, en secondes, pour que la prochaine
/// hostie (dans `next_throw_in` secondes) parte quand la main se tend.
fn throw_progress(clip: &Clip, next_throw_in: f32) -> f32 {
    let duration = clip.duration();
    if duration <= 0.0 {
        return 0.0;
    }
    (clip.start_of(RELEASE_FRAME) - next_throw_in).rem_euclid(duration)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::CENSER_TURN_SECONDS;
    use crate::sprites::init_sprite_assets;

    #[test]
    fn the_drawn_censer_turns_as_fast_as_the_real_one() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        let clips = MonkClips::from_world(app.world_mut());
        let censer = clips.with(EquippedWeapon::Censer);
        for attack in [&censer.attack, &censer.walk_and_attack] {
            for clip in [&attack.front, &attack.back] {
                assert!((clip.duration() - CENSER_TURN_SECONDS).abs() < 1e-4);
            }
        }
    }
}
