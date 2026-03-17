use std::f32::consts::PI;
use pixels::Pixels;
use crate::math::{matrix, vector};
use crate::math::matrix::Mat4;
use crate::math::transformation::{rotation_x, rotation_y, rotation_z};
use crate::math::vector::Vec4;
use crate::rasterizer::line;
use crate::ui::Gui;

pub struct Scene {
    vertex_buffer: Vec<Vec4>,
    index_buffer: Vec<(u32, u32, u32)>,
}

impl Scene {
    pub fn cube() -> Self {
        let vertex_buffer = vec![
            // Front face
            Vec4::new(-0.5, -0.5, 0.5, 1.0),
            Vec4::new(0.5, -0.5, 0.5, 1.0),
            Vec4::new(0.5, 0.5, 0.5, 1.0),
            Vec4::new(-0.5, 0.5, 0.5, 1.0),
            // Back face
            Vec4::new(-0.5, -0.5, -0.5, 1.0),
            Vec4::new(0.5, -0.5, -0.5, 1.0),
            Vec4::new(0.5, 0.5, -0.5, 1.0),
            Vec4::new(-0.5, 0.5, -0.5, 1.0),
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
            index_buffer,
        }
    }
}



pub struct Camera {
    //
    position: Vec4,
    viewing_direction: Vec4,
    up_direction: Vec4,
    right_direction: Vec4,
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
        position: Vec4, viewing_direction: Vec4, up_direction: Vec4,
        fovy: f32, aspect: f32, near: f32, far: f32
    ) -> Self {

        let top = near * (fovy / 2.0).tan();
        let bottom = -top;
        let right = top * aspect;
        let left = -right;
        let right_direction = viewing_direction.cross(&up_direction).normalize();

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


    pub fn frustum(&self) -> Mat4 {

        let n = self.near;
        let f = self.far;
        let r = self.right;
        let l = self.left;
        let t = self.top;
        let b = self.bottom;

        Mat4::new([
            [(2.0 * n) / (r - l), 0.0, (r + l) / (r - l) , 0.0],
            [0.0, (2.0 * n) / (t - b), (t + b) / (t - b) , 0.0],
            [0.0, 0.0, (-f - n) / (f - n), -(2.0 * f * n) / (f - n)],
            [0.0, 0.0, -1.0, 0.0],
        ])
    }

    pub fn camera_space(&self) -> Mat4 {
        let forward = self.viewing_direction.normalize();
        let z_axis = forward.scalar(&-1.0); // Backwards
        let x_axis = self.up_direction.cross(&z_axis).normalize(); // Right
        let y_axis = z_axis.cross(&x_axis).normalize(); // Up

        Mat4::new([
            [x_axis.x, x_axis.y, x_axis.z, -x_axis.dot(&self.position)],
            [y_axis.x, y_axis.y, y_axis.z, -y_axis.dot(&self.position)],
            [z_axis.x, z_axis.y, z_axis.z, -z_axis.dot(&self.position)],
            [0.0, 0.0, 0.0, 1.0]
        ])
    }

    pub fn ndc_to_pixel(point: &Vec4, width: u32, height: u32) -> (i32, i32) {

        let x = (point.x + 1.0) / 2.0 * (width as f32);
        let y = (1.0 - point.y) / 2.0 * (height as f32);

        (x as i32,y as i32)
    }


    pub fn render(&self, scene: &Scene, pixels: &mut Pixels, gui: &Gui) {
        let width = pixels.texture().width();
        let height = pixels.texture().height();

        let transformed: Vec<Vec4> = scene.vertex_buffer.iter().map(|vertex| {
            let world_transformation_matrix = rotation_x(gui.alpha) * rotation_y(gui.beta) * rotation_z(gui.gamma);

            let transformed = world_transformation_matrix * *vertex;

            let c_space = self.camera_space().vector_multiplication(&transformed);
            let mut clip_space = self.frustum().vector_multiplication(&c_space);

            if clip_space.w != 0.0 {
                clip_space.x /= clip_space.w;
                clip_space.y /= clip_space.w;
                clip_space.z /= clip_space.w;
                clip_space.w /= clip_space.w;
            }

            clip_space
        }).collect();

        for triangle in scene.index_buffer.iter() {
            let a = transformed.get(triangle.0 as usize).unwrap();
            let b = transformed.get(triangle.1 as usize).unwrap();
            let c = transformed.get(triangle.2 as usize).unwrap();


            let a_coord = Self::ndc_to_pixel(a, width, height);
            let b_coord = Self::ndc_to_pixel(b, width, height);
            let c_coord = Self::ndc_to_pixel(c, width, height);

            line(pixels, a_coord.0, a_coord.1, b_coord.0, b_coord.1);
            line(pixels, b_coord.0, b_coord.1, c_coord.0, c_coord.1);
            line(pixels, c_coord.0, c_coord.1, a_coord.0, a_coord.1);
        }
    }

}

impl Default for Camera {
    fn default() -> Self {
        Camera::new(
            Vec4::new(0.0, 3.0, 0.0, 0.0),
            Vec4::new(0.0, -1.0, 0.0, 0.0),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            PI / 2.0, 640.0 / 480.0, 0.1, 100.0)
    }
}
