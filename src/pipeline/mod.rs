pub mod vertex;
pub mod fragment;
pub mod clipping;
pub mod rasterizer;

use pixels::Pixels;
use crate::camera::Camera;
use crate::pipeline::clipping::clip_triangle;
use crate::pipeline::vertex::{VertexIn};
use crate::pipeline::rasterizer::{Rasterizer, Shades};
use crate::scene::Scene;


pub fn run(pixels: &mut Pixels, rasterizer: &mut Rasterizer, scene: &Scene, camera: &Camera) {

    rasterizer.prepare(pixels);
    let frame = pixels.frame_mut();
    // Clear the frame
    for pixel in frame.chunks_exact_mut(4) {
        pixel[0] = 0;
        pixel[1] = 29;
        pixel[2] = 61;
        pixel[3] = 255;
    }

    for mesh in scene.meshes.iter() {
        for triangle in &mesh.index_buffer {

            let globals = vertex::Globals {
                view_matrix: camera.camera_space(),
                projection_matrix: camera.view_projection(),
                camera_position: camera.position,
            };

            let vertices_out = triangle.map_vertices(|vertex| {
                vertex::pseudo_shader(
                    VertexIn {
                        local_position: &vertex.position,
                        normal: &vertex.normal,
                        uv: &vertex.uv,
                    }, &globals
                )
            }, mesh);


            let clipped_triangles = clip_triangle(vertices_out);

            let globals = fragment::Globals {

            };

            clipped_triangles.iter().for_each(|triangle| {
                rasterizer.rasterize(pixels, triangle, Shades::Flat, &globals);
            })
        }
    }
}