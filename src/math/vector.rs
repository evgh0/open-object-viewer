use std::ops::Mul;

type Scalar = f32;

#[derive(Default, Copy, Clone, Debug)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {

    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    pub fn scalar(&self, rhs: &Scalar) -> Vec4 {
        Vec4 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
            w: self.w * rhs,
        }
    }

    pub(crate) fn dot(&self, rhs: &Vec4) -> Scalar {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }

    pub(crate) fn cross(&self, rhs: &Vec4) -> Vec4 {
        Vec4 {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
            w: 0.0
        }
    }

    pub(crate) fn normalize(&self) -> Vec4 {
        let l = self.length();
        Vec4 {
            x: self.x / l,
            y: self.y / l,
            z: self.z / l,
            w: self.w / l,
        }
    }
    fn length(&self) -> Scalar {
        self.dot(self).sqrt()
    }

    fn normalized(&self) -> Vec4 {
        let length = self.length();

        Vec4 {
            x: self.x / length,
            y: self.y / length,
            z: self.z / length,
            w: 0.0
        }
    }
}
