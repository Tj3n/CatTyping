// K53 native3d: flat-colour meshes (three's MeshBasicMaterial), instanced key caps, and the outline pass.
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
@group(0) @binding(1) var map: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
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

struct FullOut {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> FullOut {
    let x = select(-1.0, 3.0, i == 1u);
    let y = select(-1.0, 3.0, i == 2u);
    var o: FullOut;
    o.p = vec4<f32>(x, y, 0.0, 1.0);
    o.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return o;
}

// The model's outline shader: the scene, plus a rim where a neighbour 8 ways round at `px` covers it.
@fragment fn fs_outline(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let c = textureSample(map, samp, uv);
    var a = 0.0;
    for (var i = 0; i < 8; i++) {
        let k = f32(i) * 0.7853982;
        a = max(a, textureSample(map, samp, uv + vec2<f32>(cos(k), sin(k)) * g.px).a);
    }
    a *= g.on;
    return vec4<f32>(c.rgb + g.rim.rgb * a * (1.0 - c.a), c.a + a * (1.0 - c.a));
}
