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
| Recommencer (mort)  | Espace ou Entrée                             | (A) ou Start                   |

## Vie du moine

Le moine a 6 points de vie (barre en haut à gauche). Un maléfice du tireur ou un coup
du fonceur au contact retire 1 point ; ensuite le moine clignote et ne peut pas être
blessé pendant 1 seconde. À 0, la run est finie : l'écran de fin propose de recommencer
sur un nouvel étage.

## Ennemis (formes provisoires)

| Forme            | Ennemi  | Comportement                                            |
|------------------|---------|---------------------------------------------------------|
| carré rouge      | fonceur | court droit sur le moine et le frappe, 3 hosties        |
| triangle violet  | tireur  | garde ses distances et lance des maléfices, 2 hosties   |

## Le boss : le Prieur maudit

Un gros octogone bronze qui attend dans la salle du boss, avec sa barre de vie en haut de
l'écran (40 hosties). Il enchaîne toujours ses attaques dans le même ordre, pour qu'on
puisse les apprendre :

1. **Éventail** : une salve de maléfices dorés vers toi.
2. **Cercle** : des maléfices dans toutes les directions, à esquiver entre les trous.
3. **Charge** : il devient blanc et s'immobilise, puis fonce là où tu étais. Écarte-toi !

Entre deux attaques, il se rapproche lentement. À mi-vie il s'énerve : il devient orange,
attaque plus vite, tire plus de maléfices et appelle deux fonceurs.

## L'étage

Chaque partie génère un étage de 5 à 8 salles de tailles variées, reliées par des couloirs.

- Tu commences dans une salle calme (sol clair).
- Quand tu entres dans une salle sombre, ses portes se ferment et des ennemis apparaissent.
- Une fois tous les ennemis vaincus, la salle est **purifiée** : son sol s'éclaircit et les portes se rouvrent.
- La salle au sol rougeâtre, la plus grande et la plus éloignée, est celle du boss.
- Quand toutes les salles sont purifiées, « Étage purifié ! » s'affiche.

### Minicarte

En haut à droite, la minicarte se révèle **salle par salle** :

- une salle où tu es entré est dessinée en entier : grise si elle est encore souillée, claire une fois purifiée, rouge pour le boss ;
- ses voisines apparaissent en sombre (la salle du boss se devine à sa teinte rouge sombre) ;
- le reste de l'étage reste caché ;
- ta salle est encadrée en doré, et le point blanc, c'est toi.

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
