use pixels::Pixels;
use crate::mesh::Vertex;
use crate::oovm::{Vec3, Vec4};
use crate::scene::{LightSource, Settings, Shading};

fn ndc_to_pixel(point: Vec4, width: u32, height: u32) -> (i32, i32) {

    let x = (point.x + 1.0) / 2.0 * (width as f32);
    let y = (1.0 - point.y) / 2.0 * (height as f32);

    (x as i32,y as i32)
}



pub struct Rasterizer {
    pub(crate) z_buffer: Vec<f32>,
}

impl Rasterizer {

    pub fn new(pixels: &Pixels) -> Self {
        let width = pixels.texture().width() as usize;
        let height = pixels.texture().height() as usize;
        let z_buffer = vec![f32::MAX; width * height];
        Self {
            z_buffer
        }
    }

    pub fn prepare(&mut self, pixels: &Pixels) {
        let width = pixels.texture().width() as usize;
        let height = pixels.texture().height() as usize;

        self.z_buffer = vec![f32::MAX; width * height];
    }


    pub fn rasterize(&mut self, pixels: &mut Pixels, triangle: (&mut Vertex, &mut Vertex, &mut Vertex), normal: Vec4, sun: LightSource, settings: &Settings) {
        let width = pixels.texture().width() as usize;
        let height = pixels.texture().height() as usize;

        let frame = pixels.frame_mut();

        let a_coord = ndc_to_pixel(triangle.0.position, width as u32, height as u32);
        let b_coord = ndc_to_pixel(triangle.1.position, width as u32, height as u32);
        let c_coord = ndc_to_pixel(triangle.2.position, width as u32, height as u32);

        let min_x = a_coord.0.min(b_coord.0).min(c_coord.0).max(0);
        let max_x = a_coord.0.max(b_coord.0).max(c_coord.0).min(width as i32 - 1);
        let min_y = a_coord.1.min(b_coord.1).min(c_coord.1).max(0);
        let max_y = a_coord.1.max(b_coord.1).max(c_coord.1).min(height as i32 - 1);

        // Edge functions: E(x, y) = (x - p1.x) * (p2.y - p1.y) - (y - p1.y) * (p2.x - p1.x)
        // We use the formula from Pineda's paper: E(x, y) = (p2.y - p1.y) * x - (p2.x - p1.x) * y + (p2.x * p1.y - p2.y * p1.x)

        let dy01 = (b_coord.1 - a_coord.1) as i64;
        let dx01 = (b_coord.0 - a_coord.0) as i64;
        let dy12 = (c_coord.1 - b_coord.1) as i64;
        let dx12 = (c_coord.0 - b_coord.0) as i64;
        let dy20 = (a_coord.1 - c_coord.1) as i64;
        let dx20 = (a_coord.0 - c_coord.0) as i64;

        // Initial values at (min_x, min_y)
        let mut w0_row = (min_x - b_coord.0) as i64 * dy12 - (min_y - b_coord.1) as i64 * dx12;
        let mut w1_row = (min_x - c_coord.0) as i64 * dy20 - (min_y - c_coord.1) as i64 * dx20;
        let mut w2_row = (min_x - a_coord.0) as i64 * dy01 - (min_y - a_coord.1) as i64 * dx01;

        // Determine winding order
        let area = (b_coord.0 - a_coord.0) as i64 * (c_coord.1 - a_coord.1) as i64 - (b_coord.1 - a_coord.1) as i64 * (c_coord.0 - a_coord.0) as i64;
        if area == 0 { return; }

        for _y in min_y..=max_y {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;

            for _x in min_x..=max_x {
                // Check if point is inside triangle.
                // With the edge function definition used, weights have the opposite sign of the area
                // for points inside the triangle.
                if (area > 0 && w0 <= 0 && w1 <= 0 && w2 <= 0) || (area < 0 && w0 >= 0 && w1 >= 0 && w2 >= 0) {

                    // compute depth
                    let area_f = area as f32;
                    let lambda0 = (w0 as f32 / area_f).abs();
                    let lambda1 = (w1 as f32 / area_f).abs();
                    let lambda2 = (w2 as f32 / area_f).abs();

                    let interpolated_point = (triangle.0.position) * lambda0 + (triangle.1.position) * lambda1 + (triangle.2.position) * lambda2;
                    let depth = (interpolated_point.z + 1.0) / 2.0;

                    let z_idx = (_y as usize * width + _x as usize);
                    if depth < self.z_buffer[z_idx] {
                        self.z_buffer[z_idx] = depth;

                        let ambient_term = triangle.0.color * lambda0 + triangle.1.color * lambda1 + triangle.2.color * lambda2;

                        // Interpolate vertex normals instead of computing from screen-space positions
                        let interpolated_normal = (triangle.0.normal * lambda0 + triangle.1.normal * lambda1 + triangle.2.normal * lambda2).norm();
                        let light_direction = (sun.position - interpolated_point).norm();

                        let diffuse_intensity = match settings.shading {
                            Shading::Flat => normal.dot(light_direction).max(0.0),
                            Shading::Rounded => interpolated_normal.dot(light_direction).max(0.0),
                        };

                        let diffuse_term = sun.color * diffuse_intensity;
                        let color = ambient_term * 0.0 + diffuse_term * 1.0;

                        let pixel_idx = z_idx * 4;
                        frame[pixel_idx] = (color.x * 255.0) as u8;
                        frame[pixel_idx + 1] = (color.y * 255.0) as u8;
                        frame[pixel_idx + 2] = (color.z * 255.0) as u8;

                    }

                }

                // Step horizontally
                w0 += dy12;
                w1 += dy20;
                w2 += dy01;
            }

            // Step vertically
            w0_row -= dx12;
            w1_row -= dx20;
            w2_row -= dx01;
        }
    }


}

