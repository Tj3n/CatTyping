# Turns the scarf model (.glb) about the neck so its end hangs on the screen's left, the end itself turned back to face
# the viewer, before scripts/hats/bake.py bakes it (crates/cat-scene3d/src/model/scarf.rs has the bake settings):
#
#   blender -b --factory-startup -P scripts/hats/scarf-turn.py -- <scarf.glb> <out.glb> '<json>'
#
# json: "axis" [x, y] the neck's vertical axis, "turn" degrees (negative: the end goes to the screen's left), "face"
# [z0, z1] the end below z0 turned back to face the front, blended in up to z1, and "shift" how far right it then moves
# to hang on from where it comes over the wrap (Blender axes: x right, y back, z up). Keep z1 under the wrap's lowest
# point, or its bottom turns with the end. Optional "fringe" {"x": strand middles, "y": the fringe is in front of this,
# "hem": the end's lower edge, "tip": the strands' rounded tips' height, "w": width kept, "l": length kept between tip
# and hem} thins and shortens the white strands. Optional "crease" {"x": [x0, x1] darkening toward the end's right
# edge x1, "y": in front of this, "z": the band over the wrap, "k": darkest}. Optional "narrow" {"z": [z0, z1] the end
# kept as wide as it is above z1 and k as wide at z0 and below (the fringe too), easing in, "k"}. All run before the
# turn.
import bpy, sys, json, math
import numpy as np

argv = sys.argv[sys.argv.index("--") + 1:]
src, out, p = argv[0], argv[1], json.loads(argv[2])
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
cx, cy = p["axis"]
a = math.radians(p["turn"])
z0, z1 = p["face"]
for o in [o for o in bpy.data.objects if o.type == 'MESH']:
    # In world space (glTF import may leave a transform on the object), as bake.py reads it.
    o.data.transform(o.matrix_world)
    o.matrix_world.identity()
    me = o.data
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    if "fringe" in p:
        f = p["fringe"]
        # Where the model is white: its texture's darkest channel at each vertex.
        img = next(n.image for n in me.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE' and n.image)
        tw, th = img.size
        px = np.empty(tw * th * 4, np.float32)
        img.pixels.foreach_get(px)
        px = px.reshape(th, tw, 4)
        uv = np.empty(len(me.loops) * 2)
        me.uv_layers.active.data.foreach_get("uv", uv)
        uv = uv.reshape(-1, 2)
        lv = np.empty(len(me.loops), int)
        me.loops.foreach_get("vertex_index", lv)
        white = np.zeros(len(co), bool)
        white[lv] = px[(uv[:, 1] % 1 * th).astype(int).clip(0, th - 1), (uv[:, 0] % 1 * tw).astype(int).clip(0, tw - 1), :3].min(axis=1) > 0.5
        # Everything under the hem (the strands' texture seams are not all white), and the white strands on up into the end.
        s = (co[:, 1] < f["y"]) & ((white & (co[:, 2] < f["hem"] + 0.04)) | (co[:, 2] < f["hem"] - 0.01))
        # Each connected piece goes to the strand nearest its middle: strands touch in places, so a vertex's own x can
        # pick the neighbour.
        ev = np.empty(len(me.edges) * 2, int)
        me.edges.foreach_get("vertices", ev)
        ev = ev.reshape(-1, 2)
        ev = ev[s[ev].all(axis=1)]
        label = np.arange(len(co))
        while True:
            m = np.minimum(label[ev[:, 0]], label[ev[:, 1]])
            new = label.copy()
            np.minimum.at(new, ev[:, 0], m)
            np.minimum.at(new, ev[:, 1], m)
            if (new == label).all():
                break
            label = new
        ids, inv = np.unique(label[s], return_inverse=True)
        piece_x = np.bincount(inv, co[s, 0]) / np.bincount(inv)
        mid = np.array(f["x"])
        c = mid[np.abs(piece_x[inv, None] - mid).argmin(axis=1)]
        # The mesh is split at its texture's seams: vertices at one spot take the middle of the biggest piece among
        # them, or the seam opens.
        _, spot = np.unique(np.round(co[s] * 1e5), axis=0, return_inverse=True)
        spot = spot.ravel()
        size = np.bincount(inv)[inv]
        best = np.full(spot.max() + 1, -1)
        order = np.argsort(size)
        best[spot[order]] = order
        c = c[best[spot]]
        co[s, 0] = c + (co[s, 0] - c) * f["w"]
        # Shorter by pressing the strands between their tips and the hem; the rounded tips (the lowest "tip") keep
        # their shape and move up.
        z, hem, tip = co[s, 2], f["hem"], f["tip"]
        d = (hem - tip) * (1 - f["l"])
        co[s, 2] = np.where(z < tip, z + d, np.where(z < hem, hem - (hem - z) * (hem - tip - d) / (hem - tip), z))
        print("fringe vertices", s.sum())
    if "crease" in p:
        # A darker strip down the end's right edge where it comes over the wrap, as a vertex colour that bake.py's
        # "shade" multiplies into the light (so it recolours with the strap). Before the turn the end is in the middle.
        c = p["crease"]
        x0, x1 = c["x"]
        z0_, z1_ = c["z"]
        k = np.clip((co[:, 0] - x0) / (x1 - x0), 0, 1) * (co[:, 1] < c["y"]) * (co[:, 0] < x1 + 0.01)
        k *= np.clip((co[:, 2] - z0_) / 0.02, 0, 1) * np.clip((z1_ - co[:, 2]) / 0.02, 0, 1)
        k = k * k * (3 - 2 * k)
        v = 1 - c["k"] * k
        me.color_attributes.new("crease", 'FLOAT_COLOR', 'POINT').data.foreach_set("color", np.column_stack([v, v, v, np.ones_like(v)]).ravel().astype(np.float32))
    if "narrow" in p:
        # The end narrower toward its lower edge (it flares there), about its own middle line.
        n = p["narrow"]
        t = np.clip((n["z"][1] - co[:, 2]) / (n["z"][1] - n["z"][0]), 0, 1)
        mx = co[co[:, 2] < n["z"][0], 0].mean()
        co[:, 0] = mx + (co[:, 0] - mx) * (1 - (1 - n["k"]) * t)
    x, y = co[:, 0] - cx, co[:, 1] - cy
    co[:, 0], co[:, 1] = cx + x * math.cos(a) - y * math.sin(a), cy + x * math.sin(a) + y * math.cos(a)
    # The end turned back about its own vertical middle line, so it faces the front where it hangs.
    hang = co[:, 2] < z0
    ex, ey = co[hang, 0].mean(), co[hang, 1].mean()
    w = np.clip((z1 - co[:, 2]) / (z1 - z0), 0, 1)
    w = w * w * (3 - 2 * w)
    b = -a * w
    x, y = co[:, 0] - ex, co[:, 1] - ey
    co[:, 0], co[:, 1] = ex + x * np.cos(b) - y * np.sin(b) + p.get("shift", 0) * w, ey + x * np.sin(b) + y * np.cos(b)
    me.vertices.foreach_set("co", co.ravel())
    me.update()
    print("end middle", round(ex, 3), round(ey, 3))
bpy.ops.export_scene.gltf(filepath=out, export_format='GLB', export_vertex_color='NAME', export_vertex_color_name='crease',
                          export_all_vertex_colors=True)
print("wrote", out)
