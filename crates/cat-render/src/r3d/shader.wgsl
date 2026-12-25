// three's MeshBasicMaterial: colour x vertex colour x map texel, alpha = opacity x texel alpha; and instanced key caps.
struct Globals {
    view_proj: mat4x4<f32>,
    px: vec2<f32>,
    on: f32,
    pad: f32,
    rim: vec4<f32>,
};
struct Draw {
    world: mat4x4<f32>,
    // rgb, opacity
    color: vec4<f32>,
    // x: has a map, y: vertex colours
    flags: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var<uniform> d: Draw;
@group(2) @binding(0) var map: texture_2d<f32>;
@group(2) @binding(1) var map_sampler: sampler;

struct MeshOut {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec3<f32>,
};

@vertex fn vs_mesh(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec3<f32>) -> MeshOut {
    var o: MeshOut;
    o.p = g.view_proj * d.world * vec4<f32>(pos, 1.0);
    o.uv = uv;
    o.color = color;
    return o;
}

@fragment fn fs_mesh(i: MeshOut) -> @location(0) vec4<f32> {
    // three uploads canvases with flipY: v = 1 is the canvas's top row, which is row 0 here.
    let texel = textureSample(map, map_sampler, vec2<f32>(i.uv.x, 1.0 - i.uv.y));
    var c = d.color.rgb * mix(vec3<f32>(1.0), i.color, d.flags.y);
    let t = mix(vec4<f32>(1.0), texel, d.flags.x);
    return vec4<f32>(c * t.rgb, d.color.a * t.a);
}

// Most of the cat: no map, no vertex colours.
@vertex fn vs_plain(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return g.view_proj * d.world * vec4<f32>(pos, 1.0);
}

@fragment fn fs_plain() -> @location(0) vec4<f32> {
    return d.color;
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
