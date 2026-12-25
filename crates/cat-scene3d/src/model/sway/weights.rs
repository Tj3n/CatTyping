//! Which vertices follow which bone: chains, painted masks and the weights built from them.
use super::*;

/// A polyline in the anchor's space (n points: n - 1 bones, each starting where the one before ends), how far from it
/// a vertex may be and still follow it, and whether it is a firm part (an eye, an ear, a claw): one piece that tilts
/// whole on its bone, every vertex within reach at full weight but for a short blend at the seam where it joins.
/// `vertices`, when the manifest names them, are the part's own (painted by hand on the baked mesh): the chain takes
/// those and no others, and a firm part takes them whole at any distance, but for a blend `PAINTED_EDGE` wide inside
/// its painted edge.
pub(in crate::model) struct Chain {
    pub(in crate::model) points: Vec<DVec3>,
    pub(in crate::model) reach: f64,
    pub(in crate::model) firm: bool,
    pub(in crate::model) vertices: Vec<usize>,
}

impl Chain {
    /// A soft part that bends along its bones.
    pub(in crate::model) fn soft(points: Vec<DVec3>, reach: f64) -> Chain {
        Chain { points, reach, firm: false, vertices: Vec::new() }
    }
}

/// A firm part's seam: over the first this much of its bone, and this much of its reach past its reach, its weight
/// fades from none to full.
pub(super) const FIRM_SEAM: f64 = 0.15;

/// How far over the surface a firm part's painted vertices blend in from its painted edge, so the triangles between it
/// and what stays still bend there instead of stretching.
pub(super) const PAINTED_EDGE: f64 = 0.05;

/// Per vertex: how far over the surface it lies from the nearest vertex outside `painted`, up to `PAINTED_EDGE` (-1 when
/// it is not painted). Copies of a vertex at one spot (along a uv seam) count as one.
pub(super) fn inward(rest: &MeshData, painted: &[usize]) -> Vec<f64> {
    use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};
    let mut key = HashMap::new();
    let weld: Vec<usize> = rest.positions.iter().map(|p| { let n = key.len(); *key.entry((DVec3::from(p.map(f64::from)) * 1e4).round().as_ivec3()).or_insert(n) }).collect();
    let mut at = vec![DVec3::ZERO; key.len()];
    weld.iter().zip(&rest.positions).for_each(|(w, p)| at[*w] = DVec3::from(p.map(f64::from)));
    let mut on = vec![false; key.len()];
    painted.iter().for_each(|&v| on[weld[v]] = true);
    let mut near = vec![Vec::new(); key.len()];
    for t in rest.indices.chunks(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (weld[a as usize], weld[b as usize]);
            near[a].push(b);
            near[b].push(a);
        }
    }
    let mut d = vec![PAINTED_EDGE; key.len()];
    let mut todo = BinaryHeap::new();
    for u in (0..key.len()).filter(|&u| on[u] && near[u].iter().any(|&w| !on[w])) {
        d[u] = 0.0;
        todo.push((Reverse(0u64), u));
    }
    while let Some((Reverse(e), u)) = todo.pop() {
        let e = f64::from_bits(e);
        if e > d[u] { continue }
        for &w in &near[u] {
            let f = e + at[u].distance(at[w]);
            if on[w] && f < d[w] { d[w] = f; todo.push((Reverse(f.to_bits()), w)); }
        }
    }
    weld.iter().map(|&w| if on[w] { d[w] } else { -1.0 }).collect()
}

impl SwayRig {
    pub(in crate::model) fn new(chains: &[Chain], feel: Feel, rest: Arc<MeshData>) -> SwayRig {
        SwayRig::new_along(chains, feel, rest, None)
    }

    /// As `new`, each vertex weighted by where `along` places it instead of where it is (say, a tube's vertices at their
    /// ring's centre on its spine: a part that folds over itself is then weighted along itself, not by what it folds
    /// against).
    pub(in crate::model) fn new_along(chains: &[Chain], feel: Feel, rest: Arc<MeshData>, along: Option<&[DVec3]>) -> SwayRig {
        assert!(along.is_none_or(|a| a.len() == rest.positions.len()), "one place per vertex");
        let mut bones = Vec::new();
        // Per chain: its bones' range and reach, and the vertices it may take when it names them.
        let mut spans = Vec::new();
        for Chain { points, reach, firm, vertices } in chains {
            let first = bones.len();
            for (k, w) in points.windows(2).enumerate() {
                let parent = (k > 0).then(|| bones.len() - 1);
                bones.push(SwayBone { parent, root: w[0], tip: w[1], radius: 0.0, angle: DVec2::ZERO, speed: DVec2::ZERO });
            }
            let own = (!vertices.is_empty()).then(|| inward(&rest, vertices));
            spans.push((first..bones.len(), *reach, *firm, own));
        }
        assert!(bones.len() < NONE as usize, "too many bones");
        let mut weights = Vec::new();
        for (v, p) in rest.positions.iter().enumerate() {
            let p = DVec3::from(p.map(f64::from));
            let q = along.map_or(p, |a| a[v]);
            // The nearest bone within its chain's reach, over every chain.
            // A chain naming its vertices takes only those, a firm one whatever the distance; the rest go by reach.
            let near = spans.iter().flat_map(|(range, reach, firm, own)| range.clone().map(move |i| (i, *reach, *firm, own.as_deref())))
                .map(|(i, reach, firm, own)| { let (s, d) = seg(q, bones[i].root, bones[i].tip); (i, s, d, reach, firm, own.map(|o| o[v])) })
                .filter(|&(_, _, d, reach, firm, own)| match own {
                    Some(inside) => inside >= 0.0 && (firm || d < reach),
                    None => d < reach * if firm { 1.0 + FIRM_SEAM } else { 1.0 },
                })
                .min_by(|a, b| (a.5.is_none(), a.2).partial_cmp(&(b.5.is_none(), b.2)).unwrap());
            let Some((a, s, d, reach, firm, own)) = near else { continue };
            let edge = match (firm, own) {
                (true, Some(inside)) => smoothstep(0.0, PAINTED_EDGE, inside),
                (true, None) => smoothstep(0.0, FIRM_SEAM, s) * (1.0 - smoothstep(reach, reach * (1.0 + FIRM_SEAM), d)),
                (false, _) => 1.0 - smoothstep(0.8 * reach, reach, d),
            };
            let child = bones.iter().position(|b| b.parent == Some(a));
            let pair = match (bones[a].parent, child) {
                _ if firm => [(a, 1.0), (NONE as usize, 0.0)],
                // A chain's first bone fades in from rest over its first 40%.
                (None, _) if s < 0.4 => [(a, smoothstep(0.0, 0.4, s)), (NONE as usize, 0.0)],
                // At a joint, half and half with the bone on the other side.
                (_, Some(c)) if s > 0.8 => { let w = 1.0 - 0.5 * smoothstep(0.8, 1.0, s); [(a, w), (c, 1.0 - w)] }
                (Some(up), _) if s < 0.2 => { let w = 0.5 + 0.5 * smoothstep(0.0, 0.2, s); [(a, w), (up, 1.0 - w)] }
                _ => [(a, 1.0), (NONE as usize, 0.0)],
            };
            if pair[0].1 * edge > 1e-4 {
                weights.push((v as u32, pair.map(|(b, w)| (b as u8, (w * edge) as f32))));
                if pair[0].1 >= 0.5 && s > 0.5 {
                    bones[a].radius = bones[a].radius.max(seg(p, bones[a].root, bones[a].tip).1);
                }
            }
        }
        SwayRig { bones, feel, weights, rest, prev: [None; 2], gap: 0.0, shake: 0.0, phase: 0.0, still: true, held: DVec3::ZERO }
    }
}
