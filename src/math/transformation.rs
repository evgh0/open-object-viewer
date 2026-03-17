use crate::math::matrix::Mat4;

pub fn rotation_x(angle: f32) -> Mat4 {
    Mat4::new([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, angle.cos(), -angle.sin(), 0.0],
        [0.0, angle.sin(), angle.cos(), 0.0],
        [0.0, 0.0, 0.0, 1.0]
    ])
}

pub fn rotation_y(angle: f32) -> Mat4 {
    Mat4::new([
        [angle.cos(), 0.0, angle.sin(), 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [-angle.sin(), 0.0, angle.cos(), 0.0],
        [0.0, 0.0, 0.0, 1.0]
    ])
}

pub fn rotation_z(angle: f32) -> Mat4 {
    Mat4::new([
        [angle.cos(), -angle.sin(), 0.0, 0.0],
        [angle.sin(), angle.cos(), 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0]
    ])
}