use std::fs::File;
use std::io::BufReader;
use crate::oovm::{Vec2, Vec4};

pub struct Texture {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl Texture {
    pub fn from_png(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        let mut reader = decoder.read_info()?;

        // Get image dimensions
        let (width, height) = reader.info().size();

        // Allocate the output buffer
        let mut buf = vec![0; reader.output_buffer_size()];

        // Read the frame
        let info = reader.next_frame(&mut buf)?;

        // Truncate to actual frame size
        buf.truncate(info.buffer_size());

        Ok(Self {
            bytes: buf,
            width,
            height,
        })
    }

    pub fn from_tga(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        use image::GenericImageView;
        let img = image::open(path)?;
        let (width, height) = img.dimensions();
        let rgba = img.to_rgba8();

        Ok(Self {
            bytes: rgba.into_raw(),
            width,
            height,
        })
    }

    pub fn sample(&self, uv: Vec2) -> Vec4 {
        // Clamp UV coordinates to [0, 1] range
        let u = uv.x.clamp(0.0, 1.0);
        let v = uv.y.clamp(0.0, 1.0);

        // Convert to pixel coordinates (map [0, 1] to [0, width-1] and [0, height-1])
        let x = (u * (self.width - 1) as f32).round() as u32;
        let y = (v * (self.height - 1) as f32).round() as u32;

        // Calculate byte index (4 bytes per pixel for RGBA)
        let pixel_index = (self.width * y + x) as usize * 4;

        // Bounds check
        if pixel_index >= self.bytes.len() {
            return Vec4::new(0.0, 0.0, 0.0, 1.0);
        }

        // Read color based on format
        let red = self.bytes[pixel_index] as f32 / 255.0;
        let green = self.bytes[pixel_index + 1] as f32 / 255.0;
        let blue = self.bytes[pixel_index + 2] as f32 / 255.0;
        let alpha = self.bytes[pixel_index + 3] as f32 / 255.0;

        Vec4::new(red, green, blue, alpha)
    }

    pub fn checker_board() -> Self {
        // Try loading from file first
        if let Ok(tex) = Self::from_png("./textures/Color-Test.png") {
            if tex.width > 0 && tex.height > 0 && !tex.bytes.is_empty() {
                return tex;
            }
        }


        // Fallback: create procedural checkerboard
        let size = 64u32;
        let square_size = 8u32;
        let mut bytes = vec![0u8; (size * size * 4) as usize];

        for y in 0..size {
            for x in 0..size {
                let checkerboard = ((x / square_size) + (y / square_size)) % 2 == 0;
                let color = if checkerboard { 255u8 } else { 0u8 };

                let idx = ((y * size + x) as usize) * 4;
                bytes[idx] = color;     // R
                bytes[idx + 1] = color; // G
                bytes[idx + 2] = color; // B
                bytes[idx + 3] = 255;   // A
            }
        }

        Self {
            bytes,
            width: size,
            height: size,
        }
    }
}


pub struct CubeMap {
    left: Texture,
    right: Texture,
    down: Texture,
    up: Texture,
    front: Texture,
    back: Texture,
}

impl CubeMap {

    pub fn stormy_days() -> Self {
        CubeMap {
            left: Texture::from_tga("./textures/skybox/stormydays_lf.tga").unwrap(),
            right: Texture::from_tga("./textures/skybox/stormydays_rt.tga").unwrap(),
            down: Texture::from_tga("./textures/skybox/stormydays_dn.tga").unwrap(),
            up: Texture::from_tga("./textures/skybox/stormydays_up.tga").unwrap(),
            front: Texture::from_tga("./textures/skybox/stormydays_ft.tga").unwrap(),
            back: Texture::from_tga("./textures/skybox/stormydays_bk.tga").unwrap(),
        }
    }

    pub fn sample(&self, direction: Vec4) -> Vec4 {
        let x = direction.x;
        let y = direction.y;
        let z = direction.z;
        let abs_x = x.abs();
        let abs_y = y.abs();
        let abs_z = z.abs();

        let u;
        let v;
        let face: &Texture;

        if abs_x >= abs_y && abs_x >= abs_z {
            if x > 0.0 {
                // +X: Right
                face = &self.left;
                u = -z / abs_x;
                v = -y / abs_x;
            } else {
                // -X: Left
                face = &self.right;
                u = z / abs_x;
                v = -y / abs_x;
            }
        } else if abs_y >= abs_x && abs_y >= abs_z {
            if y > 0.0 {
                // +Y: Top
                face = &self.up;
                u = -x / abs_y;
                v = z / abs_y;
            } else {
                // -Y: Bottom
                face = &self.down;
                u = x / abs_y;
                v = -z / abs_y;
            }
        } else {
            if z > 0.0 {
                // +Z: Front
                face = &self.front;
                u = x / abs_z;
                v = -y / abs_z;
            } else {
                // -Z: Back
                face = &self.back;
                u = -x / abs_z;
                v = -y / abs_z;
            }
        }

        // Convert from [-1, 1] range to [0, 1] range
        let uv = Vec2::new((u + 1.0) * 0.5, (v + 1.0) * 0.5);
        face.sample(uv)
    }
}

