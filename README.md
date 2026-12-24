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
| Attaquer            | clic gauche (maintenu)                       | incliner le stick droit        |
| Charger un coup     | garder le clic gauche, crosse et férule      | garder le stick incliné        |
| Réciter une prière  | A et E (AZERTY) / Q et E (QWERTY)            | LB et RB                       |
| Améliorer une arme  | les mêmes, devant son socle au monastère     | LB et RB                       |
| Valider             | Espace ou Entrée                             | (A) ou Start                   |

Les touches affichées dans le jeu suivent le dernier périphérique utilisé : celles du clavier dès
qu'on appuie sur une touche ou qu'on bouge la souris, celles de la manette dès qu'on s'en sert.

## Le monastère

Le jeu commence au monastère, et le moine y revient après chaque run. Il s'y promène librement ;
quand il s'approche de quelque chose, un panneau en bas de l'écran explique ce que c'est et quelle
touche presser.

- **À gauche, les armes** : valider devant un socle pour prendre l'arme. On peut l'essayer sur place.
  A ou E (LB ou RB) pour l'améliorer (voir [Les améliorations](#les-améliorations-des-armes)).
- **À droite, les prières** : A ou E (LB ou RB) devant un lutrin pour emporter la prière dans cette
  case. Si le moine l'a déjà dans l'autre case, les deux prières échangent leur place.
- **En bas à droite, les cinq autels des stats** : E ou RB pour placer un point, A ou LB pour le reprendre
  (voir [Les grades et les stats](#les-grades-et-les-stats)).
- **Au milieu, la porte scellée** : valider pour partir en run.
- **En bas à gauche, les pénitences** : A (LB) éteint un cierge, E (RB) en allume un. Voir plus bas.

L'arme et les prières emportées apparaissent en transparence à leur place. Elles sont gardées d'une
run à l'autre, même quand on ferme le jeu (voir [La sauvegarde](#la-sauvegarde)).

### Les pénitences : régler la difficulté

Le moine peut s'imposer des pénitences avant de partir, pour une run plus dure. Chacune a sa herse,
avec un à trois cierges. Chaque cierge allumé ajoute 1 au niveau de difficulté, de 0 à 10, montré en
haut de l'écran, et rapporte 10 % de deniers en plus. En run, ce niveau est affiché à côté de la graine.

| Pénitence     | Cierges | Effet de chaque cierge                               |
|---------------|---------|------------------------------------------------------|
| célérité      | 2       | les ennemis marchent 20 % plus vite                  |
| légion        | 2       | un ennemi de plus dans chaque salle de combat        |
| endurance     | 3       | les ennemis et le boss ont 30 % de vie en plus       |
| mortification | 2       | les coups reçus par le moine font 50 % plus mal      |
| jeûne         | 1       | les soins rendent deux fois moins de vie             |

La célérité fait aussi marcher les boss plus vite, mais ne change ni leurs attaques ni leurs tirs.

## Les grades et les stats

Chaque monstre vaincu rapporte 1 mérite, et chaque run jouée 10 de plus, gagnée ou perdue. Les
mérites font monter le moine en grade ; il l'apprend en rentrant au monastère. Son grade et le
chemin vers le suivant sont affichés en haut à droite.

| Grade   | Mérites |
|---------|---------|
| novice  | 0       |
| frère   | 30      |
| prêtre  | 90      |
| prieur  | 180     |
| abbé    | 300     |
| évêque  | 450     |

Chaque nouveau grade donne 3 points à répartir entre les cinq stats, jusqu'au niveau 5. Un évêque
n'a pas de quoi tout monter : il faut choisir, mais on peut reprendre ses points et les replacer
à chaque passage au monastère.

| Stat    | Effet de chaque niveau                                                             |
|---------|------------------------------------------------------------------------------------|
| Vie     | 1 point de vie en plus                                                             |
| Force   | 10 % de dégâts en plus, avec toutes les armes et l'exorcisme                       |
| Ferveur | 10 de foi maximale ; prières 10 % plus fortes ou plus longues ; la protection arrête un coup de plus au niveau 3 |
| Grâce   | 5 % de chance de coup critique (dégâts doublés), 10 % de chance de deniers doublés |
| Cadence | attaques 8 % plus rapides                                                          |

## Les armes

Le moine porte une seule arme à la fois, choisie au monastère avant la run.

| Arme      | Portée         | Effet                                                                  |
|-----------|----------------|------------------------------------------------------------------------|
| hosties   | à distance     | une rafale vers la visée, 1 point de dégâts par hostie                 |
| encensoir | corps à corps  | tourne autour du moine et sème des nuages d'encens, 2 points par coup  |
| patène    | à distance     | ricoche sur les murs et revient, 3 points à chaque passage             |
| ostensoir | à distance     | un rayon continu, de plus en plus fort sur la même cible               |
| goupillon | en cône        | repousse et « lave » les ennemis devant le moine, 2 points par coup    |
| crosse    | corps à corps  | attire et étourdit les ennemis, 2 points par coup, 4 en coup chargé    |
| férule    | en ligne       | une onde qui traverse tout, 3 points, ou un cercle qui repousse, 4,5   |
| chapelet  | moyenne portée | touche un ennemi puis rebondit sur 2 voisins, 2 points chacun          |
| cierges   | posés au sol   | 3 au maximum, chacun tire tout seul, 1 point par flamme                |
| missel    | corps à corps  | bloque tout devant le moine ; levé juste à temps, renvoie, 3 points    |

L'encensoir touche tous les ennemis à portée, une fois par tour. Ses nuages restent 2 secondes
au sol : les ennemis qui les traversent sont deux fois plus lents et perdent 1 point de vie
toutes les demi-secondes. Les boss brûlent aussi, mais ils ne sont pas ralentis.

La patène traverse les ennemis et les blesse tous, une fois par trajet entre deux murs. Au
dernier ricochet (ou après une demi-seconde de vol par ricochet permis), elle revient droit vers le moine, en passant
par-dessus les murs s'il le faut, et blesse encore ceux qu'elle croise. Tant qu'elle vole, le
moine a les mains vides : il faut la rattraper avant de la relancer.

Le rayon de l'ostensoir va jusqu'au premier ennemi ou au premier mur. Il retire 3 points de vie
par seconde, puis 6 après 0,75 seconde sur la même cible, et 9 après 2 secondes : il grossit à
chaque palier. S'il change de cible ou la perd, il repart au plus faible. Tant que le moine
brandit l'ostensoir, il marche deux fois moins vite.

Le goupillon arrose d'eau bénite tous les ennemis devant le moine, à courte distance. Il les
fait reculer et les « lave » : pendant 3 secondes, des gouttes les entourent et tous les coups,
même ceux d'une autre arme, leur font moitié plus mal. Un boss peut être lavé, mais il
est trop lourd pour être repoussé.

La crosse a deux coups. Un clic bref donne un coup en arc devant le moine : son crochet ramène
près de lui les ennemis touchés. En gardant le bouton appuyé, le moine charge un coup qui part tout
seul au bout d'une demi-seconde environ, et frappe tout autour de lui, deux fois plus fort mais
sans attirer. Les deux coups étourdissent : pendant 0,8 seconde, l'ennemi ne bouge plus et
n'attaque plus. Un boss est blessé, mais ni attiré ni étourdi.

La férule papale est lente et puissante. Un clic bref frappe le sol : une onde de lumière part vers
la visée, traverse tous les ennemis et s'arrête au premier mur ou à la première colonne. En gardant
le bouton appuyé, l'onde part en cercle : elle fait moitié plus de dégâts et repousse tout autour du
moine. Un boss est blessé, mais pas repoussé.

Le chapelet claque sur l'ennemi le plus proche devant le moine, puis rebondit de voisin en voisin, sans
jamais toucher deux fois le même. Chaque rebond prend l'ennemi le plus proche, s'il n'est pas trop
loin : l'arme est faite pour les groupes serrés. Une colonne l'arrête.

Les cierges se posent au sol, devant le moine. Chacun lance une petite flamme toutes les 0,9 seconde
sur l'ennemi le plus proche qu'il voit, pendant que le moine se déplace et esquive. Il y en a 3 au
maximum : en poser un de plus éteint le plus ancien. Un cierge s'éteint aussi au bout de 15 secondes.
Les ennemis ne peuvent pas les détruire.

Le missel protège le moine tant que le bouton est appuyé : un bouclier de lumière arrête les tirs et
les griffes qui viennent de devant, mais pas ceux des côtés ni du dos, et le moine marche moins vite.
Pendant le premier quart de seconde après l'avoir levé, le moine pare : les tirs qui touchent le
bouclier repartent vers la visée et blessent les ennemis, et ceux qui sont tout près devant lui sont
frappés et repoussés. Il faut baisser le missel avant de pouvoir parer à nouveau. Un boss
est blessé, mais pas repoussé.

### Les améliorations des armes

Chaque arme a un petit arbre de deux branches, qui s'affiche devant son socle au monastère. Une
branche a trois niveaux, à acheter dans l'ordre : 15, 30, puis 60 deniers. On peut monter les deux
branches de chaque arme, et tout ce qui est acheté est gardé pour toujours.

| Arme      | Branche         | Effet                                    | Départ | Niv. 1     | Niv. 2     | Niv. 3     |
|-----------|-----------------|------------------------------------------|--------|------------|------------|------------|
| hosties   | volée           | des lancers de 3 hosties en éventail     | aucun  | 1 sur 4    | 1 sur 3    | 1 sur 2    |
| hosties   | percée          | ennemis traversés par chaque hostie      | 0      | 1          | 2          | 3          |
| encensoir | encensoir lourd | dégâts par coup                          | 2      | 2,5        | 3          | 4          |
| encensoir | encens tenace   | durée des nuages                         | 2 s    | 2,75 s     | 3,5 s      | 4,5 s      |
| patène    | rebonds         | ricochets avant de revenir               | 3      | 4          | 5          | 6          |
| patène    | bord tranchant  | dégâts à chaque passage                  | 3      | 3,5        | 4          | 5          |
| ostensoir | embrasement     | temps avant la pleine puissance du rayon | 2 s    | 1,6 s      | 1,25 s     | 1 s        |
| ostensoir | bras solides    | vitesse du moine quand il le brandit     | 50 %   | 60 %       | 70 %       | 85 %       |
| goupillon | jet puissant    | dégâts par coup                          | 2      | 2,5        | 3          | 4          |
| goupillon | grand lavage    | dégâts en plus sur un ennemi lavé        | 50 %   | 65 %       | 80 %       | 100 %      |
| crosse    | crosse lourde   | dégâts par coup (doublés si chargé)      | 2      | 2,5        | 3          | 4          |
| crosse    | coup sonnant    | durée de l'étourdissement                | 0,8 s  | 1 s        | 1,25 s     | 1,6 s      |
| férule    | main lourde     | dégâts par coup (moitié plus si chargé)  | 3      | 3,5        | 4,25       | 5,5        |
| férule    | onde longue     | portée de l'onde en ligne, en pas        | 15     | 19         | 23         | 30         |
| chapelet  | grains lourds   | dégâts à chaque ennemi touché            | 2      | 2,5        | 3          | 4          |
| chapelet  | longue dizaine  | ennemis touchés par coup                 | 3      | 4          | 5          | 7          |
| cierges   | candélabre      | cierges allumés en même temps            | 3      | 4          | 5          | 6          |
| cierges   | flamme vive     | temps entre deux flammes d'un cierge     | 0,9 s  | 0,75 s     | 0,6 s      | 0,45 s     |
| missel    | parade large    | temps pour parer après l'avoir levé      | 0,25 s | 0,3 s      | 0,36 s     | 0,45 s     |
| missel    | verset puissant | dégâts d'un tir renvoyé ou d'une parade  | 3      | 4          | 5          | 7          |

## Vie du moine

Le moine a 6 points de vie, plus ceux de sa stat « Vie ». La barre en haut à gauche en donne le nombre exact. Un maléfice du tireur ou un coup
du fonceur au contact retire 1 point ; ensuite le moine clignote et ne peut pas être
blessé pendant 1 seconde. À 0, la run est finie : l'écran de fin propose de rentrer au
monastère. L'étage de la run suivante sera nouveau.

## La foi

Chaque ennemi vaincu laisse une flamme qui vole d'elle-même jusqu'au moine et lui donne de la
foi : de 4 pour un diablotin à 20 pour un croisé, et 50 pour un boss (voir [Ennemis](#ennemis)). L'orbe en bas à gauche
montre la réserve, qui contient 100 de foi au plus (davantage avec la Ferveur) : ce qui dépasse est perdu. La foi sert à
payer les prières. Chaque run commence sans foi.

## Les prières

Le moine emporte deux prières, choisies au monastère et affichées à droite de l'orbe de foi avec
leur touche et leur prix. L'icône est grise tant que la foi manque.

| Prière      | Prix   | Effet                                                                     |
|-------------|--------|---------------------------------------------------------------------------|
| bénédiction | 40 foi | tous les coups du moine font 50 % de dégâts en plus pendant 10 secondes   |
| protection  | 40 foi | une bulle arrête les 2 prochains coups                                    |
| exorcisme   | 50 foi | une onde de lumière retire 4 points de vie à tous les ennemis proches     |
| guérison    | 60 foi | rend 2 points de vie                                                      |

Une prière qui ne servirait à rien n'est pas récitée et ne coûte rien : se soigner en pleine
forme, exorciser sans ennemi à portée, ou relancer une prière qui agit encore.

## Les deniers

Les ennemis vaincus laissent tomber des deniers : de 1 à 3 selon
l'ennemi, 20 pour un boss (deux tas de 10). Il suffit de passer à côté pour les ramasser. La bourse est
affichée sous la barre de vie.

Les deniers ramassés sont gardés pour toujours, même si le moine tombe ; ceux qui sont restés au
sol sont alors perdus. Quand il rentre vainqueur, il emporte aussi ceux qu'il n'a pas ramassés.
Ils servent à [améliorer les armes](#les-améliorations-des-armes) au monastère.

## La sauvegarde

Le jeu garde tout seul les deniers, les améliorations achetées, l'arme, les prières emportées, les
pénitences, le grade et les stats. Une run en cours n'est pas
gardée : si on ferme le jeu au milieu, le moine se retrouve au monastère, avec les deniers qu'il
avait déjà ramassés.

La sauvegarde est un petit fichier texte, `sauvegarde.json`. Le supprimer remet la partie à zéro.

| Système | Dossier                                          |
|---------|--------------------------------------------------|
| Windows | `%APPDATA%\Washing Monastic`                     |
| macOS   | `~/Library/Application Support/Washing Monastic` |
| Linux   | `~/.local/share/Washing Monastic`                |

## Ennemis

| Ennemi        | Apparence                               | Comportement                                                                 | Vie | Foi | Deniers |
|---------------|-----------------------------------------|------------------------------------------------------------------------------|-----|-----|---------|
| fonceur       | goule grise en haillons                 | court droit sur le moine et le griffe                                        | 3   | 10  | 1       |
| tireur        | hérétique en robe rouge sombre          | garde ses distances et lance des maléfices violets                           | 2   | 15  | 2       |
| diablotin     | petit démon rouge, par trois            | court en zigzag, griffe, s'enfuit, puis revient                              | 1   | 4   | 1       |
| croisé damné  | chevalier en armure, bouclier à croix   | avance lentement ; lève son épée, puis frappe devant lui                     | 4   | 20  | 3       |
| gargouille    | bête de pierre ailée                    | ne marche pas : bondit sur l'endroit où était le moine (2 points de dégâts)  | 5   | 20  | 3       |
| fossoyeur     | grand chapeau, lanterne et pelle        | garde ses distances et déterre des goules                                    | 3   | 20  | 3       |
| feu follet    | crâne dans une flamme bleue             | flotte vers le moine, rougit, puis explose (2 points de dégâts)              | 2   | 10  | 2       |
| dame blanche  | spectre en robe pâle, cheveux noirs     | disparaît, revient dans le dos du moine et hurle                             | 3   | 20  | 3       |

Une hostie retire 1 point de vie. Quelques conseils :

- **Croisé damné** : son bouclier arrête entièrement les 2 premiers coups. Brisé, il se relève si
  tu ne le touches plus pendant 4 secondes : mieux vaut finir ce que tu as commencé.
- **Gargouille** : un cercle rouge montre où elle va tomber. En l'air, rien ne la touche ; une fois
  au sol, elle met du temps à repartir.
- **Fossoyeur** : il a 4 tombes à ouvrir, 2 goules debout à la fois. Ses goules ne rapportent ni foi
  ni deniers. Quand il n'a plus de tombe, il attaque à la pelle.
- **Feu follet** : éteint avant l'explosion, il rapporte sa récompense ; sinon, rien. Il passe
  au-dessus des obstacles.
- **Dame blanche** : elle traverse les obstacles. Tant qu'elle a disparu, aucune arme ne la touche.

Étourdir un ennemi avec la crosse interrompt l'attaque qu'il préparait. Le croisé, la gargouille, le
fossoyeur et la dame blanche ne sont jamais deux du même type dans une salle.

Un sceau rouge brille au sol là où chaque ennemi va sortir de terre. Tant qu'il en sort, il
ne bouge pas et n'attaque pas, mais tu peux déjà le toucher.

## Les boss

Un seul boss attend dans la salle du boss, avec son nom et sa barre de vie en haut de l'écran. La
graine de l'étage en choisit un parmi trois. Chacun enchaîne toujours ses attaques dans le même
ordre, pour qu'on puisse les apprendre, et s'énerve à mi-vie. Tous rapportent 50 de foi et 20 deniers.

| Boss                     | Vie | Style                                                     |
|--------------------------|-----|-----------------------------------------------------------|
| le Prieur maudit         | 40  | tire des salves et charge                                 |
| le Colosse des ossuaires | 60  | lent, frappe le sol : regarde où sont les cercles         |
| l'Abbesse aux corbeaux   | 44  | garde ses distances, disparaît et remplit l'air de plumes |

### Le Prieur maudit

Un spectre deux fois plus grand que le moine.

1. **Éventail** : une salve de maléfices verts vers toi.
2. **Cercle** : des maléfices dans toutes les directions, à esquiver entre les trous.
3. **Charge** : il blanchit et s'immobilise, puis fonce là où tu étais. Écarte-toi !

Entre deux attaques, il se rapproche lentement. À mi-vie, des flammes l'entourent, il attaque plus
vite, tire plus de maléfices et appelle deux fonceurs.

### Le Colosse des ossuaires

Un géant d'os et de pierres tombales, un brasier dans la poitrine. Il marche sur toi.

1. **Frappe** : il lève les deux poings, puis les abat. Sors du grand cercle rouge (2 points de dégâts).
2. **Pics** : il lève un poing, et des os jaillissent du sol en ligne vers toi. Fais un pas de côté.
3. **Pluie** : il hurle, et des crânes en feu tombent sur toi et tout autour. Chaque cercle en annonce un.

À mi-vie, il s'embrase : il est plus rapide, sa frappe projette des os, les pics partent sur trois
lignes et il tombe plus de crânes.

### L'Abbesse aux corbeaux

Une abbesse déchue aux ailes noires.

1. **Spirale** : ses plumes partent en tournant. Reste entre deux branches et tourne avec elles.
2. **Envol** : elle se disperse, et rien ne la touche. Un sceau brille là où elle revient, de l'autre
   côté de toi, dans un cercle de plumes.
3. **Nuée** : des corbeaux se rangent devant elle, puis fondent sur toi l'un après l'autre.
4. **Envol**, encore.

À mi-vie, des flammes violettes l'entourent : elle se repose moins, et appelle plus de plumes et plus
de corbeaux.

## L'étage

Chaque partie génère un étage de 5 à 8 salles de tailles variées, reliées par des couloirs.

- Tu commences dans une salle calme (sol clair).
- Quand tu entres dans une salle sombre, des barrières magiques ferment ses portes et des ennemis apparaissent.
- Certaines salles, un peu plus grandes, ont des obstacles en leur milieu (voir plus bas).
- Une fois tous les ennemis vaincus, la salle est **purifiée** : son sol s'éclaircit et les barrières se dissipent.
- La salle au sol rougeâtre, la plus grande et la plus éloignée, est celle du boss. Une grande porte enchaînée la scelle tant que toutes les autres salles ne sont pas purifiées, puis s'enfonce dans le sol.
- Quand toutes les salles sont purifiées, une annonce s'affiche : valider ramène au monastère.

### Obstacles

Deux salles de combat sur trois environ ont des colonnes, des rangées de bancs ou une statue en
leur milieu. Presque personne ne passe au travers : les ennemis les
contournent, sauf le feu follet, la dame blanche et la gargouille en plein bond.

| Obstacle        | Hauteur | Tirs, patène et rayon         | Goupillon        |
|-----------------|---------|-------------------------------|------------------|
| colonne, statue | haut    | arrêtés ; la patène y ricoche | arrêté           |
| banc            | bas     | passent au-dessus             | passe au-dessus  |

Derrière une colonne ou une statue, tu es à l'abri des maléfices : le tireur doit en faire le
tour pour te revoir. L'encensoir, son encens et l'exorcisme atteignent les ennemis même de
l'autre côté d'un obstacle, et la patène passe par-dessus quand elle revient.

### Minicarte

En haut à droite, la minicarte se révèle **salle par salle** :

- une salle où tu es entré est dessinée en entier : grise si elle est encore souillée, claire avec une croix une fois purifiée, rouge pour le boss ;
- ses voisines apparaissent en sombre avec un « ? » (la salle du boss se devine à son crâne et à sa teinte rouge sombre) ;
- le reste de l'étage reste caché ;
- ta salle est encadrée en doré, et la tête du moine, c'est toi.

### Graine

La graine de l'étage est affichée en haut à gauche. Même graine = même étage, mêmes ennemis.
Les ennemis ajoutés par la pénitence « légion » viennent en plus, toujours aux mêmes endroits.
Pour rejouer (ou partager) un étage :

```sh
cargo run -- 123456
```

## Les sprites

Les images sont dans `assets/sprites/`, un dossier par sujet. Chaque animation est une
planche PNG (ses images côte à côte), et un fichier JSON par dossier donne la taille et la
durée de chaque image. Pour retoucher un dessin, modifie le PNG sans changer sa taille :
aucun code à toucher. Le module `src/sprites/` charge et joue ces planches.

`cargo run` trouve ces images tout seul. Pour donner le jeu à quelqu'un, copie le dossier
`assets/` à côté de l'exécutable.

## Les textes

Les textes du jeu s'écrivent avec leurs accents. La police, Fira Mono, est dans `assets/fonts/`
avec sa licence (SIL Open Font License) ; `src/font.rs` la met à la place de celle de Bevy, qui
n'a que les caractères anglais. Elle est incluse dans l'exécutable.

## Avant de proposer une modification

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Tout passe par une pull request : voir [CONTRIBUTING.md](CONTRIBUTING.md).
