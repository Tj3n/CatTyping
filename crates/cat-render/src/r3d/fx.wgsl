// K104: the effects (cat_scene3d::fx). Each is a quad facing the camera, made from the vertex index (the beam: a
// ribbon or a cone from `at` to `to`); hash noise and maths give its shape and colours, no textures. The toon kinds (Puff, Flame, Ring, Chunk) draw in the scene pass, depth tested at their front,
// in flat steps lit from the upper left, with an ink edge as wide as the outline. The glow kinds (Spark, Glow, Flare,
// Mote, Beam, Wisp, Arc, Burst, Reticle, Splash, Cone, Lamp, Note, Screen, Drop, Bolt, Flake, Sun, Moon, Slash) draw over the outline as light with some cover: rgb x strength and
// alpha 0.7 x strength (1 in the beam's core), so they glow on a dark desktop and still tint a white page.

struct Cam {
    view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    // xyz: the camera's right and up (unit); w: clip units per world unit along them.
    right: vec4<f32>,
    up: vec4<f32>,
    // x: the ink's width in device pixels (the outline's radius); y: NDC units per device pixel, up the screen; zw:
    // the target's size, device pixels.
    px: vec4<f32>,
};
@group(0) @binding(0) var<uniform> cam: Cam;
// K119: the screen's picture (DrawList::screen): 128 x 96 palette numbers, a byte each, from the top left.
@group(0) @binding(1) var<uniform> picture: array<vec4<u32>, 768>;
const PICTURE = vec2<i32>(128, 96);
// The dark lines across the screen.
const LINES: f32 = 64.0;
const DARK_LINES: f32 = 48.0;

// The toy mouse's outline colour: the toon effects are inked as the robot and the mouse are.
const INK: u32 = 0x1c1d1au;
// A tone shows where the shape, moved up and left by this, still covers: the light comes from the upper left.
const LIGHT = vec2<f32>(0.13, -0.13);
// Seconds of a spark's motion its streak trails.
const STREAK: f32 = 0.05;
// The effects fade out over this much of the window's height before its edges, so none is cut off along a straight
// line (the robot stands near one).
const EDGE: f32 = 0.075;
// The beam's quad, in its half widths across: room for its aura.
const WIDE: f32 = 1.5;
// How far the beam goes on past its end, in its half widths there, fading out over the last half: a beam driven into
// the desk at a slant still reaches it (the crown of light where it goes in hides the rest).
const PAST: f32 = 1.0;
// The beam is cut off where it goes into the desk (y = 0), softly over this many world units.
const SINK: f32 = 0.1;

const TAU: f32 = 6.2831853;

const FLAME: u32 = 1u;
const RING: u32 = 2u;
const SPARK: u32 = 3u;
const FLARE: u32 = 5u;
const MOTE: u32 = 6u;
const BEAM: u32 = 7u;
const WISP: u32 = 8u;
const ARC: u32 = 9u;
const BURST: u32 = 10u;
const CHUNK: u32 = 11u;
const RETICLE: u32 = 12u;
const SPLASH: u32 = 13u;
const CONE: u32 = 14u;
const LAMP: u32 = 15u;
const NOTE: u32 = 16u;
const SCREEN: u32 = 17u;
const DROP: u32 = 18u;
const BOLT: u32 = 19u;
const FLAKE: u32 = 20u;
const SUN: u32 = 21u;
const MOON: u32 = 22u;
const SLASH: u32 = 23u;
const DARK: u32 = 7u;
const FIRE: u32 = 0u;
const SMOKE: u32 = 1u;
const WHITE: u32 = 6u;

// FxDraw, as fx.rs stages it.
struct Fx {
    // xyz: the centre (the beam's start), w: size.
    @location(0) at: vec4<f32>,
    // xyz: the beam's end, a spark's velocity or (x) an arc's sweep; w: spin (the beam: its far end's width).
    @location(1) to: vec4<f32>,
    // age, alpha, seed, kind x 8 + ramp.
    @location(2) life: vec4<f32>,
};

struct Out {
    @builtin(position) p: vec4<f32>,
    // The shape's coordinates, y up the screen: -1..1 across the quad. A spark's x runs tail to head; the beam's are
    // in its half widths at `at`, x from `at`.
    @location(0) q: vec2<f32>,
    // age, alpha, seed, and spin (a spark and the beam: their length over their half width).
    @location(1) life: vec4<f32>,
    // q units per device pixel.
    @location(2) px: f32,
    @location(3) @interpolate(flat) kind: u32,
    @location(4) @interpolate(flat) ramp: u32,
    // An arc's sweep, radians (0: all round); the beam's far half width over its near one.
    @location(5) @interpolate(flat) extra: f32,
    // The beam: the height over the desk, world units. The screen: how wild its picture is. The slash: its width.
    @location(6) high: f32,
};

fn hex(c: u32) -> vec3<f32> {
    return vec3<f32>(f32((c >> 16u) & 255u), f32((c >> 8u) & 255u), f32(c & 255u)) / 255.0;
}

// PCG: a well mixed u32.
fn hash(x: u32) -> u32 {
    let s = x * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}

fn unit(x: u32) -> f32 {
    return f32(hash(x) >> 8u) / 16777216.0;
}

// 0..1, the same for an effect's seed and part k every frame.
fn rand(seed: f32, k: u32) -> f32 {
    return unit(bitcast<u32>(seed) ^ (k * 0x9e3779b9u));
}

fn lattice(i: vec2<i32>) -> f32 {
    return unit(hash(bitcast<u32>(i.x)) ^ (bitcast<u32>(i.y) * 0x85ebca6bu));
}

// Value noise, 0..1, smooth.
fn noise(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = p - floor(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(lattice(i), lattice(i + vec2<i32>(1, 0)), u.x);
    let b = mix(lattice(i + vec2<i32>(0, 1)), lattice(i + vec2<i32>(1, 1)), u.x);
    return mix(a, b, u.y);
}

// `p` turned by -a: a shape drawn at the result turns by a.
fn turn(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c * p.x + s * p.y, c * p.y - s * p.x);
}

// A ramp's colours, lightest (hottest) first; past its end, its last.
fn tone(r: u32, k: u32) -> vec3<f32> {
    var c: array<u32, 5>;
    switch r {
        // Fire: the missiles' white, yellow, orange, red; a darker red for its shade.
        case 0u: { c = array<u32, 5>(0xffffffu, 0xffe45cu, 0xff8a1fu, 0xe8412cu, 0xa8301fu); }
        case 1u: { c = array<u32, 5>(0xb9b4aeu, 0x8d8680u, 0x5c5450u, 0x5c5450u, 0x5c5450u); }
        // Dust: a light warm grey.
        case 2u: { c = array<u32, 5>(0xf2ece2u, 0xd9cfc0u, 0xb3a693u, 0xb3a693u, 0xb3a693u); }
        // The cat's power.
        case 3u: { c = array<u32, 5>(0xffffffu, 0xb8fbffu, 0x4fe3ffu, 0x2a8cffu, 0x1f45c8u); }
        // Embers, then charcoal.
        case 4u: { c = array<u32, 5>(0xffb347u, 0xff7a1au, 0x2a2522u, 0x1a1715u, 0x1a1715u); }
        case 5u: { c = array<u32, 5>(0xff7a70u, 0xff3b30u, 0xb3121fu, 0xb3121fu, 0xb3121fu); }
        // Soot: dark smoke and charcoal.
        case 7u: { c = array<u32, 5>(0x5a5450u, 0x3a3532u, 0x24201eu, 0x24201eu, 0x24201eu); }
        default: { c = array<u32, 5>(0xffffffu, 0xeeeeeeu, 0xd6d6d6u, 0xd6d6d6u, 0xd6d6d6u); }
    }
    return hex(c[min(k, 4u)]);
}

// A ramp's glowing colours, blended: t 0 is its lightest.
fn glow_tone(r: u32, t: f32) -> vec3<f32> {
    var n = array<u32, 8>(4u, 3u, 3u, 5u, 2u, 3u, 1u, 3u);
    let last = n[min(r, 7u)] - 1u;
    let x = clamp(t, 0.0, 1.0) * f32(last);
    let k = min(u32(x), last);
    return mix(tone(r, k), tone(r, min(k + 1u, last)), x - f32(k));
}

fn kind_ramp(code: f32, o: ptr<function, Out>) {
    let c = u32(code + 0.5);
    (*o).kind = c / 8u;
    (*o).ramp = c % 8u;
}

// A quad facing the camera round `at`, `half` world units each way, moved `toward` the eye.
fn billboard(f: Fx, c: vec2<f32>, half: f32, toward: f32) -> Out {
    let at = f.at.xyz + normalize(cam.eye.xyz - f.at.xyz) * toward;
    var o: Out;
    o.p = cam.view_proj * vec4<f32>(at + (cam.right.xyz * c.x + cam.up.xyz * c.y) * half, 1.0);
    o.q = c;
    o.life = vec4<f32>(f.life.xyz, f.to.w);
    o.px = cam.px.y * (cam.view_proj * vec4<f32>(at, 1.0)).w / (cam.up.w * half);
    o.extra = f.to.x;
    kind_ramp(f.life.w, &o);
    return o;
}

// A streak: its round head at `at`, its tail trailing back along the velocity as the screen sees it.
fn spark_quad(f: Fx, c: vec2<f32>) -> Out {
    let v = vec2<f32>(dot(f.to.xyz, cam.right.xyz), dot(f.to.xyz, cam.up.xyz));
    let speed = length(v);
    let along = select(vec2<f32>(0.0, 1.0), v / speed, speed > 1e-5);
    let hw = max(f.at.w, 1e-6) * 0.5;
    let hl = speed * STREAK * 0.5 + hw;
    let s = along * (c.x * hl - (hl - hw)) + vec2<f32>(-along.y, along.x) * c.y * hw;
    var o: Out;
    o.p = cam.view_proj * vec4<f32>(f.at.xyz + cam.right.xyz * s.x + cam.up.xyz * s.y, 1.0);
    o.q = c;
    o.life = vec4<f32>(f.life.xyz, hl / hw);
    o.px = cam.px.y * (cam.view_proj * vec4<f32>(f.at.xyz, 1.0)).w / (cam.up.w * hw);
    o.extra = 0.0;
    kind_ramp(f.life.w, &o);
    return o;
}

// The beam: a ribbon from `at` to `to` facing the camera, `size` wide at `at` and `spin` wide at `to` (a cone; 0: as
// at `at`), round at `at` and going on past `to` as wide as there. A rectangle as wide as the wider end: q, in the near
// end's half widths, is then the same linear map on both triangles, and the shader narrows the cone.
fn beam_quad(f: Fx, c: vec2<f32>) -> Out {
    let hb = max(f.at.w, 1e-6) * 0.5;
    let far = select(hb, f.to.w * 0.5, f.to.w > 0.0);
    let w = max(hb, far) * WIDE;
    let axis = f.to.xyz - f.at.xyz;
    let len = length(axis);
    let dir = select(cam.right.xyz, axis / len, len > 1e-6);
    let side = cross(dir, cam.eye.xyz - (f.at.xyz + f.to.xyz) * 0.5);
    let across = select(cam.up.xyz, normalize(side), length(side) > 1e-6);
    let along = mix(-hb * WIDE, len + far * PAST, c.x * 0.5 + 0.5);
    let p = f.at.xyz + dir * along + across * c.y * w;
    var o: Out;
    o.p = cam.view_proj * vec4<f32>(p, 1.0);
    o.q = vec2<f32>(along / hb, c.y * w / hb);
    o.life = vec4<f32>(f.life.xyz, len / hb);
    o.px = cam.px.y * o.p.w / (cam.up.w * hb);
    o.extra = far / hb;
    o.high = p.y;
    kind_ramp(f.life.w, &o);
    return o;
}

// K119: the screen's plane, with room round it for its glow; q is -1..1 across the screen itself.
const SCREEN_ROOM: f32 = 1.12;
fn screen_quad(f: Fx, c: vec2<f32>) -> Out {
    let cy = cos(f.to.x);
    let sy = sin(f.to.x);
    let right = vec3<f32>(cy, 0.0, -sy);
    let half = max(f.at.w, 1e-6) * 0.5;
    let q = c * SCREEN_ROOM;
    var o: Out;
    o.p = cam.view_proj * vec4<f32>(f.at.xyz + (right * q.x + vec3<f32>(0.0, q.y * 0.75, 0.0)) * half, 1.0);
    o.q = q;
    o.life = vec4<f32>(f.life.xyz, f.to.w);
    o.px = cam.px.y * (cam.view_proj * vec4<f32>(f.at.xyz, 1.0)).w / (cam.up.w * half);
    o.extra = f.to.z;
    o.high = f.to.y;
    kind_ramp(f.life.w, &o);
    return o;
}

fn corner(v: u32) -> vec2<f32> {
    var c = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0));
    return c[v % 6u];
}

// Toon: moved toward the eye by half its size, so it is depth tested at its front and the cat does not slice it.
@vertex fn vs_toon(@builtin(vertex_index) v: u32, f: Fx) -> Out {
    let half = max(f.at.w, 1e-6) * 0.5;
    return billboard(f, corner(v), half, half);
}

@vertex fn vs_glow(@builtin(vertex_index) v: u32, f: Fx) -> Out {
    let kind = u32(f.life.w + 0.5) / 8u;
    if kind == BEAM || kind == CONE {
        return beam_quad(f, corner(v));
    }
    if kind == SCREEN {
        return screen_quad(f, corner(v));
    }
    if kind == SLASH {
        var o = billboard(f, corner(v), max(f.at.w, 1e-6) * 0.5, 0.0);
        o.high = f.to.y;
        return o;
    }
    if kind == SPARK || kind == DROP {
        return spark_quad(f, corner(v));
    }
    return billboard(f, corner(v), max(f.at.w, 1e-6) * 0.5, 0.0);
}

// ---- Toon ----

struct Toon {
    // > 0 inside the shape, then inside its lighter tones; any scale (their derivatives measure them in pixels).
    f: f32,
    mid: f32,
    lit: f32,
    // Shade, mid and lit tones.
    c0: vec3<f32>,
    c1: vec3<f32>,
    c2: vec3<f32>,
};

// A cartoon cloud: a disc and five bumps round it, placed by the seed.
fn cloud(q: vec2<f32>, seed: f32) -> f32 {
    var f = 0.54 - length(q);
    for (var k = 0u; k < 5u; k++) {
        let h = rand(seed, k);
        let a = seed * 2.4 + f32(k) * 1.2566 + h * 0.7;
        let c = vec2<f32>(cos(a), sin(a)) * (0.40 + 0.08 * h);
        f = max(f, 0.30 + 0.10 * rand(seed, k + 8u) - length(q - c));
    }
    return f;
}

fn tones(t: ptr<function, Toon>, r: u32, k: u32) {
    (*t).c2 = tone(r, k);
    (*t).c1 = tone(r, k + 1u);
    (*t).c0 = tone(r, k + 2u);
}

// Bites out of the edge from `start` to the end of its life, slowly at first; at 1 nothing is left.
fn worn(q: vec2<f32>, age: f32, seed: f32, start: f32) -> f32 {
    let e = max(age - start, 0.0) / (1.0 - start);
    return e * e * (0.7 + 0.35 * noise(q * 3.2 + seed));
}

// Smoke, dust or a fireball: a cloud that turns with its spin while its light stays up and left, worn away through
// the last 60 % of its life. Fire cools as it ages.
fn puff(i: Out) -> Toon {
    let age = i.life.x;
    let seed = i.life.z;
    let spin = i.life.w;
    let wear = worn(turn(i.q, spin), age, seed, 0.4);
    var t: Toon;
    t.f = cloud(turn(i.q, spin), seed) - wear;
    t.mid = cloud(turn(i.q + LIGHT, spin), seed) - wear;
    t.lit = cloud(turn(i.q + 2.2 * LIGHT, spin), seed) - 0.2 - wear;
    tones(&t, i.ramp, select(0u, u32(age * 2.99), i.ramp == FIRE));
    return t;
}

// The distance to a teardrop: a circle of radius r1 at the origin tapering up to one of r2 at height h (> r1 - r2).
fn teardrop(p: vec2<f32>, r1: f32, r2: f32, h: f32) -> f32 {
    let q = vec2<f32>(abs(p.x), p.y);
    let b = (r1 - r2) / h;
    let a = sqrt(1.0 - b * b);
    let k = dot(q, vec2<f32>(-b, a));
    if k < 0.0 {
        return length(q) - r1;
    }
    if k > a * h {
        return length(q - vec2<f32>(0.0, h)) - r2;
    }
    return dot(q, vec2<f32>(a, b)) - r1;
}

// The flame at screen coordinates q: a swaying teardrop, tip up at spin 0, that billows into a cloud (`billow` 0..1).
fn flame_shape(q: vec2<f32>, spin: f32, seed: f32, billow: f32) -> f32 {
    var p = turn(q, spin);
    p.x += (noise(vec2<f32>(p.y * 2.2 + seed, seed * 3.1)) - 0.5) * 0.3 * (p.y + 0.8);
    return mix(-teardrop(p + vec2<f32>(0.0, 0.35), 0.5, 0.06, 1.1), cloud(p, seed), billow);
}

// A tongue of fire that billows into a fireball, hotter inside (two smaller copies within) and cooling from white
// through yellow and orange to red for 60 % of its life; then smoke, lit from the upper left, wearing away.
fn flame(i: Out) -> Toon {
    let age = i.life.x;
    let seed = i.life.z;
    let spin = i.life.w;
    let billow = smoothstep(0.1, 0.5, age);
    let wear = worn(turn(i.q, spin), age, seed, 0.6);
    var t: Toon;
    t.f = flame_shape(i.q, spin, seed, billow) - wear;
    if age >= 0.6 {
        t.mid = flame_shape(i.q + LIGHT, spin, seed, billow) - wear;
        t.lit = flame_shape(i.q + 2.2 * LIGHT, spin, seed, billow) - 0.2 - wear;
        tones(&t, SMOKE, 0u);
    } else {
        t.mid = t.f - 0.12;
        t.lit = t.f - 0.25;
        // White hot the longest, so the fireball reads bright.
        tones(&t, i.ramp, u32(age > 0.25) + u32(age > 0.45));
    }
    return t;
}

// A rough convex polygon of five to seven sides its seed picks, > 0 inside.
fn rock(q: vec2<f32>, seed: f32) -> f32 {
    let n = 5u + u32(rand(seed, 30u) * 2.99);
    var f = 1.0;
    for (var k = 0u; k < 7u; k++) {
        if k < n {
            let a = (f32(k) + 0.4 * rand(seed, k)) * TAU / f32(n);
            f = min(f, 0.45 + 0.25 * rand(seed, k + 8u) - dot(q, vec2<f32>(cos(a), sin(a))));
        }
    }
    return f;
}

// A chunk of debris (charcoal in Soot): a rock tumbling with its spin while its light stays up and left.
fn chunk(i: Out) -> Toon {
    let spin = i.life.w;
    let seed = i.life.z;
    var t: Toon;
    t.f = rock(turn(i.q, spin), seed);
    t.mid = rock(turn(i.q + LIGHT, spin), seed);
    t.lit = rock(turn(i.q + 2.2 * LIGHT, spin), seed) - 0.15;
    tones(&t, i.ramp, 0u);
    return t;
}

// A shock ring: thinner as it grows, lighter on its inner side, breaking up at the end.
fn ring(i: Out) -> Toon {
    let age = i.life.x;
    let r = length(i.q);
    let half = 0.1 * (1.0 - age) + 0.025;
    let mid = 0.9 - half;
    let wear = smoothstep(0.55, 1.0, age) * 0.1 * noise(i.q * 4.0 + i.life.z);
    var t: Toon;
    t.f = half - abs(r - mid) - wear;
    t.mid = mid + half * 0.2 - r;
    t.lit = -1.0;
    t.c1 = tone(i.ramp, 0u);
    t.c0 = tone(i.ramp, 1u);
    t.c2 = t.c1;
    return t;
}

// A field in device pixels inside its edge, from how fast it changes across the screen.
fn pixels(f: f32) -> f32 {
    return f / max(length(vec2<f32>(dpdx(f), dpdy(f))), 1e-6);
}

// How much of a pixel this far inside an edge covers.
fn cover(px: f32) -> f32 {
    return clamp(px + 0.5, 0.0, 1.0);
}

// 0 at the window's edges, rising to 1 within EDGE of them; `p`: the fragment's position, device pixels.
fn edge_fade(p: vec2<f32>) -> f32 {
    let d = min(min(p.x, cam.px.z - p.x), min(p.y, cam.px.w - p.y));
    return smoothstep(0.0, EDGE * cam.px.w, d);
}

// Solid (premultiplied, alpha 1 inside), inked at the edge, fading out near the window's.
@fragment fn fs_toon(i: Out) -> @location(0) vec4<f32> {
    var t: Toon;
    switch i.kind {
        case FLAME: { t = flame(i); }
        case RING: { t = ring(i); }
        case CHUNK: { t = chunk(i); }
        default: { t = puff(i); }
    }
    let edge = pixels(t.f);
    var c = mix(t.c0, t.c1, cover(pixels(t.mid)));
    c = mix(c, t.c2, cover(pixels(t.lit)));
    c = mix(hex(INK), c, cover(edge - cam.px.x));
    let a = cover(edge) * edge_fade(i.p.xy);
    return vec4<f32>(c * a, a);
}

// ---- Glow ----

struct Glow {
    c: vec3<f32>,
    // Strength, 0..1.
    s: f32,
    // 1 where the alpha is the strength itself (the beam's core); 0: 0.7 of it.
    core: f32,
};

fn fade(age: f32) -> f32 {
    return 1.0 - smoothstep(0.55, 1.0, age);
}

// A soft halo, white hot in the middle.
fn halo(i: Out) -> Glow {
    let r = length(i.q);
    var g: Glow;
    g.s = pow(max(1.0 - r, 0.0), 1.5) * fade(i.life.x);
    g.c = glow_tone(i.ramp, r * 1.3);
    g.core = 0.0;
    return g;
}

// A halo and a four-point star, its sides curving in; the star shrinks as it fades.
fn flare(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let age = i.life.x;
    let k = (sqrt(abs(q.x)) + sqrt(abs(q.y))) / sqrt(1.0 - 0.4 * age);
    var g: Glow;
    g.s = max(1.0 - smoothstep(0.45, 1.0, k), pow(max(1.0 - length(q) * 1.5, 0.0), 2.0)) * fade(age);
    g.c = glow_tone(i.ramp, k * 0.9);
    g.core = 0.0;
    return g;
}

fn mote(i: Out) -> Glow {
    let r = length(i.q);
    var g: Glow;
    g.s = (1.0 - smoothstep(0.25, 1.0, r)) * fade(i.life.x);
    g.c = glow_tone(i.ramp, r * 1.4);
    g.core = 0.0;
    return g;
}

// A streak tapering from its round head back to a point: brightest at the head, cooling along the tail and with age.
fn spark(i: Out) -> Glow {
    let n = max(i.life.w, 1.0);
    let h = max(2.0 * n - 1.15, 0.05);
    let p = vec2<f32>(i.q.y, (n - 1.0) - i.q.x * n);
    let d = teardrop(p, 0.8, 0.12, h);
    let along = clamp(p.y / h, 0.0, 1.0);
    var g: Glow;
    g.s = clamp(0.5 - d / i.px, 0.0, 1.0) * mix(1.0, 0.4, along) * fade(i.life.x);
    g.c = glow_tone(i.ramp, 0.2 + along * 0.7 + i.life.x * 0.4);
    g.core = 0.0;
    return g;
}

// How much of a pixel lies inside the radius `e`, at `r` (both in half widths; `px`: half widths per pixel).
fn band(e: f32, r: f32, px: f32) -> f32 {
    return clamp((e - r) / px + 0.5, 0.0, 1.0);
}

// The beam: straight, clean layers of the cat's power round a white core in a soft blue aura. A cone widens from `at`
// to `to`: y and the pixel size are then measured in the half width where they are. Past `to` it goes on until the
// desk cuts it off or the quad ends.
fn beam(i: Out) -> Glow {
    let x = i.q.x;
    let len = i.life.w;
    let k = mix(1.0, i.extra, clamp(x / max(len, 1e-6), 0.0, 1.0));
    let y = i.q.y / k;
    let r = length(vec2<f32>(max(-x, 0.0), y));
    let px = i.px / k;
    let deep = band(0.92, r, px);
    let blue = band(0.78, r, px);
    let cyan = band(0.62, r, px);
    let pale = band(0.46, r, px);
    let core = band(0.32, r, px);
    var c = mix(hex(0x1f45c8u), hex(0x2a8cffu), blue);
    c = mix(c, hex(0x4fe3ffu), cyan);
    c = mix(c, hex(0xb8fbffu), pale);
    c = mix(c, vec3<f32>(1.0), core);
    let aura = (1.0 - smoothstep(0.8, WIDE, r)) * 0.4;
    let past = len + i.extra * PAST;
    let end = (1.0 - smoothstep(past - i.extra * PAST * 0.5, past, x)) * smoothstep(0.0, SINK, i.high);
    var g: Glow;
    g.s = max(deep * mix(0.85, 1.0, blue), aura) * end;
    g.c = c;
    g.core = core;
    return g;
}

// K118: a stage light's cone, flat as a cartoon's: a pale tint with a brighter cone inside it, both with clean edges,
// fading out toward its end.
fn cone(i: Out) -> Glow {
    let x = i.q.x;
    let along = clamp(x / max(i.life.w, 1e-6), 0.0, 1.0);
    let k = mix(1.0, i.extra, along);
    let y = abs(i.q.y) / k;
    let px = i.px / k;
    let inner = band(0.55, y, px);
    var g: Glow;
    g.s = band(1.0, y, px) * mix(0.55, 1.0, inner) * step(0.0, x) * (1.0 - smoothstep(0.45, 1.0, along));
    g.c = mix(hex(u32(i.life.z)), vec3<f32>(1.0), 0.3 * inner);
    g.core = 1.0;
    return g;
}

// K118: a halo in its own colour.
fn lamp(i: Out) -> Glow {
    let r = length(i.q);
    var g: Glow;
    g.s = pow(max(1.0 - r, 0.0), 1.5);
    g.c = mix(vec3<f32>(1.0), hex(u32(i.life.z)), smoothstep(0.0, 0.35, r));
    g.core = 0.0;
    return g;
}

// A band `half` wide (q units) round a line `d` away, smoothed over a pixel.
fn line(d: f32, half: f32, px: f32) -> f32 {
    return clamp((half - d) / max(px, 1e-5) + 0.5, 0.0, 1.0);
}

// How far `p` is from the segment a..b.
fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    return length(p - a - ab * clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0));
}

// A note's oval head round `c`, leaning: < 0 inside.
fn note_head(p: vec2<f32>, c: vec2<f32>) -> f32 {
    return (length(turn(p - c, 0.4) / vec2<f32>(0.29, 0.21)) - 1.0) * 0.21;
}

// K118: a music note of light in its own colour, in a soft glow: an eighth, or a beamed pair.
fn note(i: Out) -> Glow {
    // Room round it for the glow.
    let p = turn(i.q, i.life.w) * 1.6;
    var d: f32;
    if i.extra > 0.5 {
        d = min(note_head(p, vec2<f32>(-0.48, -0.52)), note_head(p, vec2<f32>(0.34, -0.4)));
        d = min(d, min(segment(p, vec2<f32>(-0.25, -0.45), vec2<f32>(-0.25, 0.48)), segment(p, vec2<f32>(0.57, -0.33), vec2<f32>(0.57, 0.6))) - 0.055);
        d = min(d, segment(p, vec2<f32>(-0.23, 0.48), vec2<f32>(0.55, 0.6)) - 0.11);
    } else {
        d = min(note_head(p, vec2<f32>(-0.2, -0.52)), segment(p, vec2<f32>(0.03, -0.45), vec2<f32>(0.03, 0.66)) - 0.055);
        d = min(d, min(segment(p, vec2<f32>(0.05, 0.62), vec2<f32>(0.36, 0.3)) - 0.085, segment(p, vec2<f32>(0.36, 0.3), vec2<f32>(0.34, 0.02)) - 0.05));
    }
    var g: Glow;
    let solid = band(0.0, d, i.px * 1.6);
    let glow = 0.6 * exp(-4.5 * max(d, 0.0)) * (1.0 - smoothstep(0.6, 1.0, length(i.q)));
    g.s = max(solid, glow);
    g.c = mix(hex(u32(i.life.z)), vec3<f32>(1.0), 0.2 * solid);
    g.core = solid;
    return g;
}

// A tongue of light licking up from the bottom of its quad (its tip up at spin 0, turned by the spin), thin, swaying
// and flickering as its seed moves, white hot along its middle and fading to its tip, in a soft glow.
fn wisp(i: Out) -> Glow {
    let p = turn(i.q, i.life.w);
    let seed = i.life.z;
    let along = clamp((p.y + 0.85) / 1.7, 0.0, 1.0);
    let sway = (noise(vec2<f32>(p.y * 1.5 - seed * 2.3, seed * 0.71)) - 0.5) * 0.6 * along;
    let half = 0.18 * (1.0 - along) * (0.7 + 0.6 * noise(vec2<f32>(p.y * 2.8 - seed * 3.7, 4.1))) + 0.01;
    let d = abs(p.x - sway);
    let root = smoothstep(-0.98, -0.8, p.y);
    var g: Glow;
    g.s = max(line(d, half, i.px), (1.0 - smoothstep(0.0, half * 3.0 + 0.04, d)) * 0.45) * root * (1.0 - along * along) * fade(i.life.x);
    g.c = glow_tone(i.ramp, d / (half * 2.0) + along * 0.5);
    g.core = 0.0;
    return g;
}

// A thin ring of light round the middle of its quad, or an arc of `extra` radians of it (0: all round) centred up
// the screen and turned by its spin, tapering to points at its ends, in a soft glow.
fn arc(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let a = abs(atan2(q.x, q.y));
    let taper = select(clamp(1.0 - a / max(i.extra * 0.5, 1e-3), 0.0, 1.0), 1.0, i.extra <= 0.0);
    let d = abs(length(q) - 0.78);
    var g: Glow;
    g.s = max(line(d, 0.07 * sqrt(taper), i.px), (1.0 - smoothstep(0.0, 0.2, d)) * 0.5 * taper) * fade(i.life.x);
    g.c = glow_tone(i.ramp, d * 5.0 + (1.0 - taper) * 0.6);
    g.core = 0.0;
    return g;
}

// A starburst: sixteen sharp rays out from a white hot heart, each at an angle and a length its seed picks.
fn burst(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let r = length(q);
    let a = atan2(q.y, q.x);
    let seed = i.life.z;
    var s = pow(max(1.0 - r * 2.2, 0.0), 1.2);
    for (var k = 0u; k < 16u; k++) {
        let ray = (f32(k) + 0.8 * rand(seed, k)) * TAU / 16.0;
        let reach = 0.35 + 0.6 * rand(seed, k + 16u);
        let da = abs(fract((a - ray) / TAU + 0.5) - 0.5) * TAU;
        s = max(s, line(da * r, 0.045 * max(1.0 - r / reach, 0.0), i.px));
    }
    var g: Glow;
    g.s = s * fade(i.life.x);
    g.c = glow_tone(i.ramp, r * 1.1);
    g.core = 0.0;
    return g;
}

// A crosshair turned by its spin: a thin ring, four ticks across it pointing in at a dot in the middle, in a soft glow.
fn reticle(i: Out) -> Glow {
    let q = abs(turn(i.q, i.life.w));
    let ring = abs(length(q) - 0.62);
    let up = length(vec2<f32>(q.x, max(max(0.3 - q.y, q.y - 0.95), 0.0)));
    let across = length(vec2<f32>(q.y, max(max(0.3 - q.x, q.x - 0.95), 0.0)));
    let tick = min(up, across);
    let mid = length(q);
    let near = min(min(ring, tick), max(mid - 0.08, 0.0));
    var g: Glow;
    let lines = max(max(line(ring, 0.045, i.px), line(tick, 0.04, i.px)), line(mid, 0.08, i.px));
    g.s = max(lines, (1.0 - smoothstep(0.0, 0.16, near)) * 0.4) * fade(i.life.x);
    g.c = glow_tone(i.ramp, near * 6.0);
    g.core = 0.0;
    return g;
}

// A crown of light thrown up where the beam goes in: sharp spikes fanning out of the middle over a half circle, flat
// along the desk on both sides, the longest straight up, each at an angle, a length and a width its seed picks (a new seed: a new crown), solid and white hot
// along their spines (they cover what is under them, the beam's end too), cyan to blue at their edges and tips.
fn splash(i: Out) -> Glow {
    // Wider than tall: it has to cover the end of a beam coming in at a slant.
    let q = i.q * vec2<f32>(1.0, 1.25);
    let r = length(q);
    let seed = i.life.z;
    var s = 0.0;
    // Each spike's spine burns white, like a shard of glass with the light in it.
    var hot = 0.0;
    let a = atan2(q.x, q.y);
    for (var k = 0u; k < 36u; k++) {
        let ray = ((f32(k) + rand(seed, k)) / 36.0 * 2.0 - 1.0) * 1.57;
        let reach = (0.4 + 0.6 * rand(seed, k + 40u)) * mix(1.0, 0.85, abs(ray) / 1.57);
        let width = (0.06 + 0.08 * rand(seed, k + 80u)) * max(1.0 - r / reach, 0.0);
        let d = abs(a - ray) * r;
        // Faded out before its tip: line() at zero width still draws a hairline, which ran on to the quad's edge.
        let tip = 1.0 - smoothstep(0.7 * reach, reach, r);
        s = max(s, line(d, width, i.px) * tip);
        hot = max(hot, line(d, width * 0.4, i.px) * tip);
    }
    var g: Glow;
    g.s = s * fade(i.life.x);
    g.c = mix(glow_tone(i.ramp, 0.3 + smoothstep(0.1, 0.9, r) * 0.5), vec3<f32>(1.0), hot);
    g.core = hot;
    return g;
}

// The picture's palette number at a pixel, 0 (nothing lit) outside it.
fn picture_at(p: vec2<i32>) -> u32 {
    if any(p < vec2<i32>(0)) || any(p >= PICTURE) {
        return 0u;
    }
    let i = u32(p.y * PICTURE.x + p.x);
    return (picture[i / 16u][(i / 4u) % 4u] >> ((i % 4u) * 8u)) & 255u;
}

// As arcade_canvas.rs names them.
fn phosphor(c: u32) -> vec3<f32> {
    var p = array<u32, 9>(0x000000u, 0x8ff6ffu, 0xffffffu, 0xff8a2au, 0xffe45cu, 0x3fb4d6u, 0x5cff8fu, 0x2fae62u, 0xff2a2au);
    return hex(p[min(c, 8u)]);
}

// K119: an old screen with nothing round it: bulging blue glass one sees through, its pixels glowing, scan lines, a
// band rolling down. It opens from a line, and shuts to one.
fn screen(i: Out) -> Glow {
    let on = i.life.x;
    let time = i.life.z;
    let flash = i.life.w;
    let open = vec2<f32>(smoothstep(0.0, 0.45, on), mix(0.014, 1.0, smoothstep(0.4, 1.0, on)));
    let q = i.q / max(open, vec2<f32>(0.001));
    let b = q * (1.0 + 0.055 * q.yx * q.yx);
    // How far outside the rounded glass, in half widths.
    let e = abs(b) * vec2<f32>(1.0, 0.75) - vec2<f32>(0.86, 0.61);
    let d = length(max(e, vec2<f32>(0.0))) + min(max(e.x, e.y), 0.0) - 0.14;
    let glass = 1.0 - smoothstep(-0.035, 0.0, d);
    let halo = (1.0 - glass) * 0.22 * exp(-26.0 * max(d, 0.0)) * (1.0 - smoothstep(0.06, 0.11, d));

    // The picture keeps off the bulging corners.
    var at = (vec2<f32>(b.x, -b.y) * 1.05 * 0.5 + 0.5) * vec2<f32>(PICTURE);
    // The dark screen is a bad signal: bands of it tear sideways, more of them the wilder it is.
    let dark = i.ramp == DARK;
    let wild = max(i.high, 0.0);
    let red = max(-i.high, 0.0);
    if dark {
        let beat = u32(max(time, 0.0) * 8.0);
        let band_at = u32(clamp(at.y, 0.0, 95.0) / 5.0) + beat * 32u;
        let torn = step(unit(band_at), 0.07 + 0.2 * wild);
        at.x += torn * (unit(band_at ^ 0x5bd1e995u) - 0.5) * (10.0 + 16.0 * wild);
    }
    // Each lit pixel is a soft spot, wider than tall, as an old tube's: `ink` how much of them is here, `light` the glow
    // farther round.
    let cell = vec2<i32>(floor(at));
    var light = vec3<f32>(0.0);
    var ink = vec4<f32>(0.0);
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let c = cell + vec2<i32>(x, y);
            let k = picture_at(c);
            if k != 0u {
                let r = at - vec2<f32>(c) - 0.5;
                light += phosphor(k) * exp(-0.6 * dot(r, r));
                ink += vec4<f32>(phosphor(k), 1.0) * exp(-1.7 * r.x * r.x - 2.6 * r.y * r.y);
            }
        }
    }
    // Dark lines across it all, gone where the window has too few pixels to show them.
    let across = select(LINES, DARK_LINES, dark);
    let lines = 1.0 - smoothstep(0.3, 0.5, i.px * across * 0.5);
    let scan = 1.0 - select(0.62, 0.9, dark) * lines * pow(0.5 + 0.5 * cos(at.y / 96.0 * across * TAU), select(1.5, 0.8, dark));
    let roll = exp(-pow((fract(time * 0.16) * 1.6 - 0.3 - at.y / 96.0) * 9.0, 2.0));

    // Lighter at its rim.
    let deep = smoothstep(-0.3, 0.05, -d - 0.12);
    let murk = mix(mix(hex(0x1c7a4cu), hex(0x0d4a30u), deep), mix(hex(0xa01c1cu), hex(0x4a0a0cu), deep), red);
    let tint = select(mix(hex(0x3cb4dcu), hex(0x0c5f8cu), deep), murk, dark) * scan * (1.0 + 0.25 * roll);
    let solid = i.extra * mix(0.9, 1.0, scan);
    var c = tint * solid + light * 0.13 * scan;
    var a = min(solid + 0.05 * dot(light, vec3<f32>(0.333)), 1.0);
    let lit = smoothstep(0.12, 0.85, ink.a);
    c = mix(c, ink.rgb / max(ink.a, 1e-4) * mix(select(0.5, 0.12, dark), 1.0, scan) * (0.96 + 0.12 * roll), lit);
    a = mix(a, 1.0, lit);
    c = c * glass + select(hex(0x6fe0ffu), mix(hex(0x4fe08au), hex(0xff4a3au), red), dark) * halo;
    a = a * glass + halo * 0.6;
    // Thin, it is all light; and the flash.
    let white = max(flash, 1.0 - smoothstep(0.5, 0.95, on)) * max(glass, halo * 2.0);
    c = mix(c, vec3<f32>(0.93, 1.0, 1.0), white);
    a = mix(a, 1.0, white);
    var g: Glow;
    g.s = a * step(0.001, on);
    g.c = c / max(a, 1e-4);
    g.core = 1.0;
    return g;
}

// K126: a drop in its own colour, light in its middle: a streak with its round head first, or a round droplet when still.
fn water(i: Out) -> Glow {
    let n = max(i.life.w, 1.0);
    let fast = smoothstep(1.0, 2.5, n);
    let tail = mix(0.8, 0.12, fast);
    let p = vec2<f32>(i.q.y, (n - 1.0) - i.q.x * n);
    let d = teardrop(p, 0.8, tail, max(2.0 * n - 1.05 - tail, 0.05));
    var g: Glow;
    g.s = clamp(0.5 - d / i.px, 0.0, 1.0) * fade(i.life.x);
    g.c = mix(hex(u32(i.life.z)), vec3<f32>(1.0), smoothstep(0.1, 0.45, -d) * mix(1.0, 0.45, fast));
    g.core = 1.0;
    return g;
}

// K126: a bolt from the top of its quad to the bottom, its corners picked by its seed, with a fork halfway, white hot
// in a glow of its ramp's.
fn bolt(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let seed = i.life.z;
    var d = 9.0;
    var last = vec2<f32>(0.0, 1.0);
    for (var k = 1u; k <= 6u; k++) {
        let zig = select(-1.0, 1.0, (k & 1u) == 0u);
        let to = vec2<f32>(zig * (0.03 + 0.11 * rand(seed, k)), 1.0 - f32(k) * 0.31 + 0.14 * rand(seed, k + 8u));
        let thin = 0.04 * (1.0 - f32(k) / 8.0);
        d = min(d, segment(q, last, to) - thin);
        if k == 3u {
            let fork = to + vec2<f32>(zig * 0.3, -0.24);
            d = min(d, min(segment(q, to, fork), segment(q, fork, fork + vec2<f32>(-zig * 0.05, -0.24))) - 0.013);
        }
        last = to;
    }
    var g: Glow;
    let solid = band(0.0, d, i.px);
    g.s = max(solid, 0.6 * exp(-9.0 * max(d, 0.0)) * (1.0 - smoothstep(0.6, 1.0, max(abs(q.x), -q.y)))) * fade(i.life.x);
    g.c = glow_tone(i.ramp, 0.05 + smoothstep(-0.03, 0.02, d) * 0.3);
    g.core = solid;
    return g;
}

// K126: a snowflake: six arms, each with two pairs of twigs, and a small hexagon round its middle.
fn flake(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let r = length(q);
    let sixth = TAU / 6.0;
    let a = abs(fract(atan2(q.y, q.x) / sixth + 0.5) - 0.5) * sixth;
    let p = vec2<f32>(cos(a), sin(a)) * r;
    var d = segment(p, vec2<f32>(0.0, 0.0), vec2<f32>(0.9, 0.0));
    d = min(d, segment(p, vec2<f32>(0.6, 0.0), vec2<f32>(0.8, 0.22)));
    d = min(d, segment(p, vec2<f32>(0.36, 0.0), vec2<f32>(0.5, 0.17)));
    d = min(d, abs(p.x - 0.2)) - 0.055;
    var g: Glow;
    g.s = band(0.0, d, i.px) * fade(i.life.x);
    g.c = mix(hex(u32(i.life.z)), vec3<f32>(1.0), smoothstep(0.0, 0.05, -d) * 0.75);
    g.core = 1.0;
    return g;
}

// A shape's flat colour in a soft halo of `warm` that ends at the quad's edge; `d`: how far outside the shape.
fn in_halo(i: Out, d: f32, c: vec3<f32>, warm: vec3<f32>) -> Glow {
    let solid = band(0.0, d, i.px);
    let glow = 0.4 * exp(-4.0 * max(d, 0.0)) * (1.0 - smoothstep(0.65, 1.0, length(i.q)));
    var g: Glow;
    g.s = max(solid, glow) * fade(i.life.x);
    g.c = mix(warm, c, solid);
    g.core = solid;
    return g;
}

// K126: the sun: a disc, a lighter one in it, and twelve pointed rays.
fn sun(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let r = length(q);
    let part = TAU / 12.0;
    let a = abs(fract(atan2(q.y, q.x) / part + 0.5) - 0.5) * part;
    let ray = max(a * r - 0.09 * (0.78 - r) / 0.2, 0.56 - r);
    let c = mix(hex(0xffc13du), hex(0xffd866u), band(0.4, r, i.px));
    return in_halo(i, min(r - 0.5, ray), c, hex(0xffc94au));
}

// K126: the moon: a disc less another to its right, with a few craters.
fn moon(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let d = max(length(q) - 0.62, 0.5 - length(q - vec2<f32>(0.34, 0.0)));
    let pits = max(max(band(0.075, length(q - vec2<f32>(-0.4, 0.12)), i.px), band(0.05, length(q - vec2<f32>(-0.3, -0.24)), i.px)), band(0.035, length(q - vec2<f32>(-0.47, -0.1)), i.px));
    return in_halo(i, d, mix(hex(0xffe9a3u), hex(0xf0d283u), pits), hex(0xffe08au));
}

// K139: a sword's slash: a crescent bent up by `extra`, a clean edge outside and its belly inside, narrow at its tail
// and fuller toward its head, white with a rim of its ramp's. It shoots across, and wears away from its tail.
fn slash(i: Out) -> Glow {
    let q = turn(i.q, i.life.w);
    let age = i.life.x;
    let head = mix(-0.9, 0.97, 1.0 - pow(1.0 - clamp(age / 0.22, 0.0, 1.0), 2.0));
    let tail = mix(-0.97, 0.9, smoothstep(0.35, 1.0, age));
    let u = clamp((q.x - tail) / max(head - tail, 1e-3), 0.0, 1.0);
    let full = 1.9 * pow(u, 0.75) * pow(1.0 - u, 0.4) * i.high * (1.0 - 0.6 * smoothstep(0.3, 1.0, age));
    let y = q.y - i.extra * (0.5 - q.x * q.x);
    let d = max(y - 0.3 * full, -y - full);
    let inside = select(0.0, 1.0, full > 1e-4);
    let solid = band(0.0, d, i.px) * inside;
    let white = band(-0.24 * full, d, i.px);
    var g: Glow;
    g.s = max(solid, 0.55 * exp(-max(d, 0.0) * 16.0) * smoothstep(0.0, 0.03, full)) * (1.0 - smoothstep(0.8, 1.0, age));
    // A white one has a steel rim, or a white page would hide it.
    let rim = select(glow_tone(i.ramp, 0.85), hex(0xa3adbcu), i.ramp == WHITE);
    g.c = mix(rim, vec3<f32>(1.0), white);
    g.core = solid;
    return g;
}

@fragment fn fs_glow(i: Out) -> @location(0) vec4<f32> {
    var g: Glow;
    switch i.kind {
        case SPARK: { g = spark(i); }
        case FLARE: { g = flare(i); }
        case MOTE: { g = mote(i); }
        case BEAM: { g = beam(i); }
        case WISP: { g = wisp(i); }
        case ARC: { g = arc(i); }
        case BURST: { g = burst(i); }
        case RETICLE: { g = reticle(i); }
        case SPLASH: { g = splash(i); }
        case CONE: { g = cone(i); }
        case LAMP: { g = lamp(i); }
        case NOTE: { g = note(i); }
        case SCREEN: { g = screen(i); }
        case DROP: { g = water(i); }
        case BOLT: { g = bolt(i); }
        case FLAKE: { g = flake(i); }
        case SUN: { g = sun(i); }
        case MOON: { g = moon(i); }
        case SLASH: { g = slash(i); }
        default: { g = halo(i); }
    }
    let s = clamp(g.s * i.life.y, 0.0, 1.0) * select(edge_fade(i.p.xy), 1.0, i.kind == SCREEN);
    return vec4<f32>(g.c * s, s * mix(0.7, 1.0, g.core));
}
