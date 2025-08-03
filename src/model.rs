use std::path::Path;
use wgpu::{VertexBufferLayout, VertexStepMode, VertexAttribute, VertexFormat};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tex_coords: [f32; 2],
}

impl Vertex {
    const ATTRIBUTES: [VertexAttribute; 3] = [
        VertexAttribute { offset: 0, shader_location: 0, format: VertexFormat::Float32x3 },
        VertexAttribute { offset: 12, shader_location: 1, format: VertexFormat::Float32x3 },
        VertexAttribute { offset: 24, shader_location: 2, format: VertexFormat::Float32x2 },
    ];

    pub fn desc() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: 32,
            step_mode: VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

#[derive(Clone)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material_index: usize,
}

#[derive(Clone)]
pub struct Model {
    pub meshes: Vec<Mesh>,
}

impl Model {
    pub fn load_gltf<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let (gltf, buffers, _) = gltf::import(path)?;
        let mut meshes = Vec::new();

        for mesh in gltf.meshes() {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
                let material_index = primitive.material().index().unwrap_or(0);

                let positions: Vec<[f32; 3]> = reader.read_positions()
                    .ok_or("No positions found")?.collect();
                let normals: Vec<[f32; 3]> = reader.read_normals()
                    .map(|iter| iter.collect())
                    .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);
                let tex_coords: Vec<[f32; 2]> = reader.read_tex_coords(0)
                    .map(|iter| iter.into_f32().collect())
                    .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);

                let vertices: Vec<Vertex> = positions.iter().zip(normals.iter()).zip(tex_coords.iter())
                    .map(|((pos, norm), tex)| Vertex { 
                        position: *pos, 
                        normal: *norm, 
                        tex_coords: *tex 
                    })
                    .collect();

                let indices: Vec<u32> = if let Some(idx_reader) = reader.read_indices() {
                    idx_reader.into_u32().collect()
                } else {
                    (0..positions.len()).step_by(3)
                        .filter(|&i| i + 2 < positions.len())
                        .flat_map(|i| [i as u32, (i + 1) as u32, (i + 2) as u32])
                        .collect()
                };

                meshes.push(Mesh {
                    vertices,
                    indices,
                    material_index,
                });
            }
        }

        if meshes.is_empty() { 
            return Ok(Self::triangle());
        }
        
        Ok(Model { meshes })
    }

    pub fn triangle() -> Self {
        Model {
            meshes: vec![Mesh {
                vertices: vec![
                    Vertex { position: [0.0, 0.5, 0.0], normal: [0.0, 0.0, 1.0], tex_coords: [0.5, 0.0] },
                    Vertex { position: [-0.5, -0.5, 0.0], normal: [0.0, 0.0, 1.0], tex_coords: [0.0, 1.0] },
                    Vertex { position: [0.5, -0.5, 0.0], normal: [0.0, 0.0, 1.0], tex_coords: [1.0, 1.0] },
                ],
                indices: vec![0, 1, 2],
                material_index: 0,
            }]
        }
    }
}