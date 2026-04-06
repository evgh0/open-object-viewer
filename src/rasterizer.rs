use pixels::Pixels;
use crate::camera::Camera;
use crate::material::Material;
use crate::mesh_old::Vertex;
use crate::oovm::Vec4;
use crate::scene_old::{LightSource, Settings, Shading};
use crate::texture::Texture;

pub(crate) fn ndc_to_pixel(point: Vec4, width: u32, height: u32) -> (i32, i32) {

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


    pub fn rasterize(
        &mut self,
        pixels: &mut Pixels,
        triangle: (&mut Vertex, &mut Vertex, &mut Vertex),
        triangle_normal: Vec4,
        texture: Option<&Texture>,
        camera: &Camera,
        material: &Material,
        sun: &LightSource,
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

                    let beta0 = pc0 / denom;
                    let beta1 = pc1 / denom;
                    let beta2 = pc2 / denom;

                    // Depth:
                    // If position is already NDC, this is fine for z-buffering.
                    // NDC depth is linear in screen space, so we use lambda (screen weights) instead of beta (perspective-correct weights).
                    let ndc_z = v0.position.z * lambda0
                        + v1.position.z * lambda1
                        + v2.position.z * lambda2;
                    let depth = (ndc_z + 1.0) * 0.5;

                    let z_idx = y as usize * width + x as usize;
                    if depth < self.z_buffer[z_idx] {

                        let interpolated_world_position =
                            v0.world_position * beta0 +
                                v1.world_position * beta1 +
                                v2.world_position * beta2;


                        // println!("{:?}", sun.get_depth_at_world_pos(Vec4::new(0.0, 0.0, 0.0, 0.0)));

                        // Shadow mapping check
                        let shadow_factor = if sun.is_in_shadow(interpolated_world_position) {
                            0.0
                        } else {
                            1.0
                        };

                        self.z_buffer[z_idx] = depth;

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

                        // Lighting calculations
                        let ambient_factor = 0.2;
                        let diffuse_intensity = normal.dot(light_direction.discard_w()).max(0.0);
                        let half_way = (light_direction + camera_direction).norm();
                        let specular_intensity = normal
                            .dot(half_way.discard_w())
                            .max(0.0)
                            .powf(material.shininess);

                        // Get base surface color (from texture or material)
                        let base_color = match texture {
                            Some(tex) => {
                                let interpolated_uv = v0.uv * beta0 + v1.uv * beta1 + v2.uv * beta2;
                                tex.sample(interpolated_uv)
                            }
                            None => Vec4::new(material.color.x, material.color.y, material.color.z, 1.0),
                        };

                        // Combine: Base * (Ambient + Diffuse * shadow) + Specular * shadow
                        // We use sun.color for diffuse and specular contributions
                        let color = Vec4::new(
                            base_color.x * (ambient_factor + diffuse_intensity * sun.color.x * material.diffuse.x * shadow_factor)
                                + (sun.color.x * specular_intensity * material.specular.x * shadow_factor),
                            base_color.y * (ambient_factor + diffuse_intensity * sun.color.y * material.diffuse.y * shadow_factor)
                                + (sun.color.y * specular_intensity * material.specular.y * shadow_factor),
                            base_color.z * (ambient_factor + diffuse_intensity * sun.color.z * material.diffuse.z * shadow_factor)
                                + (sun.color.z * specular_intensity * material.specular.z * shadow_factor),
                            1.0,
                        );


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
