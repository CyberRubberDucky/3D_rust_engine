use std::{sync::Arc, time::Instant};
use wgpu::{Buffer, BufferUsages, SurfaceError, BindGroup, BindGroupDescriptor, BindGroupEntry, util::DeviceExt};
use winit::{
    dpi::PhysicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};
use glam::Vec3;

use crate::{
    hardware_setup::HardwareSetup,
    camera_rig::CameraRig,
    render_pipeline::RenderPipelineBuilder,
    texture::TextureManager,
    transform::{Transform, CombinedUniforms},
    entity::{World, EntityId, MoveForward},
};

pub struct Engine {
    hardware: HardwareSetup,
    size: PhysicalSize<u32>,
    window: Arc<Window>,
    opaque_pipeline: wgpu::RenderPipeline,
    transparent_pipeline: wgpu::RenderPipeline,
    camera_uniform_buffer: Buffer,
    camera_bind_group: BindGroup,
    camera_uniforms: CombinedUniforms,
    texture_manager: TextureManager,
    camera_rig: CameraRig,
    last_frame_time: Instant,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    world: World,
}

impl Engine {
    pub async fn new(window: Arc<Window>, shader_source: &str) -> Self {
        let size = window.inner_size();
        let hardware = HardwareSetup::new(Arc::clone(&window), size).await;

        let camera_rig = CameraRig::new(
            Vec3::ZERO,
            10.0,
            45.0_f32.to_radians(),
            size.width as f32 / size.height as f32,
        );

        let camera_bind_group_layout = RenderPipelineBuilder::create_camera_bind_group_layout(&hardware.device);
        let texture_bind_group_layout = RenderPipelineBuilder::create_texture_bind_group_layout(&hardware.device);

        let mut camera_uniforms = CombinedUniforms::new();
        camera_uniforms.update_view_proj(camera_rig.build_view_projection_matrix());

        let camera_uniform_buffer = hardware.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Combined Uniform Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniforms]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let camera_bind_group = hardware.device.create_bind_group(&BindGroupDescriptor {
            layout: &camera_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera_uniform_buffer.as_entire_binding(),
            }],
            label: Some("camera_bind_group"),
        });

        let texture_manager = TextureManager::new(
            &hardware.device,
            &hardware.queue,
            &texture_bind_group_layout,
            "models/aporace_muscle_car/scene.gltf", // Default texture path
        );

        let (depth_texture, depth_view) = RenderPipelineBuilder::create_depth_texture(
            &hardware.device,
            size.width,
            size.height,
        );

        let opaque_pipeline = RenderPipelineBuilder::create_opaque_render_pipeline(
            &hardware,
            shader_source,
            &camera_bind_group_layout,
            &texture_bind_group_layout,
        );

        let transparent_pipeline = RenderPipelineBuilder::create_transparent_render_pipeline(
            &hardware,
            shader_source,
            &camera_bind_group_layout,
            &texture_bind_group_layout,
        );

        Self {
            hardware,
            size,
            window,
            opaque_pipeline,
            transparent_pipeline,
            camera_uniform_buffer,
            camera_bind_group,
            camera_uniforms,
            texture_manager,
            camera_rig,
            last_frame_time: Instant::now(),
            depth_texture,
            depth_view,
            world: World::new(),
        }
    }

    // Bevy-like API methods
    pub fn spawn(&mut self, transform: Transform) -> EntityId {
        self.world.spawn(transform).build()
    }

    pub fn spawn_with_model(&mut self, transform: Transform, model_path: &str) -> EntityId {
        self.world.spawn(transform).with_model(model_path).build()
    }

    pub fn spawn_with_script<S: crate::entity::Script + 'static>(&mut self, transform: Transform, model_path: &str, script: S) -> EntityId {
        self.world.spawn(transform)
            .with_model(model_path)
            .with_script(script)
            .build()
    }

    pub fn get_transform(&mut self, entity_id: EntityId) -> Option<&mut Transform> {
        self.world.get_transform(entity_id)
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.hardware.reconfigure_surface(new_size);
            self.camera_rig.update_aspect_ratio(new_size);
            
            let (depth_texture, depth_view) = RenderPipelineBuilder::create_depth_texture(
                &self.hardware.device,
                new_size.width,
                new_size.height,
            );
            self.depth_texture = depth_texture;
            self.depth_view = depth_view;
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let delta_time = (now - self.last_frame_time).as_secs_f32();
        self.last_frame_time = now;

        // Update scripts
        self.world.update_scripts(delta_time);

        // Update camera
        self.camera_uniforms.update_view_proj(self.camera_rig.build_view_projection_matrix());

        self.hardware.queue.write_buffer(
            &self.camera_uniform_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniforms]),
        );
    }

    pub fn render(&mut self) -> Result<(), SurfaceError> {
        let entities = self.world.get_renderable_entities();
        if entities.is_empty() {
            return Ok(());
        }

        // Convert entities to render data
        let mut meshes = Vec::new();
        for (entity_id, transform, model_component) in entities {
            for (mesh_idx, mesh) in model_component.model.meshes.iter().enumerate() {
                // Create buffers for this mesh (in a real engine, you'd cache these)
                let vertex_buffer = self.hardware.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("Vertex Buffer {:?}_{}", entity_id, mesh_idx)),
                    contents: bytemuck::cast_slice(&mesh.vertices),
                    usage: BufferUsages::VERTEX,
                });

                let mut fixed_indices = mesh.indices.clone();
                for chunk in fixed_indices.chunks_exact_mut(3) {
                    chunk.swap(0, 2);
                }

                let index_buffer = self.hardware.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("Index Buffer {:?}_{}", entity_id, mesh_idx)),
                    contents: bytemuck::cast_slice(&fixed_indices),
                    usage: BufferUsages::INDEX,
                });

                let is_transparent = if mesh.material_index < self.texture_manager.materials.len() {
                    self.texture_manager.materials[mesh.material_index].is_transparent
                } else {
                    false
                };

                meshes.push((vertex_buffer, index_buffer, fixed_indices.len() as u32, mesh.material_index, is_transparent, *transform));
            }
        }

        // Collect material bind groups separately to avoid borrow conflicts
        let material_count = self.texture_manager.materials.len();
        let mut material_bind_groups = Vec::with_capacity(material_count);
        for i in 0..material_count {
            material_bind_groups.push(&self.texture_manager.materials[i].bind_group);
        }

        self.render_meshes_with_transforms(&meshes, &material_bind_groups)
    }

    fn render_meshes_with_transforms(
        &self, // Changed from &mut self to &self
        meshes: &[(Buffer, Buffer, u32, usize, bool, Transform)],
        materials: &[&BindGroup],
    ) -> Result<(), SurfaceError> {
        let output = self.hardware.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.hardware.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Render opaque objects
            render_pass.set_pipeline(&self.opaque_pipeline);
            
            for (vertex_buffer, index_buffer, num_indices, material_index, is_transparent, transform) in meshes {
                if !is_transparent {
                    // Update uniforms with this object's transform
                    let mut updated_uniforms = self.camera_uniforms;
                    updated_uniforms.update_from_transform(transform);
                    self.hardware.queue.write_buffer(
                        &self.camera_uniform_buffer,
                        0,
                        bytemuck::cast_slice(&[updated_uniforms]),
                    );

                    render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                    let material_bind_group = &materials[*material_index.min(&(materials.len() - 1))];
                    render_pass.set_bind_group(1, material_bind_group, &[]);
                    render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                    render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    render_pass.draw_indexed(0..*num_indices, 0, 0..1);
                }
            }

            // Render transparent objects
            render_pass.set_pipeline(&self.transparent_pipeline);
            
            for (vertex_buffer, index_buffer, num_indices, material_index, is_transparent, transform) in meshes {
                if *is_transparent {
                    let mut updated_uniforms = self.camera_uniforms;
                    updated_uniforms.update_from_transform(transform);
                    self.hardware.queue.write_buffer(
                        &self.camera_uniform_buffer,
                        0,
                        bytemuck::cast_slice(&[updated_uniforms]),
                    );

                    render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                    let material_bind_group = &materials[*material_index.min(&(materials.len() - 1))];
                    render_pass.set_bind_group(1, material_bind_group, &[]);
                    render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                    render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    render_pass.draw_indexed(0..*num_indices, 0, 0..1);
                }
            }
        }

        self.hardware.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    pub fn run(mut self, event_loop: EventLoop<()>) {
        event_loop.run(move |event, target| {
            let camera_handled = self.camera_rig.handle_event(&event);

            match event {
                Event::WindowEvent { event, window_id } if window_id == self.window.id() && !camera_handled => {
                    match event {
                        WindowEvent::CloseRequested => target.exit(),
                        WindowEvent::Resized(size) => self.resize(size),
                        WindowEvent::RedrawRequested => {
                            self.update();
                            if let Err(e) = self.render() {
                                match e {
                                    SurfaceError::Lost => self.resize(self.size),
                                    SurfaceError::OutOfMemory => target.exit(),
                                    _ => eprintln!("Render error: {:?}", e),
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Event::AboutToWait => self.window.request_redraw(),
                _ => {}
            }
        }).expect("Event loop failed");
    }
}