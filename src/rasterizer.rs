use pixels::Pixels;
use crate::oovm::Vec4;

fn set_pixel(pixels: &mut Pixels, x: i32, y: i32, c: (u8, u8, u8)) {
    let width = pixels.texture().width() as usize;
    let height = pixels.texture().height() as usize;

    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return;
    }

    let index = (y as usize * width + x as usize) * 4;
    let frame = pixels.frame_mut();

    if index + 3 < frame.len() {
        frame[index] = c.0;
        frame[index + 1] = c.1;
        frame[index + 2] = c.2;
        frame[index + 3] = 255;
    }
}


pub fn line(pixels: &mut Pixels, x1: i32, y1: i32, x2: i32, y2: i32) {
    let dx = (x2 - x1).abs();
    let dy = -(y2 - y1).abs();
    let sx = if x1 < x2 { 1 } else { -1 };
    let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx + dy;

    let mut x = x1;
    let mut y = y1;

    loop {
        set_pixel(pixels, x, y, (255, 0, 0));
        if x == x2 && y == y2 { break; }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

fn ndc_to_pixel(point: Vec4, width: u32, height: u32) -> (i32, i32) {

    let x = (point.x + 1.0) / 2.0 * (width as f32);
    let y = (1.0 - point.y) / 2.0 * (height as f32);

    (x as i32,y as i32)
}

pub fn rasterize(pixels: &mut Pixels, normalized_device_coordinates: Vec<Vec4>, index_buffer: Vec<(u32, u32, u32)>) {
    let width = pixels.texture().width();
    let height = pixels.texture().height();

    for triangle in index_buffer.iter() {
        let a = normalized_device_coordinates.get(triangle.0 as usize).unwrap();
        let b = normalized_device_coordinates.get(triangle.1 as usize).unwrap();
        let c = normalized_device_coordinates.get(triangle.2 as usize).unwrap();


        let a_coord = ndc_to_pixel(*a, width, height);
        let b_coord = ndc_to_pixel(*b, width, height);
        let c_coord = ndc_to_pixel(*c, width, height);

        line(pixels, a_coord.0, a_coord.1, b_coord.0, b_coord.1);
        line(pixels, b_coord.0, b_coord.1, c_coord.0, c_coord.1);
        line(pixels, c_coord.0, c_coord.1, a_coord.0, a_coord.1);
    }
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
    pub fn rasterize(&mut self, pixels: &mut Pixels, normalized_device_coordinates: Vec<Vec4>, index_buffer: Vec<(u32, u32, u32)>, color_buffer: Vec<Vec4>) {
        let width = pixels.texture().width() as usize;
        let height = pixels.texture().height() as usize;

        let frame = pixels.frame_mut();

        for triangle in index_buffer.iter() {
            let a = normalized_device_coordinates.get(triangle.0 as usize).unwrap();
            let b = normalized_device_coordinates.get(triangle.1 as usize).unwrap();
            let c = normalized_device_coordinates.get(triangle.2 as usize).unwrap();

            let a_coord = ndc_to_pixel(*a, width as u32, height as u32);
            let b_coord = ndc_to_pixel(*b, width as u32, height as u32);
            let c_coord = ndc_to_pixel(*c, width as u32, height as u32);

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
            if area == 0 { continue; }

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

                        let interpolated_point = (*a) * lambda0 + (*b) * lambda1 + (*c) * lambda2;
                        let depth = (interpolated_point.z + 1.0) / 2.0;

                        let z_idx = (_y as usize * width + _x as usize);
                        if depth < self.z_buffer[z_idx] {
                            self.z_buffer[z_idx] = depth;


                            let color = color_buffer[triangle.0 as usize] * lambda0 + color_buffer[triangle.1 as usize] * lambda1 + color_buffer[triangle.2 as usize] * lambda2;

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
}
