//! The desk trackpad's finger target and click mark: a port of src/devices/trackpad.ts (Trackpad, contactCentroid)
//! with the time (ms) as an argument. Points are normalized from the user's top left.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClickMark {
    pub point: PadPoint,
    pub scale: f64,
    pub opacity: f64,
}

const PRESS_MS: f64 = 220.0;
const MARK_MS: f64 = 800.0;
const NATIVE_CONTACT_GRACE_MS: f64 = 450.0;
const HOLD_LAST_TOUCH_MS: f64 = 900.0;
const POINTER_FALLBACK_TTL_MS: f64 = 4000.0;
const WHEEL_GLIDE_TTL_MS: f64 = 1400.0;

/// The JS clamp: NaN passes through.
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

fn contact_centroid(points: &[PadPoint]) -> Option<PadPoint> {
    match points {
        [] => None,
        [p] => Some(*p),
        _ => {
            let (mut sx, mut sy) = (0.0, 0.0);
            for p in points {
                sx += p.x;
                sy += p.y;
            }
            let n = points.len() as f64;
            Some(PadPoint { x: sx / n, y: sy / n })
        }
    }
}

#[derive(Clone, Debug)]
pub struct Trackpad {
    enabled: bool,
    points: Vec<PadPoint>,
    click_point: Option<PadPoint>,
    clicked_at: f64,
    last_native_point: Option<PadPoint>,
    last_native_at: f64,
    fallback_point: Option<PadPoint>,
    fallback_at: f64,
    wheel_offset_y: f64,
    last_wheel_at: f64,
}

impl Default for Trackpad {
    fn default() -> Self {
        Self::new()
    }
}

impl Trackpad {
    pub fn new() -> Trackpad {
        Trackpad {
            enabled: false,
            points: Vec::new(),
            click_point: None,
            clicked_at: f64::NEG_INFINITY,
            last_native_point: None,
            last_native_at: f64::NEG_INFINITY,
            fallback_point: None,
            fallback_at: f64::NEG_INFINITY,
            wheel_offset_y: 0.0,
            last_wheel_at: f64::NEG_INFINITY,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn points(&self) -> &[PadPoint] {
        &self.points
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            *self = Trackpad { enabled, ..Trackpad::new() };
        }
    }

    pub fn set_contacts(&mut self, points: &[PadPoint], now: f64) {
        self.points = points.to_vec();
        if let Some(c) = contact_centroid(points) {
            self.last_native_point = Some(c);
            self.last_native_at = now;
            self.wheel_offset_y = 0.0;
        }
    }

    pub fn on_pointer_move(&mut self, nx: f64, ny: f64, now: f64) {
        if !self.enabled {
            return;
        }
        self.fallback_point = Some(PadPoint { x: clamp(nx, 0.06, 0.94), y: clamp(ny, 0.06, 0.94) });
        self.fallback_at = now;
        self.wheel_offset_y = 0.0;
    }

    pub fn on_scroll(&mut self, delta: f64, now: f64) {
        if !self.enabled || !delta.is_finite() || delta == 0.0 {
            return;
        }
        if !self.points.is_empty() || now - self.last_native_at < NATIVE_CONTACT_GRACE_MS {
            return;
        }
        let prev_elapsed = 0f64.max(now - self.last_wheel_at);
        let decayed = if prev_elapsed < WHEEL_GLIDE_TTL_MS { self.wheel_offset_y * (-prev_elapsed / 260.0).exp() } else { 0.0 };
        let step = (delta / 24.0).tanh() * 0.14;
        self.wheel_offset_y = clamp(decayed + step, -0.36, 0.36);
        self.last_wheel_at = now;
        if self.fallback_point.is_none() {
            self.fallback_point = Some(PadPoint { x: 0.5, y: 0.5 });
        }
    }

    pub fn press(&mut self, point: Option<PadPoint>, now: f64) {
        self.click_point = point.or_else(|| contact_centroid(&self.points)).or_else(|| self.target(now));
        self.clicked_at = now;
    }

    pub fn pressed(&self, now: f64) -> bool {
        now - self.clicked_at < PRESS_MS
    }

    pub fn click_mark(&self, now: f64) -> Option<ClickMark> {
        let progress = (now - self.clicked_at) / MARK_MS;
        let point = self.click_point?;
        if !self.enabled || !(0.0..1.0).contains(&progress) {
            return None;
        }
        Some(ClickMark { point, scale: 1.0 + 0.32 * progress, opacity: f64::min(1.0, (1.0 - progress) * 3.0) })
    }

    /// getTarget.
    pub fn target(&self, now: f64) -> Option<PadPoint> {
        // Live contacts.
        if let Some(live) = contact_centroid(&self.points) {
            return Some(live);
        }
        // A click right after the finger lifts, unless a newer drag came after it.
        if now - self.clicked_at < PRESS_MS && self.click_point.is_some() && self.clicked_at >= self.last_native_at {
            return self.click_point;
        }
        // Hold at the lift-off spot briefly.
        let native_age = now - self.last_native_at;
        if self.last_native_point.is_some() && native_age < NATIVE_CONTACT_GRACE_MS {
            return self.last_native_point;
        }
        // Pointer and scroll fallback when raw contacts are not arriving.
        let wheel_age = now - self.last_wheel_at;
        let recent_wheel = wheel_age < WHEEL_GLIDE_TTL_MS;
        let recent_pointer = now - self.fallback_at < POINTER_FALLBACK_TTL_MS;
        if let Some(fp) = self.fallback_point.filter(|_| recent_pointer || recent_wheel) {
            let wy = if recent_wheel { self.wheel_offset_y * (-(wheel_age.max(0.0)) / 260.0).exp() } else { 0.0 };
            return Some(PadPoint { x: clamp(fp.x, 0.06, 0.94), y: clamp(fp.y + wy, 0.08, 0.92) });
        }
        if self.last_native_point.is_some() && native_age < HOLD_LAST_TOUCH_MS {
            return self.last_native_point;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Each step (op, time, args) and what src/devices/trackpad.ts gives after it at now + each of PROBES ms:
    /// [target, pressed, click mark]. Written by running the TS class in node over the same script.
    const PROBES: [f64; 7] = [0.0, 219.0, 221.0, 449.0, 451.0, 801.0, 1500.0];
    const STEPS: &str = r#"[
{"op":"pointer","now":0,"a":0.3,"b":0.4,"enabled":false,"n":0,"looks":[[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null]]},
{"op":"enable","now":0,"a":true,"b":null,"enabled":true,"n":0,"looks":[[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null]]},
{"op":"pointer","now":10,"a":0.02,"b":0.5,"enabled":true,"n":0,"looks":[[[0.06,0.5],false,null],[[0.06,0.5],false,null],[[0.06,0.5],false,null],[[0.06,0.5],false,null],[[0.06,0.5],false,null],[[0.06,0.5],false,null],[[0.06,0.5],false,null]]},
{"op":"scroll","now":50,"a":30,"b":null,"enabled":true,"n":0,"looks":[[[0.06,0.6187597095940518],false,null],[[0.06,0.5511516378425408],false,null],[[0.06,0.5507596731943922],false,null],[[0.06,0.5211191271033818],false,null],[[0.06,0.520957295506713],false,null],[[0.06,0.5054539110426154],false,null],[[0.06,0.5],false,null]]},
{"op":"scroll","now":120,"a":-12,"b":null,"enabled":true,"n":0,"looks":[[[0.06,0.5260320893524367],false,null],[[0.06,0.5112124222212413],false,null],[[0.06,0.5111265036990549],false,null],[[0.06,0.5046293057273377],false,null],[[0.06,0.5045938322944796],false,null],[[0.06,0.5011954955099411],false,null],[[0.06,0.5],false,null]]},
{"op":"scroll","now":300,"a":0,"b":null,"enabled":true,"n":0,"looks":[[[0.06,0.5130269760805657],false,null],[[0.06,0.5056109194350027],false,null],[[0.06,0.5055679240949726],false,null],[[0.06,0.502316596803399],false,null],[[0.06,0.5022988451909532],false,null],[[0.06,0.5005982497678761],false,null],[[0.06,0.5],false,null]]},
{"op":"contacts","now":400,"a":[[0.2,0.3]],"b":null,"enabled":true,"n":1,"looks":[[[0.2,0.3],false,null],[[0.2,0.3],false,null],[[0.2,0.3],false,null],[[0.2,0.3],false,null],[[0.2,0.3],false,null],[[0.2,0.3],false,null],[[0.2,0.3],false,null]]},
{"op":"contacts","now":420,"a":[[0.2,0.3],[0.6,0.9],[0.4,0.1]],"b":null,"enabled":true,"n":3,"looks":[[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null]]},
{"op":"scroll","now":430,"a":50,"b":null,"enabled":true,"n":3,"looks":[[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null]]},
{"op":"press","now":440,"a":null,"b":null,"enabled":true,"n":3,"looks":[[[0.4000000000000001,0.43333333333333335],true,[0.4000000000000001,0.43333333333333335,1,1]],[[0.4000000000000001,0.43333333333333335],true,[0.4000000000000001,0.43333333333333335,1.0876,1]],[[0.4000000000000001,0.43333333333333335],false,[0.4000000000000001,0.43333333333333335,1.0884,1]],[[0.4000000000000001,0.43333333333333335],false,[0.4000000000000001,0.43333333333333335,1.1796,1]],[[0.4000000000000001,0.43333333333333335],false,[0.4000000000000001,0.43333333333333335,1.1804000000000001,1]],[[0.4000000000000001,0.43333333333333335],false,null],[[0.4000000000000001,0.43333333333333335],false,null]]},
{"op":"contacts","now":500,"a":[],"b":null,"enabled":true,"n":0,"looks":[[[0.4000000000000001,0.43333333333333335],true,[0.4000000000000001,0.43333333333333335,1.024,1]],[[0.4000000000000001,0.43333333333333335],false,[0.4000000000000001,0.43333333333333335,1.1116,1]],[[0.4000000000000001,0.43333333333333335],false,[0.4000000000000001,0.43333333333333335,1.1124,1]],[[0.06,0.5],false,[0.4000000000000001,0.43333333333333335,1.2036,1]],[[0.06,0.5],false,[0.4000000000000001,0.43333333333333335,1.2044000000000001,1]],[[0.06,0.5],false,null],[[0.06,0.5],false,null]]},
{"op":"press","now":600,"a":[0.7,0.2],"b":null,"enabled":true,"n":0,"looks":[[[0.7,0.2],true,[0.7,0.2,1,1]],[[0.7,0.2],true,[0.7,0.2,1.0876,1]],[[0.4000000000000001,0.43333333333333335],false,[0.7,0.2,1.0884,1]],[[0.06,0.5],false,[0.7,0.2,1.1796,1]],[[0.06,0.5],false,[0.7,0.2,1.1804000000000001,1]],[[0.06,0.5],false,null],[[0.06,0.5],false,null]]},
{"op":"scroll","now":700,"a":40,"b":null,"enabled":true,"n":0,"looks":[[[0.7,0.2],true,[0.7,0.2,1.04,1]],[[0.06,0.5],false,[0.7,0.2,1.1276,1]],[[0.06,0.5],false,[0.7,0.2,1.1284,1]],[[0.06,0.5],false,[0.7,0.2,1.2196,0.9412499999999999]],[[0.06,0.5],false,[0.7,0.2,1.2204,0.9337500000000001]],[[0.06,0.5],false,null],[[0.06,0.5],false,null]]},
{"op":"scroll","now":1000,"a":80,"b":null,"enabled":true,"n":0,"looks":[[[0.06,0.6396441154463373],false,[0.7,0.2,1.16,1]],[[0.06,0.5601468734183463],false,[0.7,0.2,1.2476,0.6787499999999999]],[[0.06,0.5596859801005364],false,[0.7,0.2,1.2484,0.67125]],[[0.06,0.524833016461824],false,null],[[0.06,0.5246427260826597],false,null],[[0.06,0.5064130047629148],false,null],[[0.06,0.5],false,null]]},
{"op":"scroll","now":1100,"a":-200,"b":null,"enabled":true,"n":0,"looks":[[[0.06,0.4550574969149188],false,[0.7,0.2,1.2,1]],[[0.06,0.48064257104195135],false,[0.7,0.2,1.2876,0.30374999999999985]],[[0.06,0.48079090310228456],false,[0.7,0.2,1.2884,0.29625]],[[0.06,0.49200784139467535],false,null],[[0.06,0.49206908368852575],false,null],[[0.06,0.4979360642199585],false,null],[[0.06,0.5],false,null]]},
{"op":"pointer","now":1200,"a":0.99,"b":0.95,"enabled":true,"n":0,"looks":[[[0.94,0.92],false,[0.7,0.2,1.24,0.75]],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null]]},
{"op":"scroll","now":1300,"a":10,"b":null,"enabled":true,"n":0,"looks":[[[0.94,0.92],false,[0.7,0.2,1.28,0.375]],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null]]},
{"op":"press","now":2000,"a":null,"b":null,"enabled":true,"n":0,"looks":[[[0.94,0.92],true,[0.94,0.92,1,1]],[[0.94,0.92],true,[0.94,0.92,1.0876,1]],[[0.94,0.92],false,[0.94,0.92,1.0884,1]],[[0.94,0.92],false,[0.94,0.92,1.1796,1]],[[0.94,0.92],false,[0.94,0.92,1.1804000000000001,1]],[[0.94,0.92],false,null],[[0.94,0.92],false,null]]},
{"op":"contacts","now":2100,"a":[[0.5,0.5]],"b":null,"enabled":true,"n":1,"looks":[[[0.5,0.5],true,[0.94,0.92,1.04,1]],[[0.5,0.5],false,[0.94,0.92,1.1276,1]],[[0.5,0.5],false,[0.94,0.92,1.1284,1]],[[0.5,0.5],false,[0.94,0.92,1.2196,0.9412499999999999]],[[0.5,0.5],false,[0.94,0.92,1.2204,0.9337500000000001]],[[0.5,0.5],false,null],[[0.5,0.5],false,null]]},
{"op":"contacts","now":2150,"a":[],"b":null,"enabled":true,"n":0,"looks":[[[0.5,0.5],true,[0.94,0.92,1.06,1]],[[0.5,0.5],false,[0.94,0.92,1.1476,1]],[[0.5,0.5],false,[0.94,0.92,1.1484,1]],[[0.94,0.92],false,[0.94,0.92,1.2396,0.7537499999999999]],[[0.94,0.92],false,[0.94,0.92,1.2404,0.7462500000000001]],[[0.94,0.92],false,null],[[0.94,0.92],false,null]]},
{"op":"scroll","now":9000,"a":5,"b":null,"enabled":true,"n":0,"looks":[[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[[0.94,0.92],false,null],[null,false,null]]},
{"op":"press","now":9100,"a":null,"b":null,"enabled":true,"n":0,"looks":[[[0.94,0.92],true,[0.94,0.92,1,1]],[[0.94,0.92],true,[0.94,0.92,1.0876,1]],[[0.94,0.92],false,[0.94,0.92,1.0884,1]],[[0.94,0.92],false,[0.94,0.92,1.1796,1]],[[0.94,0.92],false,[0.94,0.92,1.1804000000000001,1]],[[0.94,0.92],false,null],[null,false,null]]},
{"op":"enable","now":9200,"a":false,"b":null,"enabled":false,"n":0,"looks":[[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null]]},
{"op":"enable","now":9300,"a":true,"b":null,"enabled":true,"n":0,"looks":[[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null]]},
{"op":"press","now":9400,"a":null,"b":null,"enabled":true,"n":0,"looks":[[null,true,null],[null,true,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null],[null,false,null]]}
]"#;

    fn close(got: f64, want: &Value) -> bool {
        (got - want.as_f64().unwrap()).abs() <= 1e-9
    }

    fn pt(v: &Value) -> PadPoint {
        PadPoint { x: v[0].as_f64().unwrap(), y: v[1].as_f64().unwrap() }
    }

    #[test]
    fn matches_the_ts_trackpad() {
        let steps: Value = serde_json::from_str(STEPS).unwrap();
        let mut pad = Trackpad::new();
        for (i, s) in steps.as_array().unwrap().iter().enumerate() {
            let now = s["now"].as_f64().unwrap();
            let (a, b) = (&s["a"], &s["b"]);
            match s["op"].as_str().unwrap() {
                "enable" => pad.set_enabled(a.as_bool().unwrap()),
                "pointer" => pad.on_pointer_move(a.as_f64().unwrap(), b.as_f64().unwrap(), now),
                "scroll" => pad.on_scroll(a.as_f64().unwrap(), now),
                "contacts" => pad.set_contacts(&a.as_array().unwrap().iter().map(pt).collect::<Vec<_>>(), now),
                "press" => pad.press((!a.is_null()).then(|| pt(a)), now),
                other => panic!("{other}"),
            }
            assert_eq!(pad.enabled(), s["enabled"].as_bool().unwrap(), "step {i}");
            assert_eq!(pad.points().len() as u64, s["n"].as_u64().unwrap(), "step {i}");
            for (d, want) in PROBES.iter().zip(s["looks"].as_array().unwrap()) {
                let t = now + d;
                let at = format!("step {i} {s}, +{d} ms");
                match (pad.target(t), &want[0]) {
                    (None, Value::Null) => {}
                    (Some(p), w) if !w.is_null() => assert!(close(p.x, &w[0]) && close(p.y, &w[1]), "{at}: target {p:?}, want {w}"),
                    (g, w) => panic!("{at}: target {g:?}, want {w}"),
                }
                assert_eq!(pad.pressed(t), want[1].as_bool().unwrap(), "{at}: pressed");
                match (pad.click_mark(t), &want[2]) {
                    (None, Value::Null) => {}
                    (Some(m), w) if !w.is_null() => assert!(
                        close(m.point.x, &w[0]) && close(m.point.y, &w[1]) && close(m.scale, &w[2]) && close(m.opacity, &w[3]),
                        "{at}: mark {m:?}, want {w}"
                    ),
                    (g, w) => panic!("{at}: mark {g:?}, want {w}"),
                }
            }
        }
    }
}
