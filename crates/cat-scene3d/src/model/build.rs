//! Building the cat: its state at creation and the node tree, meshes and parts (each feature file holds its build_*).
use super::*;

impl Cat3d {
    /// The tuxedo cat after applyCoat + applyShape, for a stage of `width` x `height` CSS pixels.
    pub fn new(width: f64, height: f64, now: f64) -> Cat3d {
        Cat3d::with_seed(width, height, now, now as u64)
    }

    /// As `new`, with the seed of the model's Math.random.
    pub fn with_seed(width: f64, height: f64, now: f64, seed: u64) -> Cat3d {
        let fur = hex("#151515");
        let line = hex("#8b8f86");
        let patch = hex("#f8f6ef");
        let eye_color = hex("#e2b93b");
        let mut c = Cat3d {
            nodes: Vec::new(),
            names: Vec::new(),
            hold_tick_at: now + 200.0,
            meshes: Vec::new(),
            dirty: Vec::new(),
            restyled: Vec::new(),
            hidden_scratch: Vec::new(),
            spheres: Vec::new(),
            moved_since_pick: Vec::new(),
            decal_at: Vec::new(),
            parts: Vec::new(),
            world: Vec::new(),
            keys: Vec::new(),
            cap_meshes: Vec::new(),
            stage: DVec2::new(width, height),
            keyboard: 0,
            keyboard_base: 0,
            board_color: String::new(),
            board_tone: None,
            windows_keys: false,
            layout: KeyboardLayout::Compact,
            boards: Vec::new(),
            kb_half: 0.0,
            kb_back_z: 0.0,
            show_keyboard: true,
            mouse_sign: 1.0,
            mouse_paw: L,
            mouse_rest: MOUSE_REST_RIGHT,
            mouse_group: 0,
            mouse_body: 0,
            mouse_wheel: 0,
            covers: [0; 2],
            pad: Default::default(),
            scene: None,
            scene_out: Default::default(),
            groove: Default::default(),
            scene_end_at: 0.0,
            kit: Default::default(),
            kb_scene: Default::default(),
            head_fresh: false,
            pad_on: false,
            pad_frame: None,
            body_shear: 0,
            body: 0,
            head_shear: 0,
            head: 0,
            collar: 0,
            ear_pivots: [0; 2],
            tail: 0,
            eyes: [-1.0, 1.0].map(|s| Eye { s, iris: 0, pupil: 0, lid: 0, blush: 0, spiral: 0 }),
            legs: std::array::from_fn(|side| Leg {
                sign: if side == L { -1.0 } else { 1.0 },
                rim: 0,
                core: 0,
                root: 0,
                foot: 0,
                foot_outline: 0,
                foot_fill: 0,
                pos: PAW_REST[side],
                curve: QuadBezier3(DVec3::ZERO, DVec3::ZERO, DVec3::ZERO),
                to: PAW_REST[side],
                from: DVec3::ZERO,
                tap_at: NEVER,
                landed: true,
                pending: None,
                held: false,
                mode: PawMode::Rest,
                glass: GlassPaw::default(),
                glass_amt: 0.0,
                cover_amt: 0.0,
                glass_sprite: 0,
            }),
            mouse_body_color: hex("#fbfbf3"),
            wheel_color: hex("#f2b25c"),
            key_glow: eye_color,
            looks: Default::default(),
            tex: Default::default(),
            adapter_keys: Vec::new(),
            adapter_buttons: Vec::new(),
            prev_keys: Vec::new(),
            prev_buttons: 0,
            button_down_since: 0.0,
            btn: [false; 3],
            down: HashMap::new(),
            hold: HashMap::new(),
            over_cat: false,
            active_ms: 16.0,
            fixed_pacing: false,
            fixed_ms: UNCAPPED_MS,
            asleep_ms: 1000.0 / 30.0,
            uncapped_fps: 0,
            last: now,
            last_key: NEVER,
            last_mouse: NEVER,
            last_click: NEVER,
            last_wheel: NEVER,
            wheel_at: NEVER,
            wheel_dir: 1.0,
            last_look_at: NEVER,
            jolt: NEVER,
            thump: 0.0,
            thump_side: 0.0,
            rate: 0.0,
            turn: 0.0,
            nod: 0.0,
            tilt: 0.0,
            lid: 0.0,
            happy_eyes: false,
            blink_at: now + 2500.0,
            blink_until: 0.0,
            gaze: DVec2::ZERO,
            pointer: None,
            screen_look: None,
            follow_everywhere: true,
            phase: 0.0,
            last_side: L,
            mouse_down: false,
            wig: DVec2::ZERO,
            mouse_lean: 0.0,
            sx: 0.0,
            fwd: 0.0,
            fwd_goal: 0.0,
            pupil: 1.0,
            ear_tw: 0.0,
            ear_at: 0.0,
            motion_px: None,
            motion_at: NEVER,
            motion_v: DVec2::ZERO,
            rng: Rng::new(seed),
            clock: ModelClock::framed(now),
            last_frame_at: NEVER,
            frame_timer_due: None,
            next_attempt: now,
            skipped_due: None,
            drew_late: false,
            woke_at: 0.0,
            bounce_at: NEVER,
            stretch_by: 0.0,
            act: None,
            act_until: 0.0,
            pounce_at: 0.0,
            pounced: false,
            low: 0.0,
            loaf: 0.0,
            tail_down: 0.0,
            tail_move: tail::TailMove::new(),
            tail_last: (super::tail::TAIL_POSES[0].points, 0.0, 0.0, 0.0, DVec3::ZERO),
            tail_reach: 0.0,
            tail_tap: TailTap { to: DVec3::ZERO, from: DVec3::ZERO, pos: DVec3::ZERO, tap_at: NEVER, landed: true, pending: None, held: false, released_at: NEVER },
            adapter_tail: Vec::new(),
            shake: 0.0,
            pet_side: None,
            mood: None,
            mood_at: 0.0,
            mood_until: 0.0,
            cross_amt: 0.0,
            boop_amt: 0.0,
            dizzy_amt: 0.0,
            chin_amt: 0.0,
            mood_eyes: Default::default(),
            cross_side: -1.0,
            dizzy_phase: 0.0,
            sneezed: false,
            next_heart_at: 0.0,
            secure: false,
            paused: false,
            reduced_motion: false,
            chest_fit: DMat4::IDENTITY,
            auto_acts: false,
            next_act: now + 6000.0,
            after_render: None,
            tongue: 0,
            mouth: 0,
            glass_at: 0.0,
            glass_until: 0.0,
            glass_dir: -1,
            glass_still: false,
            overlay: anchors::Overlay::new(),
            collar_mask: None,
            hats: hats::Hats::default(),
            scarf: Default::default(),
            cape: Default::default(),
            tail_ribbon: Default::default(),
            fx: crate::fx::FxPool::new(seed ^ 0x0f0f_5eed),
            cam_shake: DVec2::ZERO,
            hips_fit: DMat4::IDENTITY,
        };
        c.build(fur, line, patch);
        c.paint_fixed_textures();
        c.apply_coat();
        c.world = world_matrices(&c.nodes);
        c
    }

    /// Gives `node` the JavaScript's name for it.
    pub(super) fn name(&mut self, name: impl Into<String>, node: usize) -> usize {
        self.names.push((name.into(), node));
        node
    }

    pub(super) fn node(&mut self, parent: Option<usize>, pos: DVec3) -> usize {
        let mut n = Node::new(parent);
        n.pos = pos;
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    pub(super) fn mesh(&mut self, m: MeshData) -> usize {
        self.meshes.push(Arc::new(m));
        self.dirty.push(false);
        self.restyled.push(false);
        self.spheres.push(None);
        self.moved_since_pick.push(false);
        self.decal_at.push(None);
        self.meshes.len() - 1
    }

    /// A mesh object: its own node under `parent`, drawn with `color`.
    pub(super) fn part(&mut self, parent: Option<usize>, mesh: usize, color: DVec3, side: Side) -> usize {
        let node = self.node(parent, DVec3::ZERO);
        self.parts.push(Part::new(node, mesh, color, side));
        node
    }

    pub(super) fn part_mut(&mut self, node: usize) -> &mut Part {
        self.parts.iter_mut().find(|p| p.node == node).unwrap()
    }

    fn build(&mut self, fur: DVec3, line: DVec3, patch: DVec3) {
        // The head's ellipsoid takes the head canvas: three's sphere uvs.
        let ellipsoid = self.mesh(MeshData { uvs: uv::sphere_uvs(40, 28), ..sphere(1.0, 40, 28, 0.0, TAU, 0.0, PI) });
        self.build_keyboard();
        self.build_mouse();
        let cat_group = self.build_body(ellipsoid, fur, line, patch);
        let hg = self.build_head(ellipsoid, fur);
        self.build_face(hg, fur);
        self.build_whiskers(hg, line);
        self.build_tail(cat_group, fur);
        self.build_legs(ellipsoid, fur, line, patch);
        self.build_pad();
        self.build_butterfly();
        self.build_hats();
        self.build_scarf();
        // Last, so no earlier node, mesh or part index moves (K104).
        self.build_robot();
        self.build_power(hg);
        self.build_tail_ribbon();
        self.build_mood_eyes(hg);
        self.build_cape();
        self.build_party_props(hg);
        self.build_leaf();
        self.build_coffee();
        self.build_music_boxes();
        self.build_sushi();
    }
}
