use crate::oovm::{Mat4, Vec2, Vec4};

#[derive(Clone, Copy)]
pub struct VertexOut {
    pub clip_position: Vec4,
    pub uv: Vec2,
    pub normal: Vec4,
}

pub struct VertexIn<'a> {
    pub local_position: &'a Vec4,
    pub normal: &'a Vec4,
    pub uv: &'a Vec2,
}

pub struct Globals {
    pub view_matrix: Mat4,
    pub projection_matrix: Mat4,
    pub camera_position: Vec4,
}


pub fn pseudo_shader(vertex_in: VertexIn, globals: &Globals) -> VertexOut {
    let clip_position = globals.projection_matrix * globals.view_matrix * *vertex_in.local_position;
    VertexOut {
        clip_position,
        uv: *vertex_in.uv,
        normal: *vertex_in.normal,
    }
}