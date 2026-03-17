use crate::math::vector::Vec4;
use std::ops::Mul;



#[derive(Default)]
pub struct Mat4 {
    data: [[f32; 4]; 4],
}

impl Mat4 {

    pub fn new(data: [[f32; 4]; 4]) -> Mat4 {
        Mat4 { data }
    }

    pub fn identity() -> Mat4 {
        Mat4 {
            data: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn vector_multiplication(&self, vec4: &Vec4) -> Vec4 {
        Vec4 {
            x: self.data[0][0] * vec4.x + self.data[0][1] * vec4.y + self.data[0][2] * vec4.z + self.data[0][3] * vec4.w,
            y: self.data[1][0] * vec4.x + self.data[1][1] * vec4.y + self.data[1][2] * vec4.z + self.data[1][3] * vec4.w,
            z: self.data[2][0] * vec4.x + self.data[2][1] * vec4.y + self.data[2][2] * vec4.z + self.data[2][3] * vec4.w,
            w: self.data[3][0] * vec4.x + self.data[3][1] * vec4.y + self.data[3][2] * vec4.z + self.data[3][3] * vec4.w,
        }
    }

    pub fn matrix_multiplication(&self, rhs: &Mat4) -> Mat4 {
        let mut result = Mat4::default();

        for i in 0..4 {
            for j in 0..4 {
                result.data[i][j] = self.data[i][0] * rhs.data[0][j]
                    + self.data[i][1] * rhs.data[1][j]
                    + self.data[i][2] * rhs.data[2][j]
                    + self.data[i][3] * rhs.data[3][j];
            }
        }

        result
    }

    pub fn transpose(&self) -> Mat4 {
        let mut result = Mat4::default();

        for i in 0..4 {
            for j in 0..4 {
                result.data[i][j] = self.data[j][i];
            }
        }

        result
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        self.matrix_multiplication(&rhs)
    }
}

impl Mul<&Mat4> for &Mat4 {
    type Output = Mat4;

    fn mul(self, rhs: &Mat4) -> Self::Output {
        self.matrix_multiplication(rhs)
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;

    fn mul(self, rhs: Vec4) -> Self::Output {
        self.vector_multiplication(&rhs)
    }
}

impl Mul<&Vec4> for &Mat4 {
    type Output = Vec4;

    fn mul(self, rhs: &Vec4) -> Self::Output {
        self.vector_multiplication(rhs)
    }
}
