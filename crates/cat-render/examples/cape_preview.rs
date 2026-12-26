//! K116: the cape off screen, to look at. STRAP: its colour (a name or "#rrggbb"); PATTERN: one of CAPE_PATTERNS; HEM: one of CAPE_HEMS; COAT: the cat's.
//! Args: <dir>: stills (sit, typing, mouse, stretch, lick, glass, privacy, asleep, ...); with CLIP=typing, mouse,
//! scroll or sleep, that scene's frames (60 fps, 2x) in <dir>/clip/NNNN.png instead. Prints the model's time per frame without the cape and with it.
use cat_core::behaviour::{Act, ModelCall, Opt};
use cat_core::looks::{Collar, NameTagConfig};
use cat_render::offscreen::{decode_png, encode_png, render_png};
use cat_render::Gpu;
use cat_scene3d::Cat3d;

const STEP: f64 = 1000.0 / 60.0;

const ALL: [&str; 11] = ["KeyF", "KeyJ", "KeyQ", "KeyP", "Space", "KeyA", "KeyL", "Digit5", "Digit8", "KeyZ", "Slash"];

struct Film {
    gpu: Gpu,
    cat: Cat3d,
    dir: String,
    t: f64,
    frame: u32,
    clip: bool,
}

impl Film {
    fn shot(&self, scale: u32, path: String) {
        let c = &self.cat;
        let png = render_png(&self.gpu, c.meshes(), c.textures(), &c.draw_list(), 420 * scale, 440 * scale, scale as f32).unwrap();
        let (w, h, mut px) = decode_png(&png).unwrap();
        for p in px.chunks_mut(4) {
            let a = p[3] as u32;
            for v in &mut p[..3] {
                *v = ((*v as u32 * a + 226 * (255 - a)) / 255) as u8;
            }
            p[3] = 255;
        }
        std::fs::write(path, encode_png(&px, w, h).unwrap()).unwrap();
    }

    /// `keys` are pressed one after the other, 130 ms each.
    fn run(&mut self, ms: f64, keys: &[&str]) {
        let end = self.t + ms;
        while self.t < end {
            let t = self.t;
            let on = (t % 130.0) < 85.0;
            let keys = if on && !keys.is_empty() { vec![keys[(t / 130.0) as usize % keys.len()].to_string()] } else { vec![] };
            self.cat.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
            self.cat.animate(t);
            if self.clip {
                self.shot(2, format!("{}/clip/{:04}.png", self.dir, self.frame));
            }
            (self.t, self.frame) = (t + STEP, self.frame + 1);
        }
    }

    fn scene(&mut self, name: &str) {
        match name {
            "typing" => {
                self.run(600.0, &[]);
                self.run(3500.0, &ALL);
                self.run(1800.0, &[]);
                self.run(1200.0, &["Digit1", "Digit0", "Space"]);
                self.run(1500.0, &[]);
            }
            "mouse" => {
                // Round in circles, then far strokes from side to side.
                for i in 0..200 {
                    let a = i as f64 / 12.0;
                    let (x, y) = if i < 100 { (a.cos() * 200.0, a.sin() * 150.0) } else { ((a * 1.4).sin() * 500.0, (a * 0.7).cos() * 100.0) };
                    self.cat.call(&ModelCall::PointerMoved { x: 700.0 + x, y: 500.0 + y }, self.t);
                    self.cat.call(&ModelCall::LookAt { x: x / 250.0, y: y / 200.0 }, self.t);
                    self.cat.call(&ModelCall::MouseMoved, self.t);
                    self.run(STEP * 1.5, &[]);
                }
                self.run(3000.0, &[]);
            }
            "scroll" => {
                for i in 0..60 {
                    let way = if (i / 20) % 2 == 0 { 1 } else { -1 };
                    self.cat.call(&ModelCall::Wheel { delta: way as i16, glass: way, still: i >= 40 }, self.t);
                    self.run(80.0, &[]);
                }
                self.run(2200.0, &[]);
            }
            "sleep" => {
                self.cat.call(&ModelCall::FastForwardToSleep, self.t);
                self.run(6000.0, &[]);
                self.run(2000.0, &ALL);
                self.run(1200.0, &[]);
            }
            _ => panic!("CLIP: typing, mouse, scroll or sleep"),
        }
    }

    fn still(&self, name: &str) {
        self.shot(2, format!("{}/{name}.png", self.dir));
    }
}

/// Mean milliseconds a frame takes the model.
fn cost(cape: bool, typing: bool) -> f64 {
    let mut cat = Cat3d::new(420.0, 440.0, 0.0);
    let tag = NameTagConfig { cape, cape_hem: std::env::var("HEM").unwrap_or_default(), ..Default::default() };
    cat.call(&ModelCall::SetOptions(vec![Opt::Collar(Box::new(Collar { on: false, tag }))]), 0.0);
    let from = std::time::Instant::now();
    for i in 1..=3000 {
        let t = i as f64 * STEP;
        let keys = if typing && t % 200.0 < 110.0 { vec!["KeyF".to_string()] } else { vec![] };
        cat.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
        cat.animate(t);
    }
    from.elapsed().as_secs_f64() / 3.0
}

fn main() {
    println!("model per frame, typing: {:.3} ms, with the cape {:.3} ms; still: {:.3} and {:.3} ms", cost(false, true), cost(true, true), cost(false, false), cost(true, false));
    let dir = std::env::args().nth(1).expect("usage: cape_preview <dir>");
    std::fs::create_dir_all(format!("{dir}/clip")).unwrap();
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    if let Ok(json) = std::env::var("TUNE") {
        #[cfg(debug_assertions)]
        cat_core::tune::load(Some(&json)).unwrap();
        let _ = json;
    }
    let mut cat = Cat3d::new(420.0, 440.0, 0.0);
    let tag = NameTagConfig { cape: true, strap: env("STRAP", "red"), cape_pattern: env("PATTERN", "plain"), cape_hem: env("HEM", "round"), ..Default::default() };
    cat.set_auto_acts(false);
    cat.call(&ModelCall::SetOptions(vec![Opt::Coat(env("COAT", "black")), Opt::Collar(Box::new(Collar { on: false, tag }))]), 0.0);
    let mut f = Film { gpu: Gpu::new().unwrap(), cat, dir, t: STEP, frame: 0, clip: false };
    if let Ok(scene) = std::env::var("CLIP") {
        f.run(800.0, &[]);
        (f.clip, f.frame) = (true, 0);
        return f.scene(&scene);
    }
    f.run(1200.0, &[]);
    f.still("01-sit");
    let all = ALL;
    f.run(1300.0, &all);
    f.still("02-typing-a");
    f.run(230.0, &all);
    f.still("03-typing-b");
    f.run(900.0, &["Digit1", "Digit0"]);
    f.still("04-top-row");
    f.run(500.0, &[]);
    f.still("05-paws-up");
    f.run(1500.0, &[]);
    for (name, act) in [("06-stretch", Act::Stretch), ("07-lick", Act::Lick), ("08-look", Act::LookL)] {
        f.cat.call(&ModelCall::PlayAct(act), f.t);
        f.run(1100.0, &[]);
        f.still(name);
        f.run(2600.0, &[]);
    }
    for left in [false, true] {
        f.cat.call(&ModelCall::SetOptions(vec![Opt::LeftMouse(left)]), f.t);
        for _ in 0..16 {
            f.cat.call(&ModelCall::MouseMoved, f.t);
            f.run(50.0, &[]);
        }
        f.still(if left { "11-mouse-left" } else { "10-mouse" });
        f.run(2500.0, &[]);
    }
    for i in 0..12 {
        f.cat.call(&ModelCall::Wheel { delta: 1, glass: 1, still: false }, f.t);
        f.run(100.0, &[]);
        if i == 7 {
            f.still("12-glass");
        }
    }
    f.run(2000.0, &[]);
    f.cat.call(&ModelCall::SetSecure(true), f.t);
    f.run(900.0, &[]);
    f.still("13-privacy");
    f.cat.call(&ModelCall::SetSecure(false), f.t);
    f.run(2500.0, &[]);
    f.cat.call(&ModelCall::FastForwardToSleep, f.t);
    for (i, ms) in [700.0, 900.0, 7000.0].into_iter().enumerate() {
        f.run(ms, &[]);
        f.still(&format!("09-sleep-{i}"));
    }
    f.run(110.0, &all);
    f.still("14-woken-a");
    f.run(1400.0, &all);
    f.still("15-woken-b");
}
