# The moving parts of a hat, painted by hand in Blender on its baked mesh (plus/docs/hats.md).
#
#   blender -P scripts/hats/paint.py -- open <id>       drag over what moves: it turns orange (Ctrl takes it back)
#   blender -P scripts/hats/paint.py -- open <id> all   starts over with the whole hat orange: Ctrl off what stays still
#   blender -b -P scripts/hats/paint.py -- save <id>    writes it to the manifest's "bones"
#
# The selection is kept in target/hats/<id>.blend, saved by itself every few seconds, and "open" goes on with it.
# After a new bake it is carried over to the new mesh, each vertex as the old one nearest to it. Pieces that do not touch are
# parts of their own. A part the manifest has no bone for becomes a firm one (tilts whole), its one bone from where it
# joins the hat to its far end: adjust "points" by hand if it tilts wrong, or for a part that bends.
import bpy, sys, json, os, re, struct, zlib
import numpy as np
from mathutils.kdtree import KDTree

mode, hat, *every = sys.argv[sys.argv.index("--") + 1:]
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
folder = os.path.join(root, "plus/assets/accessories", hat)
blend = os.path.join(root, "target/hats", hat + ".blend")
manifest_path = os.path.join(folder, "manifest.json")
text = open(manifest_path).read()
bones = json.loads(text)["bones"]

b = open(os.path.join(folder, "model.hat"), "rb").read()
assert b[:4] == b"HAT2", "not a hat model"
nv, ni, size = struct.unpack("<III", b[4:16])
mesh, picture = zlib.decompress(b[16:16 + size]), b[16 + size:]
pos = np.frombuffer(mesh, "<f4", nv * 3).reshape(-1, 3)
uvs = np.frombuffer(mesh, "<f4", nv * 2, nv * 12).reshape(-1, 2)
tris = np.frombuffer(mesh, "<u4", ni, nv * 20).reshape(-1, 3)


def fits(o):
    co = np.empty(len(o.data.vertices) * 3, np.float32)
    o.data.vertices.foreach_get("co", co)
    return len(co) == nv * 3 and np.allclose(co.reshape(-1, 3), np.c_[pos[:, 0], -pos[:, 2], pos[:, 1]], atol=1e-4)


def painted(o):
    """Which of model.hat's vertices are painted."""
    if o.mode == 'EDIT':
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode='OBJECT')
    on = np.array([v.select for v in o.data.vertices])
    if fits(o):
        return on
    print("model.hat is a new bake: the painting is carried over")
    tree = KDTree(len(on))
    for i, v in enumerate(o.data.vertices):
        tree.insert(v.co, i)
    tree.balance()
    return on[[tree.find((x, -z, y))[1] for x, y, z in pos.tolist()]]


def pieces(on, weld):
    """The vertices in `on` by the pieces their triangles join them into, the biggest first."""
    up = np.arange(weld.max() + 1)
    full = weld[tris[on[tris].all(1)]]
    while True:
        low = up.copy()
        np.minimum.at(low, full.ravel(), up[full].min(1).repeat(3))
        if (low == up).all():
            break
        up = low
    mine = up[weld]
    return sorted((np.flatnonzero(on & (mine == k)) for k in np.unique(mine[on])), key=len, reverse=True)


def build(on):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    me = bpy.data.meshes.new(hat)
    me.from_pydata([(x, -z, y) for x, y, z in pos.tolist()], [], tris.tolist())
    me.shade_smooth()
    layer = me.uv_layers.new(name="bake")
    layer.data.foreach_set("uv", uvs[tris.ravel()].ravel())
    picture_path = os.path.join(os.path.dirname(blend), hat + (".webp" if picture[:4] == b"RIFF" else ".png"))
    open(picture_path, "wb").write(picture)
    img = bpy.data.images.load(picture_path)
    img.pack()
    mat = bpy.data.materials.new(hat)
    mat.use_nodes = True
    node = mat.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = img
    mat.node_tree.links.new(node.outputs[0], mat.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
    mat.node_tree.nodes.active = node
    me.materials.append(mat)
    o = bpy.data.objects.new(hat, me)
    bpy.context.scene.collection.objects.link(o)
    me.vertices.foreach_set("select", on)
    for edge in me.edges:
        edge.select = all(me.vertices[v].select for v in edge.vertices)
    for face in me.polygons:
        face.select = all(me.vertices[v].select for v in face.vertices)
    return o


def show(o):
    """Edit mode with the circle brush, adding to the selection, over the hat's own picture from the front."""
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    for win in bpy.context.window_manager.windows:
        for area in win.screen.areas:
            if area.type != 'VIEW_3D':
                continue
            space = area.spaces.active
            space.shading.color_type = 'TEXTURE'
            region = next(r for r in area.regions if r.type == 'WINDOW')
            with bpy.context.temp_override(window=win, area=area, region=region):
                bpy.ops.object.mode_set(mode='EDIT')
                bpy.ops.mesh.select_mode(type='VERT')
                bpy.ops.wm.tool_set_by_id(name="builtin.select_circle")
                brush = win.workspace.tools.from_space_view3d_mode('EDIT_MESH').operator_properties("view3d.select_circle")
                brush.mode, brush.radius = 'ADD', 15
            view = space.region_3d
            view.view_perspective = 'ORTHO'
            view.view_rotation = (0.7071, 0.7071, 0, 0)
            view.view_location = (0, 0, (pos[:, 1].min() + pos[:, 1].max()) / 2)
            view.view_distance = 5
            return


def keep():
    """Saves what was painted, so closing the window loses nothing."""
    if bpy.data.is_dirty:
        bpy.ops.wm.save_mainfile()
    return 3


if mode == "open":
    os.makedirs(os.path.dirname(blend), exist_ok=True)
    if os.path.exists(blend):
        bpy.ops.wm.open_mainfile(filepath=blend)
    o = bpy.data.objects.get(hat)
    if every or not o or not fits(o):
        build(np.ones(nv, bool) if every else painted(o) if o else np.isin(np.arange(nv), [v for b in bones for v in b.get("vertices", [])]))
        bpy.ops.wm.save_as_mainfile(filepath=blend)
    if not bpy.app.background:
        # Opening a file replaces the windows: wait for the new ones.
        bpy.app.timers.register(lambda: show(bpy.data.objects[hat]), first_interval=0.5, persistent=True)
        bpy.app.timers.register(keep, first_interval=5, persistent=True)
elif mode == "save":
    bpy.ops.wm.open_mainfile(filepath=blend)
    o = bpy.data.objects[hat]
    # Vertices at one spot (along a uv seam) are painted together, or the seam would tear open.
    _, weld = np.unique(np.round(pos.astype(float) * 1e4), axis=0, return_inverse=True)
    weld = weld.ravel()
    on = painted(o)
    on = np.isin(weld, weld[on])
    # A hand-painted part has holes and specks: fill what the paint closes in (not a part of its own that no paint touches: a
    # face rim), then
    # give each speck to the nearest piece.
    edge = tris[on[tris].any(1) & ~on[tris].all(1)]
    for q in pieces(~on, weld)[1:]:
        if np.isin(edge, q).any():
            on[q] = True
    found = pieces(on, weld)
    parts = [q for q in found if len(q) >= 100]
    assert parts, f"{hat}: nothing is painted"
    for q in (q for q in found if len(q) < 100):
        gaps = [np.linalg.norm(pos[b] - pos[q].mean(0), axis=1).min() for b in parts]
        k = int(np.argmin(gaps))
        if gaps[k] < 0.25:
            parts[k] = np.union1d(parts[k], q)
        else:
            print(f"left out a speck of {len(q)} vertices at {pos[q].mean(0).round(2)}")
    out = []
    for old in bones:
        # A bone keeps its points for the piece that takes most of what it had.
        had = old.get("vertices")
        best = max(parts, key=lambda q: np.isin(q, had).sum(), default=None) if had else None
        if had is None:
            out.append(old)
        elif best is not None and np.isin(best, had).any():
            out.append({**old, "vertices": best.tolist()})
            parts = [q for q in parts if q is not best]
    for q in parts:
        mine = np.isin(np.arange(nv), q)
        edge = mine[tris]
        rim = np.unique(tris[edge.any(1) & ~edge.all(1)])
        rim = pos[rim[mine[rim]]].astype(float)
        part = pos[q].astype(float)
        joint = rim.mean(0) if len(rim) else part[part[:, 1].argmin()]
        way = part.mean(0) - joint
        way = way / np.linalg.norm(way) if np.linalg.norm(way) > 1e-3 else np.array([0.0, 1.0, 0.0])
        tip = joint + way * max(((part - joint) @ way).max(), 0.05)
        out.append({"points": [[round(float(c), 3) for c in x] for x in (joint, tip)], "reach": 0.3, "firm": True, "vertices": q.tolist()})
    for bone in out:
        print(f"{len(bone.get('vertices', []))} vertices, bone {bone['points']}")
    rows = []
    for bone in out:
        head = json.dumps({k: v for k, v in bone.items() if k != "vertices"})
        rows.append(f"    {head[:-1]},\n     \"vertices\": {json.dumps(bone['vertices'])}}}" if "vertices" in bone else f"    {head}")
    body = "[\n" + ",\n".join(rows) + "\n  ]" if rows else "[]"
    new = text[:text.index('"bones":')] + f'"bones": {body}\n}}\n'
    json.loads(new)
    open(manifest_path, "w").write(new)
    print("wrote", manifest_path)
else:
    sys.exit("open or save")
