//! The cat thread (A7): the behaviour core, the 3D model and the renderer, fed by `Msg`s and paced by the model.
//! The core's calls go to the model, its sounds to cat-audio, the head's and hat's anchors to the webview's bubbles.
use super::hits::HitSnapshot;
use super::paws::Paws;
use super::stage::{Insets, Pose, PoseEase, Stage};
use super::{dump, Msg, PadMsg};
use arc_swap::ArcSwapOption;
use cat_core::behaviour::{json, BehaviourSettings, CatCore, Effects, IdleScene, ModelCall, ModelProbe, PeekEdge, PeekPose, Sound};
use cat_core::input::CoreEvent;
use cat_core::trackpad::Trackpad;
use cat_render::{FrameStats, Gpu, Renderer3d, WindowSurface};
use cat_scene3d::{AlphaMask, BoardTone, Cat3d, Change, KeyboardLayout, PadClick, PadFrame, PadPoint, PickScene, PresentGate};
use serde_json::{json, Value};
use std::cell::{OnceCell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub(super) struct CatThread {
    pub gpu: Gpu,
    pub surface: WindowSurface,
    pub renderer: Renderer3d,
    pub cat: Cat3d,
    pub core: CatCore,
    pub settings: BehaviourSettings,
    pub pad: Trackpad,
    pub rx: Receiver<Msg>,
    pub hits: Arc<ArcSwapOption<HitSnapshot>>,
    pub hits_wanted: Arc<AtomicBool>,
    pub key_at_calls: Arc<AtomicU32>,
    pub frames: Arc<AtomicU32>,
    pub scale: f32,
    pub app: AppHandle,
    pub stage: Stage,
    pub t0: Instant,
    /// K102: the asleep cat's Zzz goes on it as Core Animation layers where it can (`view::zzz`).
    #[cfg(target_os = "macos")]
    pub view: crate::view::PetView,
}

/// Most events never ask the model (cursor moves, keys): build the pick scene on the first question only.
struct LazyProbe<'a> {
    cat: RefCell<&'a mut Cat3d>,
    scene: OnceCell<PickScene>,
}

impl LazyProbe<'_> {
    fn scene(&self) -> &PickScene {
        self.scene.get_or_init(|| self.cat.borrow_mut().pick_scene())
    }
}

impl ModelProbe for LazyProbe<'_> {
    fn over_head(&self, x: f64, y: f64) -> bool {
        self.scene().over_head(x, y)
    }
    fn over_pet(&self, x: f64, y: f64) -> bool {
        self.scene().over_pet(x, y)
    }
    fn over_body(&self, x: f64, y: f64) -> bool {
        self.scene().over_body(x, y)
    }
    fn over_collar(&self, x: f64, y: f64) -> bool {
        self.scene().over_collar(x, y)
    }
}

/// Device pixels a vertex may move before the frame is presented: 4x MSAA places an edge to a quarter pixel, so a
/// smaller move changes at most one sample of a pixel.
const PRESENT_PX: f32 = 0.25;
/// How long a resize waits at most for the bubble insets set for the new size before drawing anyway.
const STAGE_WAIT_MS: f64 = 200.0;

struct Loop {
    peek: PoseEase,
    peek_target: Option<PeekPose>,
    /// K103: the peek's paws on the stage's edge.
    paws: Paws,
    anchors_sent: Value,
    collar_version: Option<u64>,
    hour_at: f64,
    fonts: cat_text::Fonts,
    /// The pet window is hidden: the core keeps its timers, the model and the GPU stay idle.
    hidden: bool,
    /// macOS says no part of the window can be seen: idle as when hidden.
    occluded: bool,
    /// K102: a frame that would look like the one on screen is neither drawn nor presented.
    gate: PresentGate,
    /// For the totals: when the pet under way ends (stroking renews it), and whether the cat slept.
    petted_until: f64,
    asleep: bool,
    /// K133: the webview was told that the cat plays over the work.
    slacking: bool,
    /// K102: the Zzz the pet view shows.
    #[cfg(target_os = "macos")]
    zzz_sent: Option<crate::view::zzz::ZzzPlace>,
    /// The last bubble insets (`Msg::Insets`): the stage is the window less these, once they fit its size.
    insets: Insets,
    /// After a resize, no drawing until insets set for the new size come (or this time passes).
    stage_wait_until: f64,
}

impl CatThread {
    fn now(&self) -> f64 {
        self.t0.elapsed().as_secs_f64() * 1000.0
    }

    pub(super) fn run(mut self) {
        let mut dumper = dump::SceneDumper::from_env();
        let mut lp = Loop {
            peek: PoseEase::default(),
            peek_target: None,
            paws: Paws::default(),
            anchors_sent: Value::Null,
            collar_version: None,
            hour_at: 0.0,
            fonts: cat_text::Fonts::new(),
            hidden: false,
            occluded: false,
            gate: PresentGate::new(PRESENT_PX),
            petted_until: 0.0,
            asleep: false,
            slacking: false,
            #[cfg(target_os = "macos")]
            zzz_sent: None,
            insets: Insets { view_w: self.stage.view_w, view_h: self.stage.view_h, ..Insets::default() },
            stage_wait_until: 0.0,
        };
        let mut next_due = 0.0;
        // Resize and restage show the current pose at once, even when pacing would cut the next attempt short.
        let mut redraw = false;
        let mut stats = FrameStats::new(self.now());
        // Loop wakes and how many were a message, for the stats line (wakes far above frames: the loop spins).
        let (mut wakes, mut msg_wakes, mut keys, mut presents) = (0u32, 0u32, 0u32, 0u32);
        loop {
            // The next frame or the core's next timer, whichever is first.
            let due = self.core.next_timer_ms().map_or(next_due, |t| t.min(next_due));
            let wait = Duration::try_from_secs_f64((due - self.now()).max(0.0) / 1000.0).unwrap_or(Duration::MAX);
            let first = match super::wait::recv(&self.rx, wait) {
                Ok(msg) => Some(msg),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            wakes += 1;
            msg_wakes += first.is_some() as u32;
            let msgs: Vec<Msg> = first.into_iter().chain(self.rx.try_iter()).collect();
            for msg in msgs {
                let now = self.now();
                match msg {
                    Msg::Resize { width_px, height_px, scale } => {
                        #[cfg(target_os = "macos")]
                        self.view.sync_contents_scale(&self.app);
                        self.scale = scale;
                        self.surface.resize(&self.gpu, width_px, height_px);
                        self.renderer.resize(&self.gpu, width_px, height_px);
                        let (view_w, view_h) = (width_px as f64 / scale as f64, height_px as f64 / scale as f64);
                        if lp.insets.fit(view_w, view_h) {
                            lp.stage_wait_until = 0.0;
                            self.stage = Stage::inset(view_w, view_h, lp.insets);
                            self.restage(now);
                        } else {
                            // The bubbles grew or shrank the window: their insets for the new size come right after
                            // (`bubble_headroom`). A frame drawn before would fit the cat to the old stage in the new
                            // window, a flash; until then the layer keeps the last frame on the bottom edge.
                            lp.stage_wait_until = now + STAGE_WAIT_MS;
                        }
                        next_due = 0.0;
                        redraw = true;
                    }
                    Msg::Insets(ins) => {
                        lp.insets = ins;
                        let (view_w, view_h) = self.view_size();
                        if ins.fit(view_w, view_h) {
                            lp.stage_wait_until = 0.0;
                            let st = Stage::inset(view_w, view_h, ins);
                            if st != self.stage {
                                self.stage = st;
                                self.restage(now);
                                next_due = 0.0;
                                redraw = true;
                            }
                        }
                    }
                    Msg::FpsCap(cap) => self.cat.set_fps_cap(cap),
                    Msg::Core(ev) => {
                        keys += matches!(ev, CoreEvent::Key { down: true, .. }) as u32;
                        self.count_key(&ev, "user", &lp);
                        self.event(ev, now, &mut lp)
                    }
                    Msg::Json(events) => {
                        for v in &events {
                            self.json_event(v, now, &mut lp);
                        }
                    }
                    Msg::Pad(m) => self.pad_msg(m, now, &mut lp),
                    Msg::Hits => self.publish_hits(lp.peek_target),
                    Msg::Visible(on) => {
                        lp.hidden = !on;
                        // Shown again: draw even if a "visible" occlusion change never comes.
                        lp.occluded &= !on;
                        lp.gate.forget();
                        next_due = 0.0;
                        redraw = on;
                    }
                    Msg::Occluded(on) => {
                        lp.occluded = on;
                        lp.gate.forget();
                        next_due = 0.0;
                        redraw = !on;
                    }
                    Msg::Stop => return,
                }
            }
            let t = self.now();
            let fx = self.core.tick(t);
            self.apply(fx, t, &mut lp);
            // K133: an agent's typing and the breaks to the music wait for the scene's end.
            if self.core.slacking() != lp.slacking {
                lp.slacking = self.core.slacking();
                let _ = self.app.emit("kuro-cat-slacking", lp.slacking);
            }
            let asleep = self.core.sleeping();
            if asleep && !lp.asleep {
                crate::stats::add("cat.naps");
            }
            lp.asleep = asleep;
            if t - lp.hour_at >= 60_000.0 {
                lp.hour_at = t;
                self.core.set_hour(local_hour());
            }
            if lp.hidden || lp.occluded {
                next_due = f64::INFINITY;
                continue;
            }
            if lp.stage_wait_until > 0.0 {
                if t < lp.stage_wait_until {
                    next_due = lp.stage_wait_until;
                    continue;
                }
                // No insets came for this size: the last ones, on the window as it is.
                lp.stage_wait_until = 0.0;
                let (view_w, view_h) = self.view_size();
                self.stage = Stage::inset(view_w, view_h, lp.insets);
                self.restage(t);
            }
            let started = Instant::now();
            let easing = lp.peek.moving(t) || lp.paws.moving(t);
            if self.pad.enabled() {
                let frame = self.pad_frame(t);
                self.cat.set_pad_frame(frame, t);
            }
            // A frame the model's pacing cuts short only eases the mouse; it draws nothing.
            if (t >= next_due && self.cat.animate(t)) | std::mem::take(&mut redraw) | easing {
                let mut list = self.cat.draw_list();
                let pose = lp.peek.at(t);
                list.view_proj = self.stage.clip_transform(pose).as_mat4() * list.view_proj;
                if let Some(z) = &mut list.zzz {
                    z.turn = pose.rot as f32;
                }
                // The marks turn with the stage; the paws hold the edge.
                for m in &mut list.marks {
                    m.turn = pose.rot as f32;
                }
                let peek = lp.peek_target.map(|p| (p.edge == PeekEdge::Right, self.cat.peek_colors()));
                lp.paws.set(peek, t);
                list.marks.extend(lp.paws.marks(&self.stage, t));
                #[cfg(target_os = "macos")]
                self.native_zzz(&mut list, t, &mut lp);
                let pixel_ratio = self.scale;
                let target = (self.surface.size().0, self.surface.size().1, pixel_ratio);
                // A frame held back leaves the model's moved meshes flagged: the next scene drawn uploads them.
                let change = if self.cat.restyle_pending() { Change::Scene } else { lp.gate.change(&list, self.cat.meshes(), self.cat.textures(), target) };
                let mut drawn = false;
                if change != Change::None {
                    if change == Change::Scene {
                        for mesh in self.cat.take_dirty() {
                            self.renderer.upload(&self.gpu, mesh, &self.cat.meshes()[mesh]);
                        }
                        for mesh in self.cat.take_restyled() {
                            self.renderer.restyle(&self.gpu, mesh, &self.cat.meshes()[mesh]);
                        }
                        self.renderer.sync_textures(&self.gpu, &list, self.cat.textures());
                    }
                    drawn = self.surface.render(&self.gpu, &mut self.renderer, &list, pixel_ratio, change == Change::Scene);
                    presents += drawn as u32;
                    if !drawn {
                        lp.gate.forget();
                    }
                }
                // The FPS readout counts the frames the screen is current with: presented, or held as identical.
                if drawn || change == Change::None {
                    stats.push(started.elapsed().as_secs_f64() * 1000.0);
                    self.frames.fetch_add(1, Ordering::Relaxed);
                }
                // Only a pointer over the window reads it; a snapshot held would also make the next frame's
                // make_mut copy every moved mesh.
                if self.hits_wanted.load(Ordering::Relaxed) {
                    self.publish_hits(lp.peek_target);
                } else if self.hits.load().is_some() {
                    self.hits.store(None);
                }
                self.send_anchors(&mut lp);
                if let Some(d) = dumper.as_mut() {
                    d.frame(t, &self.cat, &list, self.surface.size(), pixel_ratio);
                }
                if drawn {
                    lp.gate.presented(list, self.cat.meshes(), self.cat.textures(), target, change);
                }
            }
            next_due = self.cat.next_frame_at();
            if lp.peek.moving(t) || lp.paws.moving(t) {
                // pet.css eased the turn and the paws at the display's rate.
                next_due = next_due.min(t + 16.0);
            }
            if let Some(line) = stats.report(t) {
                eprintln!("native3d: {line} presents={presents} key_at={} wakes={wakes} msg_wakes={msg_wakes} keys={keys}", self.key_at_calls.swap(0, Ordering::Relaxed));
                (wakes, msg_wakes, keys, presents) = (0, 0, 0, 0);
            }
        }
    }

    /// The surface's size, logical px.
    fn view_size(&self) -> (f64, f64) {
        let (w, h) = self.surface.size();
        (w as f64 / self.scale as f64, h as f64 / self.scale as f64)
    }

    /// The stage changed size: the model's aspect and the settings' stage size follow it.
    fn restage(&mut self, now: f64) {
        let s = self.scale as f64;
        self.cat.resize((self.stage.w * s).round() as u32, (self.stage.h * s).round() as u32, self.scale);
        if (self.settings.stage_w, self.settings.stage_h) != (self.stage.w, self.stage.h) {
            self.settings.stage_w = self.stage.w;
            self.settings.stage_h = self.stage.h;
            let fx = self.core.handle(CoreEvent::Settings(Box::new(self.settings.clone())), now, &NoProbe);
            self.apply_quiet(fx, now);
        }
    }

    /// A webview event (`native3d_events`), in the JSON shape of `behaviour::json`.
    fn json_event(&mut self, v: &Value, now: f64, lp: &mut Loop) {
        match v["ev"].as_str() {
            Some("trackpad") => {
                let on = v["on"].as_bool().unwrap_or(false);
                if on != self.pad.enabled() {
                    self.pad.set_enabled(on);
                    self.cat.set_pad_source(on, now);
                    if !on {
                        self.cat.set_pad_frame(None, now);
                    }
                }
            }
            Some("settings") => {
                let mut s = json::settings_from_json(v, &self.settings);
                (s.stage_w, s.stage_h) = (self.stage.w, self.stage.h);
                crate::plus::strip_settings(&mut s, crate::plus::unlocked());
                self.cat.set_reduced_motion(s.reduced_motion);
                self.settings = s.clone();
                // syncCat3dState sends settings right after a NativeCat3d is built: it has no anchors yet.
                lp.anchors_sent = Value::Null;
                self.event(CoreEvent::Settings(Box::new(s)), now, lp);
                self.keyboard_settings(v);
            }
            _ => {
                let by = if v["agent"].as_bool() == Some(true) { "agent" } else { "click" };
                for mut ev in json::events_from_json(v, &self.settings) {
                    if let CoreEvent::NameTag(tag) = &mut ev {
                        crate::plus::strip_tag(tag, crate::plus::unlocked());
                    }
                    self.count_key(&ev, by, lp);
                    self.event(ev, now, lp);
                }
            }
        }
    }

    /// The layout and the board's colour.
    fn keyboard_settings(&mut self, v: &Value) {
        if let Some(id) = v["keyboardLayout"].as_str() {
            self.cat.set_keyboard_layout(KeyboardLayout::from_setting(id));
            // A layout's first use builds its meshes and maybe a cap group.
            self.renderer.add_meshes(&self.gpu, self.cat.meshes(), self.cat.draw_list().caps.len());
        }
        if let Some(c) = v["keyboardColor"].as_str() {
            self.cat.set_board_tone(match c {
                "auto" => Some(BoardTone::Fur),
                "white" => Some(BoardTone::White),
                _ => None,
            });
        }
    }

    fn publish_hits(&mut self, peek: Option<PeekPose>) {
        self.hits.store(Some(Arc::new(HitSnapshot::new(self.cat.pick_scene(), self.stage, peek))));
    }

    /// A key the cat presses, for the totals; `by`: the user's typing, an agent at work, a click on the cat's keyboard.
    fn count_key(&self, ev: &CoreEvent, by: &str, lp: &Loop) {
        if matches!(ev, CoreEvent::Key { down: true, repeat: false, .. }) && !lp.hidden && !self.core.snapshot().paused && !self.core.slacking() {
            crate::stats::add("cat.keys.total");
            crate::stats::add(&format!("cat.keys.{by}"));
        }
    }

    fn event(&mut self, ev: CoreEvent, now: f64, lp: &mut Loop) {
        let ev = match ev {
            CoreEvent::Cursor { rel_x, rel_y, over_cat } => {
                let (rel_x, rel_y) = self.stage.to_stage(rel_x, rel_y);
                CoreEvent::Cursor { rel_x, rel_y, over_cat }
            }
            ev => ev,
        };
        let tap = matches!(ev, CoreEvent::CatTap { .. });
        if tap {
            crate::stats::add("cat.taps");
            // A tap may ask overCollar: the collar's pixels as drawn now.
            self.refresh_collar_mask(lp);
        }
        let fx = match self.hits.load_full().filter(|_| !tap) {
            Some(h) => self.core.handle(ev, now, h.scene()),
            None => self.core.handle(ev, now, &LazyProbe { cat: RefCell::new(&mut self.cat), scene: OnceCell::new() }),
        };
        self.apply(fx, now, lp);
    }

    fn apply(&mut self, fx: Effects, now: f64, lp: &mut Loop) {
        if fx.calls.is_empty() && fx.sounds.is_empty() {
            return;
        }
        count_calls(&fx.calls, now, lp);
        self.apply_quiet(Effects { calls: fx.calls, sounds: Vec::new() }, now);
        let audio = self.app.state::<cat_audio::AudioEngine>();
        // K59: no sound at all while a game runs. K100: nor during a call.
        let quiet = crate::input::game_detect::is_game_active() || crate::input::call_detect::is_call_active();
        let sounds = if quiet { Vec::new() } else { fx.sounds };
        for s in sounds {
            audio.play(match s {
                Sound::Boop => cat_audio::Sound::Boop,
                Sound::Dizzy => cat_audio::Sound::Dizzy,
                Sound::Meow { n } => cat_audio::Sound::Meow { n },
            });
        }
        let target = self.core.snapshot().peek_pose;
        if target != lp.peek_target {
            lp.peek_target = target;
            let pose = target.map_or(Pose::default(), |p| Pose { dx: p.dx, dy: p.dy, rot: p.rot });
            lp.peek.set(pose, now);
        }
    }

    /// The core's model calls; no sounds, no peek change (settings and stage updates).
    fn apply_quiet(&mut self, fx: Effects, now: f64) {
        for call in &fx.calls {
            // cat3dEngine.onMouseDown: with the trackpad on, a click presses the pad and shows no mouse chip.
            if self.pad.enabled() && matches!(call, ModelCall::MouseChip { .. }) {
                continue;
            }
            self.cat.call(call, now);
        }
    }

    /// The hook's trackpad side (cat3dEngine's `pad`): contacts, pointer moves, clicks, scrolls.
    fn pad_msg(&mut self, m: PadMsg, now: f64, lp: &mut Loop) {
        if !self.pad.enabled() {
            return;
        }
        match m {
            PadMsg::Contacts(points) => {
                self.pad.set_contacts(&points, now);
                if !points.is_empty() {
                    self.event(CoreEvent::PadContact, now, lp);
                }
            }
            PadMsg::Move { nx, ny } => self.pad.on_pointer_move(nx, ny, now),
            PadMsg::Press(point) => self.pad.press(point, now),
            PadMsg::Scroll(delta) => self.pad.on_scroll(delta as f64, now),
        }
    }

    /// cat3dEngine.padFrame.
    fn pad_frame(&self, now: f64) -> Option<PadFrame> {
        // K88: without a paw on it the pad shows no fingers and no clicks. K133: nor while the cat plays over the work.
        let target = self.pad.target(now).filter(|_| self.settings.use_mouse && !self.core.slacking())?;
        Some(PadFrame {
            x: target.x,
            y: target.y,
            pressed: self.pad.pressed(now),
            contacts: self.pad.points().iter().map(|p| PadPoint { x: p.x, y: p.y }).collect(),
            click: self.pad.click_mark(now).map(|m| PadClick { x: m.point.x, y: m.point.y, scale: m.scale, opacity: m.opacity }),
        })
    }

    fn refresh_collar_mask(&mut self, lp: &mut Loop) {
        let Some(tex) = self.cat.collar_texture() else { return };
        if lp.collar_version == Some(tex.version) {
            return;
        }
        lp.collar_version = Some(tex.version);
        let rgba = cat_render::texture_pixels(tex, &lp.fonts);
        let alpha = rgba.iter().skip(3).step_by(4).copied().collect();
        let mask = AlphaMask { width: tex.width, height: tex.height, alpha };
        self.cat.set_collar_mask(Some(Arc::new(mask)));
    }

    /// `kuro-cat-anchors` for the webview's bubbles, when it changed.
    fn send_anchors(&mut self, lp: &mut Loop) {
        // K58: the reminder bubble's tail points at the head; only while it shows, the head moves on most frames.
        let head = if crate::window::hit_test::reminder_bubble_shown() { json!(self.cat.head_anchor()) } else { Value::Null };
        // K61: the bubbles over the head clear the worn hat.
        let v = json!({ "head": head, "hatLift": self.cat.hat_lift() });
        if v != lp.anchors_sent {
            let _ = self.app.emit("kuro-cat-anchors", &v);
            lp.anchors_sent = v;
        }
    }

    /// K102: the Zzz as Core Animation layers over the cat, off the renderer's list, where macOS bobs them at the
    /// cat's rate (12+). A peek turns the stage: the renderer draws the letters then, turned with it.
    #[cfg(target_os = "macos")]
    fn native_zzz(&mut self, list: &mut cat_scene3d::DrawList, now: f64, lp: &mut Loop) {
        use crate::view::zzz::{native, ZzzPlace};
        let peeking = lp.peek_target.is_some() || lp.peek.moving(now);
        let (s, scale) = (self.stage, self.scale as f64);
        let snap = |v: f64| (v * scale).round() / scale;
        let place = list.zzz.filter(|_| native() && !peeking).map(|z| {
            let p = list.view_proj.project_point3(z.at.into());
            ZzzPlace {
                x: snap((p.x as f64 + 1.0) / 2.0 * s.view_w),
                y: snap((p.y as f64 + 1.0) / 2.0 * s.view_h),
                font_px: (z.font_px as f64 * 1e4).round() / 1e4,
                scale,
                fps: (1000.0 / self.cat.frame_gap_ms(now)).round() as f32,
                asleep_for: z.seconds,
            }
        });
        if place.is_some() {
            list.zzz = None;
        }
        let same = match (place, lp.zzz_sent) {
            (Some(p), Some(q)) => p.same(&q),
            (p, q) => p.is_none() && q.is_none(),
        };
        if !same {
            self.view.set_zzz(&self.app, place);
            lp.zzz_sent = place;
        }
    }
}

/// What the cat did, for the totals.
fn count_calls(calls: &[ModelCall], now: f64, lp: &mut Loop) {
    for call in calls {
        match call {
            ModelCall::Pet { ms, .. } => {
                if now >= lp.petted_until {
                    crate::stats::add("cat.pets");
                }
                lp.petted_until = now + ms;
            }
            ModelCall::SetMood { mood: Some(mood), .. } => crate::stats::add(&format!("cat.mood.{}", mood.name())),
            ModelCall::PlayAct(act) => crate::stats::add(&format!("cat.act.{}", act.name())),
            ModelCall::IdleScene(Some((scene, _))) => crate::stats::add(match scene {
                IdleScene::Butterfly => "cat.scene.butterfly",
                IdleScene::Keyboard => "cat.scene.keyboard",
                IdleScene::Robot => "cat.scene.robot",
                IdleScene::Party => "cat.scene.party",
                IdleScene::Arcade => "cat.scene.arcade",
                IdleScene::Leaf => "cat.scene.leaf",
                IdleScene::Coffee => "cat.scene.coffee",
            }),
            _ => {}
        }
    }
}

/// For the core's settings and stage updates, which never ask the model.
struct NoProbe;

impl cat_core::behaviour::ModelProbe for NoProbe {
    fn over_head(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_pet(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_body(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_collar(&self, _: f64, _: f64) -> bool {
        false
    }
}

/// The local hour (0..23), for the yawn and sleep delays and the totals.
pub(crate) fn local_hour() -> u32 {
    #[cfg(unix)]
    {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let t = unsafe { libc::time(std::ptr::null_mut()) };
        // SAFETY: localtime_r only writes the tm we own.
        if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
            return 12;
        }
        tm.tm_hour.clamp(0, 23) as u32
    }
    #[cfg(windows)]
    {
        // SAFETY: GetLocalTime only writes the SYSTEMTIME we own.
        let mut st: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut st) };
        (st.wHour as u32).min(23)
    }
}
