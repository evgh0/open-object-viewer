use crate::oovm::{Vec3, Vec4};

#[derive(Clone)]
pub(crate) struct Material {
    pub color: Vec3,
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
}

impl Material {
    pub fn plastic_green() -> Self {
        Self {
            color: Vec3::new(0.0, 1.0, 0.0),
            diffuse: Vec3::new(0.1, 0.8, 0.1),
            specular: Vec3::new(0.5, 0.5, 0.5),
            shininess: 128.0,
        }
    }

    pub fn plastic_grey() -> Self {
        Self {
            color: Vec3::new(1.0, 1.0, 1.0),
            diffuse: Vec3::new(0.0, 0.0, 0.0),
            specular: Vec3::new(0.5, 0.5, 0.5),
            shininess: 128.0,
        }
    }

    pub fn plastic_red() -> Self {
        Self {
            color: Vec3::new(1.0, 0.0, 0.0),
            diffuse: Vec3::new(0.8, 0.1, 0.1),
            specular: Vec3::new(0.5, 0.5, 0.5),
            shininess: 32.0,
        }
    }

    pub fn plastic_blue() -> Self {
        Self {
            color: Vec3::new(0.0, 0.0, 1.0),
            diffuse: Vec3::new(0.1, 0.1, 0.8),
            specular: Vec3::new(0.5, 0.5, 0.5),
            shininess: 32.0,
        }
    }

    pub fn plastic_white() -> Self {
        Self {
            color: Vec3::new(1.0, 1.0, 1.0),
            diffuse: Vec3::new(0.9, 0.9, 0.9),
            specular: Vec3::new(0.5, 0.5, 0.5),
            shininess: 32.0,
        }
    }

    pub fn metallic_steel() -> Self {
        Self {
            color: Vec3::new(0.8, 0.8, 0.8),
            diffuse: Vec3::new(0.2, 0.2, 0.2),
            specular: Vec3::new(0.9, 0.9, 0.9),
            shininess: 128.0,
        }
    }

    pub fn rubber_black() -> Self {
        Self {
            color: Vec3::new(0.0, 0.0, 0.0),
            diffuse: Vec3::new(0.2, 0.2, 0.2),
            specular: Vec3::new(0.1, 0.1, 0.1),
            shininess: 8.0,
        }
    }
}

impl Default for Material {
    fn default() -> Self {
        Self::plastic_white()
    }
}
