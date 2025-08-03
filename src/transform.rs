use glam::{Mat4, Vec3, Quat};
use bytemuck::{Pod, Zeroable};

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub fn identity() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    pub fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self {
            translation: Vec3::new(x, y, z),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    pub fn translate(&mut self, delta: Vec3) {
        self.translation += delta;
    }

    pub fn rotate(&mut self, axis: Vec3, angle: f32) {
        let rotation = Quat::from_axis_angle(axis, angle);
        self.rotation = rotation * self.rotation;
    }

    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

    pub fn normal_matrix(&self) -> glam::Mat3 {
        let mat = self.matrix();
        let mat3 = glam::Mat3::from_cols(
            mat.x_axis.truncate(),
            mat.y_axis.truncate(),
            mat.z_axis.truncate(),
        );
        mat3.inverse().transpose()
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct CombinedUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4],
    pub normal_matrix: [[f32; 3]; 3],
    pub _padding: [f32; 23],
}

impl CombinedUniforms {
    pub fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            model: Mat4::IDENTITY.to_cols_array_2d(),
            normal_matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            _padding: [0.0; 23],
        }
    }

    pub fn update_view_proj(&mut self, matrix: Mat4) {
        self.view_proj = matrix.to_cols_array_2d();
    }

    pub fn update_from_transform(&mut self, transform: &Transform) {
        let model_matrix = transform.matrix();
        let normal_matrix = transform.normal_matrix();
        
        self.model = model_matrix.to_cols_array_2d();
        self.normal_matrix = normal_matrix.to_cols_array_2d();
    }
}