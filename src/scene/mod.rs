use crate::material::Material;
use crate::scene::mesh::Mesh;
use crate::scene_old::{LightSource, Settings};
use crate::texture::{CubeMap, Texture};

pub mod vertex;
pub mod triangle;
pub mod mesh;


pub struct Scene {
    pub meshes: Vec<Mesh>,
    pub sun: LightSource,
    pub settings: Settings,
    pub skybox: Option<CubeMap>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
}

impl Scene {
    pub(crate) fn new(meshes: Vec<Mesh>, sun: LightSource) -> Self {
        Self {
            meshes,
            sun,
            settings: Settings::default(),
            skybox: Some(CubeMap::stormy_days()),
            materials: vec![Material::plastic_green(), Material::plastic_blue(), Material::plastic_red(), Material::plastic_white(), Material::metallic_steel(), Material::rubber_black(), Material::plastic_grey()],
            textures: vec![Texture::checker_board()]
        }
    }
}