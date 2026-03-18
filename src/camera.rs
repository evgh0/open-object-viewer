use crate::oovm;
use crate::rasterizer::Rasterizer;
use crate::ui::Gui;
use crate::scene::Scene;
use pixels::Pixels;
use std::f32::consts::PI;

use oovm::{Mat4, Vec3, Vec4};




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


    pub fn clear(&self, pixels: &mut Pixels) {
        let frame = pixels.frame_mut();
        // Clear the frame
        for pixel in frame.chunks_exact_mut(4) {
            pixel[0] = 0;
            pixel[1] = 29;
            pixel[2] = 61;
            pixel[3] = 255;
        }
    }

    pub fn draw(&self, scene: &Scene, gui: &Gui, pixels: &mut Pixels, rasterizer: &mut Rasterizer) {
        let view_proj = self.frustum() * self.camera_space();

        for mesh in &scene.meshes {

            let normalized_device_pixels = mesh.vertex_buffer.iter().map(|vertex| {
                let point = Vec4::new(vertex.x, vertex.y, vertex.z, 1.0);

                let translation = Mat4::translate(mesh.position);

                let rx = Mat4::rotate(Vec3::new(1.0, 0.0, 0.0), mesh.rotation.x);
                let ry = Mat4::rotate(Vec3::new(0.0, 1.0, 0.0), mesh.rotation.y);
                let rz = Mat4::rotate(Vec3::new(0.0, 0.0, 1.0), mesh.rotation.z);

                let scale = Mat4::scale(mesh.scale);

                let world = translation * rz * ry * rx * scale;

                let transformed = world * point;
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
            rasterizer.rasterize(pixels, normalized_device_pixels, mesh.index_buffer.clone(), mesh.color_buffer.clone());
        }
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
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            PI / 3.0, 640.0 / 480.0, 0.1, 100.0)
    }
}
