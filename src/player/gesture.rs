//! Le geste d'attaque en cours, pour accorder l'animation du moine aux coups.

use bevy::ecs::query::QueryData;

use super::pose::Action;
use crate::combat::{
    AspergillumSwing, BlowKind, CenserSwing, EquippedWeapon, HostLauncher, MissalGesture,
    MissalGuard, MonstranceBeam, MonstranceGesture, PatenGesture, PatenThrower, SwingGesture,
    WeaponSwing,
};
use crate::sprites::Clip;

/// L'image des animations de lancer où l'hostie quitte la main.
const HOST_RELEASE_FRAME: usize = 2;
/// L'image de l'attaque où la patène quitte la main.
const PATEN_RELEASE_FRAME: usize = 5;
/// L'image du rattrapage où la patène est de retour dans la main.
const PATEN_CATCH_FRAME: usize = 1;
/// L'image de l'attaque où l'eau quitte le goupillon.
const SPLASH_FRAME: usize = 4;
/// L'image où la crosse frappe, pour un coup rapide puis un coup chargé.
const CROSIER_FRAMES: [usize; 2] = [4, 3];
/// L'image où la férule frappe le sol, pour un coup rapide puis un coup chargé.
const FERULA_FRAMES: [usize; 2] = [6, 6];
/// L'image où le chapelet claque.
const LASH_FRAME: usize = 6;
/// L'image où le cierge touche le sol.
const PLANTING_FRAME: usize = 4;

/// Les armes du moine.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct Weapons {
    launcher: &'static HostLauncher,
    pub(super) censer: &'static mut CenserSwing,
    thrower: &'static PatenThrower,
    pub(super) monstrance: &'static mut MonstranceBeam,
    aspergillum: &'static AspergillumSwing,
    swing: &'static WeaponSwing,
    missal: &'static MissalGuard,
}

impl WeaponsItem<'_, '_> {
    /// Vrai si l'arme a quitté la main du moine.
    pub(super) fn is_empty_handed(&self) -> bool {
        self.thrower.is_empty_handed()
    }

    /// Le geste en cours avec `weapon`, s'il y en a un.
    pub(super) fn gesture(&self, weapon: EquippedWeapon) -> Option<Gesture> {
        match weapon {
            EquippedWeapon::Hosts => self.launcher.next_throw_in().map(Gesture::NextThrowIn),
            EquippedWeapon::Censer => self.censer.turn_elapsed().map(Gesture::TurningFor),
            EquippedWeapon::Paten => self.thrower.gesture().map(Gesture::Paten),
            EquippedWeapon::Monstrance => self.monstrance.gesture().map(Gesture::Monstrance),
            EquippedWeapon::Aspergillum => self.aspergillum.since_splash().map(Gesture::Sprinkling),
            EquippedWeapon::Crosier => self.swinging(CROSIER_FRAMES),
            EquippedWeapon::Ferula => self.swinging(FERULA_FRAMES),
            EquippedWeapon::Rosary => self.swinging([LASH_FRAME; 2]),
            EquippedWeapon::Candles => self.swinging([PLANTING_FRAME; 2]),
            EquippedWeapon::Missal => self.missal.gesture().map(Gesture::Missal),
        }
    }

    /// Le geste d'une arme à élan, dont l'animation montre le coup rapide et
    /// le coup chargé aux images `blow_frames`.
    fn swinging(&self, blow_frames: [usize; 2]) -> Option<Gesture> {
        let [quick, charged] = blow_frames;
        self.swing.gesture().map(|swing| Gesture::Swinging {
            swing,
            blow_frame: match swing.kind {
                BlowKind::Quick => quick,
                BlowKind::Charged => charged,
            },
        })
    }
}

/// Où en est l'attaque du moine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Gesture {
    /// La prochaine hostie part dans ce nombre de secondes.
    NextThrowIn(f32),
    /// L'encensoir tourne depuis ce nombre de secondes.
    TurningFor(f32),
    /// Le moine lance ou rattrape la patène.
    Paten(PatenGesture),
    /// Le moine lève, tient ou baisse l'ostensoir.
    Monstrance(MonstranceGesture),
    /// Le moine lève, tient ou baisse le missel, ou pare avec.
    Missal(MissalGesture),
    /// Le moine donne un coup de goupillon. Temps par rapport au départ de
    /// l'eau, en secondes : négatif avant, positif après.
    Sprinkling(f32),
    /// Le moine donne un coup d'une arme à élan, qui porte à l'image
    /// `blow_frame` de l'animation.
    Swinging {
        swing: SwingGesture,
        blow_frame: usize,
    },
}

impl Gesture {
    /// Ce que le moine fait de son arme.
    pub(super) fn action(self) -> Action {
        match self {
            Self::Paten(PatenGesture::Catching(_)) => Action::Catch,
            Self::Monstrance(MonstranceGesture::Raising(_))
            | Self::Missal(MissalGesture::Raising(_)) => Action::Raise,
            Self::Monstrance(MonstranceGesture::Lowering(_))
            | Self::Missal(MissalGesture::Lowering(_)) => Action::Lower,
            Self::Missal(MissalGesture::Parrying(_)) => Action::Parry,
            Self::Swinging { swing, .. } if swing.kind == BlowKind::Charged => {
                Action::ChargedAttack
            }
            Self::NextThrowIn(_)
            | Self::Swinging { .. }
            | Self::TurningFor(_)
            | Self::Paten(_)
            | Self::Sprinkling(_)
            | Self::Missal(MissalGesture::Guarding(_))
            | Self::Monstrance(MonstranceGesture::Shining(_)) => Action::Attack,
        }
    }

    /// Où commencer l'animation `clip` de ce geste, en secondes.
    pub(super) fn progress(self, clip: &Clip) -> f32 {
        match self {
            Self::NextThrowIn(seconds) => throw_progress(clip, seconds),
            Self::TurningFor(seconds)
            | Self::Monstrance(
                MonstranceGesture::Raising(seconds)
                | MonstranceGesture::Shining(seconds)
                | MonstranceGesture::Lowering(seconds),
            )
            | Self::Missal(
                MissalGesture::Raising(seconds)
                | MissalGesture::Guarding(seconds)
                | MissalGesture::Parrying(seconds)
                | MissalGesture::Lowering(seconds),
            ) => seconds,
            Self::Paten(PatenGesture::Throwing(seconds)) => {
                (clip.start_of(PATEN_RELEASE_FRAME) + seconds).max(0.0)
            }
            Self::Sprinkling(seconds) => (clip.start_of(SPLASH_FRAME) + seconds).max(0.0),
            Self::Swinging { swing, blow_frame } => {
                (clip.start_of(blow_frame) + swing.since_blow).max(0.0)
            }
            Self::Paten(PatenGesture::Catching(seconds)) => {
                clip.start_of(PATEN_CATCH_FRAME) + seconds
            }
        }
    }
}

/// Où commencer l'animation de lancer, en secondes, pour que la prochaine
/// hostie (dans `next_throw_in` secondes) parte quand la main se tend.
fn throw_progress(clip: &Clip, next_throw_in: f32) -> f32 {
    let duration = clip.duration();
    if duration <= 0.0 {
        return 0.0;
    }
    (clip.start_of(HOST_RELEASE_FRAME) - next_throw_in).rem_euclid(duration)
}
