# Darkens a crease down the scarf end's right edge where it comes over the wrap, before scripts/hats/bake.py bakes the
# scarf model (.glb) with "shade" (crates/cat-scene3d/src/model/scarf.rs has the bake settings). The shape is left as
# the model has it.
#
#   blender -b --factory-startup -P scripts/hats/scarf-crease.py -- <scarf.glb> <out.glb> '<json>'
#
# json: "x" [x0, x1] darkening toward the end's right edge x1, "y": in front of this, "z" [z0, z1]: the band over the
# wrap, "k": darkest (Blender axes: x right, y back, z up). It is a vertex colour that bake.py's "shade" multiplies into
# the light, so it recolours with the strap.
import bpy, sys, json
import numpy as np

argv = sys.argv[sys.argv.index("--") + 1:]
src, out, c = argv[0], argv[1], json.loads(argv[2])
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
for o in [o for o in bpy.data.objects if o.type == 'MESH']:
    # In world space (glTF import may leave a transform on the object), as bake.py reads it.
    o.data.transform(o.matrix_world)
    o.matrix_world.identity()
    me = o.data
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    x0, x1 = c["x"]
    z0, z1 = c["z"]
    k = np.clip((co[:, 0] - x0) / (x1 - x0), 0, 1) * (co[:, 1] < c["y"]) * (co[:, 0] < x1 + 0.01)
    k *= np.clip((co[:, 2] - z0) / 0.02, 0, 1) * np.clip((z1 - co[:, 2]) / 0.02, 0, 1)
    k = k * k * (3 - 2 * k)
    v = 1 - c["k"] * k
    me.color_attributes.new("crease", 'FLOAT_COLOR', 'POINT').data.foreach_set("color", np.column_stack([v, v, v, np.ones_like(v)]).ravel().astype(np.float32))
bpy.ops.export_scene.gltf(filepath=out, export_format='GLB', export_vertex_color='NAME', export_vertex_color_name='crease',
                          export_all_vertex_colors=True)
print("wrote", out)
