struct CombinedUniform {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    normal_matrix: mat3x3<f32>,
    _padding: f32,
}

@group(0) @binding(0) var<uniform> uniforms: CombinedUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) world_position: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
}

@vertex
fn vs_main(model_input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    let world_position = uniforms.model * vec4<f32>(model_input.position, 1.0);
    out.world_position = world_position.xyz;
    
    out.clip_position = uniforms.view_proj * world_position;
    
    // Use the proper normal matrix for transformation
    out.world_normal = normalize(uniforms.normal_matrix * model_input.normal);
    
    out.tex_coords = model_input.tex_coords;
    
    return out;
}

@group(1) @binding(0) var t_diffuse: texture_2d<f32>;
@group(1) @binding(1) var s_diffuse: sampler;
@group(1) @binding(2) var t_metallic_roughness: texture_2d<f32>;
@group(1) @binding(3) var t_normal: texture_2d<f32>;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let light_dir = normalize(vec3<f32>(1.0, 1.0, 1.0));
    let light_color = vec3<f32>(1.0, 1.0, 1.0);
    let ambient_strength = 0.3;
    
    let texture_color = textureSample(t_diffuse, s_diffuse, in.tex_coords);
    let normal = normalize(in.world_normal);
    
    // Basic lighting calculation
    let diffuse = max(dot(normal, light_dir), 0.0);
    let ambient = ambient_strength * light_color;
    let lighting = ambient + diffuse * light_color;
    
    // Apply lighting to the base color
    let lit_color = texture_color.rgb * lighting;
    
    // Handle alpha more strictly
    let final_alpha = texture_color.a;
    
    // Discard fragments with very low alpha to avoid depth sorting issues
    if (final_alpha < 0.01) {
        discard;
    }
    
    return vec4<f32>(lit_color, final_alpha);
}