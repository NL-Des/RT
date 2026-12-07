# RT
- Sujet github de l'exercice : https://github.com/01-edu/public/tree/master/subjects/rt
- Guide pour créer le moteur en rust : https://the-ray-tracing-road-to-rust.vercel.app/
- Extension VSCode pour lire les images directements dans VSCode : https://marketplace.visualstudio.com/items?itemName=ngtystr.ppm-pgm-viewer-for-vscode

## Fonctionnalités

- Génération de quatre objets : sphère, cube, plan et cylindre, chacun placé où l'on veut dans la scène.
- Une caméra libre : position, point visé et angle de champ réglables, depuis la ligne de commande ou le code.
- Une lumière réglable : une lampe (sphère lumineuse) et la luminosité du ciel. Depuis le code.
- Des ombres, calculées par les rebonds des rayons (path tracing).
- Trois matières : mate (`Lambertian`), métal réfléchissant (`Metal`) et verre réfractant (`Dielectric`).
- Sortie au format PPM (`P3`), résolution choisie sur la ligne de commande.

## Lancer le programme

Prérequis : [Rust et Cargo](https://www.rust-lang.org/tools/install).

### Construire la commande

Une commande se lit en trois morceaux :

```
cargo run --release  --  --scene all --width 400  >  ../images/image.ppm
└─── 1. lancer ───┘  └┘  └──── 2. options ─────┘     └── 3. fichier ──┘
                 séparateur
```

1. `cargo run --release` compile puis lance le programme. Le mode `--release` est indispensable : sans lui, le rendu est beaucoup plus lent.
2. `--` sépare les options de Cargo des options du programme. Tout ce qui suit est destiné au ray tracer. Les options sont toutes facultatives et peuvent être données dans n'importe quel ordre.
3. `> ../images/image.ppm` enregistre l'image dans un fichier. Le programme écrit l'image sur la sortie standard. Sans cette redirection, l'image s'afficherait sous forme de texte dans le terminal.

La commande se lance depuis le dossier `ray-tracing` :

```bash
cd ray-tracing
cargo run --release > ../images/image.ppm
```

La même commande avec toutes les options. Le `\` en fin de ligne permet de couper une longue commande sur plusieurs lignes :

```bash
cargo run --release -- \
    --scene all \
    --width 400 \
    --samples 100 \
    --lookfrom 4,3,8 \
    --lookat 0,0.8,0 \
    --fov 30 \
    > ../images/image.ppm
```

Cette commande rend la scène `all` en 400x300 avec 100 rayons par pixel. La caméra est placée en `(4, 3, 8)`, vise le point `(0, 0.8, 0)` et a un champ de vision de 30°.

Sans option, le programme rend la scène `all` en 800x600 avec 200 rayons par pixel. Pendant le calcul, le terminal affiche le nombre de lignes restantes (`Scanlines remaining`).

### Options

| Option | Valeur attendue | Rôle | Défaut |
|---|---|---|---|
| `--scene` | un nom | Scène à rendre : `sphere`, `plane_cube`, `all`, `all_alt` ou `random` | `all` |
| `--width` | un entier > 1 | Largeur de l'image en pixels. La hauteur suit au format 4/3. | `800` (800x600) |
| `--samples` | un entier > 0 | Rayons par pixel : plus il y en a, moins l'image a de grain, mais plus le rendu est long. | `200` |
| `--lookfrom` | `x,y,z` | Position de la caméra | celle de la scène |
| `--lookat` | `x,y,z` | Point visé, au centre de l'image | celui de la scène |
| `--fov` | degrés, entre 0 et 180 | Champ de vision vertical : plus petit = zoom, plus grand = vue large | celui de la scène |
| `--help`, `-h` | | Affiche l'aide | |

Pour écrire une valeur :
- Un point `x,y,z` s'écrit avec trois nombres séparés par des virgules, sans espace : `--lookfrom 5,3,8`. Les décimales utilisent le point : `--lookat 0,0.8,0`.
- Le repère est le suivant : `x` vers la droite, `y` vers le haut, `z` vers le spectateur. Le sol est en `y = 0`.
- Pour la caméra, une option non donnée garde la valeur de la scène. Par exemple, `--lookfrom` seul déplace la caméra, mais elle continue de viser le même point.
- `--lookfrom` et `--lookat` doivent être deux points différents.
- Une valeur invalide arrête le programme avec un message d'erreur et l'aide.

Caméra par défaut de chaque scène, pour avoir un point de départ :

| Scène | `--lookfrom` | `--lookat` | `--fov` |
|---|---|---|---|
| `sphere` | `0,2.5,7` | `0,0.8,0` | `35` |
| `plane_cube` | `3.5,3,6` | `0,0.6,0` | `35` |
| `all` | `0,3,9` | `0,0.8,0` | `35` |
| `all_alt` | `7,5,6` | `0,0.8,0` | `35` |
| `random` | `13,2,3` | `0,0,0` | `20` |

### Exemples

```bash
# Aperçu rapide : petite image, peu de rayons
cargo run --release -- --scene all --width 240 --samples 50 > ../images/apercu.ppm

# Rendu final de qualité (plus long)
cargo run --release -- --scene random --width 800 --samples 200 > ../images/random.ppm

# Déplacer la caméra vers la droite et plus haut
cargo run --release -- --scene sphere --lookfrom 5,4,7 > ../images/sphere_droite.ppm

# Zoomer sur le centre de la scène
cargo run --release -- --scene all --fov 15 > ../images/zoom.ppm

# Viser un autre point : ici le cube, à gauche
cargo run --release -- --scene all --lookat -2.5,0.75,0 > ../images/cube.ppm
```

Conseil : régler la caméra avec `--width 240 --samples 20`, qui donne un rendu en quelques secondes. Monter la qualité seulement à la fin.

## Créer une scène

Les scènes sont décrites dans [ray-tracing/src/scenes.rs](ray-tracing/src/scenes.rs). Une scène regroupe un monde (la liste des objets), une caméra et la luminosité du ciel :

```rust
Scene {
    world,              // HittableList : les objets et la lampe
    camera,             // point de vue
    ambient: 0.3,       // luminosité du ciel
    light: Some(light), // la lampe renvoyée par add_light, ou None sans lampe
}
```

Pour ajouter une scène, écrire une fonction qui renvoie un `Scene`, puis l'ajouter dans `by_name` et dans `SCENE_NAMES`. Elle devient alors disponible avec `--scene`.

Le repère : `x` vers la droite, `y` vers le haut, `z` vers la caméra. Le sol des scènes fournies est en `y = 0`.

### Créer les objets

Chaque objet reçoit une matière, par exemple une couleur mate (rouge, vert, bleu entre 0 et 1) :

```rust
let mut world = HittableList::new();
let red = Rc::new(Lambertian::new(Color::new(0.8, 0.2, 0.2)));
```

Sphère : centre, rayon.

```rust
world.add(Box::new(Sphere::new(Point3::new(1.0, 1.0, 1.0), 1.0, red.clone())));
```

Cube : centre et longueur du côté. `Cube::new(min, max, matière)` donne une boîte quelconque à partir de deux coins opposés. Le cube reste aligné sur les axes.

```rust
world.add(Box::new(Cube::from_center(Point3::new(-2.5, 0.75, 0.0), 1.5, red.clone())));
```

Plan : un point du plan et sa normale (ici un sol horizontal).

```rust
world.add(Box::new(Plane::new(
    Point3::new(0.0, 0.0, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    red.clone(),
)));
```

Cylindre : centre de la base, rayon, hauteur. Son axe est vertical.

```rust
world.add(Box::new(Cylinder::new(Point3::new(2.5, 0.0, 0.0), 0.7, 1.8, red.clone())));
```

Pour déplacer un objet, changer son `Point3`.

Autres matières :

```rust
let metal = Rc::new(Metal::new(Color::new(0.8, 0.8, 0.8), 0.05)); // couleur, flou du reflet (0 = miroir)
let glass = Rc::new(Dielectric::new(1.5));                        // indice de réfraction
```

### Changer la luminosité

Deux réglages, tous deux dans la scène :

1. L'intensité de la lampe, dernier argument de `add_light`. La lampe est une sphère lumineuse ; c'est elle qui projette les ombres.

```rust
let light = add_light(&mut world, Point3::new(-6.0, 10.0, 5.0), 2.5); // position, intensité
```

2. La luminosité du ciel, champ `ambient` du `Scene` : `0.0` pour une nuit noire, `1.0` pour le plein jour. Plus elle est haute, plus les ombres sont claires.

La scène `sphere` utilise une lampe à `2.5` et un ciel à `0.3` ; la scène `plane_cube`, plus sombre, une lampe à `0.75` et un ciel à `0.1`.

### Déplacer la caméra

Pour un essai, utiliser les options `--lookfrom`, `--lookat` et `--fov` (voir [Options](#options)). Pour changer la caméra par défaut d'une scène, modifier son appel à `camera` dans `scenes.rs` :

```rust
camera(
    Point3::new(0.0, 3.0, 9.0), // lookfrom : position de la caméra
    Point3::new(0.0, 0.8, 0.0), // lookat : point visé
    35.0,                       // angle de champ vertical en degrés (plus petit = zoom)
)
```

Les scènes `all` et `all_alt` ont les mêmes objets. Elles ne diffèrent que par `lookfrom` : `(0, 3, 9)` pour l'une, `(7, 5, 6)` pour l'autre.

Pour un flou de profondeur de champ, remplir directement un `CameraSetup` avec une `aperture` supérieure à 0 (taille du flou) et une `focus_dist` (distance de netteté) : voir la scène `random`.
