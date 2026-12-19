// K102: the key chips, copied texel for texel onto the target (premultiplied) and faded by their opacity.
@group(0) @binding(0) var tag: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
};

@vertex fn vs_chip(@location(0) p: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) alpha: f32) -> Out {
    var o: Out;
    o.p = vec4<f32>(p, 0.0, 1.0);
    o.uv = uv;
    o.alpha = alpha;
    return o;
}

@fragment fn fs_chip(i: Out) -> @location(0) vec4<f32> {
    return textureSample(tag, samp, i.uv) * i.alpha;
}
