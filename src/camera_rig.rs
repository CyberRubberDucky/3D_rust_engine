use glam::{Mat4, Vec3};
use winit::dpi::PhysicalSize;
use winit::event::{WindowEvent, Event, DeviceEvent};
use std::f32::consts::PI;

pub struct CameraRig {
    pub position: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub aspect_ratio: f32,
    pub near: f32,
    pub far: f32,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub mouse_sensitivity: f32,
    pub zoom_sensitivity: f32,
    pub min_distance: f32,
    pub max_distance: f32,
}

impl CameraRig {
    pub fn new(target: Vec3, distance: f32, fov: f32, aspect_ratio: f32) -> Self {
        Self {
            position: target + Vec3::new(0.0, 0.0, distance),
            target,
            fov,
            aspect_ratio,
            near: 0.1,
            far: 10000.0, 
            distance,
            yaw: 0.0,
            pitch: 0.0,
            mouse_sensitivity: 0.005,
            zoom_sensitivity: 0.1,
            min_distance: 1.0,
            max_distance: f32::INFINITY,
        }
    }

    pub fn default(aspect_ratio: f32) -> Self {
        Self::new(Vec3::ZERO, 10.0, 45.0_f32.to_radians(), aspect_ratio)
    }

    pub fn build_view_projection_matrix(&self) -> Mat4 {
        let view = Mat4::look_at_rh(self.position, self.target, Vec3::Y);
        let proj = Mat4::perspective_rh(self.fov, self.aspect_ratio, self.near, self.far);
        proj * view
    }

    pub fn update_aspect_ratio(&mut self, size: PhysicalSize<u32>) {
        match (size.width > 0, size.height > 0) {
            (true, true) => self.aspect_ratio = size.width as f32 / size.height as f32,
            _ => {}
        }
    }

    fn update_position(&mut self) {
        let x = self.distance * self.yaw.cos() * self.pitch.cos();
        let y = self.distance * self.pitch.sin();
        let z = self.distance * self.yaw.sin() * self.pitch.cos();
        
        self.position = self.target + Vec3::new(x, y, z);
    }

    pub fn handle_event(&mut self, event: &Event<()>) -> bool {
        match event {
            Event::WindowEvent { event, .. } => self.handle_window_event(event),
            _ => false,
        }
    }

    fn handle_window_event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::MouseWheel { delta, .. } => {
                match delta {
                    winit::event::MouseScrollDelta::PixelDelta(pos) => {
                        self.yaw += pos.x as f32 * self.mouse_sensitivity * 0.5;
                        self.pitch -= pos.y as f32 * self.mouse_sensitivity * 0.5;
                        self.pitch = self.pitch.clamp(-PI * 0.49, PI * 0.49);
                        self.update_position();
                        true
                    }
                    winit::event::MouseScrollDelta::LineDelta(_, y) => {
                        self.distance -= y * self.zoom_sensitivity * self.distance;
                        self.distance = self.distance.max(self.min_distance); 
                        self.update_position();
                        true
                    }
                }
            }
            WindowEvent::TouchpadMagnify { delta, .. } => {
                self.distance *= 1.0 - (*delta as f32 * self.zoom_sensitivity * 2.0);
                self.distance = self.distance.max(self.min_distance); 
                self.update_position();
                true
            }
            _ => false,
        }
    }


    pub fn set_target(&mut self, target: Vec3) {
        self.target = target;
        self.update_position();
    }

    pub fn set_distance(&mut self, distance: f32) {
        self.distance = distance.max(self.min_distance); 
        self.update_position();
    }

    pub fn set_angles(&mut self, yaw: f32, pitch: f32) {
        self.yaw = yaw;
        self.pitch = pitch.clamp(-PI * 0.49, PI * 0.49);
        self.update_position();
    }

}