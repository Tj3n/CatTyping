# Turns a generated hat model (.glb) into the app's hat asset (crates/cat-scene3d/assets/accessories/<id>/model.hat):
# fitted to the cat's head, cut down to a few thousand triangles, its colour and a soft light baked into one texture
# (the renderer is unlit).
#
#   blender -b --factory-startup -P scripts/hats/bake.py -- <model.glb> <out.hat> '<json>'
#
# The .hat goes to crates/cat-scene3d/assets/accessories/<id>/model.hat, next to its manifest.json (K63); a fit change
# goes in the manifest's "fit", applied at load, with no re-bake.
#
# json: "s" [sx, sy, sz] scale, "rot" [rx, ry, rz] degrees, then either "loc" [x, y, z] or "anchor" (a model point)
# and "target" (where it goes, in head space: x right, y up, z front). Blender axes: x right, y back, z up.
# "tris" (default 14000), "tex" (texture size, default 1024), "ambient" and "sun" (light strengths).
# "squash": [[z0, z1, k], ...] presses bands of the model's height (Blender z, before the fit) to k of their height.
# "taper": [cx, cy, z0, z1, r, k] narrows the crown above the brim to k (Blender units, before the fit).
# "shade": bake the light alone, for a model the app paints itself (the scarf): red is the light on the model made
# white (times its vertex colour, if it has one: scripts/hats/scarf-crease.py's crease), green the model's own colour's
# darkest channel (high where it is white, which the app keeps white).
#
# The .hat file, little endian: b"HAT1", u32 vertex count, u32 index count, u32 PNG size, f32 x y z per vertex
# (head space), f32 u v per vertex (v up), u32 indices (counter-clockwise triangles), the PNG.
# Needs oxipng (brew install oxipng): it packs the PNG smaller, every pixel kept.
import bpy, sys, json, math, struct, subprocess, os, tempfile
import numpy as np
from mathutils import Matrix, Vector

argv = sys.argv[sys.argv.index("--") + 1:]
src, out, p = argv[0], argv[1], json.loads(argv[2])
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
view = bpy.context.view_layer


def only(*objs, active=None):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    view.objects.active = active or objs[0]


meshes = [o for o in bpy.data.objects if o.type == 'MESH']
only(*meshes)
if len(meshes) > 1:
    bpy.ops.object.join()
high = view.objects.active
bpy.ops.object.parent_clear(type='CLEAR_KEEP_TRANSFORM')
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
for o in [o for o in bpy.data.objects if o.type != 'MESH']:
    bpy.data.objects.remove(o)
me = high.data
print("high tris", sum(len(f.vertices) - 2 for f in me.polygons))

# Shorter without squashing the face: each band of height [z0, z1] is pressed to k of its height, what is above moves down.
if "squash" in p:
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    z = co[:, 2].copy()
    for z0, z1, k in p["squash"]:
        co[:, 2] -= (1 - k) * np.clip(z - z0, 0, z1 - z0)
    me.vertices.foreach_set("co", co.ravel())
    me.update()

# A narrower crown on the same brim: above z1, x and y are pulled toward the axis (cx, cy) to k of their distance,
# blended in from z0; below z1 only within radius r of the axis, so the brim's raised edge keeps its size.
if "taper" in p:
    cx, cy, z0, z1, r, k = p["taper"]
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    d = np.hypot(co[:, 0] - cx, co[:, 1] - cy)
    w = np.clip((co[:, 2] - z0) / (z1 - z0), 0, 1)
    w = np.where(co[:, 2] >= z1, w, w * np.clip((r - d) / 0.04, 0, 1))
    f = 1 - (1 - k) * w
    co[:, 0] = cx + (co[:, 0] - cx) * f
    co[:, 1] = cy + (co[:, 1] - cy) * f
    me.vertices.foreach_set("co", co.ravel())
    me.update()

for mat in me.materials:
    if mat and mat.use_nodes:
        for n in mat.node_tree.nodes:
            if n.type == 'BSDF_PRINCIPLED':
                for link in list(n.inputs["Metallic"].links):
                    mat.node_tree.links.remove(link)
                n.inputs["Metallic"].default_value = 0
                n.inputs["Roughness"].default_value = 1

# Fit: scale, then rotate, then move.
S = Matrix.Diagonal((*p.get("s", [1, 1, 1]), 1))
R = Matrix.Identity(4)
for axis, a in zip("XYZ", p.get("rot", [0, 0, 0])):
    R = Matrix.Rotation(math.radians(a), 4, axis) @ R
RS = R @ S
if "anchor" in p:
    hx, hy, hz = p["target"]
    loc = Vector((hx, -hz, hy)) - RS.to_3x3() @ Vector(p["anchor"])
else:
    loc = Vector(p.get("loc", [0, 0, 0]))
me.transform(Matrix.Translation(loc) @ RS)
me.update()

# The low model: decimated, smooth, with a fresh UV layout for the baked texture.
low = high.copy()
low.data = me.copy()
bpy.context.scene.collection.objects.link(low)
only(low)
# Generated models come split along their texture's seams: weld them, or the cut-down mesh keeps every seam and the
# new layout breaks into thousands of specks.
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.mesh.remove_doubles(threshold=0.0001)
bpy.ops.object.mode_set(mode='OBJECT')
tris = sum(len(f.vertices) - 2 for f in me.polygons)
dec = low.modifiers.new("dec", 'DECIMATE')
dec.ratio = min(1.0, p.get("tris", 14000) / tris)
bpy.ops.object.modifier_apply(modifier="dec")
for uv in list(low.data.uv_layers):
    low.data.uv_layers.remove(uv)
low.data.uv_layers.new(name="bake")
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.006)
# Smart UV leaves about two thirds of the image empty: pack the islands tighter, turned and nested (about 55% used).
bpy.ops.uv.select_all(action='SELECT')
bpy.ops.uv.pack_islands(rotate=True, margin=0.003, shape_method='CONCAVE')
bpy.ops.object.mode_set(mode='OBJECT')
size = p.get("tex", 1024)
target = bpy.data.images.new("bake", size, size, alpha=False)
bake = bpy.data.materials.new("bake")
bake.use_nodes = True
node = bake.node_tree.nodes.new("ShaderNodeTexImage")
node.image = target
bake.node_tree.nodes.active = node
low.data.materials.clear()
low.data.materials.append(bake)

# The light: soft, from the top left in front (as the code-drawn hats had it), over a white sky.
sc = bpy.context.scene
sc.render.engine = 'CYCLES'
sc.cycles.samples = p.get("samples", 64)
try:
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = 'METAL'
    prefs.get_devices()
    for d in prefs.devices:
        d.use = True
    sc.cycles.device = 'GPU'
except Exception as e:
    print("cpu bake:", e)
sc.world = bpy.data.worlds.new("sky")
sc.world.use_nodes = True
bg = sc.world.node_tree.nodes["Background"]
bg.inputs[0].default_value = (1, 1, 1, 1)
bg.inputs[1].default_value = p.get("ambient", 0.55)
sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", 'SUN'))
sun.data.energy = p.get("sun", 1.9)
sun.data.angle = math.radians(30)
light = Vector((-0.45, -0.5, 0.8)).normalized()
sun.rotation_euler = (-light).to_track_quat('-Z', 'Y').to_euler()
sc.collection.objects.link(sun)



def run(passes):
    only(high, low, active=low)
    bpy.ops.object.bake(type='DIFFUSE', pass_filter=passes, use_selected_to_active=True,
                        cage_extrusion=p.get("cage", 0.06), max_ray_distance=p.get("ray", 0.14), margin=16)


if p.get("shade"):
    node.image = bpy.data.images.new("albedo", size, size, alpha=False)
    run({'COLOR'})
    albedo = np.array(node.image.pixels[:]).reshape(-1, 4)
    node.image = target
    for mat in me.materials:
        for n in mat.node_tree.nodes if mat and mat.use_nodes else []:
            if n.type == 'BSDF_PRINCIPLED':
                for link in list(n.inputs["Base Color"].links):
                    mat.node_tree.links.remove(link)
                n.inputs["Base Color"].default_value = (1, 1, 1, 1)
                if me.color_attributes:
                    col = mat.node_tree.nodes.new("ShaderNodeVertexColor")
                    col.layer_name = me.color_attributes[0].name
                    mat.node_tree.links.new(col.outputs["Color"], n.inputs["Base Color"])
run({'DIRECT', 'INDIRECT', 'COLOR'})
if p.get("shade"):
    px = np.array(target.pixels[:]).reshape(-1, 4)
    px[:, 1], px[:, 2] = albedo[:, :3].min(axis=1), 0
    target.pixels.foreach_set(px.ravel().astype(np.float32))

png_path = os.path.join(tempfile.mkdtemp(), "bake.png")
target.filepath_raw = png_path
target.file_format = 'PNG'
target.save()
subprocess.run(["oxipng", "-q", "-o", "max", "-Z", "--strip", "all", png_path], check=True)
png = open(png_path, "rb").read()

# Export: one vertex per (position, uv) pair, in head space.
lm = low.data
lm.calc_loop_triangles()
uvs_l = lm.uv_layers["bake"].data
seen, pos, uvs, idx = {}, [], [], []
for t in lm.loop_triangles:
    for li in t.loops:
        vi = lm.loops[li].vertex_index
        u = tuple(round(c, 6) for c in uvs_l[li].uv)
        k = (vi, u)
        if k not in seen:
            seen[k] = len(pos)
            c = lm.vertices[vi].co
            pos.append((c.x, c.z, -c.y))
            uvs.append(u)
        idx.append(seen[k])
with open(out, "wb") as f:
    f.write(b"HAT1" + struct.pack("<III", len(pos), len(idx), len(png)))
    f.write(np.array(pos, np.float32).tobytes())
    f.write(np.array(uvs, np.float32).tobytes())
    f.write(np.array(idx, np.uint32).tobytes())
    f.write(png)
print("wrote", out, "verts", len(pos), "tris", len(idx) // 3, "png", len(png))
