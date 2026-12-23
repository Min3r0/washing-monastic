//! Les animations du moine : une série par arme, vues de face et de dos.

use bevy::prelude::*;

use super::look::MonkLook;
use super::pose::{Facing, Pose};
use crate::combat::EquippedWeapon;
use crate::sprites::{
    Clip, ClipLoader, ClipSet, Pivot, SHADOW_IMAGE, SheetSource, SpriteAnimation, sheet_source,
};

const HOSTS_SHEETS: SheetSource = sheet_source!("personnages/moine/hosties", "moine-hosties.json");
const CENSER_SHEETS: SheetSource =
    sheet_source!("personnages/moine/encensoir", "moine-encensoir.json");
const PATEN_SHEETS: SheetSource = sheet_source!("personnages/moine/patene", "moine-patene.json");
const MONSTRANCE_SHEETS: SheetSource =
    sheet_source!("personnages/moine/ostensoir", "moine-ostensoir.json");
const ASPERGILLUM_SHEETS: SheetSource =
    sheet_source!("personnages/moine/goupillon", "moine-goupillon.json");
const CROSIER_SHEETS: SheetSource = sheet_source!("personnages/moine/crosse", "moine-crosse.json");
const FERULA_SHEETS: SheetSource = sheet_source!("personnages/moine/ferule", "moine-ferule.json");

/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub const BODY_HEIGHT: f32 = 45.0;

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

/// Un geste fait sur place, et le même en marchant.
struct Gesture {
    still: TwoSided,
    walking: TwoSided,
}

impl Gesture {
    fn new(clips: &ClipSet, still: &str, walking: &str) -> Self {
        Self {
            still: TwoSided::new(clips, still),
            walking: TwoSided::new(clips, walking),
        }
    }

    fn pick(&self, walking: bool) -> &TwoSided {
        if walking { &self.walking } else { &self.still }
    }
}

/// Le moine entre deux gestes.
struct Stance {
    idle: TwoSided,
    walk: TwoSided,
    hurt: TwoSided,
}

/// Toutes les animations du moine, une série par arme.
#[derive(Resource)]
pub(super) struct MonkClips {
    pub(super) shadow: Handle<Image>,
    hosts: ArmedClips,
    censer: ArmedClips,
    paten: ArmedClips,
    monstrance: ArmedClips,
    aspergillum: ArmedClips,
    crosier: ArmedClips,
    ferula: ArmedClips,
}

/// Les animations du moine avec une arme en main.
pub(super) struct ArmedClips {
    pub(super) arrival: Clip,
    fall: Clip,
    armed: Stance,
    attack: Gesture,
    /// Seulement pour une arme lourde, dont on peut charger les coups.
    charged: Option<Gesture>,
    /// Seulement pour une arme qui quitte sa main.
    away: Option<AwayClips>,
    /// Seulement pour une arme qu'il lève avant de s'en servir.
    held_up: Option<HeldUpClips>,
}

/// Les animations du moine dont l'arme vole, puis revient.
struct AwayClips {
    empty_handed: Stance,
    catch: Gesture,
}

/// Les animations du moine qui lève son arme, puis la baisse.
struct HeldUpClips {
    raise: Gesture,
    lower: Gesture,
}

impl FromWorld for MonkClips {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let mut load = |sheets| loader.load(sheets, Pivot::AboveGround(BODY_HEIGHT));
        let hosts = ArmedClips::new(&load(HOSTS_SHEETS), "rafale", "marche-rafale");
        let censer = ArmedClips::new(&load(CENSER_SHEETS), "attaque", "marche-attaque");
        let paten_sheets = load(PATEN_SHEETS);
        let paten = ArmedClips {
            away: Some(AwayClips::new(&paten_sheets)),
            ..ArmedClips::new(&paten_sheets, "attaque", "marche-attaque")
        };
        let monstrance_sheets = load(MONSTRANCE_SHEETS);
        let monstrance = ArmedClips {
            held_up: Some(HeldUpClips::new(&monstrance_sheets)),
            ..ArmedClips::new(
                &monstrance_sheets,
                "attaque-boucle",
                "marche-attaque-boucle",
            )
        };
        let aspergillum = ArmedClips::new(&load(ASPERGILLUM_SHEETS), "attaque", "marche-attaque");
        let crosier = ArmedClips::heavy(&load(CROSIER_SHEETS));
        let ferula = ArmedClips::heavy(&load(FERULA_SHEETS));
        Self {
            shadow: loader.image(SHADOW_IMAGE),
            hosts,
            censer,
            paten,
            monstrance,
            aspergillum,
            crosier,
            ferula,
        }
    }
}

impl MonkClips {
    /// Les animations du moine qui porte `weapon`.
    pub(super) fn with(&self, weapon: EquippedWeapon) -> &ArmedClips {
        match weapon {
            EquippedWeapon::Hosts => &self.hosts,
            EquippedWeapon::Censer => &self.censer,
            EquippedWeapon::Paten => &self.paten,
            EquippedWeapon::Monstrance => &self.monstrance,
            EquippedWeapon::Aspergillum => &self.aspergillum,
            EquippedWeapon::Crosier => &self.crosier,
            EquippedWeapon::Ferula => &self.ferula,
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
            armed: Stance {
                idle: TwoSided::new(clips, "idle"),
                walk: TwoSided::new(clips, "marche"),
                hurt: TwoSided::new(clips, "degats"),
            },
            attack: Gesture::new(clips, attack, walk_and_attack),
            charged: None,
            away: None,
            held_up: None,
        }
    }

    /// Les animations d'une arme lourde : un coup rapide et un coup chargé.
    fn heavy(clips: &ClipSet) -> Self {
        Self {
            charged: Some(Gesture::new(
                clips,
                "attaque-chargee",
                "marche-attaque-chargee",
            )),
            ..Self::new(clips, "attaque", "marche-attaque")
        }
    }

    pub(super) fn for_look(&self, look: MonkLook) -> &Clip {
        let stance = match &self.away {
            Some(away) if look.empty_handed => &away.empty_handed,
            _ => &self.armed,
        };
        let two_sided = match look.pose {
            Pose::Arriving => return &self.arrival,
            Pose::Falling => return &self.fall,
            Pose::Idle => &stance.idle,
            Pose::Walking => &stance.walk,
            Pose::Hurt => &stance.hurt,
            Pose::Attacking { walking } => self.attack.pick(walking),
            Pose::Charging { walking } => {
                self.charged.as_ref().unwrap_or(&self.attack).pick(walking)
            }
            Pose::Raising { walking } => match &self.held_up {
                Some(held_up) => held_up.raise.pick(walking),
                None => &stance.idle,
            },
            Pose::Lowering { walking } => match &self.held_up {
                Some(held_up) => held_up.lower.pick(walking),
                None => &stance.idle,
            },
            Pose::Catching { walking } => match &self.away {
                Some(away) => away.catch.pick(walking),
                None => &stance.idle,
            },
        };
        two_sided.facing(look.facing)
    }

    /// Durée de la grimace après un coup, en secondes.
    pub(super) fn wince_seconds(&self) -> f32 {
        self.armed.hurt.front.duration()
    }

    /// Vrai si le moine est encore en train d'apparaître.
    pub(super) fn is_arriving(&self, animation: &SpriteAnimation) -> bool {
        animation.is_busy_with(&self.arrival)
    }
}

impl AwayClips {
    fn new(clips: &ClipSet) -> Self {
        Self {
            empty_handed: Stance {
                idle: TwoSided::new(clips, "attente"),
                walk: TwoSided::new(clips, "marche-attente"),
                hurt: TwoSided::new(clips, "degats-attente"),
            },
            catch: Gesture::new(clips, "rattrapage", "marche-rattrapage"),
        }
    }
}

impl HeldUpClips {
    fn new(clips: &ClipSet) -> Self {
        Self {
            raise: Gesture::new(clips, "attaque-debut", "marche-attaque-debut"),
            lower: Gesture::new(clips, "attaque-fin", "marche-attaque-fin"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{CENSER_TURN_SECONDS, MONSTRANCE_LOWER_SECONDS, MONSTRANCE_RAISE_SECONDS};
    use crate::sprites::init_sprite_assets;

    fn monk_clips() -> MonkClips {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        MonkClips::from_world(app.world_mut())
    }

    #[test]
    fn the_drawn_censer_turns_as_fast_as_the_real_one() {
        let clips = monk_clips();
        let censer = clips.with(EquippedWeapon::Censer);
        for attack in [&censer.attack.still, &censer.attack.walking] {
            for clip in [&attack.front, &attack.back] {
                assert!((clip.duration() - CENSER_TURN_SECONDS).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn the_monstrance_is_drawn_raised_when_it_shines() {
        let clips = monk_clips();
        let monstrance = clips.with(EquippedWeapon::Monstrance);
        for walking in [false, true] {
            for (pose, seconds) in [
                (Pose::Raising { walking }, MONSTRANCE_RAISE_SECONDS),
                (Pose::Lowering { walking }, MONSTRANCE_LOWER_SECONDS),
            ] {
                let clip = monstrance.for_look(MonkLook { pose, ..default() });
                assert!((clip.duration() - seconds).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn heavy_weapons_have_a_drawing_for_each_blow() {
        let clips = monk_clips();
        let crosier = clips.with(EquippedWeapon::Crosier);
        for walking in [false, true] {
            let clip = |pose| crosier.for_look(MonkLook { pose, ..default() });
            let quick = clip(Pose::Attacking { walking });
            let charged = clip(Pose::Charging { walking });
            assert!(!quick.is_same(charged));
        }
    }

    #[test]
    fn hands_are_empty_only_while_the_paten_flies() {
        let clips = monk_clips();
        let armed = MonkLook {
            pose: Pose::Idle,
            ..default()
        };
        let empty_handed = MonkLook {
            empty_handed: true,
            ..armed
        };
        let paten = clips.with(EquippedWeapon::Paten);
        let is_same = |a: &Clip, b: &Clip| a.is_same(b);
        assert!(!is_same(
            paten.for_look(armed),
            paten.for_look(empty_handed)
        ));
        let hosts = clips.with(EquippedWeapon::Hosts);
        assert!(is_same(hosts.for_look(armed), hosts.for_look(empty_handed)));
    }
}
