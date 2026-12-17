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

En attendant les salles, une vague de 3 fonceurs et 2 tireurs apparaît, puis une
nouvelle 2 secondes après que la précédente est vaincue.

## Avant de proposer une modification

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Tout passe par une pull request : voir [CONTRIBUTING.md](CONTRIBUTING.md).
