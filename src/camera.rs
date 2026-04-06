use crate::oovm;
use std::f32::consts::PI;

use oovm::{Mat4, Vec3, Vec4};

pub struct Camera {
    pub(crate) position: Vec4,
    pub(crate) target: Vec3,
    pub(crate) up: Vec3,
    //
    pub(crate) fovy: f32,
    pub(crate) aspect: f32,
    near: f32,
    far: f32,
}



impl Camera {
    pub fn new(
        position: Vec3, target: Vec3, up: Vec3,
        fovy: f32, aspect: f32, near: f32, far: f32
    ) -> Self {

        Self {
            position: Vec4::new(position.x, position.y, position.z, 1.0),
            target,
            up,
            fovy,
            aspect,
            near,
            far,
        }
    }

    pub fn view_projection(&self) -> Mat4 {
        self.frustum() * self.camera_space()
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
        let eye = self.position.discard_w();
        let forward = (self.target - eye).norm();
        let z_axis = forward * -1.0; // Backwards
        let x_axis = self.up.cross(z_axis).norm(); // Right
        let y_axis = z_axis.cross(x_axis).norm(); // Up

        Mat4::new([
            [x_axis.x, x_axis.y, x_axis.z, -x_axis.dot(eye)],
            [y_axis.x, y_axis.y, y_axis.z, -y_axis.dot(eye)],
            [z_axis.x, z_axis.y, z_axis.z, -z_axis.dot(eye)],
            [0.0, 0.0, 0.0, 1.0]
        ])
    }

    pub fn viewing_direction(&self) -> Vec4 {
        let dir = (self.target - self.position.discard_w()).norm();
        Vec4::new(dir.x, dir.y, dir.z, 0.0)
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let eye = self.position.discard_w();
        let forward = (self.target - eye).norm();
        let z_axis = forward * -1.0;
        let x_axis = self.up.cross(z_axis).norm();
        let y_axis = z_axis.cross(x_axis).norm();

        let pan_speed = 0.01;
        let movement = x_axis * (-dx * pan_speed) + y_axis * dy * pan_speed;

        let mov_vec = Vec4::new(movement.x, movement.y, movement.z, 0.0);
        self.position = self.position + mov_vec;
        self.target = self.target + movement;
    }

    pub fn zoom(&mut self, amount: f32) {
        let zoom_speed = 1.0;
        let forward = self.viewing_direction().discard_w().norm();
        let movement = forward * amount * zoom_speed;

        let mov_vec = Vec4::new(movement.x, movement.y, movement.z, 0.0);
        self.position = self.position + mov_vec;
        // In a true Look-At, usually we move the eye but keep the target,
        // or move both for "dolly". Moving both here to maintain distance.
        self.target = self.target + movement;
    }

    pub fn orbit(&mut self, dx: f32, dy: f32, center: Vec3) {
        let sensitivity = 0.005;

        let dx = dx * sensitivity;
        let dy = dy * sensitivity;

        let pos = self.position.discard_w();
        let radius_vec = pos - center;

        // Yaw around World Up (assumed Z in your previous code)
        let world_up = Vec3::new(0.0, 0.0, 1.0);
        let rot_yaw = Mat4::rotate(world_up, -dx);

        let p1 = rot_yaw * Vec4::new(radius_vec.x, radius_vec.y, radius_vec.z, 1.0);
        let radius_vec_yawed = p1.discard_w();

        // Local Right axis
        let forward = (center - (center + radius_vec_yawed)).norm();
        let z_axis = forward * -1.0;
        let right_axis = self.up.cross(z_axis).norm();

        // Pitch
        let rot_pitch = Mat4::rotate(right_axis, -dy);

        let p2 = rot_pitch * Vec4::new(radius_vec_yawed.x, radius_vec_yawed.y, radius_vec_yawed.z, 1.0);
        let final_radius_vec = p2.discard_w();

        let new_pos = center + final_radius_vec;
        self.position = Vec4::new(new_pos.x, new_pos.y, new_pos.z, 1.0);
        self.target = center;
    }
}

impl Default for Camera {
    fn default() -> Self {
        Camera::new(
            Vec3::new(0.0, 10.0, 0.0), // Eye
            Vec3::new(0.0, 0.0, 0.0), // Target (looking at origin)
            Vec3::new(0.0, 0.0, 1.0), // Up
            PI / 3.0, 640.0 / 480.0, 0.1, 100.0)
    }
}
