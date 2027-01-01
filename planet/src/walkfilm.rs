// A walk by script, kept as pictures, for looking at how the person moves: planet --walk DIR [--size W H] [--only NAME] [--view PLACE] [--seed N] [--eyes [PITCH]]
// (--eyes: the game's pictures through their own eyes, looking PITCH radians up, and the eyes' height each step.
// --fixed: a picture from beside at every step of a part's first 24, from a camera that stays where it was: a foot that is down stays on its pixels.
// --bare: no pictures, the same keys given to a plain Character on a flat plane, and the same figures printed: what FangWorld's player does by itself.)
// Each part writes DIR/NAME_side_NN.png (from beside, whatever the game would see) and DIR/NAME_game_NN.png (the game's own camera), a few a second, and prints
// how fast the body went and how fast the foot that was down went: feet that do not slide stand nearly still while the body goes on.

use fang::frame::Framebuffer;
use fang::math::{Vec3, PI};
use fangvk::gpu::Gpu;
use starship::pilot::{PULL, UNITS};
use worldlib::character::Character;

use crate::d3::D3;
use crate::person::Steps;
use crate::ship::{facing, Stick};
use crate::rocks::Rocks;
use crate::woods::Woods;
use crate::{arg, keep, options, painters, size, Lands, Scene};

// One stretch of the script: for `steps` sixtieths of a second with these keys, a picture every `every`. `look`: how far the view is turned at its start, and
// `turning` by how much more each step.
#[derive(Clone, Copy)]
struct Part {
    name: &'static str,
    steps: u32,
    every: u32,
    keys: Steps,
    look: f32,
    turning: f32,
}

pub const NONE: Steps = Steps { ahead: 0.0, right: 0.0, fast: false, jump: false, crouch: false, turn: 0.0, nose: 0.0 };

fn part(name: &'static str, steps: u32, every: u32, keys: Steps) -> Part {
    Part { name: name, steps: steps, every: every, keys: keys, look: 0.0, turning: 0.0 }
}

fn script() -> Vec<Part> {
    let go = Steps { ahead: 1.0, ..NONE };
    let run = Steps { ahead: 1.0, fast: true, ..NONE };
    vec![
        part("still", 240, 30, NONE),
        part("start", 48, 4, go),
        part("jog", 48, 4, go),
        part("sprint", 64, 4, run),
        Part { look: PI * 0.75, ..part("turn", 48, 4, go) },
        part("side", 48, 4, Steps { right: 1.0, ..NONE }),
        part("back", 48, 4, Steps { ahead: -1.0, ..NONE }),
        part("jump", 60, 4, Steps { ahead: 1.0, jump: true, ..NONE }),
        part("land", 24, 2, go),
        part("stop", 48, 4, NONE),
        part("hop", 60, 4, Steps { jump: true, ..NONE }),
        part("crouch", 72, 6, Steps { ahead: 1.0, crouch: true, ..NONE }),
    ]
}

pub fn walk(args: &[String], seed: u32) -> Result<(), String> {
    let dir = arg(args, "--walk").ok_or("--walk DIR".to_string())?;
    let only = arg(args, "--only");
    let (w, h) = size(args, 480, 600);
    if args.iter().any(|a| a == "--bare") {
        bare();
        return Ok(());
    }
    let fixed = args.iter().any(|a| a == "--fixed");
    let eyes = args.iter().any(|a| a == "--eyes");
    let pitch: f32 = arg(args, "--eyes").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir, e))?;
    let mut gpu = Gpu::new_with(w, h, options())?;
    let mut woods = Woods::new(&mut gpu)?;
    let mut stones = Rocks::new(&mut gpu)?;
    let mut scene = Scene::new(seed);
    scene.skies.hold(Some(0));
    let p = painters(&mut gpu, &scene.skies, &scene.vessel)?;
    let mut lands = Lands::new(&scene);
    let mut fb = Framebuffer::new(w, h);
    let still = Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false };
    let dt = 1.0 / 60.0;
    let view = arg(args, "--view").unwrap_or("landed".to_string());
    let k = scene.places.iter().position(|p| p.name == view).ok_or(format!("no place {}", view))?;
    // out on the ground by the ship's stern; up the ramp and down again; about the cabin; in the chair
    for stage in ["ground", "ramp", "cabin", "chair"] {
        scene.go(k);
        scene.ship.ramp = 1.0;
        scene.ship.ramp_wanted = 1.0;
        let parts = match stage {
            "ground" => {
                scene.person.eyes_out = false;
                scene.person.stand_outside(&scene.planet, &scene.sky, &scene.ship, 9.0, 14.0, 1.9);
                script()
            }
            "ramp" => {
                scene.person.stand_outside(&scene.planet, &scene.sky, &scene.ship, 0.0, 12.5, 0.0);
                let up = Steps { ahead: 1.0, ..NONE };
                vec![part("ramp-up", 72, 6, up), part("ramp-stand", 60, 12, NONE), Part { look: PI, ..part("ramp-down", 96, 6, up) }]
            }
            "cabin" => {
                scene.person.stand_aboard(0.0, 5.6, 0.0);
                let go = Steps { ahead: 1.0, ..NONE };
                vec![part("cabin-stand", 60, 12, NONE), part("cabin-walk", 96, 8, go), part("cabin-jog", 72, 8, Steps { fast: true, ..go }), Part { turning: PI / 60.0, ..part("cabin-turn", 96, 8, NONE) }]
            }
            _ => {
                scene.person.sit();
                vec![part("chair", 60, 30, NONE)]
            }
        };
        if eyes {
            scene.person.eyes_out = true;
            scene.person.eyes_in = true;
            scene.person.pilot.pitch = pitch;
        }
        for _ in 0..90 {
            scene.step(&still, &NONE, dt);
        }
        scene.follow(0.0);
        let t = std::time::Instant::now();
        while !lands.step(&mut gpu, &scene, 1.0)? {
            if t.elapsed().as_secs() > 60 {
                return Err("the ground was not ready after a minute".to_string());
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        for part in parts.iter() {
            let pictured = only.as_ref().map_or(true, |o| part.name.starts_with(o.as_str()));
            let mut stays: Option<(D3, fang::math::Quat)> = None;
            let (mut low, mut high, mut head_low, mut head_high) = (9.0f32, -9.0f32, 9.0f32, -9.0f32);
            scene.person.pilot.yaw += part.look;
            // from beside: off to the right of where the part begins by looking
            let along = scene.person.pilot.yaw;
            let beside = Vec3::new(fang::math::cos(along), 0.0, -fang::math::sin(along));
            let (mut went, mut slid, mut counted) = (0.0f64, 0.0f64, 0u32);
            let mut before = scene.person.pilot.ankles();
            let mut was = (scene.person.pilot.ch.x, scene.person.pilot.ch.y);
            for i in 0..part.steps {
                let mut keys = part.keys;
                keys.turn = -part.turning;
                if part.turning != 0.0 {
                    // (turning on the spot is what one's own eyes do)
                    scene.person.eyes_in = true;
                }
                scene.time += dt;
                scene.step(&still, &keys, dt);
                scene.follow(dt);
                scene.person.eyes_in = eyes;
                let pilot = &scene.person.pilot;
                let now = pilot.ankles();
                // the foot that is lower, if it was so before and is on the ground
                let k = if now[0][2] < now[1][2] { 0 } else { 1 };
                if before[k][2] < before[1 - k][2] && now[k][2] < 0.16 && before[k][2] < 0.16 {
                    let (dx, dy) = (now[k][0] - before[k][0], now[k][1] - before[k][1]);
                    let (bx, by) = ((pilot.ch.x - was.0) / UNITS, (pilot.ch.y - was.1) / UNITS);
                    slid += (dx * dx + dy * dy).sqrt();
                    went += (bx * bx + by * by).sqrt();
                    counted += 1;
                }
                before = now;
                was = (pilot.ch.x, pilot.ch.y);
                if eyes && stage != "chair" && i >= 12 {
                    let (at, q) = scene.person.base(&scene.ship);
                    let eye = q.conjugate().rotate((scene.eye - at).small()).y - scene.person.feet().y;
                    let head = scene.person.pilot.head_off.y;
                    low = low.min(eye);
                    high = high.max(eye);
                    head_low = head_low.min(head);
                    head_high = head_high.max(head);
                }
                let every = if fixed { 1 } else { part.every };
                if !pictured || (i + 1) % every != 0 || (fixed && i >= 24) {
                    continue;
                }
                scene.weather(dt);
                lands.step(&mut gpu, &scene, dt as f32)?;
                let (eye, turned) = (scene.eye, scene.turned);
                for from in ["game", "side"] {
                    if fixed && from == "game" {
                        continue;
                    }
                    if from == "side" {
                        let (at, q) = scene.person.base(&scene.ship);
                        // (on the ground under a jump, so that the jump is seen)
                        let mut feet = scene.person.feet();
                        if !scene.person.aboard() {
                            feet.y = 0.0;
                        }
                        // aboard there is no room beside: from behind and a little to the side
                        let off = if scene.person.aboard() && stage != "chair" { beside * 0.9 + Vec3::new(beside.z, 0.0, -beside.x) * 1.9 + Vec3::new(0.0, 1.35, 0.0) } else if stage == "chair" { Vec3::new(1.35, 1.35, -0.4) } else { beside * 2.9 + Vec3::new(0.0, 1.05, 0.0) };
                        let to = feet + Vec3::new(0.0, if stage == "chair" { 0.85 } else { 0.9 }, 0.0);
                        let (mut from_at, mut to) = (feet + off, to);
                        if fixed && !scene.person.aboard() {
                            // farther off, at the middle of the way these steps go
                            let ahead = Vec3::new(-fang::math::sin(along), 0.0, -fang::math::cos(along));
                            from_at = feet + beside * 3.4 + Vec3::new(0.0, 0.7, 0.0) + ahead * 1.2;
                            to = feet + Vec3::new(0.0, 0.7, 0.0) + ahead * 1.2;
                        }
                        scene.eye = at + D3::of(q.rotate(from_at));
                        scene.turned = facing(D3::of(q.rotate(to - from_at)), D3::of(q.rotate(Vec3::new(0.0, 1.0, 0.0))));
                        if fixed {
                            let kept = *stays.get_or_insert((scene.eye, scene.turned));
                            scene.eye = kept.0;
                            scene.turned = kept.1;
                        }
                    } else {
                        scene.eye = eye;
                        scene.turned = turned;
                    }
                    for _ in 0..2 {
                        scene.draw(&mut gpu, &p, &lands, &mut woods, &mut stones)?;
                        gpu.end_frame(&mut fb)?;
                    }
                    keep(&format!("{}/{}_{}_{:02}.png", dir, part.name, from, (i + 1) / every - 1), &fb)?;
                }
                scene.eye = eye;
                scene.turned = turned;
            }
            let s = counted.max(1) as f64 * dt;
            println!("{}: where a foot was down the body went at {:.2} m/s and that foot at {:.2} m/s ({} steps)", part.name, went / s, slid / s, counted);
            if high > low {
                println!("{}: over the feet the head went between {:.3} and {:.3} m ({:.3}), the eyes between {:.3} and {:.3} m ({:.3})", part.name, head_low, head_high, head_high - head_low, low, high, high - low);
            }
        }
    }
    Ok(())
}

// The ground parts of the script on a plain Character, with nothing of this program about it, and the same measure.
fn bare() {
    let dt = 1.0 / 60.0;
    let mut ch = Character::new();
    ch.set_rich(true);
    ch.place(0.0, 0.0, 0.0);
    let ankles = |ch: &mut Character| {
        let (x, y) = (ch.x, ch.y);
        let m = ch.pose(x, y);
        let up = (ch.drawn_z() * 0.01) as f32;
        let mut out = [[0.0f64; 3]; 2];
        for (i, bone) in [16, 20].iter().enumerate() {
            let at = m.transform_point(ch.bones()[*bone].transform_point(Vec3::ZERO));
            out[i] = [x / UNITS + (at.x * 3.0) as f64, y / UNITS + (at.z * 3.0) as f64, ((at.y - up) * 3.0) as f64];
        }
        out
    };
    let mut look = 0.0f32;
    let mut jump_held = false;
    for part in script() {
        look += part.look;
        let keys = part.keys;
        let (mut went, mut slid, mut counted) = (0.0f64, 0.0f64, 0u32);
        let mut before = ankles(&mut ch);
        let mut was = (ch.x, ch.y);
        for _ in 0..part.steps {
            let len = (keys.ahead * keys.ahead + keys.right * keys.right).sqrt();
            let dir = if len > 0.001 {
                let (mf, mr) = (keys.ahead / len, keys.right / len);
                Some((-fang::math::sin(look) * mf + fang::math::cos(look) * mr, -fang::math::cos(look) * mf - fang::math::sin(look) * mr))
            } else {
                None
            };
            let face = if keys.right != 0.0 || keys.ahead < 0.0 { Some(look) } else { None };
            ch.set_sneaking(keys.crouch);
            if keys.jump && !jump_held && !ch.airborne() {
                ch.start_jump(keys.fast, dir);
            }
            jump_held = keys.jump;
            if ch.airborne() {
                ch.step_air(dt as f32, dir, face);
                ch.step_jump_over(dt as f32, 0.0, PULL);
            } else {
                ch.step(dt as f32, dir, face, keys.crouch, keys.fast && !keys.crouch);
            }
            ch.animate(dt as f32);
            ch.settle_over(&|_, _, _| 0.0, false, dt as f32);
            let now = ankles(&mut ch);
            let k = if now[0][2] < now[1][2] { 0 } else { 1 };
            if before[k][2] < before[1 - k][2] && now[k][2] < 0.16 && before[k][2] < 0.16 {
                let (dx, dy) = (now[k][0] - before[k][0], now[k][1] - before[k][1]);
                let (bx, by) = ((ch.x - was.0) / UNITS, (ch.y - was.1) / UNITS);
                slid += (dx * dx + dy * dy).sqrt();
                went += (bx * bx + by * by).sqrt();
                counted += 1;
            }
            before = now;
            was = (ch.x, ch.y);
        }
        let s = counted.max(1) as f64 * dt;
        println!("{}: where a foot was down the body went at {:.2} m/s and that foot at {:.2} m/s ({} steps)", part.name, went / s, slid / s, counted);
    }
}
