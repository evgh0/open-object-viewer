use crate::material::Material;
use crate::oovm::{Mat4, Vec2, Vec3, Vec4};
use crate::texture::Texture;

#[derive(Clone)]
pub struct Vertex {
    pub(crate) position: Vec4,
    pub(crate) world_position: Vec4, // Added world position
    pub(crate) clip_position: Vec4,
    pub(crate) normal: Vec4,
    pub(crate) uv: Vec2,
    // pub(crate) material: Material
}

impl Vertex {
    pub fn new(position: Vec3, normal: Vec3, uv: Vec2) -> Self {
        Self {
            position: Vec4::new(position.x, position.y, position.z, 1.0),
            world_position: Vec4::new(position.x, position.y, position.z, 1.0), // Initialize with local position, will be updated to world
            clip_position: Vec4::new(0.0, 0.0, 0.0, 0.0),
            normal: Vec4::new(normal.x, normal.y, normal.z, 0.0),
            uv,
            // material
        }
    }
}

pub struct TriangleMesh {
    pub i0: u32,
    pub i1: u32,
    pub i2: u32,
    pub material: Material,
    pub texture: Texture
}

impl TriangleMesh {
    pub fn new(i0: u32, i1: u32, i2: u32, material: Material) -> Self {
        Self { i0, i1, i2, material, texture: Texture::checker_board() }
    }
}

pub struct Mesh {
    pub(crate) vertex_buffer: Vec<Vertex>,
    pub(crate) index_buffer: Vec<TriangleMesh>,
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

    pub fn simple_triangle() -> Self {
        let vertex_buffer = vec![
            Vertex::new(Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, -0.5, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec2::new(1.0, 0.0)),
            Vertex::new(Vec3::new(0.5, 0.5, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec2::new(1.0, 1.0)),
            Vertex::new(Vec3::new(-0.5, 0.5, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 1.0)),
        ];

        let index_buffer = vec![
            TriangleMesh::new(0, 1, 2, Material::plastic_green()),
            TriangleMesh::new(0, 2, 3, Material::plastic_green()),
        ];

        Self {
            vertex_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

    pub fn cube() -> Self {
        let vertex_buffer = vec![
            // Front face
            Vertex::new(Vec3::new(-0.5, -0.5, 0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, -0.5, 0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, 0.5, 0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(-0.5, 0.5, 0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),

            Vertex::new(Vec3::new(-0.5, -0.5, -0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, -0.5, -0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(0.5, 0.5, -0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(-0.5, 0.5, -0.5), Vec3::new(0.0, 0.0, 0.0), Vec2::new(0.0, 0.0)),
        ];

        let index_buffer = vec![
            // Front face
            TriangleMesh::new(0, 1, 2, Material::plastic_green()),
            TriangleMesh::new(0, 2, 3, Material::plastic_green()),
            // Right face
            TriangleMesh::new(1, 5, 6, Material::plastic_red()),
            TriangleMesh::new(1, 6, 2, Material::plastic_red()),
            // Back face
            TriangleMesh::new(5, 4, 7, Material::plastic_blue()),
            TriangleMesh::new(5, 7, 6, Material::plastic_blue()),
            // Left face
            TriangleMesh::new(4, 0, 3, Material::metallic_steel()),
            TriangleMesh::new(4, 3, 7, Material::metallic_steel()),
            // Top face
            TriangleMesh::new(4, 5, 1, Material::plastic_white()),
            TriangleMesh::new(4, 1, 0, Material::plastic_white()),
            // Bottom face
            TriangleMesh::new(3, 2, 6, Material::rubber_black()),
            TriangleMesh::new(3, 6, 7, Material::rubber_black()),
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
            Vertex::new(Vec3::new(-5.0, -5.0, -2.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(5.0, -5.0, -2.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(-5.0, 5.0, -2.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 0.0)),
            Vertex::new(Vec3::new(5.0, 5.0, -2.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 0.0)),
        ];

        let index_buffer = vec![
            TriangleMesh::new(0, 1, 2, Material::plastic_white()),
            TriangleMesh::new(3, 2, 1, Material::plastic_white()),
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
            .map(|v| Vertex::new(*v, *v, Vec2::new(0.0, 0.0)))
            .collect();

        let index_buffer = indices
            .iter()
            .map(|(i1, i2, i3)| TriangleMesh::new(*i1, *i2, *i3, Material::plastic_green()))
            .collect();

        Self {
            vertex_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

    pub fn from_norm(path: &str) -> std::io::Result<Self> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        let num_tris = lines
            .next()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Empty file"))??
            .trim()
            .parse::<usize>()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

        let mut vertex_buffer = Vec::with_capacity(num_tris * 3);
        let mut index_buffer = Vec::with_capacity(num_tris);

        for i in 0..num_tris {
            for _ in 0..3 {
                let mut pos_line = String::new();
                while pos_line.trim().is_empty() {
                    pos_line = lines
                        .next()
                        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "Missing vertex position"))??;
                }

                let mut norm_line = String::new();
                while norm_line.trim().is_empty() {
                    norm_line = lines
                        .next()
                        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "Missing vertex normal"))??;
                }

                let pos: Vec<f32> = pos_line
                    .split_whitespace()
                    .map(|s| s.parse().unwrap())
                    .collect();
                let norm: Vec<f32> = norm_line
                    .split_whitespace()
                    .map(|s| s.parse().unwrap())
                    .collect();

                vertex_buffer.push(Vertex::new(
                    Vec3::new(pos[0], pos[1], pos[2]),
                    Vec3::new(norm[0], norm[1], norm[2]),
                    Vec2::new(0.0, 0.0),
                ));
            }
            let base = (i * 3) as u32;
            index_buffer.push(TriangleMesh::new(base, base + 1, base + 2, Material::plastic_green()));
        }

        Ok(Self {
            vertex_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        })
    }

    pub fn from_ply(path: &str) -> std::io::Result<Self> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        let mut num_vertices = 0;
        let mut num_faces = 0;
        let mut header_ended = false;

        while let Some(line) = lines.next() {
            let line = line?;
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            match parts[0] {
                "element" if parts.len() >= 3 => {
                    match parts[1] {
                        "vertex" => num_vertices = parts[2].parse().unwrap_or(0),
                        "face" => num_faces = parts[2].parse().unwrap_or(0),
                        _ => {}
                    }
                }
                "end_header" => {
                    header_ended = true;
                    break;
                }
                _ => {}
            }
        }

        if !header_ended {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "PLY header not found"));
        }

        let mut vertex_positions = Vec::with_capacity(num_vertices);
        for _ in 0..num_vertices {
            let line = lines.next().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "Missing vertex"))??;
            let coords: Vec<f32> = line.split_whitespace().map(|s| s.parse().unwrap()).collect();
            if coords.len() >= 3 {
                vertex_positions.push(Vec3::new(coords[0], coords[1], coords[2]));
            }
        }

        let mut vertex_buffer = Vec::new();
        let mut index_buffer = Vec::with_capacity(num_faces);

        // For PLY, we might want to calculate normals if they aren't provided.
        // For now, let's just create vertices. Since PLY shares vertices,
        // we can use the positions directly but we'll need to handle the indices.

        // Simple approach: one vertex per unique position, though normals will be flat if we don't calculate them.
        // To keep it simple and consistent with others:
        for pos in &vertex_positions {
            vertex_buffer.push(Vertex::new(*pos, Vec3::new(0.0, 1.0, 0.0), Vec2::new(0.0, 0.0)));
        }

        for _ in 0..num_faces {
            let line = lines.next().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "Missing face"))??;
            let parts: Vec<u32> = line.split_whitespace().map(|s| s.parse().unwrap()).collect();
            if parts.len() >= 4 {
                let count = parts[0];
                if count == 3 {
                    index_buffer.push(TriangleMesh::new(parts[1], parts[2], parts[3], Material::plastic_green()));
                } else if count == 4 {
                    // Quad split
                    index_buffer.push(TriangleMesh::new(parts[1], parts[2], parts[3], Material::plastic_green()));
                    index_buffer.push(TriangleMesh::new(parts[1], parts[3], parts[4], Material::plastic_green()));
                }
            }
        }

        Ok(Self {
            vertex_buffer,
            index_buffer,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        })
    }
}
