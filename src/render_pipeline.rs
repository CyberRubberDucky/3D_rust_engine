use wgpu::{
    BlendState, ColorTargetState, ColorWrites, FragmentState, MultisampleState,
    PipelineLayoutDescriptor, RenderPipeline, RenderPipelineDescriptor, 
    ShaderModuleDescriptor, ShaderSource, VertexState, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, 
    BufferBindingType, ShaderStages, PrimitiveState, PrimitiveTopology,
    CommandEncoderDescriptor, LoadOp, Operations, RenderPassColorAttachment,
    RenderPassDescriptor, StoreOp, TextureViewDescriptor, Color, Buffer, BindGroup,
    SurfaceError, TextureSampleType, TextureViewDimension, SamplerBindingType,
    DepthStencilState, CompareFunction, DepthBiasState, StencilState,
    BlendComponent, BlendFactor, BlendOperation, Texture, TextureDescriptor,
    TextureDimension, TextureFormat, TextureUsages,
};

use crate::model::Vertex;
use crate::hardware_setup::HardwareSetup;

pub struct RenderPipelineBuilder;

impl RenderPipelineBuilder {
    pub fn create_camera_bind_group_layout(device: &wgpu::Device) -> BindGroupLayout {
        device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("camera_bind_group_layout"),
        })
    }

    pub fn create_texture_bind_group_layout(device: &wgpu::Device) -> BindGroupLayout {
        device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        multisampled: false,
                        view_dimension: TextureViewDimension::D2,
                        sample_type: TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        multisampled: false,
                        view_dimension: TextureViewDimension::D2,
                        sample_type: TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 3,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        multisampled: false,
                        view_dimension: TextureViewDimension::D2,
                        sample_type: TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
            ],
            label: Some("texture_bind_group_layout"),
        })
    }

    // Create depth texture for proper depth testing
    pub fn create_depth_texture(device: &wgpu::Device, width: u32, height: u32) -> (Texture, wgpu::TextureView) {
        let depth_texture = device.create_texture(&TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let depth_view = depth_texture.create_view(&TextureViewDescriptor::default());
        (depth_texture, depth_view)
    }

    // Create pipeline for opaque objects
    pub fn create_opaque_render_pipeline(
        hardware: &HardwareSetup,
        shader_source: &str,
        camera_bind_group_layout: &BindGroupLayout,
        texture_bind_group_layout: &BindGroupLayout,
    ) -> RenderPipeline {
        let shader = hardware.device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Opaque Shader"),
            source: ShaderSource::Wgsl(shader_source.into()),
        });

        let render_pipeline_layout = hardware.device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Opaque Render Pipeline Layout"),
            bind_group_layouts: &[
                camera_bind_group_layout,
                texture_bind_group_layout,
            ],
            push_constant_ranges: &[],
        });

        hardware.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Opaque Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(ColorTargetState {
                    format: hardware.config.format,
                    blend: Some(BlendState::REPLACE), // No blending for opaque objects
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: true, // Write to depth buffer
                depth_compare: CompareFunction::Less,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        })
    }

    // Create pipeline for transparent objects
    pub fn create_transparent_render_pipeline(
        hardware: &HardwareSetup,
        shader_source: &str,
        camera_bind_group_layout: &BindGroupLayout,
        texture_bind_group_layout: &BindGroupLayout,
    ) -> RenderPipeline {
        let shader = hardware.device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Transparent Shader"),
            source: ShaderSource::Wgsl(shader_source.into()),
        });

        let render_pipeline_layout = hardware.device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Transparent Render Pipeline Layout"),
            bind_group_layouts: &[
                camera_bind_group_layout,
                texture_bind_group_layout,
            ],
            push_constant_ranges: &[],
        });

        hardware.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Transparent Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(ColorTargetState {
                    format: hardware.config.format,
                    blend: Some(BlendState {
                        color: BlendComponent {
                            src_factor: BlendFactor::SrcAlpha,
                            dst_factor: BlendFactor::OneMinusSrcAlpha,
                            operation: BlendOperation::Add,
                        },
                        alpha: BlendComponent {
                            src_factor: BlendFactor::One,
                            dst_factor: BlendFactor::OneMinusSrcAlpha,
                            operation: BlendOperation::Add,
                        },
                    }),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, // Disable back-face culling for transparent objects
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: false, // Don't write to depth buffer for transparent objects
                depth_compare: CompareFunction::Less,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        })
    }

    // Legacy method - kept for compatibility but recommend using separate pipelines
    pub fn create_render_pipeline(
        hardware: &HardwareSetup,
        shader_source: &str,
        camera_bind_group_layout: &BindGroupLayout,
        texture_bind_group_layout: &BindGroupLayout,
    ) -> RenderPipeline {
        Self::create_transparent_render_pipeline(
            hardware,
            shader_source,
            camera_bind_group_layout,
            texture_bind_group_layout,
        )
    }

    pub fn render_meshes_with_transparency(
        hardware: &HardwareSetup,
        opaque_pipeline: &RenderPipeline,
        transparent_pipeline: &RenderPipeline,
        camera_bind_group: &BindGroup,
        meshes: &[(Buffer, Buffer, u32, usize, bool)], // Added bool for is_transparent
        materials: &[&BindGroup],
        depth_view: &wgpu::TextureView,
    ) -> Result<(), SurfaceError> {
        let output = hardware.surface.get_current_texture()?;
        let view = output.texture.create_view(&TextureViewDescriptor::default());

        let mut encoder = hardware.device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // First pass: Render opaque objects
            render_pass.set_pipeline(opaque_pipeline);
            render_pass.set_bind_group(0, camera_bind_group, &[]);

            for (vertex_buffer, index_buffer, num_indices, material_index, is_transparent) in meshes {
                if !is_transparent {
                    let material_bind_group = &materials[*material_index.min(&(materials.len() - 1))];
                    render_pass.set_bind_group(1, material_bind_group, &[]);
                    render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                    render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    render_pass.draw_indexed(0..*num_indices, 0, 0..1);
                }
            }

            // Second pass: Render transparent objects (back to front sorted would be ideal)
            render_pass.set_pipeline(transparent_pipeline);
            render_pass.set_bind_group(0, camera_bind_group, &[]);

            for (vertex_buffer, index_buffer, num_indices, material_index, is_transparent) in meshes {
                if *is_transparent {
                    let material_bind_group = &materials[*material_index.min(&(materials.len() - 1))];
                    render_pass.set_bind_group(1, material_bind_group, &[]);
                    render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                    render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    render_pass.draw_indexed(0..*num_indices, 0, 0..1);
                }
            }
        }

        hardware.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    // Legacy render method - kept for compatibility
    pub fn render_meshes(
        hardware: &HardwareSetup,
        pipeline: &RenderPipeline,
        camera_bind_group: &BindGroup,
        meshes: &[(Buffer, Buffer, u32, usize)],
        materials: &[&BindGroup], 
    ) -> Result<(), SurfaceError> {
        let output = hardware.surface.get_current_texture()?;
        let view = output.texture.create_view(&TextureViewDescriptor::default());

        let mut encoder = hardware.device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            render_pass.set_pipeline(pipeline);
            render_pass.set_bind_group(0, camera_bind_group, &[]);

            for (vertex_buffer, index_buffer, num_indices, material_index) in meshes {
                let material_bind_group = &materials[*material_index.min(&(materials.len() - 1))];
                render_pass.set_bind_group(1, material_bind_group, &[]);
                render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..*num_indices, 0, 0..1);
            }
        }

        hardware.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}