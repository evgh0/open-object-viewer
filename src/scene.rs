use pixels::Pixels;
use pixels::wgpu::TextureViewDimension::Cube;
use crate::camera::Camera;
use crate::clipper::clip_triangle;
use crate::mesh::{Mesh, Vertex};
use crate::oovm::{Mat4, Vec3, Vec4};
use crate::rasterizer::Rasterizer;
use crate::scene::Shading::Flat;
use crate::texture::{CubeMap, Texture};

#[derive(Copy, Clone)]
pub(crate) struct LightSource {
    pub(crate) position: Vec4,
    pub(crate) color: Vec3,
}

impl LightSource {
    fn new(position: Vec3, color: Vec3) -> Self {
        Self {
            position: Vec4::new(position.x, position.y, position.z, 1.0),
            color
        }
    }
}

impl Default for LightSource {
    fn default() -> Self {
        LightSource::new(Vec3::new(0.0, 0.0, 20.0), Vec3::new(1.0, 1.0, 1.0))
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
}

impl Scene {
    pub(crate) fn new(meshes: Vec<Mesh>, sun: LightSource) -> Self {
        Self {
            meshes,
            sun,
            settings: Settings::default(),
            skybox: Some(CubeMap::stormy_days()),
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

        for y in 0..height {
            for x in 0..width {
                // Map (x, y) to Normalized Device Coordinates [-1, 1]
                let nx = (2.0 * (x as f32 + 0.5) / width as f32) - 1.0;
                let ny = 1.0 - (2.0 * (y as f32 + 0.5) / height as f32);

                // Map NDC to view space coordinates
                let view_x = nx * camera.aspect * tan_half_fovy;
                let view_y = ny * tan_half_fovy;
                let view_z = 1.0; // Assume view direction is along +Z in view space

                // Transform view space direction to world space
                let forward = camera.viewing_direction.norm();
                let right = camera.right_direction.norm();
                let up = right.cross(forward).norm();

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


    pub(crate) fn render(&self, pixels: &mut Pixels, camera: &Camera, rasterizer: &mut Rasterizer) {


        // render skybox.
        if let Some(ref skybox) = self.skybox {
            Self::skybox(pixels, camera, skybox);
        }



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

                    rasterizer.rasterize(pixels, (v0, v1, v2), face_normal, &triangle.texture, &camera, &triangle.material, self.sun.clone(), &self.settings);
                });
            }

        }
    }
}