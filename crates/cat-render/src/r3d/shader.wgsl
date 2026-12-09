// Flat-colour meshes (three's MeshBasicMaterial) and instanced key caps.
struct Globals {
    view_proj: mat4x4<f32>,
    px: vec2<f32>,
    on: f32,
    pad: f32,
    rim: vec4<f32>,
};
struct Draw {
    world: mat4x4<f32>,
    color: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var<uniform> d: Draw;

@vertex fn vs_mesh(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return g.view_proj * d.world * vec4<f32>(pos, 1.0);
}

@fragment fn fs_mesh() -> @location(0) vec4<f32> {
    return vec4<f32>(d.color.rgb, 1.0);
}

struct CapOut {
    @builtin(position) p: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex fn vs_cap(@location(0) pos: vec3<f32>, @location(1) offset: vec3<f32>, @location(2) color: vec3<f32>) -> CapOut {
    var o: CapOut;
    o.p = g.view_proj * d.world * vec4<f32>(pos + offset, 1.0);
    o.color = color;
    return o;
}

@fragment fn fs_cap(@location(0) color: vec3<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(color, 1.0);
}
