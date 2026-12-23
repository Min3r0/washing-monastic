//! La police du jeu : Fira Mono, avec toutes les lettres accentuées.
//!
//! Bevy fournit la même police, mais réduite aux caractères anglais : un « é »
//! y devient un rectangle. On la remplace par la version complète, et tous les
//! textes du jeu en profitent sans avoir à la choisir.

use bevy::asset::AssetId;
use bevy::prelude::*;

/// Remplace la police par défaut de Bevy.
pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, replace_default_font);
    }
}

/// La police est incluse dans l'exécutable : elle est prête dès la première
/// image. Sa licence est à côté d'elle, dans `FiraMono-OFL.txt`.
const FONT_DATA: &[u8] = include_bytes!("../assets/fonts/FiraMono-Medium.ttf");

fn replace_default_font(mut fonts: ResMut<Assets<Font>>) {
    let font = Font::from_bytes(FONT_DATA.to_vec());
    if let Err(error) = fonts.insert(AssetId::default(), font) {
        error!("Police du jeu non installée : {error}");
    }
}

/// Vrai si la police a un dessin pour chaque caractère de `text`.
#[cfg(test)]
pub(crate) fn can_display(text: &str) -> bool {
    use skrifa::{FontRef, MetadataProvider};

    let font = FontRef::new(FONT_DATA).expect("la police est lisible");
    let letters = font.charmap();
    text.chars().all(|letter| letters.map(letter).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_every_french_character() {
        assert!(can_display("àâæçéèêëîïôœùûüÿ"));
        assert!(can_display("ÀÂÆÇÉÈÊËÎÏÔŒÙÛÜŸ"));
        assert!(can_display("«\u{a0}»’…–—€°"));
        assert!(!can_display("漢"));
    }

    #[test]
    fn it_replaces_the_font_of_bevy() {
        let mut app = App::new();
        app.init_resource::<Assets<Font>>().add_plugins(FontPlugin);
        app.update();
        let fonts = app.world().resource::<Assets<Font>>();
        let font = fonts.get(AssetId::default()).expect("elle est installée");
        assert_eq!(font.data.as_ref(), FONT_DATA);
    }
}
