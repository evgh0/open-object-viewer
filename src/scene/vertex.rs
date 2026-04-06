use crate::oovm::{Vec2, Vec3, Vec4};

pub struct Vertex {
    pub position: Vec4,
    pub normal: Vec4,
    pub uv: Vec2,
}

impl Vertex {
    pub fn new(position: Vec3, normal: Vec3, uv: Vec2) -> Self {
        Self {
            position: Vec4::new(position.x, position.y, position.z, 1.0),
            normal: Vec4::new(normal.x, normal.y, normal.z, 0.0),
            uv,
        }
    }
}