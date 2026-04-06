use std::ops::{Add, Mul};

#[derive(Clone, Copy)]
pub(crate) struct Vec2 {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

impl Vec2 {
    /// Creates a new Vec2.
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Calculates the dot product of two Vec2.
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y
    }

    /// Calculates the length (magnitude) of the Vec2.
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Returns a normalized version of the Vec2 (unit vector).
    /// Panics if the length is zero.
    pub fn norm(self) -> Self {
        let len = self.length();
        self * (1.0 / len)
    }

    /// Calculates the angle (in radians) between this Vec2 and another Vec2.
    pub fn angle(self, rhs: Self) -> f32 {
        let dot = self.dot(rhs);
        let len_product = self.length() * rhs.length();
        (dot / len_product).clamp(-1.0, 1.0).acos()
    }

    /// Linear interpolation between this Vec2 and another Vec2 with a weight t.
    /// Uses a vector-matrix multiplication style (weighted sum of 1-t and t).
    pub fn lerp(self, rhs: Self, t: f32) -> Self {
        let weights = [1.0 - t, t];
        Self {
            x: self.x * weights[0] + rhs.x * weights[1],
            y: self.y * weights[0] + rhs.y * weights[1],
        }
    }
}

impl Add for Vec2 {
    type Output = Self;
    /// Adds two Vec2 together component-wise.
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Self;
    /// Subtracts two Vec2 together component-wise.
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    /// Multiplies a Vec2 by a scalar value.
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Vec3 {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
}

impl Vec3 {
    /// Creates a new Vec3.
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Calculates the dot product of two Vec3.
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// Calculates the length (magnitude) of the Vec3.
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Returns a normalized version of the Vec3 (unit vector).
    /// Panics if the length is zero.
    pub fn norm(self) -> Self {
        let len = self.length();
        self * (1.0 / len)
    }

    /// Calculates the cross product of two Vec3.
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    /// Calculates the angle (in radians) between this Vec3 and another Vec3.
    pub fn angle(self, rhs: Self) -> f32 {
        let dot = self.dot(rhs);
        let len_product = self.length() * rhs.length();
        (dot / len_product).clamp(-1.0, 1.0).acos()
    }

    /// Linear interpolation between this Vec3 and another Vec3 with a weight t.
    /// Uses a vector-matrix multiplication style (weighted sum of 1-t and t).
    pub fn lerp(self, rhs: Self, t: f32) -> Self {
        let weights = [1.0 - t, t];
        Self {
            x: self.x * weights[0] + rhs.x * weights[1],
            y: self.y * weights[0] + rhs.y * weights[1],
            z: self.z * weights[0] + rhs.z * weights[1],
        }
    }
}

impl Add for Vec3 {
    type Output = Self;
    /// Adds two Vec3 together component-wise.
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Self;
    /// Subtracts two Vec3 together component-wise.
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    /// Multiplies a Vec3 by a scalar value.
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Vec4 {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
    pub(crate) w: f32,
}

impl Vec4 {
    /// Creates a new Vec4.
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Calculates the dot product of two Vec4.
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }

    /// Calculates the length (magnitude) of the Vec4.
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Returns a normalized version of the Vec4 (unit vector).
    /// Panics if the length is zero.
    pub fn norm(self) -> Self {
        let len = self.length();
        self * (1.0 / len)
    }

    /// Calculates the angle (in radians) between this Vec4 and another Vec4.
    pub fn angle(self, rhs: Self) -> f32 {
        let dot = self.dot(rhs);
        let len_product = self.length() * rhs.length();
        (dot / len_product).clamp(-1.0, 1.0).acos()
    }

    pub fn discard_w(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
            w: 0.0,
        }
    }

    /// Linear interpolation between this Vec4 and another Vec4 with a weight t.
    /// Uses a Mat4 product with weights for vector-matrix multiplication.
    pub fn lerp(self, rhs: Self, t: f32) -> Self {
        let m = Mat4::new([
            [self.x, rhs.x, 0.0, 0.0],
            [self.y, rhs.y, 0.0, 0.0],
            [self.z, rhs.z, 0.0, 0.0],
            [self.w, rhs.w, 0.0, 0.0],
        ]);
        let weights = Vec4::new(1.0 - t, t, 0.0, 0.0);
        m * weights
    }
}

impl Add for Vec4 {
    type Output = Self;
    /// Adds two Vec4 together component-wise.
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
            w: self.w + rhs.w,
        }
    }
}

impl std::ops::Sub for Vec4 {
    type Output = Self;
    /// Subtracts two Vec4 together component-wise.
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
            w: self.w - rhs.w,
        }
    }
}

impl Mul<f32> for Vec4 {
    type Output = Self;
    /// Multiplies a Vec4 by a scalar value.
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
            w: self.w * rhs,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Mat4 {
    pub data: [[f32; 4]; 4],
}

impl Mat4 {
    /// Creates a new Mat4 from a 2D array.
    pub fn new(data: [[f32; 4]; 4]) -> Self {
        Self { data }
    }

    /// Returns the identity matrix.
    pub fn identity() -> Self {
        Self {
            data: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Creates a rotation matrix from an axis and an angle (in radians).
    pub fn rotate(axis: Vec3, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let axis = axis.norm();
        let t = 1.0 - c;

        let x = axis.x;
        let y = axis.y;
        let z = axis.z;

        Self {
            data: [
                [
                    t * x * x + c,
                    t * x * y - s * z,
                    t * x * z + s * y,
                    0.0,
                ],
                [
                    t * x * y + s * z,
                    t * y * y + c,
                    t * y * z - s * x,
                    0.0,
                ],
                [
                    t * x * z - s * y,
                    t * y * z + s * x,
                    t * z * z + c,
                    0.0,
                ],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Creates a translation matrix from a Vec3.
    pub fn translate(translation: Vec3) -> Self {
        Self {
            data: [
                [1.0, 0.0, 0.0, translation.x],
                [0.0, 1.0, 0.0, translation.y],
                [0.0, 0.0, 1.0, translation.z],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Creates a scaling matrix from a Vec3.
    pub fn scale(scale: Vec3) -> Self {
        Self {
            data: [
                [scale.x, 0.0, 0.0, 0.0],
                [0.0, scale.y, 0.0, 0.0],
                [0.0, 0.0, scale.z, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Calculates the inverse of the Mat4.
    /// Returns None if the matrix is singular (determinant is zero).
    pub fn inverse(&self) -> Option<Mat4> {
        let m = self.data;
        let mut inv = [[0.0; 4]; 4];

        let s0 = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let s1 = m[0][0] * m[1][2] - m[0][2] * m[1][0];
        let s2 = m[0][0] * m[1][3] - m[0][3] * m[1][0];
        let s3 = m[0][1] * m[1][2] - m[0][2] * m[1][1];
        let s4 = m[0][1] * m[1][3] - m[0][3] * m[1][1];
        let s5 = m[0][2] * m[1][3] - m[0][3] * m[1][2];

        let c5 = m[2][2] * m[3][3] - m[2][3] * m[3][2];
        let c4 = m[2][1] * m[3][3] - m[2][3] * m[3][1];
        let c3 = m[2][1] * m[3][2] - m[2][2] * m[3][1];
        let c2 = m[2][0] * m[3][3] - m[2][3] * m[3][0];
        let c1 = m[2][0] * m[3][2] - m[2][2] * m[3][0];
        let c0 = m[2][0] * m[3][1] - m[2][1] * m[3][0];

        let det = s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0;

        if det == 0.0 {
            return None;
        }

        let inv_det = 1.0 / det;

        inv[0][0] = (m[1][1] * c5 - m[1][2] * c4 + m[1][3] * c3) * inv_det;
        inv[0][1] = (-m[0][1] * c5 + m[0][2] * c4 - m[0][3] * c3) * inv_det;
        inv[0][2] = (m[3][1] * s5 - m[3][2] * s4 + m[3][3] * s3) * inv_det;
        inv[0][3] = (-m[2][1] * s5 + m[2][2] * s4 - m[2][3] * s3) * inv_det;

        inv[1][0] = (-m[1][0] * c5 + m[1][2] * c2 - m[1][3] * c1) * inv_det;
        inv[1][1] = (m[0][0] * c5 - m[0][2] * c2 + m[0][3] * c1) * inv_det;
        inv[1][2] = (-m[3][0] * s5 + m[3][2] * s2 - m[3][3] * s1) * inv_det;
        inv[1][3] = (m[2][0] * s5 - m[2][2] * s2 + m[2][3] * s1) * inv_det;

        inv[2][0] = (m[1][0] * c4 - m[1][1] * c2 + m[1][3] * c0) * inv_det;
        inv[2][1] = (-m[0][0] * c4 + m[0][1] * c2 - m[0][3] * c0) * inv_det;
        inv[2][2] = (m[3][0] * s4 - m[3][1] * s2 + m[3][3] * s0) * inv_det;
        inv[2][3] = (-m[2][0] * s4 + m[2][1] * s2 - m[2][3] * s0) * inv_det;

        inv[3][0] = (-m[1][0] * c3 + m[1][1] * c1 - m[1][2] * c0) * inv_det;
        inv[3][1] = (m[0][0] * c3 - m[0][1] * c1 + m[0][2] * c0) * inv_det;
        inv[3][2] = (-m[3][0] * s3 + m[3][1] * s1 - m[3][2] * s0) * inv_det;
        inv[3][3] = (m[2][0] * s3 - m[2][1] * s1 + m[2][2] * s0) * inv_det;

        Some(Mat4 { data: inv })
    }

    /// Calculates the transpose of the Mat4.
    pub fn transpose(&self) -> Mat4 {
        let mut result = Mat4::default();
        for i in 0..4 {
            for j in 0..4 {
                result.data[i][j] = self.data[j][i];
            }
        }
        result
    }

    /// Calculates the determinant of the Mat4.
    pub fn determinant(&self) -> f32 {
        let m = self.data;

        let s0 = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let s1 = m[0][0] * m[1][2] - m[0][2] * m[1][0];
        let s2 = m[0][0] * m[1][3] - m[0][3] * m[1][0];
        let s3 = m[0][1] * m[1][2] - m[0][2] * m[1][1];
        let s4 = m[0][1] * m[1][3] - m[0][3] * m[1][1];
        let s5 = m[0][2] * m[1][3] - m[0][3] * m[1][2];

        let c5 = m[2][2] * m[3][3] - m[2][3] * m[3][2];
        let c4 = m[2][1] * m[3][3] - m[2][3] * m[3][1];
        let c3 = m[2][1] * m[3][2] - m[2][2] * m[3][1];
        let c2 = m[2][0] * m[3][3] - m[2][3] * m[3][0];
        let c1 = m[2][0] * m[3][2] - m[2][2] * m[3][0];
        let c0 = m[2][0] * m[3][1] - m[2][1] * m[3][0];

        s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0
    }
}

impl Add for Mat4 {
    type Output = Self;
    /// Adds two Mat4 together component-wise.
    fn add(self, rhs: Self) -> Self {
        let mut data = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                data[i][j] = self.data[i][j] + rhs.data[i][j];
            }
        }
        Self { data }
    }
}

impl Mul for Mat4 {
    type Output = Self;
    /// Multiplies two Mat4 matrices.
    fn mul(self, rhs: Self) -> Self {
        let mut data = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    data[i][j] += self.data[i][k] * rhs.data[k][j];
                }
            }
        }
        Self { data }
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;
    /// Multiplies a Mat4 by a Vec4.
    fn mul(self, rhs: Vec4) -> Vec4 {
        let x = self.data[0][0] * rhs.x + self.data[0][1] * rhs.y + self.data[0][2] * rhs.z + self.data[0][3] * rhs.w;
        let y = self.data[1][0] * rhs.x + self.data[1][1] * rhs.y + self.data[1][2] * rhs.z + self.data[1][3] * rhs.w;
        let z = self.data[2][0] * rhs.x + self.data[2][1] * rhs.y + self.data[2][2] * rhs.z + self.data[2][3] * rhs.w;
        let w = self.data[3][0] * rhs.x + self.data[3][1] * rhs.y + self.data[3][2] * rhs.z + self.data[3][3] * rhs.w;
        Vec4::new(x, y, z, w)
    }
}
