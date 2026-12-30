# Turns a generated hat model (.glb) into the app's hat asset (plus/assets/accessories/<id>/model.hat):
# fitted to the cat's head, cut down to a few thousand triangles, its colour and a soft light baked into one texture
# (the renderer is unlit).
#
#   blender -b --factory-startup -P scripts/hats/bake.py -- <model.glb> <out.hat> '<json>'
#
# The .hat goes to plus/assets/accessories/<id>/model.hat, next to its manifest.json (K63); a fit change
# goes in the manifest's "fit", applied at load, with no re-bake.
#
# json: "s" [sx, sy, sz] scale, "rot" [rx, ry, rz] degrees, then either "loc" [x, y, z] or "anchor" (a model point)
# and "target" (where it goes, in head space: x right, y up, z front). Blender axes: x right, y back, z up.
# "tris" (default 14000), "tex" (texture size, default 1024), "ambient" and "sun" (light strengths).
# "squash": [[z0, z1, k], ...] presses bands of the model's height (Blender z, before the fit) to k of their height.
# "taper": [cx, cy, z0, z1, r, k] narrows the crown above the brim to k (Blender units, before the fit).
# "wedge": [x0, x1, k] narrows a model that looks along x toward its front: y is as it came at x0, k of it at x1
# (Blender units, before the fit).
# "hole": [x, z, r, k, far] widens a face hole in the front: what is within r of x z grows to k of its size ([kx, kz] for an oval), less and less
# out to far, where nothing moves (Blender units, before the fit; the back, y over 0, stays).
# "ring": [x, y, z, r, w] lays a round piping over a face hole's rim, r from its middle, w thick (a radius), in the colour
# of the model there. It is not cut down with the rest, so it stays smooth (Blender units, the model as it came).
# "flare": [z0, z1, dx, dy] moves what hangs in front (ear flaps, strings) clear of the head and chest: out to its side
# by dx and forward by dy at z0 and below, less and less up to z1 (Blender units, before the fit and after "squash").
# "balls": [[x, y, z, r], ...] keeps pompoms round: what is within r of a point (Blender units, the model as it came)
# becomes a true ball, moved whole by "squash" and "flare" and grown by the mean of "s", however uneven "s" is.
# "cut": [[[x, y, z], [px, py, pz], [nx, ny, nz]], ...] takes off what hangs from the rest (a bow's tails): all that is
# joined to the model's point nearest x y z on the side of the plane through p that n points to (Blender units, the
# model as it came); the hole is closed. A fourth point, on the bare surface beside it (a spike off a roof), leaves no
# stump: the surface is patched flat, in its own colour.
# "paint": [[[x0, y0, z0], [x1, y1, z1], [nx, ny, nz], [r, g, b]], ...] multiplies the model's own colour by r g b
# (linear) on the faces in that box that look along n, either way (Blender units, the model as it came).
# "spots": [[[x, y, z], [ux, uy, uz], [vx, vy, vz], [r, g, b]], ...] paints an oval of that colour (linear) on the surface
# at x y z, u and v its half axes (Blender units, the model as it came).
# "gloss": a roughness (0 to 1) for a smooth hat: its sheen, as the app's camera sees it, is baked in too.
# "rich": deepens the baked colours by this power (1 leaves them; [r, g, b] for a power each), their brightest channel and greys kept: white light
# leaves a pastel hat's shadows grey where its picture has them in its own colour.
# "floor": [r, g, b], the darkest a pale hat gets (0 to 1, as in the picture): what lies hidden inside it bakes black, and
# shows when a part sways off it.
# "shade": bake the light alone, for a model the app paints itself (the scarf): red is the light on the model made
# white (times its vertex colour, if it has one: scripts/hats/scarf-crease.py's crease), green the model's own colour's
# darkest channel (high where it is white, which the app keeps white).
#
# The .hat file, little endian: b"HAT2", u32 vertex count, u32 index count, u32 packed mesh size, the mesh packed with
# zlib (f32 x y z per vertex in head space, f32 u v per vertex with v up, u32 indices of counter-clockwise triangles),
# then the picture: a WebP, or with "shade" a PNG, which the app reads faster (it repaints the scarf at every step of a
# colour drag).
# Needs cwebp (brew install webp), and oxipng for "shade" (brew install oxipng).
import bpy, bmesh, sys, json, math, struct, subprocess, os, tempfile, zlib
import numpy as np
from mathutils import Matrix, Vector

argv = sys.argv[sys.argv.index("--") + 1:]
src, out, p = argv[0], argv[1], json.loads(argv[2])
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
view = bpy.context.view_layer


def split_overlaps(me, n=4096, room=16):
    """Smart UV lays a rolled-up ribbon (a bow's loops) over itself, so one wall gets the other's light: what falls
    within `room` texels (of n) of another wall of its island becomes an island of its own. me is all triangles."""
    layer = me.uv_layers.active.data
    uv = np.empty(len(layer) * 2)
    layer.foreach_get("uv", uv)
    uv = uv.reshape(-1, 3, 2)
    vert = np.empty(len(me.loops), int)
    me.loops.foreach_get("vertex_index", vert)
    vert = vert.reshape(-1, 3)
    corner = [[(v, *np.round(q, 6)) for v, q in zip(*f)] for f in zip(vert.tolist(), uv)]
    edges = {}
    for f, c in enumerate(corner):
        for k in range(3):
            edges.setdefault(frozenset((c[k], c[k - 1])), []).append(f)

    beside = [{g for k in range(3) for g in edges[frozenset((c[k], c[k - 1]))]} for c in corner]

    def around(f):
        """f and what lies next to it on the same wall."""
        near = last = {f}
        for _ in range(8):
            last = set().union(*(beside[g] for g in last)) - near
            near = near | last
        return near

    def texels(t, grow=0):
        """The texels within `grow` of triangle t."""
        lo, hi = np.floor(t.min(0) * n).astype(int) - grow, np.ceil(t.max(0) * n).astype(int) + grow + 1
        x, y = np.meshgrid(*[np.arange(max(a, 0), min(b, n)) for a, b in zip(lo, hi)])
        p = np.stack([x, y], -1) + 0.5
        side = []
        for a, b in zip(t * n, np.roll(t, -1, 0) * n):
            d = (b - a) / max(np.linalg.norm(b - a), 1e-9)
            side.append(d[0] * (p[..., 1] - a[1]) - d[1] * (p[..., 0] - a[0]))
        on = np.all([s > -grow for s in side], 0) | np.all([s < grow for s in side], 0)
        return y[on], x[on]

    piece, pieces = np.full(len(uv), -1), 0
    taken = np.full((n, n), -1)
    for seed in range(len(uv)):
        if piece[seed] >= 0:
            continue
        todo, seen = [seed], {seed}
        while todo:
            f = todo.pop(0)
            others = np.unique(taken[texels(uv[f], room)])
            others = {g for g in others.tolist() if g >= 0 and piece[g] == pieces}
            if others and not others <= around(f):
                continue
            taken[texels(uv[f])], piece[f] = f, pieces
            for g in beside[f]:
                if piece[g] < 0 and g not in seen:
                    seen.add(g)
                    todo.append(g)
        pieces += 1
    uv[:, :, 0] += 2 * piece[:, None]
    layer.foreach_set("uv", uv.ravel())
    # Crumbs and slivers get no texels of their own, and so a stranger's colour: each is to take the
    # colour of a corner next to it on a proper island, once the islands are packed.
    crumb = np.zeros(len(uv), bool)
    for k in range(pieces):
        t = uv[piece == k]
        e1, e2 = t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]
        area = np.abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]).sum() / 2
        crumb[piece == k] = area < max(3e-5, 0.003 * np.ptp(t, (0, 1)).max())
    proper = {v: 3 * f + k for f in np.flatnonzero(~crumb) for k, v in enumerate(vert[f])}
    todo, places = list(np.flatnonzero(crumb)), []
    while todo:
        next_to = [(f, next((proper[v] for v in vert[f] if v in proper), None)) for f in todo]
        found = [(f, at) for f, at in next_to if at is not None]
        if not found:
            break
        places += found
        for f, at in found:
            for v in vert[f]:
                proper.setdefault(v, at)
        todo = [f for f, at in next_to if at is None]
    print("uv islands", pieces, "crumbs", int(crumb.sum()))
    return places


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

if "cut" in p:
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.0001)
    for tip, at, way, *like in p["cut"]:
        at, way = Vector(at), Vector(way)
        bmesh.ops.bisect_plane(bm, geom=[*bm.verts, *bm.edges, *bm.faces], plane_co=at, plane_no=way)
        first = min(bm.faces, key=lambda f: (f.calc_center_median() - Vector(tip)).length)
        off, todo = {first}, [first]
        while todo:
            for e in todo.pop().edges:
                for f in e.link_faces:
                    if f not in off and (f.calc_center_median() - at).dot(way) > 0:
                        off.add(f)
                        todo.append(f)
        rim = [e for f in off for e in f.edges if any(g not in off for g in e.link_faces)]
        print("cut:", len(off), "faces, rim", len(rim))
        foot = np.array([v.co for e in rim for v in e.verts])
        lo, hi = foot.min(0) - 0.006, foot.max(0) + 0.006
        bmesh.ops.delete(bm, geom=list(off), context='FACES')
        uv = bm.loops.layers.uv.active
        if like:
            on, up = Vector(like[0]), way.normalized()
            stump = {v for v in bm.verts if all(a < c < b for a, c, b in zip(lo, v.co, hi)) and -0.003 < (v.co - on).dot(up) < 0.01}
            for v in stump:
                v.co -= max((v.co - on).dot(up), 0) * up
            bmesh.ops.delete(bm, geom=[f for f in bm.faces if stump.issuperset(f.verts)], context='FACES')
            rim = [e for e in bm.edges if e.is_boundary and stump.issuperset(e.verts)]
            # One face's middle: a corner may lie on a seam of the texture.
            near = min((f for f in bm.faces if f.normal.dot(up) > 0.95), key=lambda f: (f.calc_center_median() - on).length)
            colour = sum((c[uv].uv for c in near.loops), Vector((0, 0))) / len(near.loops)
        for f in bmesh.ops.holes_fill(bm, edges=[e for e in rim if e.is_valid])["faces"]:
            f.smooth = True
            for c in f.loops:
                c[uv].uv = colour if like else next((o[uv].uv for o in c.vert.link_loops if o.face != f), c[uv].uv)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()

if "paint" in p:
    gain = np.ones((len(me.polygons), 4), np.float32)
    for lo, hi, way, rgb in p["paint"]:
        way = Vector(way).normalized()
        on = [all(a < c < b for a, c, b in zip(lo, f.center, hi)) and abs(f.normal.dot(way)) > 0.9 for f in me.polygons]
        gain[on, :3] = rgb
        print("paint:", sum(on), "faces")
    me.color_attributes.new("paint", 'FLOAT_COLOR', 'CORNER').data.foreach_set("color", np.repeat(gain, [len(f.vertices) for f in me.polygons], 0).ravel())
    for mat in me.materials:
        nodes, links = mat.node_tree.nodes, mat.node_tree.links
        base = next(n for n in nodes if n.type == 'BSDF_PRINCIPLED').inputs["Base Color"]
        col, mul = nodes.new("ShaderNodeVertexColor"), nodes.new("ShaderNodeVectorMath")
        col.layer_name, mul.operation = "paint", 'MULTIPLY'
        links.new(base.links[0].from_socket, mul.inputs[0])
        links.new(col.outputs["Color"], mul.inputs[1])
        links.new(mul.outputs[0], base)

if "spots" in p:
    # The model as it came, for the shader: what bends it later takes the spots along.
    co = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", co)
    me.attributes.new("came", 'FLOAT_VECTOR', 'POINT').data.foreach_set("vector", co)
    for mat in me.materials:
        nodes, links = mat.node_tree.nodes, mat.node_tree.links
        base = next(n for n in nodes if n.type == 'BSDF_PRINCIPLED').inputs["Base Color"]
        came = nodes.new("ShaderNodeAttribute")
        came.attribute_name = "came"
        for at, u, v, rgb in p["spots"]:
            u, v = Vector(u), Vector(v)
            # In units of its half axes, and 0.05 deep, so it stays on this wall.
            axes = [u / u.length_squared, v / v.length_squared, u.cross(v).normalized() / 0.05]
            away, oval = nodes.new("ShaderNodeVectorMath"), nodes.new("ShaderNodeCombineXYZ")
            away.operation, away.inputs[1].default_value = 'SUBTRACT', at
            links.new(came.outputs["Vector"], away.inputs[0])
            for k, axis in enumerate(axes):
                dot = nodes.new("ShaderNodeVectorMath")
                dot.operation, dot.inputs[1].default_value = 'DOT_PRODUCT', axis
                links.new(away.outputs[0], dot.inputs[0])
                links.new(dot.outputs["Value"], oval.inputs[k])
            far, on, mix = nodes.new("ShaderNodeVectorMath"), nodes.new("ShaderNodeMath"), nodes.new("ShaderNodeMixRGB")
            far.operation, on.operation, on.inputs[1].default_value = 'LENGTH', 'LESS_THAN', 1
            links.new(oval.outputs[0], far.inputs[0])
            links.new(far.outputs["Value"], on.inputs[0])
            links.new(on.outputs[0], mix.inputs[0])
            links.new(base.links[0].from_socket, mix.inputs[1])
            mix.inputs[2].default_value = (*rgb, 1)
            links.new(mix.outputs[0], base)

if "ring" in p:
    x, y, z, r, w = p["ring"]
    image = next(n.image for n in me.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE' and n.image.colorspace_settings.name == 'sRGB')
    px = np.array(image.pixels[:]).reshape(image.size[1], image.size[0], -1)
    rim = {v.index for v in me.vertices if v.co.y < y and abs(math.hypot(v.co.x - x, v.co.z - z) - r) < w / 2}
    uv = np.array([me.uv_layers.active.data[c.index].uv for c in me.loops if c.vertex_index in rim]) % 1
    rgb = np.median(px[(uv[:, 1] * image.size[1]).astype(int), (uv[:, 0] * image.size[0]).astype(int), :3], 0)
    print("ring:", len(rim), "rim vertices, colour", rgb.round(3))
    # The old rim is pressed in, out of sight under the new one.
    for v in me.vertices:
        d = math.hypot(v.co.x - x, v.co.z - z)
        if d < r + 2 * w:
            v.co.y = max(v.co.y, y if d < r + 0.7 * w else y - 0.2 * w)
    mat = bpy.data.materials.new("ring")
    mat.use_nodes = True
    next(n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED').inputs["Base Color"].default_value = (*np.where(rgb < 0.04045, rgb / 12.92, ((rgb + 0.055) / 1.055) ** 2.4), 1)
    me.materials.append(mat)
    bm = bmesh.new()
    bm.from_mesh(me)
    mark = bm.faces.layers.int.new("ring")
    around, across = 80, 12
    vs = [[bm.verts.new((x + (r + w * math.cos(b)) * math.cos(a), y - w * math.sin(b), z + (r + w * math.cos(b)) * math.sin(a)))
           for b in np.arange(across) * 2 * math.pi / across] for a in np.arange(around) * 2 * math.pi / around]
    faces = [bm.faces.new((vs[i][j], vs[i][j - 1], vs[i - 1][j - 1], vs[i - 1][j])) for i in range(around) for j in range(across)]
    for f in faces:
        f[mark], f.smooth, f.material_index = 1, True, len(me.materials) - 1
    bmesh.ops.recalc_face_normals(bm, faces=faces)
    bmesh.ops.triangulate(bm, faces=faces)
    bm.to_mesh(me)
    bm.free()

# Each ball's vertices and where they were, before anything bends them.
balls = []
for *c, reach in p.get("balls", []):
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    away = co.reshape(-1, 3) - c
    on = np.linalg.norm(away, axis=1) < reach
    balls.append((np.array(c), on, away[on]))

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

if "wedge" in p:
    x0, x1, k = p["wedge"]
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    co[:, 1] *= 1 - (1 - k) * np.clip((co[:, 0] - x0) / (x1 - x0), 0, 1)
    me.vertices.foreach_set("co", co.ravel())
    me.update()

if "hole" in p:
    x, z, r, k, far = p["hole"]
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    away = co[:, [0, 2]] - (x, z)
    d = np.maximum(np.linalg.norm(away, axis=1), 1e-9)
    for i, k in enumerate(np.broadcast_to(k, 2)):
        grown = np.where(d < far, np.interp(d, [0, r, far], [0, r * k, far]) / d, 1)
        away[:, i] *= 1 + (grown - 1) * np.clip(-co[:, 1] / 0.1, 0, 1)
    co[:, [0, 2]] = away + (x, z)
    me.vertices.foreach_set("co", co.ravel())
    me.update()

if "flare" in p:
    z0, z1, dx, dy = p["flare"]
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    # The back stays: nothing behind the middle moves, all of it from 0.15 in front.
    w = np.clip((z1 - co[:, 2]) / (z1 - z0), 0, 1) * np.clip(-co[:, 1] / 0.15, 0, 1)
    co[:, 0] += np.sign(co[:, 0]) * dx * w
    co[:, 1] -= dy * w
    me.vertices.foreach_set("co", co.ravel())
    me.update()

for c, on, away in balls:
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    far = np.linalg.norm(away, axis=1, keepdims=True)
    s = np.array(p.get("s", [1, 1, 1]))
    centre = c + (co[on] - c - away).mean(0)
    co[on] = centre + away / far * np.median(far) * np.cbrt(s.prod()) / s
    me.vertices.foreach_set("co", co.ravel())
    me.update()
    print("ball:", on.sum(), "vertices, radius", np.median(far).round(3))

for mat in me.materials:
    if mat and mat.use_nodes:
        for n in mat.node_tree.nodes:
            if n.type == 'BSDF_PRINCIPLED':
                for link in list(n.inputs["Metallic"].links):
                    mat.node_tree.links.remove(link)
                n.inputs["Metallic"].default_value = 0
                n.inputs["Roughness"].default_value = p.get("gloss", 1)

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


def keep_faces(me, ring):
    """Only the piping's faces (ring 1), or all but them (0)."""
    bm = bmesh.new()
    bm.from_mesh(me)
    mark = bm.faces.layers.int["ring"]
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[mark] != ring], context='FACES')
    bm.to_mesh(me)
    bm.free()


piping = None
if "ring" in p:
    piping = high.copy()
    piping.data = me.copy()
    bpy.context.scene.collection.objects.link(piping)
    keep_faces(piping.data, 1)
    keep_faces(low.data, 0)
only(low)
# Generated models come split along their texture's seams: weld them, or the cut-down mesh keeps every seam and the
# new layout breaks into thousands of specks.
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.mesh.remove_doubles(threshold=0.0001)
bpy.ops.object.mode_set(mode='OBJECT')
tris = sum(len(f.vertices) - 2 for f in low.data.polygons)
dec = low.modifiers.new("dec", 'DECIMATE')
dec.ratio = min(1.0, (p.get("tris", 14000) - (len(piping.data.polygons) if piping else 0)) / tris)
bpy.ops.object.modifier_apply(modifier="dec")
if low.data.has_custom_normals:
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
low.data.shade_smooth()
if piping:
    only(low, piping, active=low)
    bpy.ops.object.join()
for uv in list(low.data.uv_layers):
    low.data.uv_layers.remove(uv)
low.data.uv_layers.new(name="bake")
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.006)
bpy.ops.object.mode_set(mode='OBJECT')
crumbs = split_overlaps(low.data)
bpy.ops.object.mode_set(mode='EDIT')
# Smart UV leaves about two thirds of the image empty: pack the islands tighter, turned and nested (about 55% used).
bpy.ops.uv.select_all(action='SELECT')
bpy.ops.uv.pack_islands(rotate=True, margin=0.003, shape_method='CONCAVE')
bpy.ops.object.mode_set(mode='OBJECT')
uvs = low.data.uv_layers.active.data
for f, at in crumbs:
    for k in range(3):
        uvs[3 * f + k].uv = uvs[at].uv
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


if "gloss" in p:
    # Where the app's camera is from the head (CAMERA_EYE): a sheen depends on it.
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.location = (0, -10.1, 2.7)
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.bake.view_from = 'ACTIVE_CAMERA'


def run(passes):
    only(high, low, active=low)
    kind = 'DIFFUSE'
    if "gloss" in p:
        kind, passes = 'COMBINED', {'DIRECT', 'INDIRECT', 'DIFFUSE', 'GLOSSY'}
    bpy.ops.object.bake(type=kind, pass_filter=passes, use_selected_to_active=True,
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

if "rich" in p:
    px = np.array(target.pixels[:]).reshape(-1, 4)
    top = px[:, :3].max(axis=1, keepdims=True)
    px[:, :3] = top * (px[:, :3] / np.maximum(top, 1e-6)) ** np.array(p["rich"])
    target.pixels.foreach_set(px.ravel().astype(np.float32))

if "floor" in p:
    px = np.array(target.pixels[:]).reshape(-1, 4)
    px[:, :3] = np.maximum(px[:, :3], p["floor"])
    target.pixels.foreach_set(px.ravel().astype(np.float32))

png_path = os.path.join(tempfile.mkdtemp(), "bake.png")
target.filepath_raw = png_path
target.file_format = 'PNG'
target.save()
if p.get("shade"):
    subprocess.run(["oxipng", "-q", "-o", "max", "-Z", "--strip", "all", png_path], check=True)
    picture = open(png_path, "rb").read()
else:
    webp_path = png_path[:-3] + "webp"
    subprocess.run(["cwebp", "-quiet", "-q", "90", "-m", "6", "-sharp_yuv", png_path, "-o", webp_path], check=True)
    picture = open(webp_path, "rb").read()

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
mesh = zlib.compress(b"".join(np.array(a, t).tobytes() for a, t in [(pos, np.float32), (uvs, np.float32), (idx, np.uint32)]), 9)
with open(out, "wb") as f:
    f.write(b"HAT2" + struct.pack("<III", len(pos), len(idx), len(mesh)) + mesh + picture)
print("wrote", out, "verts", len(pos), "tris", len(idx) // 3, "mesh", len(mesh), "picture", len(picture))
