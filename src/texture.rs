use std::path::Path;
use wgpu::{*, Device, Queue, BindGroupLayout};
use image::GenericImageView;

pub struct MaterialTextures {
    pub base_color: Option<TextureView>,
    pub metallic_roughness: Option<TextureView>,
    pub normal: Option<TextureView>,
    pub bind_group: BindGroup,
    pub is_transparent: bool,
    pub alpha_cutoff: f32,
}

pub struct TextureManager {
    pub materials: Vec<MaterialTextures>,
    pub sampler: Sampler,
    pub default_texture: TextureView,
}

impl TextureManager {
    pub fn new(device: &Device, queue: &Queue, layout: &BindGroupLayout, gltf_path: &str) -> Self {
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat, 
            address_mode_w: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Nearest,
            mipmap_filter: FilterMode::Nearest,
            ..Default::default()
        });

        let default_texture = Self::create_default(device, queue);
        let mut tm = Self { materials: Vec::new(), sampler, default_texture };
        tm.load_gltf(device, queue, layout, gltf_path);
        tm
    }

    fn create_default(device: &Device, queue: &Queue) -> TextureView {
        let size = Extent3d { width: 1, height: 1, depth_or_array_layers: 1 };
        let texture = device.create_texture(&TextureDescriptor {
            size, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb, 
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            label: Some("default"), view_formats: &[],
        });
        queue.write_texture(
            ImageCopyTexture { aspect: TextureAspect::All, texture: &texture, mip_level: 0, origin: Origin3d::ZERO },
            &[255, 255, 255, 255],
            ImageDataLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) },
            size,
        );
        texture.create_view(&TextureViewDescriptor::default())
    }

    fn load_texture(&self, device: &Device, queue: &Queue, path: &str) -> Option<TextureView> {
        let img = image::open(path).ok()?;
        let rgba = img.to_rgba8();
        let (w, h) = img.dimensions();
        let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let texture = device.create_texture(&TextureDescriptor {
            size, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            label: None, view_formats: &[],
        });
        queue.write_texture(
            ImageCopyTexture { aspect: TextureAspect::All, texture: &texture, mip_level: 0, origin: Origin3d::ZERO },
            &rgba,
            ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) },
            size,
        );
        Some(texture.create_view(&TextureViewDescriptor::default()))
    }

    fn texture_has_alpha(&self, path: &str) -> bool {
        if let Ok(img) = image::open(path) {
            match img.color() {
                image::ColorType::La8 | image::ColorType::La16 |
                image::ColorType::Rgba8 | image::ColorType::Rgba16 |
                image::ColorType::Rgba32F => img.to_rgba8().pixels().any(|p| p[3] < 255),
                _ => false,
            }
        } else {
            false
        }
    }

    fn load_gltf(&mut self, device: &Device, queue: &Queue, layout: &BindGroupLayout, path: &str) {
        if let Ok((gltf, _, _)) = gltf::import(path) {
            let base = Path::new(path).parent().unwrap();
            for mat in gltf.materials() {
                let mut base_color = None;
                let mut metallic_roughness = None;
                let mut normal = None;
                let mut is_transparent = false;
                let mut alpha_cutoff = 0.5;
                let pbr = mat.pbr_metallic_roughness();
                let base_color_factor = pbr.base_color_factor();

                match mat.alpha_mode() {
                    gltf::material::AlphaMode::Blend => is_transparent = true,
                    gltf::material::AlphaMode::Mask => {
                        is_transparent = true;
                        alpha_cutoff = mat.alpha_cutoff().unwrap_or(0.5);
                    }
                    gltf::material::AlphaMode::Opaque => {
                        if base_color_factor[3] < 1.0 {
                            is_transparent = true;
                        }
                    }
                }

                if let Some(info) = pbr.base_color_texture() {
                    if let gltf::image::Source::Uri { uri, .. } = info.texture().source().source() {
                        let texture_path = base.join(uri);
                        if let Some(texture_path) = texture_path.to_str() {
                            base_color = self.load_texture(device, queue, texture_path);
                            if !is_transparent {
                                is_transparent = self.texture_has_alpha(texture_path);
                            }
                        }
                    }
                }

                if let Some(info) = pbr.metallic_roughness_texture() {
                    if let gltf::image::Source::Uri { uri, .. } = info.texture().source().source() {
                        let texture_path = base.join(uri);
                        if let Some(texture_path) = texture_path.to_str() {
                            metallic_roughness = self.load_texture(device, queue, texture_path);
                        }
                    }
                }

                if let Some(info) = mat.normal_texture() {
                    if let gltf::image::Source::Uri { uri, .. } = info.texture().source().source() {
                        let texture_path = base.join(uri);
                        if let Some(texture_path) = texture_path.to_str() {
                            normal = self.load_texture(device, queue, texture_path);
                        }
                    }
                }

                let bg = device.create_bind_group(&BindGroupDescriptor {
                    layout, label: None,
                    entries: &[
                        BindGroupEntry { binding: 0, resource: BindingResource::TextureView(base_color.as_ref().unwrap_or(&self.default_texture)) },
                        BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.sampler) },
                        BindGroupEntry { binding: 2, resource: BindingResource::TextureView(metallic_roughness.as_ref().unwrap_or(&self.default_texture)) },
                        BindGroupEntry { binding: 3, resource: BindingResource::TextureView(normal.as_ref().unwrap_or(&self.default_texture)) },
                    ],
                });

                self.materials.push(MaterialTextures {
                    base_color,
                    metallic_roughness,
                    normal,
                    bind_group: bg,
                    is_transparent,
                    alpha_cutoff,
                });
            }
        }

        if self.materials.is_empty() {
            let bg = device.create_bind_group(&BindGroupDescriptor {
                layout, label: None,
                entries: &[
                    BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&self.default_texture) },
                    BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.sampler) },
                    BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&self.default_texture) },
                    BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&self.default_texture) },
                ],
            });

            self.materials.push(MaterialTextures {
                base_color: None,
                metallic_roughness: None,
                normal: None,
                bind_group: bg,
                is_transparent: false,
                alpha_cutoff: 0.5,
            });
        }
    }
}
