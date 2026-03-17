use std::f32::consts::PI;
use pixels::Pixels;
use crate::oovm;
use crate::rasterizer::{line, rasterize, rasterize_triangle};
use crate::ui::Gui;

use oovm::{Vec4, Vec3, Vec2, Mat4};

pub struct Scene {
    vertex_buffer: Vec<Vec3>,
    color_buffer: Vec<Vec4>,
    index_buffer: Vec<(u32, u32, u32)>,
}

impl Scene {
    pub fn cube() -> Self {
        let vertex_buffer = vec![
            // Front face
            Vec3::new(-0.5, -0.5, 0.5),
            Vec3::new(0.5, -0.5, 0.5),
            Vec3::new(0.5, 0.5, 0.5),
            Vec3::new(-0.5, 0.5, 0.5),
            // Back face
            Vec3::new(-0.5, -0.5, -0.5),
            Vec3::new(0.5, -0.5, -0.5),
            Vec3::new(0.5, 0.5, -0.5),
            Vec3::new(-0.5, 0.5, -0.5),
        ];

        let color_buffer = vec![
            Vec4::new(1.0, 0.0, 0.0, 1.0), // Red
            Vec4::new(0.0, 1.0, 0.0, 1.0), // Green
            Vec4::new(0.0, 0.0, 1.0, 1.0), // Blue
            Vec4::new(1.0, 1.0, 0.0, 1.0), // Yellow
            Vec4::new(1.0, 0.0, 1.0, 1.0), // Magenta
            Vec4::new(0.0, 1.0, 1.0, 1.0), // Cyan
            Vec4::new(1.0, 1.0, 1.0, 1.0), // White
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
        ];

        let index_buffer = vec![
            // Front face
            (0, 1, 2), (0, 2, 3),
            // Right face
            (1, 5, 6), (1, 6, 2),
            // Back face
            (5, 4, 7), (5, 7, 6),
            // Left face
            (4, 0, 3), (4, 3, 7),
            // Top face
            (4, 5, 1), (4, 1, 0),
            // Bottom face
            (3, 2, 6), (3, 6, 7),
        ];

        Self {
            vertex_buffer,
            color_buffer,
            index_buffer,
        }
    }
}



pub struct Camera {
    //
    position: Vec3,
    viewing_direction: Vec3,
    up_direction: Vec3,
    right_direction: Vec3,
    //
    fovy: f32,
    pub(crate) aspect: f32,
    near: f32,
    far: f32,
    top: f32,
    bottom: f32,
    left: f32,
    right: f32,
}


impl Camera {
    pub fn new(
        position: Vec3, viewing_direction: Vec3, up_direction: Vec3,
        fovy: f32, aspect: f32, near: f32, far: f32
    ) -> Self {

        let top = near * (fovy / 2.0).tan();
        let bottom = -top;
        let right = top * aspect;
        let left = -right;
        let right_direction = viewing_direction.cross(up_direction).norm();

        Self {
            position,
            viewing_direction,
            up_direction,
            right_direction,
            fovy,
            aspect,
            near,
            far,
            top,
            bottom,
            left,
            right,
        }
    }



    pub fn draw(&self, scene: &Scene, gui: &Gui, pixels: &mut Pixels) {
        let view_proj = self.frustum() * self.camera_space();

        let normalized_device_pixels = scene.vertex_buffer.iter().map(|vertex| {
            let point = Vec4::new(vertex.x, vertex.y, vertex.z, 1.0);
            let transformed = Mat4::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), gui.alpha) * point;
            let mut projected = view_proj * transformed;

            // Perspective division
            if projected.w != 0.0 {
                projected.x /= projected.w;
                projected.y /= projected.w;
                projected.z /= projected.w;
            }

            projected
        }).collect::<Vec<_>>();

        // send to rasterizer;
        rasterize_triangle(pixels, normalized_device_pixels, scene.index_buffer.clone(), scene.color_buffer.clone());
    }



    fn frustum(&self) -> Mat4 {

        let top = self.near * (self.fovy / 2.0).tan();
        let bottom = -top;
        let right = top * self.aspect;
        let left = -right;

        let n = self.near;
        let f = self.far;
        let r = right;
        let l = left;
        let t = top;
        let b = bottom;

        Mat4::new([
            [(2.0 * n) / (r - l), 0.0, (r + l) / (r - l) , 0.0],
            [0.0, (2.0 * n) / (t - b), (t + b) / (t - b) , 0.0],
            [0.0, 0.0, (-f - n) / (f - n), -(2.0 * f * n) / (f - n)],
            [0.0, 0.0, -1.0, 0.0],
        ])
    }

    pub fn camera_space(&self) -> Mat4 {
        let forward = self.viewing_direction.norm();
        let z_axis = forward * -1.0; // Backwards
        let x_axis = self.up_direction.cross(z_axis).norm(); // Right
        let y_axis = z_axis.cross(x_axis).norm(); // Up

        Mat4::new([
            [x_axis.x, x_axis.y, x_axis.z, -x_axis.dot(self.position)],
            [y_axis.x, y_axis.y, y_axis.z, -y_axis.dot(self.position)],
            [z_axis.x, z_axis.y, z_axis.z, -z_axis.dot(self.position)],
            [0.0, 0.0, 0.0, 1.0]
        ])
    }


}

impl Default for Camera {
    fn default() -> Self {
        Camera::new(
            Vec3::new(0.0, 3.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            PI / 2.0, 640.0 / 480.0, 0.1, 100.0)
    }
}
