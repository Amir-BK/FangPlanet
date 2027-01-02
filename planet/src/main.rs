// Tiny planet: a ball of 6 km radius with craters old and young, deserts, forests, grass and mountains, made out of a number while one flies round it in a
// ship one can walk about in and get out of. README.md says how it is made.
//   planet                     the window: W S ahead and back, A D or the mouse (click first) turn, Space and Ctrl up and down, Shift fast, 1-9 places to look at, R a river, B the wheat,
//                              Q E roll, T the ship flies by itself, O the sun goes on, F2 frames a second, then what is being streamed, then neither, C the camera nearer, further, without the ship, Tab the keys, F11, Escape
//                              G the gas giant and the second moon, V the next weather
//                              F gets up from the chair, sits down again, lowers and raises the ramp: one walks about aboard, in flight too, and on the planet and the second moon
//                              (on foot Shift jogs aboard and sprints outside, Space jumps outside, Ctrl or X crouches, C own eyes or from behind)
//   planet --picture OUT.png [--view NAME] [--size W H]       a picture, no window; --pictures DIR all places; --weather rain;
//                              --who chair|aboard|foot|walker where one is: in the pilot's chair, in the cabin, out by the ramp, there seen from behind; --alone no ship
//                              --watch ex,ey,ez,tx,ty,tz,fov[;...]  an eye about the ship and what it looks at, metres in the ship's frame; --ramp down
//                              --by fall:N, meeting:N, mouth:N or here:0  the same, upright, about the Nth highest waterfall, widest meeting of rivers or widest mouth (x right, y up, -z down the stream)
//   planet --check [SEEDS]     how much of everything there is, and how long a square takes
//   planet --walk DIR          frames of a scripted walk, from beside and as the game sees it (walkfilm.rs)
//   F8 reports what is wrong, with a picture and the place (report.rs; FANG_REPORT=0: not); --report R24 comes back to where it was filed, with --picture too
//   --seed N    another planet          --levels    squares of each level in a colour of their own          --hidden N    the window's program, unseen, for N frames, flown by itself, or walked with --who (--from NAME; --back: at the end a look back; --picture OUT.png the last of them)
mod clouds;
mod d3;
mod giant;
mod globe;
mod ground;
mod heavens;
mod moon;
mod fields;
mod patch;
mod person;
mod places;
mod report;
mod rivers;
mod rocks;
mod sea;
mod shape;
mod ship;
mod skies;
mod splash;
#[rustfmt::skip]
mod spv;
mod stream;
mod trail;
mod vessel;
mod walkfilm;
mod waters;
mod worn;
mod waves;
mod woods;

use std::time::Instant;

use fang::camera::Camera;
use fang::color::Color;
use fang::frame::Framebuffer;
use fang::host::*;
use fang::math::{self, Quat, Vec3, PI};
use fangvk::compute::DrawerId;
use fangvk::gpu::{Environment, Gpu, GpuOptions, MeshId, WindowTarget, OWN_FLOATS};
use fangvk::mesh::Vertex;
use fangvk::sys::{VkVertexInputAttributeDescription, FORMAT_R16G16_SNORM, FORMAT_R32G32B32A32_SFLOAT, FORMAT_R32G32B32_SFLOAT, FORMAT_R8G8B8A8_SNORM, FORMAT_R8G8B8A8_UNORM};
use fangvk::window::Window;

use worldgen::weather;

use d3::{mix, smooth, D3};
use globe::Globe;
use ground::{Planet, RADIUS};
use heavens::{Heavens, Near, AXIS, GIANT, MOON};
use person::{Person, Steps};
use trail::Trail;
use places::Place;
use report::Reports;
use rocks::Rocks;
use shape::corner;
use ship::{Ship, Stick};
use skies::Skies;
use starship::interior::{self, Action};
use stream::Streamer;
use vessel::Vessel;
use waves::Waves;
use woods::Woods;

// The part of the dots a square covers and its level, in one number (air.glsl).
fn dots(d: &stream::Draw) -> f32 {
    (d.from * 255.0).floor() + (d.to * 255.0).floor() * 256.0 + d.level as f32 * 65536.0
}

struct Painters {
    ground: DrawerId,
    things: DrawerId,
    sky: DrawerId,
    flame: DrawerId,
    shade: DrawerId,
    river: DrawerId,
    sea: DrawerId, // and the lakes
    tree: DrawerId,
    plant: DrawerId,
    blade: DrawerId,
    over: DrawerId,
    rock: DrawerId, // and what is by the second moon or in space, without air
    bare: DrawerId,
    stone: DrawerId, // rocks.rs
    bare_stone: DrawerId,
    bare_shade: DrawerId,
    glass: DrawerId,
    bare_glass: DrawerId,
    rain: DrawerId,
    ship: DrawerId,
    pane: DrawerId,
    bare_ship: DrawerId,
    bare_pane: DrawerId,
    solid: MeshId, // the ship's
    clear: MeshId,
}

fn painters(gpu: &mut Gpu, skies: &Skies, vessel: &Vessel) -> Result<Painters, String> {
    let at = |location: u32, format: u32, offset: u32| VkVertexInputAttributeDescription { location: location, binding: 0, format: format, offset: offset };
    let ground = [at(0, FORMAT_R32G32B32_SFLOAT, 0), at(1, FORMAT_R16G16_SNORM, 12), at(2, FORMAT_R8G8B8A8_UNORM, 16)];
    let things = [at(0, FORMAT_R32G32B32_SFLOAT, 0), at(1, FORMAT_R8G8B8A8_SNORM, 12), at(2, FORMAT_R8G8B8A8_UNORM, 16)];
    // the same, and from the second binding a record for each tree (fangvk's mesh.rs GroveInstance)
    let of = |location: u32, format: u32, offset: u32| VkVertexInputAttributeDescription { location: location, binding: 1, format: format, offset: offset };
    let grown = [things[0], things[1], things[2], of(3, FORMAT_R32G32B32A32_SFLOAT, 0), of(4, FORMAT_R32G32B32A32_SFLOAT, 16), of(5, FORMAT_R8G8B8A8_UNORM, 32), of(6, FORMAT_R8G8B8A8_UNORM, 36)];
    let noise = gpu.storage_from(&clouds::volume())?;
    let cover = gpu.storage_from(&skies.clouds.map)?;
    let giant = gpu.storage_from(&giant::map())?;
    let hold = gpu.storage_from(&vessel.hold)?;
    gpu.compute.painters_read(&[noise, cover, giant, hold], (skies::FRAME + vessel::FRAME + waves::FRAME) * 4)?;
    let (solid, clear) = (gpu.upload_shape(&vessel.solid.verts, &vessel.solid.index)?, gpu.upload_shape(&vessel.glass.verts, &vessel.glass.index)?);
    let c = &mut gpu.compute;
    Ok(Painters {
        ground: c.painter_create(&spv::GROUND_VERT, &spv::GROUND_FRAG, &ground, false)?,
        things: c.painter_create(&spv::THINGS_VERT, &spv::THINGS_FRAG, &things, false)?,
        sky: c.painter_create(&spv::SKY_VERT, &spv::SKY_FRAG, &things[..1], false)?,
        shade: c.painter_create(&spv::SHADE_VERT, &spv::SHADE_FRAG, &things, true)?,
        sea: c.painter_create_skin(&spv::SEA_VERT, &spv::SEA_FRAG, &ground)?,
        river: c.painter_create(&spv::RIVER_VERT, &spv::RIVER_FRAG, &ground, true)?,
        tree: c.painter_create(&spv::TREE_VERT, &spv::TREE_FRAG, &grown, false)?,
        plant: c.painter_create(&spv::PLANT_VERT, &spv::TREE_FRAG, &grown, false)?,
        blade: c.painter_create(&spv::BLADE_VERT, &spv::TREE_FRAG, &grown, false)?,
        over: c.painter_create(&spv::SKY_VERT, &spv::OVER_FRAG, &things[..1], true)?,
        rock: c.painter_create(&spv::GROUND_VERT, &spv::ROCK_FRAG, &ground, false)?,
        bare: c.painter_create(&spv::THINGS_VERT, &spv::BARE_THINGS_FRAG, &things, false)?,
        stone: c.painter_create(&spv::ROCK_THING_VERT, &spv::ROCK_THING_FRAG, &grown, false)?,
        bare_stone: c.painter_create(&spv::BARE_ROCK_THING_VERT, &spv::BARE_ROCK_THING_FRAG, &grown, false)?,
        bare_shade: c.painter_create(&spv::SHADE_VERT, &spv::BARE_SHADE_FRAG, &things, true)?,
        glass: c.painter_create(&spv::THINGS_VERT, &spv::GLASS_FRAG, &things, true)?,
        bare_glass: c.painter_create(&spv::THINGS_VERT, &spv::BARE_GLASS_FRAG, &things, true)?,
        rain: c.painter_create(&spv::THINGS_VERT, &spv::RAIN_FRAG, &things, true)?,
        ship: c.painter_create(&spv::SHIP_VERT, &spv::SHIP_FRAG, &things, false)?,
        pane: c.painter_create(&spv::SHIP_VERT, &spv::PANE_FRAG, &things, true)?,
        bare_ship: c.painter_create(&spv::SHIP_VERT, &spv::BARE_SHIP_FRAG, &things, false)?,
        bare_pane: c.painter_create(&spv::SHIP_VERT, &spv::BARE_PANE_FRAG, &things, true)?,
        solid: solid,
        clear: clear,
        flame: c.painter_create(&spv::THINGS_VERT, &spv::FLAME_FRAG, &things, true)?,
    })
}

fn options() -> GpuOptions {
    let mut o = GpuOptions::from_env();
    o.look = Some(false); // the planet brings its own
    o.clouds = Some(false);
    o
}

// Everything that is there.
struct Scene {
    planet: Planet,
    sky: Heavens,
    skies: Skies,
    waves: Waves,
    places: Vec<Place>,
    ship: Ship,
    vessel: Vessel,
    watch: Option<[f32; 7]>, // for pictures: an eye and what it looks at, in the ship's frame, and how wide it sees
    person: Person,
    trail: Trail,
    trod: Vec<(Vec3, Vec3, f32)>,
    sun: D3,
    time: f64,
    eye: D3, // the camera
    turned: Quat,
    boom: usize, // which of BOOMS
    drag: f64,
    levels: bool,
    hull: Vec<Vertex>,
    panes: Vec<Vertex>,
    body: Vec<Vertex>,
    flames: Vec<Vertex>,
    drops: Vec<Vertex>,
    splashes: splash::Splashes,
}

const BOOMS: [(f64, f64); 4] = [(27.0, 6.5), (56.0, 15.0), (0.0, 0.0), (0.0, 0.0)]; // how far behind and above the ship the camera is
const CHAIR: usize = 2; // from the pilot's chair
const ALONE: usize = 3; // without the ship

impl Scene {
    fn new(seed: u32) -> Scene {
        let vessel = std::thread::spawn(Vessel::new); // (it takes as long as the planet's rivers and weather do)
        let planet = Planet::new(seed);
        let mut places = places::find(&planet);
        let sky = Heavens::new(places::giant(seed, &places));
        places::turn(&mut places, sky.giant.unit());
        let mut skies = Skies::new(seed);
        let low: Vec<(D3, D3)> = places.iter().filter(|p| p.at.length() < RADIUS + 1500.0).map(|p| (p.at.unit(), p.sun)).collect();
        skies.clouds.begin_dry(seed, &low);
        places.extend(places::above(&sky));
        places.extend(places::storms());
        let mut s = Scene {
            planet: planet, sky: sky, skies: skies, waves: Waves::new(seed), ship: Ship::new(places[0].at, places[0].ahead), vessel: vessel.join().expect("the ship"), watch: None, person: Person::new(), trail: Trail::new(), trod: Vec::new(), sun: places[0].sun, time: 0.0, eye: D3::ZERO, turned: Quat::IDENTITY,
            boom: 0, drag: 0.0, levels: false, hull: Vec::new(), panes: Vec::new(), body: Vec::new(), flames: Vec::new(), drops: Vec::new(), splashes: splash::Splashes::new(), places: places,
        };
        s.go(0);
        s
    }

    fn go(&mut self, k: usize) {
        let p = places::now(self.places[k], &self.planet, &self.skies, self.time);
        self.sun = p.sun;
        self.ship = Ship::new(p.at, p.ahead);
        let there = self.sky.at(&self.planet, p.at);
        self.ship.turned = ship::facing(p.ahead, if there.level > 0.9 { there.up } else { AXIS }); // (in space the bands of the giant lie level)
        self.ship.over = there.over;
        self.ship.legs = if self.ship.over < 5.0 { 1.0 } else { 0.0 };
        self.person.sit();
        self.trail.clear();
        if self.ship.over < 5.0 {
            self.ship.stand(&self.planet, &self.sky);
        }
        self.ship.flame = if self.ship.over < 5.0 { 0.0 } else { 0.7 };
        self.turned = self.ship.turned;
        self.drag = 0.0;
        self.follow(0.0);
        self.weather(-1.0);
    }

    // --who
    fn put(&mut self, who: Option<&str>) -> Result<(), String> {
        let down = self.ship.over < 5.0;
        match who {
            None => return Ok(()),
            Some("chair") => self.boom = CHAIR,
            Some("aboard") => self.person.stand_aboard(0.25, 1.2, 0.0),
            Some("aft") => self.person.stand_aboard(0.1, -1.9, fang::math::PI),
            Some("foot") | Some("walker") if down => {
                self.ship.ramp = 1.0;
                self.ship.ramp_wanted = 1.0;
                self.person.eyes_out = who == Some("foot");
                self.person.stand_outside(&self.planet, &self.sky, &self.ship, 5.5, 14.5, 0.45);
            }
            Some("foot") | Some("walker") => return Err("one gets out only where the ship stands".to_string()),
            Some("swimmer") => {
                // in the water right below, and the ship out of the way
                self.person.stand_outside(&self.planet, &self.sky, &self.ship, 0.0, 0.0, 0.0);
                self.ship.at = self.ship.at + self.ship.at.unit() * 90.0 - self.ship.ahead() * 150.0;
                self.waves.step(self.person.at, self.skies.blows(), self.time, -1.0);
                for _ in 0..90 {
                    self.person.step(&self.planet, &self.sky, &self.waves, &self.ship, &walkfilm::NONE, 1.0 / 60.0);
                }
            }
            Some(w) => return Err(format!("--who chair, aboard, aft, foot, walker or swimmer, not {}", w)),
        }
        self.follow(0.0);
        self.weather(-1.0);
        Ok(())
    }

    // Everything that moves, but for the ground that is made on the way.
    fn step(&mut self, stick: &Stick, steps: &Steps, dt: f64) {
        self.ship.step(&self.planet, &self.sky, stick, dt);
        self.ship.float(&self.planet, &self.waves, dt);
        self.person.step(&self.planet, &self.sky, &self.waves, &self.ship, steps, dt);
        self.trail.step(self.person.at, !self.person.aboard() && self.person.hop < 0.25 && !self.person.pilot.ch.swimming && !self.airless(), self.time);
        let open = interior::should_auto_open_door(self.person.aboard() && !self.person.flies(), self.person.pilot.local_pos);
        let d = if open { 2.6 } else { -1.8 } * dt as f32;
        self.ship.door = (self.ship.door + d).max(0.0).min(1.0);
    }

    // The key F: whatever is at hand.
    fn use_it(&mut self) {
        if self.person.flies() {
            self.person.get_up();
            return;
        }
        match self.person.at_hand(&self.ship) {
            Action::SitPilot => self.person.sit(),
            Action::ToggleRamp => self.ship.ramp_wanted = 1.0 - self.ship.ramp_wanted.round(),
            _ => {}
        }
    }

    // What that key would do now.
    fn offered(&self) -> &'static str {
        if self.person.flies() {
            return "";
        }
        match self.person.at_hand(&self.ship) {
            Action::SitPilot => "F  sit down and fly",
            Action::ToggleRamp => if self.ship.ramp_wanted > 0.5 { "F  raise the ramp" } else { "F  lower the ramp" },
            _ => "",
        }
    }

    // `dt` below 0: one has just come here.
    fn weather(&mut self, dt: f64) {
        self.skies.step(self.eye.unit(), self.eye.length() - RADIUS, self.time, dt);
        self.waves.step(self.eye, self.skies.blows(), self.time, dt);
        let much = if self.airless() || (self.ship.at - self.eye).length() > 120.0 { 0.0 } else { self.skies.rains() };
        let along = self.ship.shown().conjugate().rotate((self.skies.falls() - self.ship.way).small());
        self.splashes.step(&self.vessel, along, much, dt);
    }

    // The camera comes after the ship: it turns a little later, and hangs back when that gathers speed.
    fn follow(&mut self, dt: f64) {
        let k = 1.0 - math::exp2((-7.0 * dt) as f32);
        let to = self.ship.turned;
        self.turned = self.turned.nlerp(if self.turned.dot(to) < 0.0 { Quat::new(-to.x, -to.y, -to.z, -to.w) } else { to }, k).normalized();
        let fast = self.ship.way.length() / Ship::pace(self.ship.over);
        if !self.person.flies() {
            self.drag = 0.0;
            let (eye, turned) = self.person.camera(&self.planet, &self.sky, &self.ship, dt);
            self.eye = eye;
            self.turned = turned;
            self.clear_of_ground(0.25);
            return;
        }
        self.drag = mix(self.drag, fast.min(2.6), 1.0 - math::exp2((-2.5 * dt) as f32) as f64);
        let (back, high) = BOOMS[self.boom];
        let f = D3::of(self.turned.rotate(Vec3::new(0.0, 0.0, -1.0)));
        let u = D3::of(self.turned.rotate(Vec3::new(0.0, 1.0, 0.0)));
        if self.boom == CHAIR {
            let (eye, turned) = self.person.chair(&self.ship);
            self.eye = eye;
            self.turned = turned;
            return;
        }
        self.eye = self.ship.at - f * (back * (1.0 + 0.16 * self.drag)) + u * high;
        self.clear_of_ground(1.1);
    }

    // The camera never goes under the ground.
    fn clear_of_ground(&mut self, by: f64) {
        if let Some((middle, globe)) = self.sky.ground(&self.planet, self.sky.at(&self.planet, self.eye).near) {
            let e = self.eye - middle;
            if e.length() < globe.radius() + 700.0 {
                let mut floor = globe.radius() + globe.floor(e.unit()) + by;
                if let (Globe::Planet(p), true) = (&globe, e.length() < floor + 6.0) {
                    // (nor under the waves, where there is water)
                    let s = p.site(e.unit());
                    if s.still > s.height && s.still > -1000.0 {
                        floor += self.waves.at(e.unit() * (RADIUS + s.still), s.still - s.height, s.lake) + if s.lake { 0.0 } else { self.waves.surf(s.still - s.height) };
                    }
                }
                if e.length() < floor {
                    self.eye = middle + e.unit() * floor;
                }
            }
        }
    }

    fn camera(&self) -> Camera {
        let mut camera = Camera::new();
        camera.orientation = self.turned.mul(Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), if self.person.flies() && self.boom < CHAIR { 0.015 } else { 0.0 }));
        camera.fov_y = (if !self.person.flies() || self.boom == CHAIR { 66.0 } else { 58.0 } + 5.0 * self.drag as f32) * PI / 180.0;
        if let Some(v) = self.watch {
            camera.fov_y = v[6] * PI / 180.0;
        }
        camera.near = if self.watch.is_some() { 0.05 } else if self.person.flies() && self.boom != CHAIR { 0.4 } else { 0.08 };
        camera.far = 900000.0;
        camera
    }

    fn draw(&mut self, gpu: &mut Gpu, p: &Painters, lands: &Lands, w: &mut Woods, stones: &mut Rocks) -> Result<(), String> {
        let black = Color::BLACK;
        let s = &lands.planet;
        if let Some(v) = self.watch {
            let at = |k: usize| self.ship.pads() + D3::of(self.ship.turned.rotate(Vec3::new(v[k], v[k + 1], v[k + 2])));
            let up = D3::of(self.ship.turned.rotate(Vec3::new(0.0, 1.0, 0.0)));
            self.eye = at(0);
            self.turned = ship::facing(at(3) - at(0), up);
        }
        let camera = self.camera();
        let env = Environment { light_dir: self.sun.small(), ambient: 0.2, fog_color: black, fog_start: 1.0e7, fog_end: 2.0e7, sky_top: black, sun_glow: 0.0 };
        let seen = self.boom != ALONE || !self.person.flies();
        self.hull.clear();
        self.panes.clear();
        self.flames.clear();
        let ship = (self.ship.shown_at() - self.eye).small();
        if seen {
            self.vessel.flames(ship, self.ship.shown(), self.ship.flame, &mut self.flames);
            self.body.clear();
            let own = if self.person.flies() { self.boom == CHAIR } else { self.person.head_hidden() };
            let (at, q) = self.person.base(&self.ship);
            let at = (at - self.eye).small();
            let suited = !self.person.aboard() && self.airless();
            self.person.pilot.pack = suited;
            self.person.pilot.push_mesh([0.0; 3], Quat::IDENTITY, [0.0; 3], 1.0, &mut self.body);
            let head = self.person.pilot.head;
            vessel::person(&self.body, at, q, self.person.aboard(), head, own, suited, &mut self.hull);
            if !own && suited {
                vessel::helmet(head, self.person.pilot.head_axes(), at, q, &mut self.hull, &mut self.panes);
            }
        }
        let (eye, sun, time) = (self.eye.small(), self.sun.small(), self.time as f32);
        let (packed, sized) = (if self.levels { 1.0 } else { 0.0 }, if seen { ship::SIZE } else { 0.0 });
        let own = |at: Vec3, w: f32| -> [f32; OWN_FLOATS] {
            [at.x, at.y, at.z, w, eye.x, eye.y, eye.z, time, sun.x, sun.y, sun.z, packed, ship.x, ship.y, ship.z, sized]
        };
        // the same without air: from the moon's middle, and with the giant's direction in the place of the weather
        let off = self.eye - self.sky.moon;
        let from = off.small();
        let shine = folded((self.sky.giant - self.sky.moon).unit());
        let marked = if seen { ship::SIZE } else { 0.0 } + if self.levels { 16.0 } else { 0.0 };
        let bare = |at: Vec3, w: f32| -> [f32; OWN_FLOATS] {
            [at.x, at.y, at.z, w, from.x, from.y, from.z, time, sun.x, sun.y, sun.z, shine, ship.x, ship.y, ship.z, marked]
        };
        let airless = self.airless();
        // the moon is a picture in the sky from afar and has its ground from near; between the two one gives way to the other, dot by dot
        let solid = smooth(16000.0, 14500.0, off.length()) as f32;
        let all = 255.0 * 256.0;
        gpu.skip_sky(true);
        gpu.begin_frame(&camera, &env)?;
        // the cabin's lamps are dim by day
        let dark = smooth(0.25, -0.12, self.sun.dot(self.ship.at.unit())) as f32;
        let mut told = self.skies.frame().to_vec();
        told.extend_from_slice(&self.vessel.frame(ship, self.ship.shown(), &self.ship.state(), if airless { 0.8 } else { 0.55 + 0.45 * dark }, self.ship.dials()));
        // (who is aboard stands dry, however the waves go)
        let round = [if self.person.aboard() { waves::DRY_THERE } else { self.waves.round(&self.planet, self.person.at) }, self.waves.round(&self.planet, self.ship.at)];
        told.extend_from_slice(&self.waves.frame(self.eye, self.sky.giant, GIANT, round[0], round[1]));
        gpu.painters_frame(&told);
        if seen {
            let o = if airless { bare(Vec3::ZERO, all) } else { own(Vec3::ZERO, all) };
            gpu.paint_mesh(if airless { p.bare_ship } else { p.ship }, p.solid, &o);
        }
        if airless {
            gpu.paint_now(p.bare, &self.hull, &bare(Vec3::ZERO, all));
        } else {
            gpu.paint_now(p.things, &self.hull, &own(Vec3::ZERO, all));
        }
        // the nearest first: what they hide costs nothing
        let sorted = |s: &Streamer| {
            let mut order: Vec<usize> = (0..s.draws.len()).collect();
            let far = |i: usize| s.draws[i].at.length();
            order.sort_by(|a, b| far(*a).partial_cmp(&far(*b)).unwrap_or(std::cmp::Ordering::Equal));
            order
        };
        let mut order = sorted(s);
        // in the giant's clouds there is nothing else to see; and it, and the moon, may stand before the planet
        let inside = (self.eye - self.sky.giant).length() < GIANT - 1500.0;
        let before = (self.eye - self.sky.giant).length() - GIANT < self.eye.length() || (solid < 1.0 && off.length() - MOON < self.eye.length());
        if inside {
            order.clear();
        }
        for &i in order.iter() {
            let d = &s.draws[i];
            let o = own(d.at.small(), dots(d));
            gpu.paint_mesh(p.ground, d.ground, &o);
            if let Some(t) = d.things {
                gpu.paint_mesh(p.things, t, &o);
            }
        }
        if self.eye.length() < RADIUS + 3000.0 {
            self.trail.near(self.eye, self.time, 90.0, &mut self.trod);
            w.draw(gpu, p.tree, p.plant, p.blade, s, &self.trod, &own(self.skies.wind(), 0.0));
            if !inside {
                stones.draw(gpu, p.stone, s, 1.0, &own(Vec3::ZERO, 0.0));
            }
        }
        for &i in order.iter() {
            let d = &s.draws[i];
            if let Some(t) = d.shades {
                gpu.paint_mesh(p.shade, t, &own(d.at.small(), dots(d)));
            }
        }
        // the sea and the lakes, over their beds and whatever stands in them; the nearest first, for of two waves it hides the other
        for &i in order.iter() {
            let d = &s.draws[i];
            if let Some(t) = d.sea {
                gpu.paint_mesh(p.sea, t, &own(d.at.small(), dots(d)));
            }
        }
        // the sky, behind everything; or, once more, what hides the planet, behind the ship only
        let v = |x: f32, y: f32, z: f32| corner(Vec3::new(x, y, z), Vec3::ZERO, black, 0);
        let giant = self.sky.giant.unit().small();
        let bodies = if solid < 1.0 { 2.0 } else { 1.0 };
        gpu.paint_now(p.sky, &[v(-1.0, -1.0, 1.0e-9), v(3.0, -1.0, 1.0e-9), v(-1.0, 3.0, 1.0e-9)], &own(giant, if before && !inside { 0.0 } else { bodies }));
        if before && !inside {
            let z = camera.near / 400.0;
            gpu.paint_now(p.over, &[v(-1.0, -1.0, z), v(3.0, -1.0, z), v(-1.0, 3.0, z)], &own(giant, bodies));
        }
        // the rivers let through what is behind them at their edges, falls and spray: after the sky
        for &i in order.iter() {
            let d = &s.draws[i];
            if let Some(t) = d.water {
                gpu.paint_mesh(p.river, t, &own(d.at.small(), dots(d)));
            }
        }
        if solid > 0.0 {
            let m = &lands.moon;
            let order = sorted(m);
            let part = |d: &stream::Draw| dots(&stream::Draw { from: d.from * solid, to: d.to * solid, ..*d });
            for &i in order.iter() {
                let d = &m.draws[i];
                let o = bare(d.at.small(), part(d));
                gpu.paint_mesh(p.rock, d.ground, &o);
                if let Some(t) = d.things {
                    gpu.paint_mesh(p.bare, t, &o);
                }
            }
            if off.length() < MOON + 1500.0 {
                stones.draw(gpu, p.bare_stone, m, solid, &bare(Vec3::ZERO, 0.0));
                for &i in order.iter() {
                    let d = &m.draws[i];
                    if let Some(t) = d.shades {
                        gpu.paint_mesh(p.bare_shade, t, &bare(d.at.small(), part(d)));
                    }
                }
            }
        }
        let day = smooth(-0.15, 0.3, self.sun.dot(self.eye.unit())) as f32;
        self.skies.drops(self.eye, self.ship.way, day, &mut self.drops);
        self.skies.strokes(self.eye, &mut self.flames);
        if seen {
            let o = if airless { bare(Vec3::ZERO, all) } else { own(Vec3::ZERO, all) };
            gpu.paint_mesh(if airless { p.bare_pane } else { p.pane }, p.clear, &o);
        }
        if !self.panes.is_empty() {
            if airless {
                gpu.paint_now(p.bare_glass, &self.panes, &bare(Vec3::ZERO, all));
            } else {
                gpu.paint_now(p.glass, &self.panes, &own(Vec3::ZERO, all));
            }
        }
        if seen {
            self.keep_dry(ship);
            self.splashes.draw(ship, self.ship.shown(), day, &mut self.drops);
        }
        if !self.drops.is_empty() {
            gpu.paint_now(p.rain, &self.drops, &own(Vec3::ZERO, all));
        }
        if !self.flames.is_empty() {
            gpu.paint_now(p.flame, &self.flames, &own(Vec3::ZERO, all));
        }
        Ok(())
    }

    // No rain in the cabin.
    fn keep_dry(&mut self, ship: Vec3) {
        if ship.length() > 24.0 {
            return;
        }
        let back = self.ship.shown().conjugate();
        let mut kept = 0;
        for i in 0..self.drops.len() / 6 {
            let v = self.drops[i * 6].pos;
            let l = back.rotate(Vec3::new(v[0], v[1], v[2]) - ship);
            let inside = l.x.abs() < 2.1 && l.y > -1.0 && l.y < 1.9 && l.z > -8.5 && l.z < interior::RAMP_Z0 + 0.6;
            if !inside {
                self.drops.copy_within(i * 6..i * 6 + 6, kept * 6);
                kept += 1;
            }
        }
        self.drops.truncate(kept * 6);
    }

    // Whether the ship is out of the planet's air.
    fn airless(&self) -> bool {
        self.ship.at.length() > RADIUS + 1500.0
    }

    // What kind of land lies below, in a word.
    fn land(&self) -> &'static str {
        self.land_at(self.ship.at, self.ship.over)
    }

    fn land_at(&self, at: D3, over: f64) -> &'static str {
        match self.sky.at(&self.planet, at).near {
            Near::Giant => return if over < 0.0 { "in the giant's clouds" } else { "to the gas giant" },
            Near::Moon => return if over < 1400.0 { "the second moon" } else { "to the second moon" },
            Near::Planet => {}
        }
        let s = self.planet.site(at.unit());
        if s.over < 0.0 {
            if s.height > 0.0 || s.height - s.over > 0.5 { "fresh water" } else { "sea" }
        } else if s.fresh > 0.4 {
            "impact crater"
        } else if s.warmth < 0.2 {
            "snow"
        } else if s.barren > 0.5 {
            "bare stone"
        } else if s.dry > 0.5 {
            "desert"
        } else if s.wood > 0.5 {
            "forest"
        } else {
            "grass"
        }
    }
}

// A direction in one number, 11 bits for each of two: the faces of an octahedron, unfolded (air.glsl `giant_way`).
fn folded(n: D3) -> f32 {
    let l = n.x.abs() + n.y.abs() + n.z.abs();
    let (mut a, mut b) = (n.x / l, n.y / l);
    if n.z < 0.0 {
        let (c, d) = (a, b);
        a = (1.0 - d.abs()) * if c < 0.0 { -1.0 } else { 1.0 };
        b = (1.0 - c.abs()) * if d < 0.0 { -1.0 } else { 1.0 };
    }
    let k = |v: f64| ((v * 0.5 + 0.5) * 2047.0 + 0.5).floor() as f32;
    k(a) + k(b) * 2048.0
}

// The ground of the two bodies that have some.
struct Lands {
    planet: Streamer,
    moon: Streamer,
}

impl Lands {
    fn new(scene: &Scene) -> Lands {
        let mut moon = Streamer::new(Globe::Moon(scene.sky.rock));
        moon.detail = 4.5; // (its squares cost little, and its edge stands sharp against the black)
        Lands { planet: Streamer::new(Globe::Planet(scene.planet)), moon: moon }
    }

    fn step(&mut self, gpu: &mut Gpu, scene: &Scene, dt: f32) -> Result<bool, String> {
        let a = self.planet.step(gpu, scene.eye, dt)?;
        let b = self.moon.step(gpu, scene.eye - scene.sky.moon, dt)?;
        Ok(a && b)
    }

    // The one that the eye is nearer to.
    fn near(&self, scene: &Scene) -> &Streamer {
        if (scene.eye - scene.sky.moon).length() < scene.eye.length() { &self.moon } else { &self.planet }
    }

    fn made(&self) -> u64 {
        self.planet.made + self.moon.made
    }
}

// Flies by itself: ahead, up and down between the tree tops and the clouds, in a wide bow.
fn pilot(ship: &Ship, t: f64) -> Stick {
    let high = 45.0 + 700.0 * smooth(0.0, 1.0, 0.5 - 0.5 * math::cos((t * 0.09) as f32) as f64);
    let want = ((high - ship.over) / (40.0 + 0.5 * ship.over)).max(-0.45).min(0.5);
    let climb = ship.ahead().dot(ship.at.unit());
    Stick { ahead: 1.0, turn: 0.16 * math::sin((t * 0.13) as f32) as f64, nose: ((want - climb) * 2.0).max(-1.0).min(1.0), rise: 0.0, roll: 0.0, fast: false }
}

// --weather NAME
fn wanted_weather(args: &[String]) -> Result<Option<u8>, String> {
    match arg(args, "--weather") {
        Some(w) => weather::spell_named(&w).map(Some).ok_or(format!("no weather {}; there are: {}", w, weather::WORDS.join(", "))),
        None => Ok(None),
    }
}

fn settle(scene: &Scene, gpu: &mut Gpu, s: &mut Lands) -> Result<(), String> {
    let t = Instant::now();
    while !s.step(gpu, scene, 1.0)? {
        if t.elapsed().as_secs() > 60 {
            return Err("the ground was not ready after a minute".to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    Ok(())
}

fn keep(path: &str, fb: &Framebuffer) -> Result<(), String> {
    std::fs::write(path, rattlib::png::encode(fb)).map_err(|e| format!("{}: {}", path, e))
}

// --film DIR --frames N: a picture each thirtieth of a second from where one is, as 0000.png and on. --drift M: the camera goes ahead by so many metres a second, over
// the ground or the water as high as it began; --swim: whoever is outside goes ahead; --turns R: and looks to the right, radians a second.
fn film(args: &[String], scene: &mut Scene, gpu: &mut Gpu, lands: &mut Lands, p: &Painters, woods: &mut Woods, stones: &mut Rocks, fb: &mut Framebuffer) -> Result<bool, String> {
    let dir = match arg(args, "--film") { Some(d) => d, None => return Ok(false) };
    let of = |name: &str| arg(args, name).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let (drift, turns, dt) = (of("--drift"), of("--turns"), 1.0 / 30.0);
    let high = scene.ship.at.length() - RADIUS - scene.planet.floor(scene.ship.at.unit());
    let mut level = scene.planet.floor(scene.ship.at.unit());
    if let Some(y) = arg(args, "--yaw").and_then(|v| v.parse::<f32>().ok()) {
        scene.person.pilot.yaw += y; // (turned by so much first)
    }
    for i in 0..number(args, "--frames", 60) {
        scene.time += dt;
        if scene.person.flies() {
            if drift != 0.0 {
                let (up, f) = (scene.ship.at.unit(), scene.ship.ahead());
                let to = (scene.ship.at + (f - up * f.dot(up)).unit() * (drift * dt)).unit();
                level += (scene.planet.floor(to) - level) * 0.06;
                scene.ship.at = to * (RADIUS + level + high);
                scene.ship.turned = Quat::from_axis_angle(to.small(), (-turns * dt) as f32).mul(ship::carried(up, to)).mul(scene.ship.turned).normalized();
            }
        } else {
            let keys = Steps { ahead: if args.iter().any(|a| a == "--swim") { 1.0 } else { 0.0 }, turn: (turns * dt * 0.5) as f32, ..walkfilm::NONE };
            for _ in 0..2 {
                scene.person.step(&scene.planet, &scene.sky, &scene.waves, &scene.ship, &keys, dt * 0.5);
            }
        }
        scene.follow(dt);
        scene.weather(dt);
        lands.step(gpu, scene, dt as f32)?;
        scene.draw(gpu, p, lands, woods, stones)?;
        gpu.end_frame(fb)?;
        keep(&format!("{}/{:04}.png", dir, i), fb)?;
    }
    Ok(true)
}

// --watch: pictures from an eye of its own.
fn watched(args: &[String], scene: &mut Scene, gpu: &mut Gpu, lands: &mut Lands, p: &Painters, woods: &mut Woods, stones: &mut Rocks, fb: &mut Framebuffer) -> Result<bool, String> {
    let all = match arg(args, "--watch") { Some(a) => a, None => return Ok(false) };
    if args.iter().any(|a| a == "--ramp") {
        scene.ship.ramp = 1.0;
        scene.ship.door = 1.0;
    }
    if let Some(by) = arg(args, "--by") {
        let (what, k) = by.split_once(':').ok_or("--by fall:N, meeting:N, mouth:N or here:UP")?;
        let waters = scene.planet.waters.ok_or("no rivers")?;
        let all = if what == "here" { let d = scene.ship.at.unit(); let f = scene.ship.ahead(); vec![(d, (f - d * f.dot(d)).unit(), scene.planet.floor(d), 0.0)] } else if what == "mouth" { waters.mouths() } else { waters.sights(what == "meeting") };
        let (d, f, high, much) = *all.get(k.parse::<usize>().map_err(|_| "--by: a number")?).ok_or(format!("there are {}", all.len()))?;
        println!("{} of {}: {:.1} m", by, all.len(), much);
        scene.ship.turned = ship::facing(f, d);
        scene.ship.at = d * (RADIUS + high);
        scene.ship.at = scene.ship.at * 2.0 - scene.ship.pads();
        scene.boom = ALONE;
        scene.sun = (d * 0.75 + f * 0.5 + f.cross(d) * 0.4).unit();
        scene.follow(0.0);
        settle(scene, gpu, lands)?;
    }
    for (i, one) in all.split(';').enumerate() {
        let n: Vec<f32> = one.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        scene.watch = Some(n.try_into().map_err(|_| "--watch: seven numbers".to_string())?);
        for _ in 0..2 {
            lands.step(gpu, scene, 0.0)?;
            scene.draw(gpu, p, lands, woods, stones)?;
            gpu.end_frame(fb)?;
        }
        keep(&format!("{}/watch-{:02}.png", arg(args, "--pictures").unwrap_or(".".to_string()), i), fb)?;
    }
    Ok(true)
}

fn pictures(args: &[String], seed: u32, levels: bool) -> Result<(), String> {
    let (w, h) = size(args, 1920, 1080);
    let mut gpu = Gpu::new_with(w, h, options())?;
    let mut scene = Scene::new(seed);
    let p = painters(&mut gpu, &scene.skies, &scene.vessel)?;
    let mut woods = Woods::new(&mut gpu)?;
    let mut stones = Rocks::new(&mut gpu)?;
    scene.levels = levels;
    scene.time = 40.0;
    scene.skies.hold(wanted_weather(args)?);
    if args.iter().any(|a| a == "--alone") {
        scene.boom = ALONE;
    }
    let mut s = Lands::new(&scene);
    let mut fb = Framebuffer::new(w, h);
    if let Some((told, _)) = report::place(args)? {
        scene.back_to(&told)?;
        settle(&scene, &mut gpu, &mut s)?;
        if watched(args, &mut scene, &mut gpu, &mut s, &p, &mut woods, &mut stones, &mut fb)? {
            return Ok(());
        }
        for _ in 0..2 {
            s.step(&mut gpu, &scene, 0.0)?;
            scene.draw(&mut gpu, &p, &s, &mut woods, &mut stones)?;
            gpu.end_frame(&mut fb)?;
        }
        if film(args, &mut scene, &mut gpu, &mut s, &p, &mut woods, &mut stones, &mut fb)? {
            return Ok(());
        }
        return keep(&arg(args, "--picture").unwrap_or("planet.png".to_string()), &fb);
    }
    let all = arg(args, "--pictures");
    let who = arg(args, "--who");
    let name = arg(args, "--view").unwrap_or("orbit".to_string());
    let names: Vec<&str> = name.split(',').collect();
    if let Some(way) = arg(args, "--strip") {
        scene.places = places::strip(&way, &scene.planet, &scene.sky, &scene.skies, scene.time)?;
    }
    let chosen = arg(args, "--view").is_some() || all.is_none();
    let mut found = false;
    for k in 0..scene.places.len() {
        let place = scene.places[k];
        if chosen && !names.contains(&place.name) {
            continue;
        }
        found = true;
        if let Some(s) = arg(args, "--sun") {
            scene.places[k].sun = places::sun(&s, &scene.places[k])?;
        }
        scene.go(k);
        scene.put(who.as_deref())?;
        let t = Instant::now();
        let before = s.made();
        settle(&scene, &mut gpu, &mut s)?;
        let took = t.elapsed().as_millis();
        if watched(args, &mut scene, &mut gpu, &mut s, &p, &mut woods, &mut stones, &mut fb)? {
            return Ok(());
        }
        for _ in 0..2 {
            s.step(&mut gpu, &scene, 0.0)?;
            scene.draw(&mut gpu, &p, &s, &mut woods, &mut stones)?;
            gpu.end_frame(&mut fb)?;
        }
        if film(args, &mut scene, &mut gpu, &mut s, &p, &mut woods, &mut stones, &mut fb)? {
            return Ok(());
        }
        let out = match &all {
            Some(dir) => format!("{}/{}.png", dir, if arg(args, "--strip").is_some() { format!("{}-{:02}", place.name, k) } else { place.name.replace(' ', "-") }),
            None => arg(args, "--picture").unwrap_or("planet.png".to_string()),
        };
        keep(&out, &fb)?;
        println!("{}: {} squares made in {} ms, {} drawn, {} triangles, drawn in {:.1} ms; {}", place.name, s.made() - before, took, s.near(&scene).draws.len(), gpu.stats.triangles, gpu.stats.wait_us as f64 / 1000.0, out);
    }
    if !found {
        return Err(format!("no view {}; there are: {}", name, scene.places.iter().map(|p| p.name).collect::<Vec<_>>().join(", ")));
    }
    Ok(())
}

// The ship by numbers, at 60 steps a second: from every place ahead at full speed for a minute, then hands off until it stands.
fn flights(p: &Planet, sky: &Heavens) -> Result<(), String> {
    let still = Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false };
    let mut nearest = f64::MAX;
    let mut slowest = 0.0f64;
    for place in places::find(p).iter() {
        let mut ship = Ship::new(place.at, place.ahead);
        for i in 0..3600 {
            ship.step(p, sky, &Stick { ahead: 1.0, fast: true, ..still }, 1.0 / 60.0);
            if i > 120 && place.name != "landed" {
                nearest = nearest.min(ship.over);
            }
            let q = ship.turned;
            if !(ship.at.length() > RADIUS && (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w - 1.0).abs() < 0.01) {
                return Err(format!("from {}: the ship was lost after {} steps", place.name, i));
            }
        }
        // stop, straight down, then let go of everything
        for _ in 0..480 {
            ship.step(p, sky, &still, 1.0 / 60.0);
        }
        let mut t = 0.0;
        while ship.over > 12.0 && t < 300.0 {
            ship.step(p, sky, &Stick { rise: -1.0, ..still }, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let let_go = t;
        while (ship.over > ship::LEGS + 0.1 || ship.way.length() > 0.5) && t < 360.0 {
            ship.step(p, sky, &still, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        if t >= 360.0 {
            return Err(format!("from {}: the ship does not come to stand ({:.1} m over the ground, {:.1} m/s)", place.name, ship.over, ship.way.length()));
        }
        slowest = slowest.max(t - let_go);
    }
    // from above the planet straight to the giant and into it
    let place = places::above(sky)[0];
    let mut ship = Ship::new(place.at, sky.giant - place.at);
    let (mut t, mut longest) = (0.0f64, 0.0f64);
    while ship.over > -4000.0 || sky.at(p, ship.at).near != Near::Giant {
        ship.step(p, sky, &Stick { ahead: 1.0, fast: true, ..still }, 1.0 / 60.0);
        t += 1.0 / 60.0;
        longest = longest.max(ship.way.length());
        if t > 200.0 || !ship.at.length().is_finite() {
            return Err(format!("the ship does not get into the giant ({:.0} m from its clouds after {:.0} s)", ship.over, t));
        }
    }
    println!("to the giant and 4 km deep into it in {:.0} s, at up to {:.1} km/s", t, longest / 1000.0);
    for _ in 0..1800 {
        ship.step(p, sky, &Stick { ahead: 1.0, fast: true, ..still }, 1.0 / 60.0);
    }
    if (ship.at - sky.giant).length() < GIANT - 9100.0 && sky.at(p, ship.at).near == Near::Giant {
        return Err("the ship fell through the giant".to_string());
    }
    // from beside the second moon into its ground at full speed, once along it, and down on its legs
    let place = places::above(sky).into_iter().find(|p| p.name == "second moon").ok_or("no view of the second moon".to_string())?;
    let mut ship = Ship::new(place.at, sky.moon - place.at);
    let mut low = f64::MAX;
    for i in 0..3600 {
        // (at first straight at it, then along the ground, the nose a little down)
        let nose = if i > 600 { ((-0.10 - ship.ahead().dot((ship.at - sky.moon).unit())) * 2.0).max(-1.0).min(1.0) } else { 0.0 };
        ship.step(p, sky, &Stick { ahead: 1.0, fast: true, nose: nose, ..still }, 1.0 / 60.0);
        let off = ship.at - sky.moon;
        low = low.min(off.length() - MOON - sky.rock.height(off.unit()));
    }
    // (a hump may come up between its legs, footing)
    if low < ship::LEGS - 0.75 || low > 200.0 {
        return Err(format!("flown at the second moon the ship came to {:.1} m over its ground", low));
    }
    let mut t = 0.0;
    while (ship.over > ship::LEGS + 0.1 || ship.way.length() > 0.5) && t < 120.0 {
        ship.step(p, sky, &Stick { rise: if ship.over > 12.0 { -1.0 } else { 0.0 }, ..still }, 1.0 / 60.0);
        t += 1.0 / 60.0;
    }
    if t >= 120.0 || sky.at(p, ship.at).near != Near::Moon {
        return Err(format!("the ship does not come to stand on the second moon ({:.1} m over it, {:.1} m/s)", ship.over, ship.way.length()));
    }
    rolls(p, sky)?;
    println!("the second moon: at full speed never nearer to its ground than {:.1} m, and down on its legs in {:.0} s", low, t);
    println!("flown from every place at full speed: never nearer to the ground than {:.1} m; let go of at 12 m it stands after {:.0} s at most", nearest, slowest);
    Ok(())
}

// Rolled: to the right its right wing goes down, all the way round if one likes; let go over the ground it comes level, in space it stays as it is, and on its legs it
// does not roll at all.
fn rolls(p: &Planet, sky: &Heavens) -> Result<(), String> {
    let still = Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false };
    let right = Stick { roll: 1.0, ..still };
    let dt = 1.0 / 60.0;
    // how high the right wing and the mast point, along `up`
    let wing = |s: &Ship, up: D3| D3::of(s.turned.rotate(Vec3::new(1.0, 0.0, 0.0))).dot(up);
    let mast = |s: &Ship, up: D3| D3::of(s.turned.rotate(Vec3::new(0.0, 1.0, 0.0))).dot(up);
    let place = places::find(p)[0];
    let up = place.at.unit();
    let (e, _) = up.ground();
    let mut ship = Ship::new(up * (RADIUS + p.floor(up).max(0.0) + 400.0), e);
    for _ in 0..30 {
        ship.step(p, sky, &right, dt);
    }
    if wing(&ship, ship.at.unit()) > -0.4 {
        return Err("rolled to the right the ship's right wing is not down".to_string());
    }
    let mut over = false;
    for _ in 0..180 {
        ship.step(p, sky, &Stick { ahead: 1.0, nose: 0.3, ..right }, dt);
        over = over || mast(&ship, ship.at.unit()) < -0.8;
    }
    if !over {
        return Err("the ship does not roll over onto its back".to_string());
    }
    for _ in 0..420 {
        ship.step(p, sky, &still, dt);
    }
    if mast(&ship, ship.at.unit()) < 0.995 {
        return Err("let go, the ship does not come level".to_string());
    }
    let place = places::above(sky)[0];
    let mut ship = Ship::new(place.at, sky.giant - place.at);
    for _ in 0..45 {
        ship.step(p, sky, &right, dt);
    }
    for _ in 0..60 {
        ship.step(p, sky, &still, dt);
    }
    let m = D3::of(ship.turned.rotate(Vec3::new(0.0, 1.0, 0.0)));
    for _ in 0..300 {
        ship.step(p, sky, &still, dt);
    }
    if D3::of(ship.turned.rotate(Vec3::new(0.0, 1.0, 0.0))).dot(m) < 0.999 {
        return Err("in space the ship does not stay as it was rolled".to_string());
    }
    let place = places::find(p).into_iter().find(|p| p.name == "landed").ok_or("no place to stand".to_string())?;
    let mut ship = Ship::new(place.at, place.ahead);
    ship.stand(p, sky);
    for _ in 0..60 {
        ship.step(p, sky, &still, dt);
    }
    let m = D3::of(ship.turned.rotate(Vec3::new(0.0, 1.0, 0.0)));
    for _ in 0..60 {
        ship.step(p, sky, &right, dt);
    }
    if !ship.standing || D3::of(ship.turned.rotate(Vec3::new(0.0, 1.0, 0.0))).dot(m) < 0.9999 {
        return Err("the ship rolls on its legs".to_string());
    }
    println!("rolled: the right wing down, over onto its back, level again once let go; as it is in space; not on its legs");
    Ok(())
}

// Out of the chair, down the ramp, away from the ship, round it and back into the chair: where the ship stands on the planet and on the second moon.
// Nobody walks up a waterfall, and who goes over its edge falls.
fn cliffs(seed: u32) -> Result<(), String> {
    let mut s = Scene::new(seed);
    let none = Steps { ahead: 1.0, right: 0.0, fast: false, jump: false, crouch: false, turn: 0.0, nose: 0.0 };
    let all = match s.planet.waters { Some(w) => w.sights(false), None => return Ok(()) };
    let (mut up, mut fell, mut tried) = (0, 0, 0);
    for (d, f, _, drop) in all.into_iter().filter(|a| a.3 > 4.0).step_by(40) {
        tried += 1;
        for down in [false, true] {
            let from = (d + f * (if down { -2.5 } else { 7.0 } / RADIUS)).unit();
            let way = if down { f } else { -f };
            let at = from * (RADIUS + s.planet.site(from).height);
            s.person.put_back(&s.planet, &s.sky, at, ship::facing(way - from * way.dot(from), from), 0.0, 0.0);
            let (mut was, mut hop, first) = (s.person.at.length(), 0.0f64, s.person.at.length());
            for _ in 0..240 {
                s.person.step(&s.planet, &s.sky, &s.waves, &s.ship, &none, 1.0 / 60.0);
                let now = s.person.at.length() + s.person.hop;
                if now - was > 1.5 || was - now > 0.9 {
                    return Err(format!("by a waterfall of {:.1} m one is {:.1} m higher from one step to the next", drop, now - was));
                }
                was = now;
                hop = hop.max(s.person.hop);
            }
            if !down && was - first > drop * 0.8 + 1.0 {
                up += 1;
            }
            if down && hop > drop * 0.4 {
                fell += 1;
            }
        }
    }
    println!("at {} waterfalls: up {} of them somebody gets on foot, down {} they fall", tried, up, fell);
    if up * 10 > tried || fell * 10 < tried * 7 { Err("waterfalls are no cliffs".to_string()) } else { Ok(()) }
}

fn walks(seed: u32) -> Result<(), String> {
    let mut s = Scene::new(seed);
    let still = Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false };
    let none = Steps { ahead: 0.0, right: 0.0, fast: false, jump: false, crouch: false, turn: 0.0, nose: 0.0 };
    let dt = 1.0 / 60.0;
    for name in ["landed", "on the second moon"] {
        let bad = |what: &str| Err(format!("{}: {}", name, what));
        let k = s.places.iter().position(|p| p.name == name).ok_or(format!("no place {}", name))?;
        s.go(k);
        for _ in 0..120 {
            s.step(&still, &none, dt);
        }
        if !s.ship.standing {
            return bad("the ship does not stand");
        }
        let stood = s.ship.at;
        s.use_it();
        // walks towards a place told from the ship's pads, as a person at the keys would
        let to = |s: &mut Scene, x: f32, z: f32, steps: usize| -> bool {
            for _ in 0..steps {
                let l = s.person.from_ship(&s.ship);
                let (dx, dz) = (x - l.x, z - l.z);
                if (dx * dx + dz * dz).sqrt() < 0.35 {
                    return true;
                }
                let turn = s.person.pilot.yaw - math::atan2(-dx, -dz);
                s.step(&still, &Steps { ahead: 1.0, turn: turn, ..none }, 1.0 / 60.0);
            }
            false
        };
        if !to(&mut s, 0.0, 5.3, 900) {
            return bad("no way from the chair to the ramp");
        }
        if s.person.at_hand(&s.ship) != Action::ToggleRamp {
            return bad("the ramp is not at hand beside it");
        }
        s.use_it();
        for _ in 0..90 {
            s.step(&still, &none, dt);
        }
        if !to(&mut s, 0.0, 12.0, 900) || s.person.aboard() {
            return bad("one does not get out");
        }
        // how far the ramp's end is over the ground
        let (middle, globe) = s.sky.ground(&s.planet, s.sky.at(&s.planet, s.ship.at).near).ok_or("no ground".to_string())?;
        let end = s.ship.pads() + D3::of(s.ship.turned.rotate(Vec3::new(0.0, 0.0, interior::RAMP_Z1))) - middle;
        let gap = end.length() - globe.radius() - globe.floor(end.unit());
        // round the ship: nobody walks through it
        for (x, z) in [(11.0, 12.0), (11.0, -14.0), (-11.0, -14.0), (-11.0, 12.0)] {
            if !to(&mut s, x, z, 1500) {
                return bad("one does not get round the ship");
            }
        }
        if to(&mut s, 0.0, -2.0, 1500) {
            return bad("one walks through the hull");
        }
        let l = s.person.from_ship(&s.ship);
        if l.x.abs() < 1.9 && l.z > -9.0 && l.z < 6.0 {
            return bad("one stands in the hull");
        }
        // a jump
        s.step(&still, &Steps { jump: true, ..none }, dt);
        let (mut high, mut long) = (0.0f64, 0);
        while s.person.hop > 0.0 && long < 1200 {
            s.step(&still, &none, dt);
            high = high.max(s.person.hop);
            long += 1;
        }
        if !to(&mut s, -11.0, 12.0, 1500) || !to(&mut s, 0.0, 12.0, 900) || !to(&mut s, 0.0, 5.3, 900) || !s.person.aboard() {
            return bad("one does not get back in");
        }
        if !to(&mut s, 0.0, -4.7, 900) || s.person.at_hand(&s.ship) != Action::SitPilot {
            return bad("no way back to the chair");
        }
        s.use_it();
        if !s.person.flies() || (s.ship.at - stood).length() > 0.05 {
            return bad("the ship has moved, or the chair is taken");
        }
        // away: the ramp closes first; then up from the chair in flight
        for _ in 0..240 {
            s.step(&Stick { rise: 1.0, ..still }, &none, dt);
        }
        if s.ship.standing || s.ship.ramp > 0.01 {
            return bad("the ship does not leave with its ramp up");
        }
        s.use_it();
        if !to(&mut s, 0.0, 1.2, 900) || !s.person.aboard() || s.ship.ramp > 0.01 {
            return bad("one cannot walk about in flight");
        }
        println!("{}: out by the ramp, whose end is {:.2} m over the ground, round the ship, a jump of {:.1} m that takes {:.1} s, back in, and up from the chair in flight", name, gap, high, long as f64 * dt);
    }
    Ok(())
}

fn check(seeds: u32) -> Result<(), String> {
    let t = Instant::now();
    let p = Planet::new(1);
    println!("the rivers and lakes of a planet are found in {} ms", t.elapsed().as_millis());
    for seed in 1..seeds + 1 {
        let planet = Planet::new(seed);
        planet.check()?;
        if let Some(w) = planet.waters {
            let (all, lost) = w.arrive(&planet);
            println!("{} of the {} parts of its rivers end on dry land or at a step", lost, all);
            if lost * 100 > all {
                return Err("rivers do not arrive".to_string());
            }
            let (seen, bad) = w.spills(&planet, 400);
            println!("{} of {} places where a lake lies by a waterfall hang in the air", bad.len(), seen);
            if bad.len() * 200 > seen {
                return Err("lakes hang in the air".to_string());
            }
        }
        clouds::Clouds::new(seed).check(&Planet::new(seed))?;
    }
    let t = Instant::now();
    let mut n = 0;
    for x in 0..6 {
        for y in 0..6 {
            patch::build(&Globe::Planet(p), patch::Key { face: 0, level: 6, x: 10 * x, y: 10 * y });
            n += 1;
        }
    }
    if let Some(w) = p.waters {
        println!("{} lakes above the sea, {:.0} km of rivers with {} waterfalls", w.lakes, w.rivers / 1000.0, w.falls());
    }
    // what lies in the desert above the sea is to be dry, but for rivers that come through
    let (mut sand, mut wet) = (0, 0);
    for i in 0..200000 {
        let s = p.site(Planet::spread(i, 200000));
        if s.dry > 0.6 && (s.height > 3.0 || s.over > 3.0) {
            sand += 1;
            if s.over < 0.0 {
                wet += 1;
            }
        }
    }
    println!("{:.2} % of the desert above the sea is under water", wet as f64 * 100.0 / sand.max(1) as f64);
    if wet * 50 > sand {
        return Err("the desert is flooded".to_string());
    }
    println!("a square takes {:.1} ms on one thread", t.elapsed().as_micros() as f64 / 1000.0 / n as f64);
    // where squares meet they must agree to the bit of a corner: of one face, and of two
    let a = patch::direction(0, 1.0, 0.3);
    let b = patch::direction(5, -1.0, 0.3);
    if (a - b).length() > 1.0e-12 || (p.height(a) - p.height(b)).abs() > 1.0e-6 {
        return Err("two faces of the planet do not meet".to_string());
    }
    flights(&p, &Heavens::new(places::giant(p.seed, &places::find(&p))))?;
    cliffs(1)?;
    walks(1)?;
    println!("ok");
    Ok(())
}

fn hud(gpu: &mut Gpu, scene: &Scene, s: &Streamer, keys: bool, rate: bool, fps: f64) {
    let (w, h) = (gpu.width(), gpu.height());
    let k = (h / 420).max(1);
    let mut line = |x: i32, y: i32, text: &str| {
        let wide = gpu.hud_words_width(k, text);
        gpu.hud_panel(x, y, wide + 8 * k, 11 * k, Color::WHITE, 0.78);
        gpu.hud_words(x + 4 * k, y + 2 * k, k, Color::BLACK, 1.0, text);
    };
    let over = scene.ship.over - ship::LEGS;
    let metres = |v: f64| if v.abs() >= 10000.0 { format!("{:.0} km", v / 1000.0) } else { format!("{:.0} m", v) };
    let near = scene.sky.at(&scene.planet, scene.ship.at).near;
    let what = if near != Near::Planet { scene.land().to_string() } else if over > 9000.0 { "space".to_string() } else { format!("{}   {}", scene.land(), scene.skies.word()) };
    line(6 * k, h - 17 * k, &format!("{}{}   {}/s   {}", metres(over), if near != Near::Giant { " up" } else { "" }, metres(scene.ship.way.length()), what));
    if scene.levels {
        line(6 * k, h - 30 * k, &format!("{} squares drawn, {} kept, {} made so far, finest level {}, {} triangles", s.draws.len(), s.meshes, s.made, s.level, gpu_triangles(s)));
    }
    if keys {
        let lines = ["W S  ahead, back     A D or mouse  turn     Q E  roll     Space Ctrl  up, down     Shift  fast", "F  get up, sit down, the ramp     1-9  places     R  a river     B  wheat     G  the gas giant, its clouds, the second moon     T  it flies by itself", "C  camera     V  the next weather     O  the sun goes on     F2  frames a second, streaming     Ctrl or X  crouch, on foot     F8  say what is wrong     Tab  hide this"];
        for (i, l) in lines.iter().enumerate() {
            line(6 * k, (6 + 13 * i as i32) * k, l);
        }
    }
    if rate {
        let told = format!("{:.0} FPS   {:.1} ms", fps, 1000.0 / fps.max(0.1));
        let wide = gpu.hud_words_width(k, &told) + 8 * k;
        gpu.hud_panel(w - wide - 6 * k, h - 17 * k, wide, 11 * k, Color::WHITE, 0.78);
        gpu.hud_words(w - wide - 2 * k, h - 15 * k, k, Color::BLACK, 1.0, &told);
    }
    let offer = scene.offered();
    if !offer.is_empty() {
        let wide = gpu.hud_words_width(k, offer) + 8 * k;
        gpu.hud_panel((w - wide) / 2, h - 60 * k, wide, 11 * k, Color::WHITE, 0.78);
        gpu.hud_words((w - wide) / 2 + 4 * k, h - 58 * k, k, Color::BLACK, 1.0, offer);
    }
}

fn gpu_triangles(s: &Streamer) -> usize {
    s.draws.len() * patch::QUADS * patch::QUADS * 2
}

fn play(args: &[String], seed: u32, levels: bool) -> Result<(), String> {
    let hidden = number(args, "--hidden", 0);
    let (w, h) = size(args, 1600, 900);
    let mut window = if hidden > 0 { Window::open_unmapped("Tiny planet", w, h)? } else { Window::open("Tiny planet", w, h)? };
    let target = WindowTarget { connection: window.connection(), window: window.id() as usize };
    let mut gpu = Gpu::new_windowed_with(w, h, &target, hidden == 0, true, options())?;
    let mut scene = Scene::new(seed);
    let p = painters(&mut gpu, &scene.skies, &scene.vessel)?;
    let mut woods = Woods::new(&mut gpu)?;
    let mut stones = Rocks::new(&mut gpu)?;
    scene.levels = levels;
    let mut s = Lands::new(&scene);
    let mut rate = levels; // the frames a second are shown
    let (mut last, mut held, mut keys_shown) = (Instant::now(), 0u64, true);
    let (mut auto, mut since, mut goes_on) = (hidden > 0, 0.0f64, false);
    let (mut mx, mut my) = (0.0f64, 0.0f64);
    let mut fps = 60.0f64;
    let mut times: Vec<f64> = Vec::new();
    let mut frame = 0u32;
    let mut turn_of_g = 0usize;
    scene.skies.hold(wanted_weather(args)?);
    if hidden > 0 {
        let from = arg(args, "--from").unwrap_or("forest".to_string());
        scene.go(scene.places.iter().position(|p| p.name == from).ok_or(format!("no place {}", from))?);
        scene.put(arg(args, "--who").as_deref())?;
    }
    let mut fb = Framebuffer::new(gpu.width(), gpu.height());
    let last_one = arg(args, "--picture").filter(|_| hidden > 0);
    let back = args.iter().any(|a| a == "--back");
    let mut reports = Reports::new(args, hidden > 0);
    if let Some((told, _)) = report::place(args)? {
        scene.back_to(&told)?;
        auto = false;
    }
    let start = Instant::now();
    loop {
        window.poll()?;
        if window.take_fullscreen_toggle() {
            let on = !window.fullscreen();
            window.set_fullscreen(on)?;
        }
        if window.take_resized() {
            let (w, h) = window.size();
            gpu.note_window_size(w, h);
        }
        let keys = window.keys();
        let new = keys & !held;
        held = keys;
        if window.closed() || (hidden > 0 && frame >= hidden) {
            break;
        }
        if new & KEY_ESCAPE != 0 {
            if window.captured() {
                window.set_capture(false);
            } else {
                break;
            }
        }
        if window.buttons() & BUTTON_LEFT != 0 && !window.captured() && window.can_capture() {
            window.set_capture(true);
        }
        gpu.sync_window()?;
        let took = last.elapsed().as_secs_f64();
        last = Instant::now();
        let dt = took.max(0.0005).min(0.05);
        fps = mix(fps, 1.0 / took.max(0.0001), 0.05);
        frame += 1;
        let hit = |k: u64| new & k != 0;
        let on = |k: u64| if keys & k != 0 { 1.0 } else { 0.0 };
        for (i, k) in [KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9, KEY_R].iter().enumerate() {
            if hit(*k) && i < scene.places.len() {
                scene.go(i);
                auto = false;
            }
        }
        if hit(KEY_G) {
            // each time the next of those that are not on the planet
            let all: Vec<usize> = (0..scene.places.len()).filter(|i| scene.places[*i].away).collect();
            let i = all[turn_of_g % all.len()];
            turn_of_g += 1;
            scene.go(i);
            auto = false;
        }
        if hit(KEY_B) {
            if let Some(i) = scene.places.iter().position(|p| p.name == "wheat") {
                scene.go(i);
                auto = false;
            }
        }
        if hit(KEY_F) {
            scene.use_it();
        }
        if hit(KEY_V) {
            scene.skies.hold_next();
        }
        if hit(KEY_T) && scene.person.aboard() {
            auto = !auto;
            since = 0.0;
        }
        if hit(KEY_F2) {
            // nothing, how fast it is, and that with what is being streamed
            (rate, scene.levels) = match (rate, scene.levels) { (false, false) => (true, false), (true, false) => (true, true), _ => (false, false) };
        }
        if hit(KEY_C) {
            if scene.person.flies() {
                scene.boom = (scene.boom + 1) % BOOMS.len();
            } else if scene.person.aboard() {
                scene.person.eyes_in = !scene.person.eyes_in;
            } else {
                scene.person.eyes_out = !scene.person.eyes_out;
            }
        }
        if hit(KEY_O) {
            goes_on = !goes_on;
        }
        if hit(KEY_TAB) {
            keys_shown = !keys_shown;
        }
        let typed = window.take_typed();
        if let Some(r) = reports.as_mut() {
            r.frame(took * 1000.0);
            if typed.contains(fangvk::typing::REPORT) || (r.speaks() && frame == hidden / 2) {
                let shown = keys_shown && scene.time < 40.0;
                r.ask(&mut window, &mut gpu, &mut scene, &p, &s, &mut woods, &mut stones, &|gpu, scene| hud(gpu, scene, s.near(scene), shown, rate, fps))?;
                last = Instant::now();
                held = u64::MAX; // (what is down still is not hit)
                continue;
            }
        }
        // the mouse pushes the nose, and what it pushed runs out
        let (dx, dy, _) = window.take_mouse();
        let mut steps = Steps { ahead: 0.0, right: 0.0, fast: false, jump: false, crouch: false, turn: 0.0, nose: 0.0 };
        let flies = scene.person.flies();
        if window.captured() && !flies {
            steps.turn = dx as f32 * 0.0024;
            steps.nose = -dy as f32 * 0.0024;
        } else if window.captured() {
            mx += dx as f64 * 0.012;
            my += dy as f64 * 0.012;
        }
        let run = (12.0 * dt).min(1.0);
        if !flies {
            (mx, my) = (0.0, 0.0);
            steps.ahead = (on(KEY_UP) - on(KEY_DOWN)) as f32;
            steps.right = (on(KEY_RIGHT) - on(KEY_LEFT)) as f32;
            steps.fast = keys & KEY_THRUST != 0;
            steps.jump = keys & KEY_FIRE != 0;
            steps.crouch = keys & (KEY_CTRL | KEY_BRAKE) != 0; // Ctrl or X
            if hidden > 0 {
                // tried out: a walk in a wide bow, with a jump now and then
                steps = Steps { ahead: 1.0, right: 0.0, fast: frame % 400 > 200, jump: frame % 180 == 0, crouch: false, turn: 0.004, nose: 0.0 };
                if back && frame + 50 > hidden {
                    // and at the end a look at the way they came
                    steps = Steps { ahead: 0.0, right: 0.0, fast: false, jump: false, crouch: false, turn: if frame + 10 > hidden { 0.0 } else { PI / 40.0 }, nose: if frame + 10 > hidden { 0.0 } else { -0.007 } };
                }
            }
            auto = auto && scene.person.aboard();
        }
        let stick = if auto && (!flies || keys & (KEY_UP | KEY_DOWN | KEY_LEFT | KEY_RIGHT | KEY_Q | KEY_E) == 0) {
            since += dt;
            if scene.sky.at(&scene.planet, scene.ship.at).near == Near::Planet { pilot(&scene.ship, since) } else { Stick { ahead: 1.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false } }
        } else if !flies {
            // nobody at the stick: it hovers, and close to the ground it sets itself down
            Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false }
        } else {
            auto = false;
            Stick {
                ahead: on(KEY_UP) - on(KEY_DOWN),
                turn: (on(KEY_RIGHT) - on(KEY_LEFT) + mx * run / dt * 0.25).max(-2.5).min(2.5),
                nose: (-my * run / dt * 0.25).max(-2.5).min(2.5),
                rise: on(KEY_FIRE) - on(KEY_CTRL),
                roll: on(KEY_E) - on(KEY_Q),
                fast: keys & KEY_THRUST != 0,
            }
        };
        mx *= 1.0 - run;
        my *= 1.0 - run;
        scene.time += dt;
        if goes_on {
            // a day in four minutes
            let (c, z) = (math::cos((dt * 0.0262) as f32) as f64, math::sin((dt * 0.0262) as f32) as f64);
            let v = scene.sun;
            scene.sun = D3::new(v.x * c - v.z * z, v.y, v.x * z + v.z * c).unit();
        }
        scene.step(&stick, &steps, dt);
        scene.follow(dt);
        scene.weather(dt);
        s.step(&mut gpu, &scene, dt as f32)?;
        scene.draw(&mut gpu, &p, &s, &mut woods, &mut stones)?;
        hud(&mut gpu, &scene, s.near(&scene), keys_shown && scene.time < 40.0, rate, fps);
        if let Some(r) = &reports {
            r.draw_note(&mut gpu);
        }
        let kept = last_one.is_some() && frame == hidden - 1;
        gpu.end_frame_present(if kept { Some(&mut fb) } else { None })?;
        if hidden > 0 {
            // what the frame took, and then the rest of a sixtieth of a second: the threads have as long as when somebody looks on
            let work = last.elapsed();
            times.push(work.as_secs_f64() * 1000.0);
            std::thread::sleep(std::time::Duration::from_micros(16600).saturating_sub(work));
        }
    }
    if let Some(path) = last_one {
        keep(&path, &fb)?;
    }
    if hidden > 0 && times.len() > 20 {
        times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let q = |p: f64| times[((times.len() - 1) as f64 * p) as usize];
        let s = s.near(&scene);
        println!("finest level {} at the end, {:.0} m up\n{} frames in {:.1} s at {} x {}: half took under {:.1} ms, 99 of 100 under {:.1}, the longest {:.1}; {} squares made, {} kept", s.level, scene.ship.over, times.len(), start.elapsed().as_secs_f64(), gpu.width(), gpu.height(), q(0.5), q(0.99), q(1.0), s.made, s.meshes);
    }
    Ok(())
}

fn arg(args: &[String], name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).cloned()
}

fn number(args: &[String], name: &str, or: u32) -> u32 {
    arg(args, name).and_then(|s| s.parse().ok()).unwrap_or(or)
}

fn size(args: &[String], w: i32, h: i32) -> (i32, i32) {
    let i = match args.iter().position(|a| a == "--size") {
        Some(i) => i,
        None => return (w, h),
    };
    let one = |k: usize, or: i32| args.get(i + k).and_then(|s| s.parse::<i32>().ok()).unwrap_or(or).max(64).min(7680);
    (one(1, w), one(2, h))
}

const HELP: &str = "planet [--seed N]                      fly there, in a window
planet --view NAME --picture OUT.png    a picture without a window (--size W H, --seed N, --alone: no ship, --weather storm, --sun HIGH,ROUND)
planet --pictures DIR                   one of every place
planet --view NAME --film DIR           a clip, a picture each thirtieth of a second (--frames N, --drift METRES, --turns RADIANS)
planet --hidden FRAMES --from orbit     the window's program without showing it, and how long its frames took
planet --check 3                        its own checks, on so many planets
What it prints is seen only in a build made with CONSOLE=1. README.md has the keys and the rest.";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |n: &str| args.iter().any(|a| a == n);
    if has("--help") || has("-h") {
        println!("{}", HELP);
        return;
    }
    let told = report::place(&args);
    let seed = match &told {
        Ok(Some((_, seed))) => *seed,
        _ => number(&args, "--seed", 1),
    };
    let r = if let Err(e) = told {
        Err(e)
    } else if has("--walk") {
        walkfilm::walk(&args, seed)
    } else if has("--check") {
        check(number(&args, "--check", 3))
    } else if (has("--picture") || has("--pictures") || has("--film")) && !has("--hidden") {
        pictures(&args, seed, has("--levels"))
    } else {
        play(&args, seed, has("--levels"))
    };
    if let Err(e) = r {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }
}
