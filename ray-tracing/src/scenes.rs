use std::rc::Rc;

use crate::camera::Camera;
use crate::color::Color;
use crate::common;
use crate::cube::Cube;
use crate::cylinder::Cylinder;
use crate::hittable_list::HittableList;
use crate::material::{Dielectric, DiffuseLight, Lambertian, Metal};
use crate::plane::Plane;
use crate::sphere::Sphere;
use crate::vec3::{Point3, Vec3};

// Les noms des différentes scènes possibles à simuler.
pub const SCENE_NAMES: [&str; 5] = ["sphere", "plane_cube", "all", "all_alt", "random"];

// Position et taille de la lampe, pour pouvoir la viser depuis les surfaces mates.
pub struct Light {
    pub center: Point3,
    pub radius: f64,
}

// Regroupe tout ce qu'il faut pour réaliser un rendu.
pub struct Scene {
    pub world: HittableList, // La liste de tous les objets sur lesquels la lumière peut s'arrêter ou rebondir.
    pub camera: CameraSetup, // La position de notre point de vision.
    pub ambient: f64, // Luminosité du ciel : 0.0 = nuit noire, 1.0 = plein jour
    pub light: Option<Light>, // La lampe, "None" si elle n'y est pas.
}

// Réglages de la caméra d'une scène. Ils sont gardés tels quels (et non une Camera déjà construite)
// pour que les options --lookfrom, --lookat et --fov puissent en remplacer un seul.
pub struct CameraSetup {
    pub lookfrom: Point3, // Position de la caméra.
    pub lookat: Point3, // Point visé, au centre de l'image.
    pub vfov: f64, // Champ de vision vertical, en degrés. Plus petit = zoom.
    pub aperture: f64, // Ouverture de la lentille : 0.0 = image entièrement nette.
    pub focus_dist: f64, // Distance à laquelle l'image est nette (utile seulement si aperture > 0).
}

impl CameraSetup {
    // Construit la caméra, avec "y" comme direction du haut.
    pub fn build(&self, aspect_ratio: f64) -> Camera {
        let vup = Vec3::new(0.0, 1.0, 0.0);
        Camera::new(self.lookfrom, self.lookat, vup, self.vfov, aspect_ratio, self.aperture, self.focus_dist)
    }
}

// La fonction utilise match, pour trouver la scène qui correspond, depuis l'information de la commande dans le terminal.
// Qui est amenée jusqu'ici.
pub fn by_name(name: &str) -> Option<Scene> {
    match name {
        "sphere" => Some(sphere()),
        "plane_cube" => Some(plane_cube()),
        "all" => Some(all()),
        "all_alt" => Some(all_alt()),
        "random" => Some(random()),
        _ => None,
    }
}

// Caméra nette placée en "lookfrom" et visant "lookat". "vfov" règle le zoom.
fn camera(lookfrom: Point3, lookat: Point3, vfov: f64) -> CameraSetup {
    CameraSetup { lookfrom, lookat, vfov, aperture: 0.0, focus_dist: 1.0 }
}

// Ceci ajoute le sol, le plan infini, avec un matériau gris mat.
fn add_ground(world: &mut HittableList) {
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));
}

// Mets en place la sphère de lumière avec le matériaux qui diffuse la lumière "DiffuseLight".
fn add_light(world: &mut HittableList, position: Point3, intensity: f64) -> Light {
    let light = Light {
        center: position,
        radius: 6.0,
    };
    let light_material = Rc::new(DiffuseLight::new(Color::new(intensity, intensity, intensity)));
    world.add(Box::new(Sphere::new(light.center, light.radius, light_material)));
    light
}

// Scène 1 : une sphère.
fn sphere() -> Scene {
    let mut world = HittableList::new();
    add_ground(&mut world);

    let sphere_material = Rc::new(Lambertian::new(Color::new(0.8, 0.2, 0.2)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    let light = add_light(&mut world, Point3::new(-6.0, 10.0, 5.0), 2.5);

    Scene {
        world,
        camera: camera(
            Point3::new(0.0, 2.5, 7.0),
            Point3::new(0.0, 0.8, 0.0),
            35.0,
        ),
        ambient: 0.3,
        light: Some(light),
    }
}

// Scène 2 : un cube.
fn plane_cube() -> Scene {
    let mut world = HittableList::new();
    add_ground(&mut world);

    let cube_material = Rc::new(Lambertian::new(Color::new(0.2, 0.4, 0.8)));
    world.add(Box::new(Cube::from_center(
        Point3::new(0.0, 0.75, 0.0),
        1.5,
        cube_material,
    )));

    let light = add_light(&mut world, Point3::new(-6.0, 10.0, 5.0), 0.75);

    Scene {
        world,
        camera: camera(
            Point3::new(3.5, 3.0, 6.0),
            Point3::new(0.0, 0.6, 0.0),
            35.0,
        ),
        ambient: 0.1,
        light: Some(light),
    }
}

// Objets des scènes 3 et 4 : un cube, une sphère, un cylindre et un plan.
fn all_objects() -> (HittableList, Light) {
    let mut world = HittableList::new();
    add_ground(&mut world);

    let cube_material = Rc::new(Lambertian::new(Color::new(0.2, 0.4, 0.8)));
    world.add(Box::new(Cube::from_center(
        Point3::new(-2.5, 0.75, 0.0),
        1.5,
        cube_material,
    )));

    let sphere_material = Rc::new(Metal::new(Color::new(0.8, 0.8, 0.8), 0.05));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.2, 0.7, 0.3)));
    world.add(Box::new(Cylinder::new(
        Point3::new(2.5, 0.0, 0.0),
        0.7,
        1.8,
        cylinder_material,
    )));

    let light = add_light(&mut world, Point3::new(-6.0, 10.0, 5.0), 2.5);

    (world, light)
}

// Scène 3 : tous les objets, vus de face.
fn all() -> Scene {
    let (world, light) = all_objects();
    Scene {
        world,
        camera: camera(
            Point3::new(0.0, 3.0, 9.0),
            Point3::new(0.0, 0.8, 0.0),
            35.0,
        ),
        ambient: 0.3,
        light: Some(light),
    }
}

// Scène 4 : la scène 3 vue depuis une autre position.
fn all_alt() -> Scene {
    let (world, light) = all_objects();
    Scene {
        world,
        camera: camera(
            Point3::new(7.0, 5.0, 6.0),
            Point3::new(0.0, 0.8, 0.0),
            35.0,
        ),
        ambient: 0.3,
        light: Some(light),
    }
}

// Environs 480 petites sphères aléatoires et 3 grosses sphères.
fn random() -> Scene {
    let mut world = HittableList::new();

    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = common::random_double();
            let center = Point3::new(
                a as f64 + 0.9 * common::random_double(),
                0.2,
                b as f64 + 0.9 * common::random_double(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 { // 80 % de chance que la matière soit mate.
                    // Diffuse
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Rc::new(Lambertian::new(albedo));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else if choose_mat < 0.95 { // 15 % de chance que la matière soit métallique.
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = common::random_double_range(0.0, 0.5);
                    let sphere_material = Rc::new(Metal::new(albedo, fuzz));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else { // 5 % de chances que la matière soit de verre.
                    // Glass
                    let sphere_material = Rc::new(Dielectric::new(1.5));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                }
            }
        }
    }

    let material1 = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));

    let material2 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));

    let material3 = Rc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0));
    world.add(Box::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        material3,
    )));

    let lookfrom = Point3::new(13.0, 2.0, 3.0);
    let lookat = Point3::new(0.0, 0.0, 0.0);
    let dist_to_focus = 10.0;
    let aperture = 0.1;

    Scene {
        world,
        camera: CameraSetup {
            lookfrom,
            lookat,
            vfov: 20.0,
            aperture,
            focus_dist: dist_to_focus,
        },
        ambient: 1.0, // Éclairage par le ciel.
        light: None, // Notre point de vue n'est pas la source de lumière.
    }
}
