# Washing Monastic

Roguelike temps réel en Rust avec [Bevy](https://bevyengine.org/) 0.20.
Tu incarnes un moine qui purifie des lieux hantés à coups d'objets du culte.

## Lancer le jeu

Prérequis : [Rust](https://rustup.rs/) (la bonne version s'installe toute seule grâce à `rust-toolchain.toml`).
Sous Windows, installe aussi les « Build Tools for Visual Studio » (charge de travail C++) si `rustup` te le demande.

```sh
cargo run
```

La première compilation est longue (Bevy est gros), les suivantes sont rapides.

## Contrôles

| Action              | Clavier / souris                             | Manette                        |
|---------------------|----------------------------------------------|--------------------------------|
| Se déplacer         | ZQSD (AZERTY) / WASD (QWERTY) ou les flèches | stick gauche                   |
| Viser               | curseur de la souris                         | stick droit                    |
| Lancer des hosties  | clic gauche (maintenu = rafale)              | incliner le stick droit        |

## Ennemis (formes provisoires)

| Forme            | Ennemi  | Comportement                                            |
|------------------|---------|---------------------------------------------------------|
| carré rouge      | fonceur | court droit sur le moine, 3 hosties pour l'abattre      |
| triangle violet  | tireur  | garde ses distances et lance des maléfices, 2 hosties   |

## L'étage

Chaque partie génère un étage de 5 à 8 salles de tailles variées, reliées par des couloirs.

- Tu commences dans une salle calme (sol clair).
- Quand tu entres dans une salle sombre, ses portes se ferment et des ennemis apparaissent.
- Une fois tous les ennemis vaincus, la salle est **purifiée** : son sol s'éclaircit et les portes se rouvrent.
- La salle au sol rougeâtre, la plus grande et la plus éloignée, est celle du boss
  (pour l'instant, une grosse vague d'ennemis en attendant le boss).
- Quand toutes les salles sont purifiées, « Étage purifié ! » s'affiche.

### Graine

La graine de l'étage est affichée en haut à gauche. Même graine = même étage, mêmes ennemis.
Pour rejouer (ou partager) un étage :

```sh
cargo run -- 123456
```

## Avant de proposer une modification

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Tout passe par une pull request : voir [CONTRIBUTING.md](CONTRIBUTING.md).
