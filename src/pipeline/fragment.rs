use crate::oovm::{Vec2, Vec3, Vec4};

pub struct FragmentIn<'a> {
    pub position: &'a Vec4,
    pub normal: &'a Vec4,
    pub uv: &'a Vec2,
}

pub struct Globals {

}

pub type FragmentOut = Vec4;

pub fn pseudo_shader(fragment_in: FragmentIn, globals: &Globals) -> FragmentOut {
    Vec4::new(1.0, 1.0, 1.0, 1.0) * (fragment_in.normal.dot(Vec4::new(1.0, 0.0, 0.0, 0.0)))
}