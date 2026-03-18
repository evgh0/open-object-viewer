use crate::oovm::{Mat4, Vec2, Vec3, Vec4};


#[derive(Clone)]
pub struct Vertex {
    pub(crate) position: Vec4,
    pub(crate) normal: Vec4,
    pub(crate) uv: Vec2,
    pub(crate) color: Vec3
}

impl Vertex {
    pub fn new(position: Vec3, normal: Vec3, uv: Vec2, color: Vec3) -> Self {
        Self {
            position: Vec4::new(position.x, position.y, position.z, 1.0),
            normal: Vec4::new(normal.x, normal.y, normal.z, 0.0),
            uv,
            color
        }
    }
}


pub struct Mesh {
    pub(crate) vertex_buffer: Vec<Vertex>,
    pub(crate) index_buffer: Vec<(u32, u32, u32)>,
    // transformation matrix.
    pub(crate) position: Vec3,
    pub(crate) rotation: Vec3,
    pub(crate) scale: Vec3,
}

impl Mesh {

    pub fn transformation(&self) -> Mat4 {
        let translation = Mat4::translate(self.position);

        let rx = Mat4::rotate(Vec3::new(1.0, 0.0, 0.0), self.rotation.x);
        let ry = Mat4::rotate(Vec3::new(0.0, 1.0, 0.0), self.rotation.y);
        let rz = Mat4::rotate(Vec3::new(0.0, 0.0, 1.0), self.rotation.z);

        let scale = Mat4::scale(self.scale);

        translation * rz * ry * rx * scale
    }

    pub fn cube() -> Self {
        let vertex_buffer = vec![
            // Front face
            Vertex::new(Vec3::new(-0.5, -0.5, 0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, -0.5, 0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            Vertex::new(Vec3::new(0.5, 0.5, 0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
            Vertex::new(Vec3::new(-0.5, 0.5, 0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 1.0, 0.0)),

            Vertex::new(Vec3::new(-0.5, -0.5, -0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, -0.5, -0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            Vertex::new(Vec3::new(0.5, 0.5, -0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
            Vertex::new(Vec3::new(-0.5, 0.5, -0.5), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 1.0, 0.0)),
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
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

    pub fn floor() -> Self {
        let vertex_buffer = vec![
            Vertex::new(Vec3::new(-5.0, -5.0, -2.0), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            Vertex::new(Vec3::new(5.0, -5.0, -2.0), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            Vertex::new(Vec3::new(-5.0, 5.0, -2.0), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            Vertex::new(Vec3::new(5.0, 5.0, -2.0), Vec3::new(0.0, 0.0,0.0), Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        ];

        let color_buffer = vec![

            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
            Vec4::new(0.5, 0.5, 0.5, 1.0), // Grey
        ];

        let index_buffer = vec![
            (0, 1, 2), (1, 2, 3),
        ];

        Self {
            vertex_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

    pub fn icosphere(subdivisions: u32) -> Self {
        use std::collections::HashMap;

        // Golden ratio
        let phi = (1.0 + 5.0_f32.sqrt()) / 2.0;

        // Initial icosahedron vertices
        let mut vertices = vec![
            Vec3::new(-1.0, phi, 0.0).norm(),
            Vec3::new(1.0, phi, 0.0).norm(),
            Vec3::new(-1.0, -phi, 0.0).norm(),
            Vec3::new(1.0, -phi, 0.0).norm(),
            Vec3::new(0.0, -1.0, phi).norm(),
            Vec3::new(0.0, 1.0, phi).norm(),
            Vec3::new(0.0, -1.0, -phi).norm(),
            Vec3::new(0.0, 1.0, -phi).norm(),
            Vec3::new(phi, 0.0, -1.0).norm(),
            Vec3::new(phi, 0.0, 1.0).norm(),
            Vec3::new(-phi, 0.0, -1.0).norm(),
            Vec3::new(-phi, 0.0, 1.0).norm(),
        ];

        // Initial icosahedron indices
        let mut indices = vec![
            (0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11),
            (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
            (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9),
            (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1),
        ];

        // Subdivision loop
        for _ in 0..subdivisions {
            let mut new_indices = Vec::new();
            let mut midpoint_cache: HashMap<(u32, u32), u32> = HashMap::new();

            for (i1, i2, i3) in indices {
                // Get or create midpoints
                let mut get_midpoint = |a: u32, b: u32| {
                    let key = if a < b { (a, b) } else { (b, a) };
                    if let Some(&idx) = midpoint_cache.get(&key) {
                        idx
                    } else {
                        let mid = (vertices[a as usize] + vertices[b as usize]).norm();
                        let new_idx = vertices.len() as u32;
                        vertices.push(mid);
                        midpoint_cache.insert(key, new_idx);
                        new_idx
                    }
                };

                let m12 = get_midpoint(i1, i2);
                let m23 = get_midpoint(i2, i3);
                let m31 = get_midpoint(i3, i1);

                // Create 4 new triangles
                new_indices.push((i1, m12, m31));
                new_indices.push((i2, m23, m12));
                new_indices.push((i3, m31, m23));
                new_indices.push((m12, m23, m31));
            }

            indices = new_indices;
        }

        let vertex_buffer = vertices
            .iter()
            .map(|v| Vertex::new(*v, *v, Vec2::new(0.0, 0.0), Vec3::new(0.5, 0.5, 0.5)))
            .collect();

        Self {
            vertex_buffer,
            index_buffer: indices,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

}
