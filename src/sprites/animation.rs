//! Joue les animations : le temps avance, puis le sprite montre la bonne image.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::time::Real;

use super::Clip;

/// L'animation en cours d'une entité. Elle remplit d'elle-même le [`Sprite`].
#[derive(Component, Debug, Clone, Default)]
#[require(Sprite, Anchor)]
pub struct SpriteAnimation {
    clip: Clip,
    /// Temps passé dans l'animation, en secondes.
    elapsed: f32,
    /// Vitesse de lecture : 1 pour la vitesse normale.
    speed: f32,
    mirrored: bool,
}

/// L'animation continue quand le jeu est en pause (la chute du moine se
/// joue pendant que tout le reste est figé).
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct PlaysWhilePaused;

impl SpriteAnimation {
    /// Joue `clip` depuis le début, à vitesse normale.
    #[must_use]
    pub fn new(clip: &Clip) -> Self {
        Self {
            clip: clip.clone(),
            elapsed: 0.0,
            speed: 1.0,
            mirrored: false,
        }
    }

    /// Accélère ou ralentit pour que l'animation dure `seconds` secondes.
    #[must_use]
    pub fn lasting(mut self, seconds: f32) -> Self {
        if seconds > 0.0 {
            self.speed = self.clip.duration() / seconds;
        }
        self
    }

    /// Retourne l'image de gauche à droite.
    #[must_use]
    pub fn mirrored(mut self, mirrored: bool) -> Self {
        self.mirrored = mirrored;
        self
    }

    /// Passe à `clip`, sans rien changer s'il est déjà en cours.
    pub fn play(&mut self, clip: &Clip) {
        if !self.is_playing(clip) {
            self.restart(clip);
        }
    }

    /// Joue `clip` depuis le début, même s'il est déjà en cours.
    pub fn restart(&mut self, clip: &Clip) {
        *self = Self::new(clip).mirrored(self.mirrored);
    }

    /// Joue `clip` en répétant même s'il ne boucle pas : il recommence dès
    /// qu'il est arrivé au bout.
    pub fn repeat(&mut self, clip: &Clip) {
        if !self.is_playing(clip) || self.is_finished() {
            self.restart(clip);
        }
    }

    /// Joue `clip` en commençant après `elapsed` secondes.
    pub fn play_from(&mut self, clip: &Clip, elapsed: f32) {
        self.restart(clip);
        self.elapsed = elapsed;
    }

    /// Joue `clip` depuis le début, en `seconds` secondes.
    pub fn restart_lasting(&mut self, clip: &Clip, seconds: f32) {
        *self = Self::new(clip).lasting(seconds).mirrored(self.mirrored);
    }

    /// Règle la vitesse de lecture : 1 pour la vitesse normale.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    /// Retourne ou non l'image, sans toucher à l'animation.
    pub fn set_mirrored(&mut self, mirrored: bool) {
        self.mirrored = mirrored;
    }

    /// Vrai si l'image est retournée de gauche à droite.
    #[must_use]
    pub fn is_mirrored(&self) -> bool {
        self.mirrored
    }

    /// Temps passé dans l'animation, en secondes.
    #[must_use]
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Vrai si `clip` est l'animation en cours, même terminée.
    #[must_use]
    pub fn is_playing(&self, clip: &Clip) -> bool {
        self.clip.is_same(clip)
    }

    /// Vrai si `clip` est en cours et n'est pas encore arrivé au bout.
    #[must_use]
    pub fn is_busy_with(&self, clip: &Clip) -> bool {
        self.is_playing(clip) && !self.is_finished()
    }

    /// Vrai quand une animation qui ne boucle pas est arrivée au bout.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        !self.clip.is_looping() && self.has_played_once()
    }

    /// Vrai quand l'animation a été jouée une fois en entier, boucle ou non.
    #[must_use]
    pub fn has_played_once(&self) -> bool {
        self.elapsed >= self.clip.duration()
    }

    fn advance(&mut self, delta_secs: f32) {
        self.elapsed += delta_secs * self.speed;
    }
}

/// Fait avancer toutes les animations.
pub(super) fn advance_animations(
    game_time: Res<Time>,
    real_time: Res<Time<Real>>,
    mut animations: Query<(&mut SpriteAnimation, Has<PlaysWhilePaused>)>,
) {
    for (mut animation, plays_while_paused) in &mut animations {
        animation.advance(if plays_while_paused {
            real_time.delta_secs()
        } else {
            game_time.delta_secs()
        });
    }
}

/// Montre l'image du moment de chaque animation.
pub(super) fn show_current_frames(
    mut animations: Query<(&SpriteAnimation, &mut Sprite, &mut Anchor)>,
) {
    for (animation, mut sprite, mut anchor) in &mut animations {
        let clip = &animation.clip;
        let atlas = clip.atlas(clip.frame_at(animation.elapsed));
        // On ne touche au sprite que si l'image change : Bevy repère les changements.
        if sprite.image != *clip.image() {
            sprite.image = clip.image().clone();
        }
        if sprite.texture_atlas.as_ref() != Some(&atlas) {
            sprite.texture_atlas = Some(atlas);
        }
        if sprite.flip_x != animation.mirrored {
            sprite.flip_x = animation.mirrored;
        }
        anchor.set_if_neq(clip.anchor(animation.mirrored));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_pass_finishes_but_a_loop_never_does() {
        let mut once = SpriteAnimation::new(&Clip::for_tests(&[100, 100], false));
        let mut forever = SpriteAnimation::new(&Clip::for_tests(&[100, 100], true));
        for animation in [&mut once, &mut forever] {
            assert!(!animation.is_finished());
            animation.advance(1.0);
        }
        assert!(once.is_finished());
        assert!(!forever.is_finished());
    }

    #[test]
    fn a_stretched_animation_lasts_the_requested_time() {
        let mut animation = SpriteAnimation::new(&Clip::for_tests(&[100, 100], false)).lasting(1.0);
        animation.advance(0.9);
        assert!(!animation.is_finished());
        animation.advance(0.2);
        assert!(animation.is_finished());
    }

    #[test]
    fn restarting_keeps_the_side_it_faces() {
        let clip = Clip::for_tests(&[100], false);
        let mut animation = SpriteAnimation::new(&clip).mirrored(true);
        animation.advance(1.0);
        animation.restart(&clip);
        assert!(animation.is_mirrored());
        assert!(!animation.is_finished());
    }
}
