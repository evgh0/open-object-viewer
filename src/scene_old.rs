use std::f32::consts::PI;
use pixels::Pixels;
use crate::camera::Camera;
use crate::clipper::clip_triangle;
use crate::material::Material;
use crate::mesh_old::{Mesh, Vertex};
use crate::oovm::{Mat4, Vec3, Vec4};
use crate::rasterizer::Rasterizer;
use crate::scene_old::Shading::Flat;
use crate::texture::{CubeMap, Texture};

pub(crate) struct LightSource {
    pub(crate) position: Vec4,
    pub(crate) color: Vec3,
    pub(crate) z_buffer: Vec<f32>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    //
    pub(crate) up: Vec3,
    pub(crate) target: Vec3,
    //
    pub(crate) fovy: f32,
    pub(crate) aspect: f32,
    near: f32,
    far: f32,
}

impl LightSource {
    fn new(position: Vec3, color: Vec3, width: usize, height: usize) -> Self {
        Self {
            position: Vec4::new(position.x, position.y, position.z, 1.0),
            color,
            z_buffer: vec![f32::MAX; width * height],
            width: width as u32,
            height: height as u32,
            fovy: PI / 3.0,
            aspect: 640.0 / 480.0,
            near: 1.0,
            far: 50.0,
            up: Vec3::new(0.0, 1.0, 0.0),
            target: Vec3::new(0.0, 0.0, 0.0),
        }
    }

    pub fn clear_z_buffer(&mut self) {
        self.z_buffer.fill(f32::MAX);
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



    pub fn project(vert: &mut Vertex, projection: Mat4) {
        vert.position = projection * vert.position;
    }


    pub(crate) fn render(&mut self, meshes: &Vec<Mesh>) {

        self.clear_z_buffer();

        for mesh in meshes {

            for triangle in &mesh.index_buffer {

                let mut v0 = mesh.vertex_buffer[triangle.i0 as usize].clone();
                let mut v1 = mesh.vertex_buffer[triangle.i1 as usize].clone();
                let mut v2 = mesh.vertex_buffer[triangle.i2 as usize].clone();

                Self::world_transformation(&mut v0, mesh.transformation());
                Self::world_transformation(&mut v1, mesh.transformation());
                Self::world_transformation(&mut v2, mesh.transformation());

                Self::project(&mut v0, self.view_projection());
                Self::project(&mut v1, self.view_projection());
                Self::project(&mut v2, self.view_projection());

                v0.clip_position = v0.position.clone();
                v1.clip_position = v1.position.clone();
                v2.clip_position = v2.position.clone();



                let mut triangles = clip_triangle((v0, v1, v2));


                triangles.iter_mut().for_each(|(v0, v1, v2)| {



                    Scene::perspective_divide(v0);
                    Scene::perspective_divide(v1);
                    Scene::perspective_divide(v2);


                    self.compute_z((v0, v1, v2));
                });
            }

        }
    }


    /// Maps a global (world) position to the depth value currently stored in the light's z-buffer.
    /// Returns `None` if the position is outside the light's view frustum or viewport.
    pub(crate) fn get_depth_at_world_pos(&self, global_pos: Vec4) -> Option<f32> {
        // 1. Transform world position to clip space
        let mut clip_pos = self.view_projection() * global_pos;

        // 2. Perform perspective divide to get NDC (Normalized Device Coordinates)
        if clip_pos.w == 0.0 {
            return None;
        }
        let ndc_pos = Vec4::new(
            clip_pos.x / clip_pos.w,
            clip_pos.y / clip_pos.w,
            clip_pos.z / clip_pos.w,
            clip_pos.w,
        );

        // 3. Convert NDC to pixel coordinates
        // Using the utility from rasterizer.rs
        let (px, py) = crate::rasterizer::ndc_to_pixel(ndc_pos, self.width, self.height);

        // 4. Bounds check
        if px < 0 || px >= self.width as i32 || py < 0 || py >= self.height as i32 {
            return None;
        }

        // 5. Retrieve depth from z-buffer
        let z_idx = py as usize * self.width as usize + px as usize;
        let depth = self.z_buffer[z_idx];
        if depth != f32::MAX {
            Some(depth)
        } else { None }
    }

    /// Checks if a world position is in shadow from the perspective of this light source.
    /// Returns true if the position is in shadow, false otherwise.
    pub(crate) fn is_in_shadow(&self, world_pos: Vec4) -> bool {
        // 1. Transform world position to clip space
        let clip_pos = self.view_projection() * world_pos;

        // 2. Perform perspective divide to get NDC
        if clip_pos.w <= 0.0 {
            return true;
        }
        let ndc_pos = Vec4::new(
            clip_pos.x / clip_pos.w,
            clip_pos.y / clip_pos.w,
            clip_pos.z / clip_pos.w,
            clip_pos.w,
        );

        // 3. Convert NDC to pixel coordinates
        let (px, py) = crate::rasterizer::ndc_to_pixel(ndc_pos, self.width, self.height);

        // 4. Bounds check
        if px < 0 || px >= self.width as i32 || py < 0 || py >= self.height as i32 {
            return false;
        }

        // 5. Current depth of this point from the light's view
        // Map ndc_z [-1, 1] to [0, 1] as in compute_z
        let current_depth = (ndc_pos.z + 1.0) * 0.5;

        // 6. Retrieve stored depth from z-buffer
        let z_idx = py as usize * self.width as usize + px as usize;
        let stored_depth = self.z_buffer[z_idx];

        // 7. Shadow check with depth bias to prevent shadow acne
        let bias = 0.005;
        current_depth > stored_depth + bias
    }


    pub fn world_transformation(vert: &mut Vertex, transform: Mat4) {
        vert.position = transform * vert.position;
        vert.world_position = vert.position;
    }

    pub fn compute_z(
        &mut self,
        triangle: (&mut Vertex, &mut Vertex, &mut Vertex),
    ) {

        let width = self.width;
        let height = self.height;

        let v0 = &*triangle.0;
        let v1 = &*triangle.1;
        let v2 = &*triangle.2;

        let a_coord = crate::rasterizer::ndc_to_pixel(v0.position, width, height);
        let b_coord = crate::rasterizer::ndc_to_pixel(v1.position, width, height);
        let c_coord = crate::rasterizer::ndc_to_pixel(v2.position, width, height);

        let min_x = a_coord.0.min(b_coord.0).min(c_coord.0).max(0);
        let max_x = a_coord.0.max(b_coord.0).max(c_coord.0).min(width as i32 - 1);
        let min_y = a_coord.1.min(b_coord.1).min(c_coord.1).max(0);
        let max_y = a_coord.1.max(b_coord.1).max(c_coord.1).min(height as i32 - 1);

        let dy01 = (b_coord.1 - a_coord.1) as i64;
        let dx01 = (b_coord.0 - a_coord.0) as i64;
        let dy12 = (c_coord.1 - b_coord.1) as i64;
        let dx12 = (c_coord.0 - b_coord.0) as i64;
        let dy20 = (a_coord.1 - c_coord.1) as i64;
        let dx20 = (a_coord.0 - c_coord.0) as i64;

        let mut w0_row = (min_x - b_coord.0) as i64 * dy12 - (min_y - b_coord.1) as i64 * dx12;
        let mut w1_row = (min_x - c_coord.0) as i64 * dy20 - (min_y - c_coord.1) as i64 * dx20;
        let mut w2_row = (min_x - a_coord.0) as i64 * dy01 - (min_y - a_coord.1) as i64 * dx01;

        let area = (b_coord.0 - a_coord.0) as i64 * (c_coord.1 - a_coord.1) as i64
            - (b_coord.1 - a_coord.1) as i64 * (c_coord.0 - a_coord.0) as i64;

        if area == 0 {
            return;
        }

        let area_f = area as f32;

        // IMPORTANT:
        // These must be the clip-space w values from BEFORE perspective divide.
        let clip_w0 = v0.clip_position.w;
        let clip_w1 = v1.clip_position.w;
        let clip_w2 = v2.clip_position.w;

        for y in min_y..=max_y {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;

            for x in min_x..=max_x {
                let inside = if area > 0 {
                    w0 <= 0 && w1 <= 0 && w2 <= 0
                } else {
                    w0 >= 0 && w1 >= 0 && w2 >= 0
                };

                if inside {
                    // Screen-space barycentric coordinates.
                    // No abs(): keep signs consistent with your winding convention.
                    let lambda0 = w0 as f32 / area_f;
                    let lambda1 = w1 as f32 / area_f;
                    let lambda2 = w2 as f32 / area_f;

                    // Ensure positive barycentric coordinates.
                    // The inside check implies w/area is negative in both cases (area > 0 or area < 0).
                    // We negate them to get standard positive weights that sum to 1.
                    let lambda0 = -lambda0;
                    let lambda1 = -lambda1;
                    let lambda2 = -lambda2;

                    // Perspective-correct weights
                    let inv_w0 = 1.0 / clip_w0;
                    let inv_w1 = 1.0 / clip_w1;
                    let inv_w2 = 1.0 / clip_w2;

                    let pc0 = lambda0 * inv_w0;
                    let pc1 = lambda1 * inv_w1;
                    let pc2 = lambda2 * inv_w2;

                    let denom = pc0 + pc1 + pc2;
                    if denom == 0.0 {
                        w0 += dy12;
                        w1 += dy20;
                        w2 += dy01;
                        continue;
                    }



                    // Depth:
                    // If position is already NDC, this is fine for z-buffering.
                    // NDC depth is linear in screen space, so we use lambda (screen weights) instead of beta (perspective-correct weights).
                    let ndc_z = v0.position.z * lambda0
                        + v1.position.z * lambda1
                        + v2.position.z * lambda2;
                    let depth = (ndc_z + 1.0) * 0.5;

                    // panic!();

                    let z_idx = y as usize * width as usize + x as usize;
                    if depth < self.z_buffer[z_idx] {
                        self.z_buffer[z_idx] = depth;
                    }
                }

                w0 += dy12;
                w1 += dy20;
                w2 += dy01;
            }

            w0_row -= dx12;
            w1_row -= dx20;
            w2_row -= dx01;
        }
    }

}




impl Default for LightSource {
    fn default() -> Self {
        LightSource::new(Vec3::new(10.0, 10.0, 10.0), Vec3::new(1.0, 1.0, 1.0), 640, 480)
    }
}

pub enum Shading {
    Flat,
    Rounded
}

pub struct Settings {
    pub(crate) shading: Shading,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shading: Flat
        }
    }
}


pub(crate) struct Scene {
    pub(crate) meshes: Vec<Mesh>,
    pub(crate) sun: LightSource,
    pub(crate) settings: Settings,
    pub(crate) skybox: Option<CubeMap>,
    pub(crate) materials: Vec<Material>,
    pub(crate) textures: Vec<Texture>,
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


    pub fn world_transformation(vert: &mut Vertex, transform: Mat4) {
        vert.position = transform * vert.position;
        vert.world_position = vert.position;
    }

    pub fn project(vert: &mut Vertex, projection: Mat4) {
        vert.position = projection * vert.position;
    }

    pub fn perspective_divide(vert: &mut Vertex) {
        // Perspective division
        if vert.position.w != 0.0 {
            vert.position.x /= vert.position.w;
            vert.position.y /= vert.position.w;
            vert.position.z /= vert.position.w;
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

    fn skybox(pixels: &mut Pixels, camera: &Camera, skybox: &CubeMap) {
        let width = pixels.texture().width();
        let height = pixels.texture().height();

        // The aspect ratio and fov can be used to determine the clip space to view space conversion
        let fov_rad = camera.fovy;
        let tan_half_fovy = (fov_rad / 2.0).tan();

        let frame = pixels.frame_mut();

        // Transform view space direction to world space
        let eye = camera.position.discard_w();
        let forward = (camera.target - eye).norm();
        let right = camera.up.cross(forward * -1.0).norm();
        let up = (forward * -1.0).cross(right).norm();


        for y in 0..height {
            for x in 0..width {
                // Map (x, y) to Normalized Device Coordinates [-1, 1]
                let nx = (2.0 * (x as f32 + 0.5) / width as f32) - 1.0;
                let ny = 1.0 - (2.0 * (y as f32 + 0.5) / height as f32);

                // Map NDC to view space coordinates
                let view_x = nx * camera.aspect * tan_half_fovy;
                let view_y = ny * tan_half_fovy;
                let view_z = 1.0; // Assume view direction is along +Z in view space


                // direction = view_x * right + view_y * up + view_z * forward
                let direction_vec3 = right * view_x +
                                     up * view_y +
                                     forward * view_z;

                let direction = Vec4::new(direction_vec3.x, direction_vec3.y, direction_vec3.z, 0.0);
                let color = skybox.sample(direction);

                let pixel_index = ((y * width + x) * 4) as usize;
                frame[pixel_index] = (color.x.clamp(0.0, 1.0) * 255.0) as u8;
                frame[pixel_index + 1] = (color.y.clamp(0.0, 1.0) * 255.0) as u8;
                frame[pixel_index + 2] = (color.z.clamp(0.0, 1.0) * 255.0) as u8;
                frame[pixel_index + 3] = 255;
            }
        }

    }


    pub(crate) fn render(&mut self, pixels: &mut Pixels, camera: &Camera, rasterizer: &mut Rasterizer) {


        // render skybox.
        if let Some(ref skybox) = self.skybox {
            Self::skybox(pixels, camera, skybox);
        }


        self.sun.render(&self.meshes);


        for mesh in &self.meshes {

            for triangle in &mesh.index_buffer {
                let mut v0 = mesh.vertex_buffer[triangle.i0 as usize].clone();
                let mut v1 = mesh.vertex_buffer[triangle.i1 as usize].clone();
                let mut v2 = mesh.vertex_buffer[triangle.i2 as usize].clone();

                Self::world_transformation(&mut v0, mesh.transformation());
                Self::world_transformation(&mut v1, mesh.transformation());
                Self::world_transformation(&mut v2, mesh.transformation());

                Self::project(&mut v0, camera.view_projection());
                Self::project(&mut v1, camera.view_projection());
                Self::project(&mut v2, camera.view_projection());

                v0.clip_position = v0.position.clone();
                v1.clip_position = v1.position.clone();
                v2.clip_position = v2.position.clone();

                let mut triangles = clip_triangle((v0, v1, v2));

                triangles.iter_mut().for_each(|(v0, v1, v2)| {

                    let edge1 = v1.world_position - v0.world_position;
                    let edge2 = v2.world_position - v0.world_position;
                    let face_normal = edge1.cross(edge2).norm();


                    Self::perspective_divide(v0);
                    Self::perspective_divide(v1);
                    Self::perspective_divide(v2);

                    let tex = match triangle.texture_id {
                        Some(id) => Some(self.textures.get(id as usize).unwrap()),
                        None => None
                    };

                    let mat = self.materials.get(triangle.material_id.unwrap() as usize).unwrap();

                    rasterizer.rasterize(pixels, (v0, v1, v2), face_normal, tex, &camera, mat, &self.sun, &self.settings);
                });
            }

        }
    }
}