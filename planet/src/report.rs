// F8: what is wrong is said from inside the planet (README.md, as in FangWorld). The planet stands still, the mouse moves a
// pointer over the picture, the keys write a line, Enter files it, Escape drops it. There is no tape here: a report has the picture and the place, from which
// `--report R24` comes back to the same spot, in the window or with --picture.
//   on unless FANG_REPORT=0; the folder is FANG_REPORTS, else FangReports in the user's home
//   a run without a person (--hidden N) files only what --say "TEXT" says, half-way, with the pointer at --point X,Y (--say "": it waits for keys sent to its window); --form OUT.png keeps a picture of the form

use std::time::Instant;

use fang::color::Color;
use fang::frame::Framebuffer;
use fang::host::KEY_ESCAPE;
use fang::math::{Quat, Vec3};
use fang::reports;
use fangvk::gpu::Gpu;
use fangvk::typing;
use fangvk::window::Window;
use worldgen::weather;

use crate::d3::D3;
use crate::heavens::{Near, GIANT};
use crate::rocks::Rocks;
use crate::woods::Woods;
use crate::{arg, keep, ship, Lands, Painters, Scene, ALONE};

const KEPT: usize = 600; // frames whose times a report has
const TEXT_MAX: usize = 200;
const NOTE_SECONDS: f32 = 5.0;
const SIGHT: f64 = 40000.0; // so far the ground under the pointer is looked for

pub struct Reports {
    folder: String,
    times: Vec<f64>, // a ring, milliseconds
    at: usize,
    note: String,
    noted: Option<Instant>,
    say: Option<String>,
    point: Option<(i32, i32)>,
    form: Option<String>,
}

impl Reports {
    // None when it is switched off, or there is no folder.
    pub fn new(args: &[String], hidden: bool) -> Option<Reports> {
        let say = arg(args, "--say").filter(|_| hidden);
        if std::env::var("FANG_REPORT").map_or(false, |v| v == "0") || (hidden && say.is_none()) {
            return None;
        }
        let point = arg(args, "--point").and_then(|v| {
            let (x, y) = v.split_once(',')?;
            Some((x.trim().parse::<i32>().ok()?, y.trim().parse::<i32>().ok()?))
        });
        match reports::place() {
            Ok(folder) => Some(Reports { folder: folder, times: Vec::with_capacity(KEPT), at: 0, note: String::new(), noted: None, say: say, point: point, form: arg(args, "--form") }),
            Err(e) => {
                eprintln!("planet: report: {}", e);
                None
            }
        }
    }

    // A run without a person has something to say.
    pub fn speaks(&self) -> bool {
        self.say.as_ref().map_or(false, |s| !s.is_empty())
    }

    pub fn frame(&mut self, ms: f64) {
        if self.times.len() < KEPT {
            self.times.push(ms);
        } else {
            self.times[self.at] = ms;
            self.at = (self.at + 1) % KEPT;
        }
    }

    // Everything stands still in here. `hud` draws what was on the screen.
    pub fn ask(&mut self, window: &mut Window, gpu: &mut Gpu, scene: &mut Scene, p: &Painters, lands: &Lands, woods: &mut Woods, stones: &mut Rocks, hud: &dyn Fn(&mut Gpu, &Scene)) -> Result<(), String> {
        let had = window.captured();
        window.set_capture(false); // the system's own pointer
        window.set_exact_typing(true); // capitals, and every sign
        let mut cursor = window.cursor();
        let mut picture: Option<Framebuffer> = None;
        let mut text = self.say.clone().unwrap_or(String::new());
        let mut at = self.point.unwrap_or((gpu.width() / 2, gpu.height() / 2));
        let mut thing: Option<(String, String)> = None; // under the pointer; looked for when it rests
        let mut escape_up = false; // an Escape that was down already drops nothing
        let (mut shown, mut file) = (0, false);
        loop {
            window.poll()?;
            if window.take_resized() {
                let (w, h) = window.size();
                gpu.note_window_size(w, h);
            }
            gpu.sync_window()?;
            file = file || (self.speaks() && shown > 2); // (it stays until there is a picture to file)
            for c in window.take_typed().chars() {
                if c == typing::ENTER {
                    file = file || !text.trim().is_empty();
                } else if c == typing::BACKSPACE {
                    text.pop();
                } else if c >= ' ' && c.is_ascii() && text.len() < TEXT_MAX {
                    text.push(c);
                }
            }
            let escape = window.keys() & KEY_ESCAPE != 0;
            if window.closed() || (escape && escape_up) {
                break;
            }
            escape_up = escape_up || !escape;
            let now = window.cursor();
            let to = if now != cursor { gpu.window_to_frame(now.0, now.1) } else { at };
            cursor = now;
            let moves = to != at;
            if moves {
                at = to;
                thing = None;
            }
            // (Enter does not wait for the pointer to rest)
            if thing.is_none() && shown > 0 && (file || !moves) {
                thing = Some(scene.pointed(ray(scene, at, gpu.width(), gpu.height())));
            }
            if let (true, Some(fb), Some(t)) = (file, &picture, &thing) {
                self.note = match self.write(scene, fb, text.trim(), at, &t.1) {
                    Ok(name) => format!("{} is filed. Thank you.", name),
                    Err(e) => format!("not filed: {}", e),
                };
                eprintln!("planet: report: {}", self.note);
                self.noted = Some(Instant::now());
                break;
            }
            scene.draw(gpu, p, lands, woods, stones)?;
            hud(gpu, scene);
            // the first picture is the report's: as the last frame was, without the form
            if picture.is_some() {
                form(gpu, &text, at, thing.as_ref().map_or("", |t| t.0.as_str()));
            }
            let want = picture.is_none() || (self.form.is_some() && shown == 2);
            let mut fb = Framebuffer::new(if want { gpu.width() } else { 1 }, if want { gpu.height() } else { 1 });
            gpu.end_frame_present(if want { Some(&mut fb) } else { None })?;
            if picture.is_none() {
                picture = Some(fb);
            } else if let (true, Some(path)) = (want, &self.form) {
                keep(path, &fb)?;
            }
            shown += 1;
        }
        self.say = None;
        window.set_exact_typing(false);
        if had {
            window.set_capture(true);
        }
        window.take_mouse();
        window.take_typed();
        Ok(())
    }

    fn write(&self, scene: &Scene, fb: &Framebuffer, text: &str, at: (i32, i32), thing: &str) -> Result<String, String> {
        let mut s = format!("build {}\npointer {} {} of {} {}\nthing {}\n", reports::build(), at.0, at.1, fb.width, fb.height, thing);
        s.push_str(&format!("weather there {}\n", scene.skies.word()));
        s.push_str(&reports::times(&self.times));
        reports::trouble(&self.folder, text, "the tiny planet", &s, &[("picture.png", &rattlib::png::encode(fb)), ("place.txt", scene.told().as_bytes())])
    }

    // What became of the last report, for a moment.
    pub fn draw_note(&self, gpu: &mut Gpu) {
        if self.noted.map_or(false, |t| t.elapsed().as_secs_f32() < NOTE_SECONDS) {
            let k = scale(gpu);
            let w = gpu.hud_words_width(k, &self.note) + 8 * k;
            let x = (gpu.width() - w) / 2;
            gpu.hud_panel(x, 60 * k, w, 11 * k, Color::WHITE, 0.9);
            gpu.hud_words(x + 4 * k, 62 * k, k, Color::BLACK, 1.0, &self.note);
        }
    }
}

fn scale(gpu: &Gpu) -> i32 {
    (gpu.height() / 420).max(1)
}

// The direction of a pixel.
fn ray(scene: &Scene, at: (i32, i32), w: i32, h: i32) -> D3 {
    let camera = scene.camera();
    let aspect = (w as f32) / (h as f32);
    let tan = 1.0 / camera.projection(aspect).m[5];
    let x = (2.0 * (at.0 as f32 + 0.5) / (w as f32) - 1.0) * tan * aspect;
    let y = (1.0 - 2.0 * (at.1 as f32 + 0.5) / (h as f32)) * tan;
    D3::of(camera.forward() + camera.right() * x + camera.up() * y).unit()
}

fn form(gpu: &mut Gpu, text: &str, at: (i32, i32), thing: &str) {
    let k = scale(gpu);
    let (w, step) = (gpu.width(), 12 * k);
    // at the top, or at the bottom when what is pointed at is up there
    let high = 4 * step + 8 * k;
    let top = if at.1 < high + step { gpu.height() - high } else { 0 };
    gpu.hud_panel(0, top, w, high, Color::WHITE, 0.92);
    let x = 8 * k;
    let mut y = top + 6 * k;
    gpu.hud_words(x, y, k, Color::BLACK, 1.0, "What is wrong here? Everything waits.");
    y += step;
    // the end of a long line is what is being typed
    let mut from = 0;
    while gpu.hud_words_width(k, &text[from..]) > w - 3 * x {
        from += 1; // (the text is ASCII)
    }
    gpu.hud_words(x, y, k, Color::BLACK, 1.0, &text[from..]);
    gpu.hud_rect(x + gpu.hud_words_width(k, &text[from..]) + 2 * k, y, k, 7 * k, Color::BLACK);
    y += step;
    gpu.hud_words(x, y, k, Color::BLACK, 0.7, &format!("Pointing at: {}", thing));
    y += step;
    gpu.hud_words(x, y, k, Color::BLACK, 0.7, "Mouse  point     Enter  send     Esc  back");
    // the pointer: a cross with a dark edge and nothing in its middle
    for (c, e) in [(Color::BLACK, k), (Color::WHITE, 0)] {
        let (a, b, t) = (3 * k, 9 * k, k);
        gpu.hud_rect(at.0 - b - e, at.1 - t / 2 - e, b - a + 2 * e, t + 2 * e, c);
        gpu.hud_rect(at.0 + a - e, at.1 - t / 2 - e, b - a + 2 * e, t + 2 * e, c);
        gpu.hud_rect(at.0 - t / 2 - e, at.1 - b - e, t + 2 * e, b - a + 2 * e, c);
        gpu.hud_rect(at.0 - t / 2 - e, at.1 + a - e, t + 2 * e, b - a + 2 * e, c);
    }
}

impl Scene {
    // What one sees from the eye along `way`: for the person, and with its place for whoever works on it.
    fn pointed(&self, way: D3) -> (String, String) {
        let far = |m: f64| if m < 10.0 { format!("{:.1} m away", m) } else if m < 10000.0 { format!("{:.0} m away", m) } else { format!("{:.0} km away", m / 1000.0) };
        if self.boom != ALONE || !self.person.flies() {
            // in the ship's frame, from between its pads
            let back = self.ship.shown().conjugate();
            let eye = back.rotate((self.eye - self.ship.shown_at()).small()) + Vec3::new(0.0, crate::vessel::LIFT, 0.0);
            if let Some((t, p)) = self.vessel.struck(eye, back.rotate(way.small())) {
                let s = format!("the ship, {}", far(t as f64));
                return (s.clone(), format!("{} at {:.2} {:.2} {:.2} in its own frame", s, p.x, p.y, p.z));
            }
        }
        // (near a body as far as one is over its ground, and a little less: a hill may come)
        let mut t = 0.3;
        for _ in 0..4000 {
            let p = self.eye + way * t;
            let there = self.sky.at(&self.planet, p);
            if there.over < 0.05 {
                let s = match there.near {
                    Near::Giant => "the gas giant".to_string(),
                    _ => format!("{}, {}", self.land_at(p, there.over.max(0.0)), far(t)),
                };
                return (s.clone(), format!("{} at {:.1} {:.1} {:.1}", s, p.x, p.y, p.z));
            }
            t += (there.over * 0.5).max(0.05 + t * 0.001);
            if t > SIGHT && (p - self.sky.giant).length() > 3.0 * GIANT && there.over > SIGHT {
                break;
            }
        }
        ("the sky".to_string(), format!("the sky along {:.4} {:.4} {:.4}", way.x, way.y, way.z))
    }

    // Where everything stands, a word and its numbers on each line; `back_to` reads it.
    pub fn told(&self) -> String {
        let d = |v: D3| format!("{:.7} {:.7} {:.7}", v.x, v.y, v.z);
        let q = |v: Quat| format!("{:.8} {:.8} {:.8} {:.8}", v.x, v.y, v.z, v.w);
        let b = |v: bool| if v { 1 } else { 0 };
        let (s, n) = (&self.ship, &self.person);
        let mut out = format!("planet {}\ntime {:.4}\nsun {}\n", self.planet.seed, self.time, d(self.sun));
        if let Some((k, at)) = self.skies.holds() {
            out.push_str(&format!("weather {} {}\n", k, d(at)));
        }
        out.push_str(&format!("ship {} {}\nway {}\n", d(s.at), q(s.turned), d(s.way)));
        out.push_str(&format!("parts {} {} {} {} {} {} {} {}\n", s.bank, s.legs, s.flame, s.lift, s.ramp, s.ramp_wanted, s.door, b(s.standing)));
        let l = n.pilot.local_pos;
        out.push_str(&format!("person {} {} {} {} {} {} {}\n", b(n.aboard()), b(n.flies()), l.x, l.y, l.z, n.pilot.yaw, n.pilot.pitch));
        out.push_str(&format!("feet {} {} {}\n", d(n.at), q(n.frame), n.hop));
        out.push_str(&format!("camera {} {} {} {} {} {}\n", self.boom, b(n.eyes_in), b(n.eyes_out), self.drag, d(self.eye), q(self.turned)));
        out
    }

    // And everything stands there again. The camera follows from there when the time goes on.
    pub fn back_to(&mut self, told: &str) -> Result<(), String> {
        let line = |name: &str, n: usize| -> Result<Vec<f64>, String> {
            let l = told.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(' ')).ok_or(format!("the place has no line {}", name))?;
            let v: Vec<f64> = l.split_whitespace().filter_map(|w| w.parse::<f64>().ok()).filter(|v| v.is_finite()).collect();
            if v.len() == n { Ok(v) } else { Err(format!("the place's line {} is not {} numbers", name, n)) }
        };
        let d = |v: &[f64]| D3::new(v[0], v[1], v[2]);
        let q = |v: &[f64]| Quat::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32);
        self.time = line("time", 1)?[0];
        self.sun = d(&line("sun", 3)?).unit();
        let (at, way, parts) = (line("ship", 7)?, d(&line("way", 3)?), line("parts", 8)?);
        let ahead = D3::of(q(&at[3..]).rotate(Vec3::new(0.0, 0.0, -1.0)));
        self.ship = ship::Ship::new(d(&at), ahead);
        if parts[7] > 0.5 {
            self.ship.stand(&self.planet, &self.sky); // (for how its legs stand)
        }
        let s = &mut self.ship;
        s.at = d(&at);
        s.turned = q(&at[3..]);
        s.way = way;
        s.over = self.sky.at(&self.planet, s.at).over;
        let f = |k: usize| parts[k] as f32;
        (s.bank, s.legs, s.flame, s.lift, s.ramp, s.ramp_wanted, s.door) = (f(0), f(1), f(2), f(3), f(4), f(5), f(6));
        let (who, feet, c) = (line("person", 7)?, line("feet", 8)?, line("camera", 11)?);
        if who[1] > 0.5 {
            self.person.sit();
        } else if who[0] > 0.5 {
            self.person.stand_aboard(who[2] as f32, who[4] as f32, who[5] as f32);
        } else {
            self.person.put_back(&self.planet, &self.sky, d(&feet), q(&feet[3..]), feet[7], who[5] as f32);
        }
        self.person.pilot.pitch = who[6] as f32;
        self.person.eyes_in = c[1] > 0.5;
        self.person.eyes_out = c[2] > 0.5;
        self.boom = (c[0].max(0.0) as usize).min(ALONE);
        self.trail.clear();
        self.skies.hold(None);
        if let Ok(w) = line("weather", 4) {
            self.skies.hold(Some((w[0].max(0.0) as usize).min(weather::WORDS.len() - 1) as u8));
            self.skies.step(d(&w[1..]), 0.0, self.time, -1.0); // (it is held round where one was then)
        }
        self.follow(0.0);
        self.drag = c[3];
        self.eye = d(&c[4..]);
        self.turned = q(&c[7..]);
        self.weather(0.0);
        Ok(())
    }
}

// --report R24, or a place.txt: what it tells, and its planet.
pub fn place(args: &[String]) -> Result<Option<(String, u32)>, String> {
    let name = match arg(args, "--report") {
        Some(n) => n,
        None => return Ok(None),
    };
    let number = name.trim_start_matches(|c| c == 'R' || c == 'r');
    let path = if number.parse::<u32>().is_ok() { format!("{}/R{}/files/place.txt", reports::place()?, number) } else { name.clone() };
    let told = std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?;
    let seed = told.lines().find_map(|l| l.strip_prefix("planet ")).and_then(|v| v.trim().parse::<u32>().ok()).ok_or(format!("{} is no place on a planet", path))?;
    Ok(Some((told, seed)))
}
