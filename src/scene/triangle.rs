use crate::scene::mesh::Mesh;
use crate::scene::vertex::Vertex;

pub struct Triangle {
    pub i0: u32,
    pub i1: u32,
    pub i2: u32,
    pub material_id: u32,
}

impl Triangle {
    pub fn new(i0: u32, i1: u32, i2: u32, material_id: u32) -> Self {
        Self { i0, i1, i2, material_id }
    }

    pub fn map_vertices<F, K>(&self, func: F, mesh: &Mesh) -> [K; 3] where F: Fn(&Vertex) -> K {

        let v0 = &mesh.vertex_buffer[self.i0 as usize];
        let v1 = &mesh.vertex_buffer[self.i1 as usize];
        let v2 = &mesh.vertex_buffer[self.i2 as usize];

        [func(v0), func(v1), func(v2)]
    }

    fn consume_with_relish<F>(func: F)
        where F: FnOnce() -> String
    {
        // `func` consumes its captured variables, so it cannot be run more
        // than once.
        println!("Consumed: {}", func());

        println!("Delicious!");

        // Attempting to invoke `func()` again will throw a `use of moved
        // value` error for `func`.
    }
}