use crate::oovm::{Mat4, Vec3, Vec4};





pub struct Mesh {
    pub(crate) vertex_buffer: Vec<Vec3>,
    pub(crate) color_buffer: Vec<Vec4>,
    pub(crate) index_buffer: Vec<(u32, u32, u32)>,
    // transformation matrix.
    pub(crate) position: Vec3,
    pub(crate) rotation: Vec3,
    pub(crate) scale: Vec3,
}

impl Mesh {

    pub fn cube() -> Self {
        let vertex_buffer = vec![
            // Front face
            Vec3::new(-0.5, -0.5, 0.5),
            Vec3::new(0.5, -0.5, 0.5),
            Vec3::new(0.5, 0.5, 0.5),
            Vec3::new(-0.5, 0.5, 0.5),
            // Back face
            Vec3::new(-0.5, -0.5, -0.5),
            Vec3::new(0.5, -0.5, -0.5),
            Vec3::new(0.5, 0.5, -0.5),
            Vec3::new(-0.5, 0.5, -0.5),
        ];

        let color_buffer = vec![
            Vec4::new(1.0, 0.0, 0.0, 1.0), // Red
            Vec4::new(0.0, 1.0, 0.0, 1.0), // Green
            Vec4::new(0.0, 0.0, 1.0, 1.0), // Blue
            Vec4::new(1.0, 1.0, 0.0, 1.0), // Yellow
            Vec4::new(1.0, 0.0, 1.0, 1.0), // Magenta
            Vec4::new(0.0, 1.0, 1.0, 1.0), // Cyan
            Vec4::new(1.0, 1.0, 1.0, 1.0), // White
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
        ];

        let index_buffer = vec![
            // Front face
            (0, 1, 2), (0, 2, 3),
            // Right face
            (1, 5, 6), (1, 6, 2),
            // Back face
            (5, 4, 7), (5, 7, 6),
            // Left face
            (4, 0, 3), (4, 3, 7),
            // Top face
            (4, 5, 1), (4, 1, 0),
            // Bottom face
            (3, 2, 6), (3, 6, 7),
        ];

        Self {
            vertex_buffer,
            color_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

    pub fn floor() -> Self {
        let vertex_buffer = vec![
            Vec3::new(-5.0, -5.0, -2.0),
            Vec3::new(5.0, -5.0, -2.0),
            Vec3::new(5.0, 5.0, -2.0),
            Vec3::new(-5.0, 5.0, -2.0),
        ];

        let color_buffer = vec![
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
        ];

        let index_buffer = vec![
            (0, 1, 2), (0, 2, 3),
        ];

        Self {
            vertex_buffer,
            color_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }



}
