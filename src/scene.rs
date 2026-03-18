use pixels::Pixels;
use crate::camera::Camera;
use crate::clipper::clip_triangle;
use crate::mesh::{Mesh, Vertex};
use crate::oovm::{Mat4, Vec3};
use crate::rasterizer::Rasterizer;

pub(crate) struct Scene {
    pub(crate) meshes: Vec<Mesh>,
}

impl Scene {
    pub(crate) fn new(meshes: Vec<Mesh>) -> Self {
        Self {
            meshes
        }
    }


    pub fn world_transformation(vert: &mut Vertex, transform: Mat4) {
        vert.position = transform * vert.position;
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

    pub(crate) fn render(&self, pixels: &mut Pixels, camera: &Camera, rasterizer: &mut Rasterizer) {
        for mesh in &self.meshes {

            for triangle_indices in &mesh.index_buffer {
                let mut t1 = mesh.vertex_buffer[triangle_indices.0 as usize].clone();
                let mut t2 = mesh.vertex_buffer[triangle_indices.1 as usize].clone();
                let mut t3 = mesh.vertex_buffer[triangle_indices.2 as usize].clone();

                Self::world_transformation(&mut t1, mesh.transformation());
                Self::world_transformation(&mut t2, mesh.transformation());
                Self::world_transformation(&mut t3, mesh.transformation());

                Self::project(&mut t1, camera.view_projection());
                Self::project(&mut t2, camera.view_projection());
                Self::project(&mut t3, camera.view_projection());

                let mut triangles = clip_triangle((t1, t2, t3));

                triangles.iter_mut().for_each(|(v1, v2, v3)| {
                    Self::perspective_divide(v1);
                    Self::perspective_divide(v2);
                    Self::perspective_divide(v3);

                    rasterizer.rasterize(pixels, (v1, v2, v3));
                });
            }

        }
    }
}