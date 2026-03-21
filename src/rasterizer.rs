use pixels::Pixels;
use crate::camera::Camera;
use crate::material::Material;
use crate::mesh::Vertex;
use crate::oovm::{Vec3, Vec4};
use crate::scene::{LightSource, Settings, Shading};
use crate::texture::{CubeMap, Texture};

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


    // The rasterizer should know the triangle vertices, the normal of the triangle, the material of the triangle,
    // the lighting in the scene.
    /*
    pub fn rasterize(
        &mut self,
        pixels: &mut Pixels,
        triangle: (&mut Vertex, &mut Vertex, &mut Vertex),
        triangle_normal: Vec4,
        camera: &Camera,
        material: &Material,
        sun: LightSource,
        settings: &Settings
    ) {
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

                        let interpolated_point = (triangle.0.world_position) * lambda0 + (triangle.1.world_position) * lambda1 + (triangle.2.world_position) * lambda2;
                        let interpolated_normal = (triangle.0.normal * lambda0 + triangle.1.normal * lambda1 + triangle.2.normal * lambda2).norm().discard_w();

                        let light_pos = sun.position;
                        let cam_pos = camera.position;
                        
                        let light_direction = (light_pos - interpolated_point).norm();
                        let camera_direction = (cam_pos - interpolated_point).norm();

                        let normal = match settings.shading {
                            Shading::Flat => triangle_normal.discard_w(),
                            Shading::Rounded => interpolated_normal,
                        };

                        // ambient lighting
                        let ambient_term = material.color;

                        // diffuse lighting
                        let diffuse_intensity = match settings.shading {
                            Shading::Flat => normal.dot(light_direction.discard_w()).max(0.0),
                            Shading::Rounded => interpolated_normal.dot(light_direction.discard_w()).max(0.0),
                        };

                        let diffuse_term = sun.color * diffuse_intensity;

                        // specular lighting
                        let half_way = (light_direction + camera_direction).norm();
                        let specular_intensity = normal.dot(half_way.discard_w()).max(0.0).powf(material.shininess);
                        let specular_term = sun.color * specular_intensity;

                        let color = Vec3::new(
                            ambient_term.x * 0.1 + diffuse_term.x * material.diffuse.x + specular_term.x * material.specular.x * 0.0,
                            ambient_term.y * 0.1 + diffuse_term.y * material.diffuse.y + specular_term.y * material.specular.y * 0.0,
                            ambient_term.z * 0.1 + diffuse_term.z * material.diffuse.z + specular_term.z * material.specular.z * 0.0,
                        );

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

     */

    pub fn rasterize(
        &mut self,
        pixels: &mut Pixels,
        triangle: (&mut Vertex, &mut Vertex, &mut Vertex),
        triangle_normal: Vec4,
        texture: &Texture,
        camera: &Camera,
        material: &Material,
        sun: LightSource,
        settings: &Settings,
    ) {
        let width = pixels.texture().width() as usize;
        let height = pixels.texture().height() as usize;

        let frame = pixels.frame_mut();

        let v0 = &*triangle.0;
        let v1 = &*triangle.1;
        let v2 = &*triangle.2;

        let a_coord = ndc_to_pixel(v0.position, width as u32, height as u32);
        let b_coord = ndc_to_pixel(v1.position, width as u32, height as u32);
        let c_coord = ndc_to_pixel(v2.position, width as u32, height as u32);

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

                    // If your convention makes inside weights negative, flip them once.
                    let (lambda0, lambda1, lambda2) = if area > 0 {
                        (-lambda0, -lambda1, -lambda2)
                    } else {
                        (lambda0, lambda1, lambda2)
                    };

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

                    let beta0 = pc0 / denom;
                    let beta1 = pc1 / denom;
                    let beta2 = pc2 / denom;

                    // Depth:
                    // If position is already NDC, this is fine for z-buffering.
                    let ndc_z = v0.position.z * beta0
                        + v1.position.z * beta1
                        + v2.position.z * beta2;
                    let depth = (ndc_z + 1.0) * 0.5;

                    let z_idx = y as usize * width + x as usize;
                    if depth < self.z_buffer[z_idx] {
                        self.z_buffer[z_idx] = depth;

                        let interpolated_world_position =
                            v0.world_position * beta0 +
                                v1.world_position * beta1 +
                                v2.world_position * beta2;

                        let interpolated_normal =
                            (v0.normal * beta0 +
                                v1.normal * beta1 +
                                v2.normal * beta2)
                                .norm()
                                .discard_w();

                        let light_pos = sun.position;
                        let cam_pos = camera.position;

                        let light_direction = (light_pos - interpolated_world_position).norm();
                        let camera_direction = (cam_pos - interpolated_world_position).norm();

                        let normal = match settings.shading {
                            Shading::Flat => triangle_normal.discard_w(),
                            Shading::Rounded => interpolated_normal,
                        };

                        // Ambient
                        let ambient_term = material.color * 0.1;

                        // Diffuse
                        let diffuse_intensity = normal
                            .dot(light_direction.discard_w())
                            .max(0.0);
                        let diffuse_term = sun.color * diffuse_intensity;

                        // Specular
                        let half_way = (light_direction + camera_direction).norm();
                        let specular_intensity = normal
                            .dot(half_way.discard_w())
                            .max(0.0)
                            .powf(material.shininess);
                        let specular_term = sun.color * specular_intensity;

                        let color = Vec3::new(
                            ambient_term.x
                                + diffuse_term.x * material.diffuse.x
                                + specular_term.x * material.specular.x,
                            ambient_term.y
                                + diffuse_term.y * material.diffuse.y
                                + specular_term.y * material.specular.y,
                            ambient_term.z
                                + diffuse_term.z * material.diffuse.z
                                + specular_term.z * material.specular.z,
                        );


                        // texturing
                        // After calculating beta0, beta1, beta2:
                        let interpolated_uv = v0.uv * beta0 + v1.uv * beta1 + v2.uv * beta2;

                        // Then sample from your texture using interpolated_uv
                        let color = texture.sample(interpolated_uv);


                        let pixel_idx = z_idx * 4;
                        frame[pixel_idx]     = (color.x.clamp(0.0, 1.0) * 255.0) as u8;
                        frame[pixel_idx + 1] = (color.y.clamp(0.0, 1.0) * 255.0) as u8;
                        frame[pixel_idx + 2] = (color.z.clamp(0.0, 1.0) * 255.0) as u8;
                        frame[pixel_idx + 3] = 255;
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

