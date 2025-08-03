use std::sync::Arc;
use winit::{event_loop::EventLoop, window::WindowBuilder};
use glam::Vec3;

mod hardware_setup;
mod camera_rig;
mod render_pipeline;
mod texture;
mod model;
mod transform;
mod entity;
mod wgpu_window;

use transform::Transform;
use entity::MoveForward;
use wgpu_window::Engine;

#[tokio::main]
async fn main() {
    let event_loop = EventLoop::new().unwrap();
    let window = Arc::new(
        WindowBuilder::new()
            .with_title("3D Engine")
            .build(&event_loop)
            .unwrap(),
    );

    let shader_source = include_str!("shader.wgsl");
    let mut engine = Engine::new(window, shader_source).await;

    // Configure model path here in main
    let car_model_path = "models/aporace_muscle_car/scene.gltf";
    
    // You can also load from command line arguments:
    // let args: Vec<String> = std::env::args().collect();
    // let car_model_path = if args.len() > 1 {
    //     &args[1]
    // } else {
    //     "models/aporace_muscle_car/scene.gltf"  // Default fallback
    // };

    let car = engine.spawn_with_script(
        Transform::from_xyz(5.0, 0.0, 0.0),
        car_model_path,  // Now configurable in main
        MoveForward { speed: 10.0 }
    );

    // You can easily spawn multiple different models:
    // let tree = engine.spawn_with_model(
    //     Transform::from_xyz(-3.0, 0.0, 2.0),
    //     "models/tree/scene.gltf"
    // );

    // Move entities around if needed
    // if let Some(transform) = engine.get_transform(car) {
    //     transform.translate(Vec3::new(0.0, 0.0, 1.0));
    //     transform.rotate(Vec3::Y, 45.0_f32.to_radians());
    // }

    engine.run(event_loop);
}