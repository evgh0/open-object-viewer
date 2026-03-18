use crate::mesh::Mesh;

pub(crate) struct Scene {
    pub(crate) meshes: Vec<Mesh>,
}

impl Scene {
    pub(crate) fn new(meshes: Vec<Mesh>) -> Self {
        Self {
            meshes
        }
    }
}