//! The player among the seasons.

use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec2, Vec3, vec3, vec4};
use serde::Deserialize;
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, Live, MotionSource, MouseButton, PadButton,
        Tick,
    },
    graph::{NodeId, Value},
    physics::{Capsule, ColliderId, Shape, World as Solid},
    render::{Camera, Instance, Lamp, Mesh, Scene, Window},
};

use crate::{
    flow::Flow,
    land::Land,
    look::{FOLDS, GROUND, LAMP, Look, MOTES, PLAYER, SEA, SEED, Shapes, Thing},
    web::{self, News, line},
    world::{TICK, World, noise},
};

const BODY: Capsule = Capsule {
    radius: 0.3,
    height: 1.5,
};
/// Falling this low brings you out of the sky.
const ABYSS: f32 = -22.0;
const SKY: f32 = 34.0;
/// How far around the player the ground is solid.
const SOLID: f32 = 9.0;
/// How far you sink into the mirror before it lets go of you.
const DEEP: f32 = 1.6;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    walk_speed: f32,
    grip: f32,
    air_grip: f32,
    jump_speed: f32,
    gravity: [f32; 4],
    reach: f32,
    hurry: f32,
    sinking: f32,
    camera_distance: f32,
}

/// What the player stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Footing {
    Air,
    Ground,
    Mirror,
    Clod(NodeId),
}

struct Clod {
    collider: ColliderId,
    plant: NodeId,
    top: Vec3,
    risen: f32,
    /// How high it is this tick.
    now: f32,
}

pub struct Seasons {
    pub tuning: Live<Tuning>,
    flow: Flow,
    shapes: Shapes,
    scene: Scene,
    /// Waits for the other threads, so that scripts always play out the same.
    patient: bool,

    look: Look,
    /// How far each floating plant rose in the last tick of the world.
    risen: Vec<f32>,
    /// Time since the last tick of the world, in ticks.
    progress: f32,
    waiting: bool,
    sea: [f32; 2],
    future: bool,
    /// How much the mirror is stirred, while what it shows is being worked out.
    stir: f32,

    solid: Solid,
    clods: Vec<Clod>,
    sea_collider: Option<ColliderId>,

    feet: [Vec3; 2],
    velocity: Vec3,
    footing: Footing,
    sunk: f32,
    yaw: f32,
    pitch: f32,
    seconds: f32,
    /// Whether the graph has been asked for. It comes with the next tick.
    graph: bool,
    news: News,
}

impl Seasons {
    pub fn new(world: World, year: f64, tuning: Live<Tuning>, patient: bool) -> Self {
        let mut scene = Scene::default();
        let shapes = Shapes::new(&mut scene);
        let mut beyond = Scene::default();
        Shapes::new(&mut beyond);
        let look = Look::new(&world, &shapes, false);
        let start = world.graph.outgoing(world.walker).next();
        let start = start.map_or(Vec3::ZERO, |e| look.land.cell(world.graph.target(e)).middle);
        let flow = Flow::new(world, shapes, year);
        flow.tick(None);
        scene.beyond = Some(Box::new(beyond));
        let mut game = Self {
            tuning,
            flow,
            shapes,
            scene,
            patient,
            risen: vec![0.0; look.floating.len()],
            progress: 0.0,
            waiting: true,
            sea: [look.sea.unwrap_or(ABYSS); 2],
            future: false,
            stir: 1.0,
            solid: Solid::default(),
            clods: Vec::new(),
            sea_collider: None,
            feet: [start + Vec3::Y * 0.1; 2],
            velocity: Vec3::ZERO,
            footing: Footing::Air,
            sunk: 0.0,
            yaw: 0.4,
            pitch: 0.32,
            seconds: 0.0,
            graph: false,
            news: News::default(),
            look,
        };
        game.scene
            .set_mesh(shapes.ground, std::mem::take(&mut game.look.ground));
        game.make_solid();
        game
    }

    /// Changes between the world and the graph behind it.
    pub fn toggle_graph(&mut self) {
        self.graph = !self.graph;
        self.flow.show_graph(self.graph);
    }

    /// Puts the player somewhere, looking along an angle.
    pub fn place(&mut self, x: f32, z: f32, yaw: f32) {
        let at = vec3(x, 0.0, z);
        let sea = self.look.sea.unwrap_or(ABYSS);
        let height = self.look.land.height(at).unwrap_or(0.0).max(sea);
        self.feet = [at.with_y(height + 0.05); 2];
        self.velocity = Vec3::ZERO;
        self.yaw = yaw;
        self.make_solid();
    }

    fn feet(&self) -> Vec3 {
        self.feet[1]
    }

    /// Takes in the world as it is after its next tick.
    fn catch_up(&mut self, look: Look) {
        self.risen = look.risen(&self.look);
        if let (Some(before), Some(after)) = (&self.look.web, &look.web) {
            self.news.update(before, after, self.seconds);
        }
        self.sea = [self.sea[1], look.sea.unwrap_or(ABYSS)];
        self.look = look;
        self.scene
            .set_mesh(self.shapes.ground, std::mem::take(&mut self.look.ground));
        // The ground may have come up a little around the player's feet.
        let feet = self.feet();
        if self.footing != Footing::Air
            && let Some(height) = self.look.land.height(feet)
            && feet.y < height
            && feet.y > height - 0.7
        {
            self.feet[1].y = height + 0.002;
        }
        self.make_solid();
    }

    /// Makes what is around the player solid.
    fn make_solid(&mut self) {
        self.solid = Solid::default();
        let feet = self.feet();
        let close = |at: Vec3| (at - feet).with_y(0.0).length() < SOLID;
        let cells = self.look.land.cells.iter().filter(|c| close(c.middle));
        let ground = Land::mesh(cells);
        if !ground.indices.is_empty() {
            self.solid
                .add(&shape(&ground), Vec3::ZERO, Quat::IDENTITY, GROUND, 0);
        }
        self.clods.clear();
        let clod = clod_shape();
        for ((floating, _), &risen) in self.look.floating.iter().zip(&self.risen) {
            if close(floating.top) {
                let collider = self.solid.add(
                    &clod,
                    floating.top - Vec3::Y * risen,
                    Quat::IDENTITY,
                    floating.object,
                    0,
                );
                self.clods.push(Clod {
                    collider,
                    plant: floating.plant,
                    top: floating.top,
                    risen,
                    now: floating.top.y - risen,
                });
            }
        }
        self.sea_collider = self.look.sea.map(|_| {
            self.solid.add(
                &Shape::Cuboid(vec3(60.0, 1.0, 60.0)),
                Vec3::Y * ABYSS,
                Quat::IDENTITY,
                SEA,
                0,
            )
        });
    }

    fn sea_now(&self) -> f32 {
        self.sea[0] + (self.sea[1] - self.sea[0]) * self.progress.min(1.0)
    }

    /// Lets time pass for the world, and moves what moves between its ticks. Says
    /// whether the world was asked for its next one.
    fn flow(&mut self, tick: &Tick) -> bool {
        let mut asked = false;
        let hurry = if tick.input.held("hurry") {
            self.tuning.hurry
        } else {
            1.0
        };
        self.progress += tick.seconds * hurry / TICK as f32;
        if self.progress >= 1.0 {
            if self.waiting
                && let Some(look) = self.flow.present(self.patient)
            {
                self.waiting = false;
                self.progress = (self.progress - 1.0).min(1.0);
                self.catch_up(look);
            }
            if !self.waiting {
                let standing = match self.footing {
                    Footing::Ground => self.look.land.nearest(self.feet()).map(|c| c.plot),
                    _ => None,
                };
                self.flow.tick(standing);
                self.waiting = true;
                asked = true;
            }
        }
        let feet = self.feet();
        let mut carried = 0.0;
        for clod in &mut self.clods {
            let y = clod.top.y - clod.risen * (1.0 - self.progress.min(1.0));
            if self.footing == Footing::Clod(clod.plant) {
                carried = y - clod.now;
            }
            clod.now = y;
            self.solid
                .set_pose(clod.collider, clod.top.with_y(y), Quat::IDENTITY);
        }
        if let Some(sea) = self.sea_collider {
            let top = if self.sunk > DEEP {
                ABYSS * 2.0
            } else {
                self.sea_now() - self.sunk
            };
            // It also lifts whoever it rises around.
            if self.footing == Footing::Mirror || (feet.y < top && feet.y > top - 1.2) {
                carried = top - feet.y;
            }
            self.solid
                .set_pose(sea, vec3(feet.x, top - 0.5, feet.z), Quat::IDENTITY);
        }
        // Being carried is not falling, however fast it goes.
        self.feet[1].y += carried.clamp(-0.5, 0.5);
        asked
    }

    fn walk(&mut self, tick: &Tick) {
        let tuning = &*self.tuning;
        let feet = self.feet();
        let stick = tick.input.axis("move");
        let wanted = Quat::from_rotation_y(self.yaw) * vec3(stick.x, 0.0, -stick.y);
        let grounded = self.footing != Footing::Air;
        let grip = if grounded {
            tuning.grip
        } else {
            tuning.air_grip
        };
        let ease = 1.0 - (-grip * tick.seconds).exp();
        let change = (wanted * tuning.walk_speed - self.velocity) * ease;
        self.velocity += change.with_y(0.0);
        let seasons = self.look.seasons(feet);
        let total: f32 = seasons.iter().sum::<f32>().max(1e-3);
        let gravity = seasons
            .iter()
            .zip(tuning.gravity)
            .map(|(s, g)| s * g)
            .sum::<f32>()
            / total;
        self.velocity.y = (self.velocity.y - gravity * tick.seconds).max(-38.0);
        if grounded && tick.input.pressed("jump") {
            self.velocity.y = tuning.jump_speed;
        }

        // The mirror bears whoever keeps moving.
        let still = self.velocity.with_y(0.0).length() < 1.0;
        self.sunk = match self.footing {
            Footing::Mirror if still => self.sunk + tuning.sinking * tick.seconds,
            Footing::Mirror => (self.sunk - 3.0 * tick.seconds).max(0.0),
            // Once it has let go, it does not bear anyone who is still below it.
            _ if self.sunk > DEEP && feet.y < self.sea_now() => self.sunk,
            _ => (self.sunk - tick.seconds).max(0.0),
        };

        let slide = self.solid.slide(BODY, feet, self.velocity * tick.seconds);
        self.footing = Footing::Air;
        for contact in &slide.contacts {
            if self.velocity.dot(contact.normal) < 0.0 {
                self.velocity = self.velocity.reject_from_normalized(contact.normal);
            }
            if contact.normal.y > 0.6 {
                let clod = self.clods.iter().find(|c| c.collider == contact.collider);
                self.footing = match (contact.object, clod) {
                    (_, Some(clod)) => Footing::Clod(clod.plant),
                    (SEA, _) => Footing::Mirror,
                    _ => Footing::Ground,
                };
            }
        }
        self.feet = [self.feet[1], slide.position];
    }

    /// Goes through folds, and out of the sky after falling out of the world.
    fn travel(&mut self) {
        let [from, to] = self.feet.map(centre);
        for fold in &self.look.folds {
            for end in 0..2 {
                if fold.size > 0.55 && fold.crosses(end, from, to) {
                    let shift = fold.shift(end);
                    self.feet = self.feet.map(|feet| feet + shift);
                    // The ground there is not quite as high.
                    if let Some(height) = self.look.land.height(self.feet[1])
                        && self.feet[1].y < height
                    {
                        self.feet[1].y = height + 0.01;
                    }
                    self.make_solid();
                    return;
                }
            }
        }
        if to.y < ABYSS {
            // Straight above, or above the nearest land if that is nowhere.
            let land = &self.look.land;
            let feet = self.feet();
            let at = if land.height(feet).is_some() {
                feet
            } else {
                let far = |c: &crate::land::Cell| (c.middle - feet).with_y(0.0).length();
                let near = land.cells.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
                near.map_or(Vec3::ZERO, |c| c.middle)
            };
            self.feet = [at.with_y(SKY); 2];
            self.sunk = 0.0;
            self.velocity = vec3(0.0, self.velocity.y.max(-14.0), 0.0);
            self.make_solid();
        }
    }

    /// The nearest of some things, if it is in reach.
    fn near(&self, things: &[Thing], reach: f32) -> Option<Thing> {
        let far = |t: &Thing| (t.at - self.feet()).length();
        things
            .iter()
            .filter(|t| far(t) < reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .copied()
    }

    /// Where something put down now would go, or be planted.
    fn spot(&self) -> Option<(NodeId, Vec3)> {
        if self.footing != Footing::Ground {
            return None;
        }
        let ahead = Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z;
        let cell = self.look.land.nearest(self.feet() + ahead * 0.9)?;
        Some((cell.plot, cell.middle))
    }

    fn act(&mut self, tick: &Tick) {
        let reach = self.tuning.reach;
        if tick.input.pressed("lamp") {
            if self.look.carried_lamp {
                if let Some((plot, _)) = self.spot() {
                    self.change("PutLamp", plot);
                }
            } else if let Some(lamp) = self.near(&self.look.lamps, reach) {
                self.change("TakeLamp", lamp.node);
            }
        }
        if tick.input.pressed("gather") {
            if let Some(seed) = self.near(&self.look.seeds, reach) {
                self.change("TakeSeed", seed.node);
            } else if let Some(bulb) = self.near(&self.look.ripe, reach + 1.0) {
                self.change("Pick", bulb.node);
            }
        }
        if tick.input.pressed("plant")
            && self.look.carried_seeds > 0
            && let Some((plot, _)) = self.spot()
        {
            self.change("PlantSeed", plot);
        }
    }

    fn change(&mut self, rule: &'static str, on: NodeId) {
        self.flow.act(rule, vec![Value::from(on)]);
        // What the mirror shows is no longer what will be.
        self.stir = 1.0;
    }

    /// One line about how things are, for scripts.
    pub fn describe(&self) -> String {
        format!(
            "year {:.2}, at {:.1} on {:?}, carrying {} seeds{}; {} plants of which {} float, folds {:.1?}, mirror at {:.2}",
            self.look.year,
            self.feet(),
            self.footing,
            self.look.carried_seeds,
            if self.look.carried_lamp {
                " and a lamp"
            } else {
                ""
            },
            self.look.planted.len(),
            self.look.floating.len(),
            self.look.folds.iter().map(|f| f.ends).collect::<Vec<_>>(),
            self.look.sea.unwrap_or(ABYSS),
        )
    }

    /// Everything there is to see, apart from what is through windows.
    fn furnish(&mut self, at: Vec3, eye: Vec3) {
        let scene = &mut self.scene;
        scene.instances.clear();
        let behind = 1.0 - self.progress.min(1.0);
        let web = self.look.web.as_ref();
        if let Some(web) = web {
            let fallen: Vec<f32> = self.risen.iter().map(|r| r * behind).collect();
            web.draw(
                &self.shapes,
                &fallen,
                &self.news,
                self.seconds,
                &mut scene.instances,
            );
            // The player's own edge moves along with them.
            if self.footing == Footing::Ground
                && let Some(cell) = self.look.land.nearest(at)
            {
                let ends = [at, cell.middle];
                scene
                    .instances
                    .extend(line(&self.shapes, ends, 0.04, web::PLAYER));
            }
        } else {
            scene.instances.extend(&self.look.instances);
        }
        let floating = self.look.floating.iter().filter(|_| web.is_none());
        for ((_, range), risen) in floating.zip(&self.risen) {
            for instance in &mut scene.instances[range.clone()] {
                instance.transform.w_axis.y -= risen * behind;
            }
        }

        let mut lights = self.look.lights.clone();
        let feet = at - Vec3::Y * (BODY.height * 0.5);
        let mut me = vec![feet];
        // Part of the player is already at the other end of a fold.
        for fold in &self.look.folds {
            for end in 0..2 {
                if fold.size > 0.55 && (at - fold.ends[end]).length() < 2.0 {
                    me.push(feet + fold.shift(end));
                }
            }
        }
        let turn = Quat::from_rotation_y(self.yaw);
        for feet in me {
            scene.instances.push(Instance {
                color: if web.is_some() {
                    web::PLAYER
                } else {
                    vec3(0.10, 0.10, 0.13)
                },
                glow: if web.is_some() { 0.5 } else { 0.0 },
                ..Instance::new(self.shapes.body, Mat4::from_translation(feet), PLAYER)
            });
            scene.instances.push(Instance {
                color: Vec3::splat(0.95),
                glow: 0.4,
                ..Instance::new(
                    self.shapes.ball,
                    Mat4::from_translation(feet + Vec3::Y * 1.22 + turn * Vec3::NEG_Z * 0.17)
                        * Mat4::from_scale(vec3(0.2, 0.2, 0.17)),
                    PLAYER + 100_000,
                )
            });
            scene.instances.push(Instance {
                color: vec3(0.80, 0.10, 0.08),
                glow: 0.25,
                ..Instance::new(
                    self.shapes.ring,
                    Mat4::from_translation(feet + Vec3::Y * 1.02)
                        * Mat4::from_rotation_x(TAU / 4.0)
                        * Mat4::from_scale(vec3(0.28, 0.28, 1.6)),
                    PLAYER + 100_003,
                )
            });
            if self.look.carried_lamp {
                let hand = feet + Vec3::Y * 1.75 + turn * vec3(0.45, 0.0, -0.1);
                lights.push(Lamp {
                    position: hand,
                    reach: 6.5,
                });
                scene.instances.push(Instance {
                    color: LAMP,
                    glow: 1.0,
                    ..Instance::new(
                        self.shapes.ball,
                        Mat4::from_translation(hand) * Mat4::from_scale(Vec3::splat(0.2)),
                        PLAYER + 100_001,
                    )
                });
            }
            for i in 0..self.look.carried_seeds.min(12) {
                let angle = self.seconds * 1.4 + i as f32 / self.look.carried_seeds as f32 * TAU;
                let place = feet + vec3(angle.cos() * 0.6, 0.75, angle.sin() * 0.6);
                scene.instances.push(Instance {
                    color: SEED,
                    glow: 0.7,
                    ..Instance::new(
                        self.shapes.ball,
                        Mat4::from_translation(place) * Mat4::from_scale(Vec3::splat(0.08)),
                        PLAYER + 100_002,
                    )
                });
            }
        }
        lights.sort_by(|a, b| {
            let far = |l: &Lamp| (l.position - at).length();
            far(a).total_cmp(&far(b))
        });
        scene.lamps = lights;
        scene.lamp_color = LAMP;

        self.marks();
        if self.look.web.is_none() {
            self.motes(at);
        }
        self.windows(at, eye);
    }

    /// Rings around whatever a button would do something to.
    fn marks(&mut self) {
        let reach = self.tuning.reach;
        let mut marks = Vec::new();
        if let Some((_, at)) = self.spot()
            && (self.look.carried_lamp || self.look.carried_seeds > 0)
        {
            let color = if self.look.carried_lamp { LAMP } else { SEED };
            marks.push((at, 0.75, color));
        }
        if !self.look.carried_lamp
            && let Some(lamp) = self.near(&self.look.lamps, reach)
        {
            marks.push((lamp.at, 0.45, LAMP));
        }
        if let Some(seed) = self.near(&self.look.seeds, reach) {
            marks.push((seed.at, 0.35, SEED));
        } else if let Some(bulb) = self.near(&self.look.ripe, reach + 1.0) {
            marks.push((bulb.at, 0.6, vec3(1.0, 0.6, 0.75)));
        }
        for (at, size, color) in marks {
            let size = size * (1.0 + (self.seconds * 4.0).sin() * 0.06);
            self.scene.instances.push(Instance {
                color,
                glow: 1.0,
                shadow: false,
                ..Instance::new(
                    self.shapes.ring,
                    Mat4::from_translation(at + Vec3::Y * 0.09)
                        * Mat4::from_rotation_x(TAU / 4.0)
                        * Mat4::from_scale(Vec3::splat(size)),
                    MOTES,
                )
            });
        }
    }

    /// Whatever is in the air: pollen going up, sparks, leaves and snow.
    fn motes(&mut self, at: Vec3) {
        const COLORS: [Vec3; 4] = [
            vec3(1.0, 0.78, 0.86),
            vec3(1.0, 0.86, 0.45),
            vec3(0.80, 0.36, 0.14),
            vec3(1.0, 1.0, 1.0),
        ];
        const RISES: [f32; 4] = [0.7, 0.25, -1.3, -1.0];
        let size = vec3(26.0, 12.0, 26.0);
        let seasons = self.look.seasons(at);
        let total: f32 = seasons.iter().sum::<f32>().max(1e-3);
        for i in 0..150 {
            let one = |k: f64| noise(f64::from(i) * 17.31 + k * 5.0, k * 91.7) as f32;
            // Each mote belongs to a season, so many change over at any time.
            let mut pick = one(1.0) * total;
            let mut season = 0;
            while season < 3 && pick > seasons[season] {
                pick -= seasons[season];
                season += 1;
            }
            let t = self.seconds;
            let sway = vec3(
                (t * 0.7 + one(2.0) * 40.0).sin(),
                0.0,
                (t * 0.9 + one(3.0) * 40.0).cos(),
            );
            let place = vec3(one(4.0), one(5.0), one(6.0)) * size * 3.0
                + Vec3::Y * t * RISES[season] * (0.6 + one(7.0) * 0.8)
                + sway * 0.6;
            // The same motes come around again and again, wherever the player is.
            let low = at - size * 0.5;
            let place = low + (place - low).rem_euclid(size);
            let spin = Quat::from_euler(
                glam::EulerRot::XYZ,
                t + one(8.0) * 9.0,
                t * 0.6,
                one(9.0) * 9.0,
            );
            let (mesh, scale) = if season == 2 {
                (self.shapes.leaf, 0.2)
            } else {
                (self.shapes.ball, 0.035)
            };
            self.scene.instances.push(Instance {
                color: COLORS[season],
                glow: 0.8,
                shadow: false,
                ..Instance::new(
                    mesh,
                    Mat4::from_translation(place)
                        * Mat4::from_quat(spin)
                        * Mat4::from_scale(Vec3::splat(scale)),
                    MOTES,
                )
            });
        }
    }

    fn windows(&mut self, at: Vec3, eye: Vec3) {
        let scene = &mut self.scene;
        scene.windows.clear();
        // The two ends nearest to the player can be seen through.
        let mut ends: Vec<(usize, usize)> = (0..self.look.folds.len())
            .flat_map(|f| [(f, 0), (f, 1)])
            .collect();
        ends.sort_by(|a, b| {
            let far = |&(f, end): &(usize, usize)| (self.look.folds[f].ends[end] - at).length();
            far(a).total_cmp(&far(b))
        });
        for (i, (f, end)) in ends.into_iter().enumerate() {
            let fold = &self.look.folds[f];
            let (here, there) = (fold.ends[end], fold.ends[1 - end]);
            let (wide, high) = fold.reach();
            if wide < 0.05 {
                continue;
            }
            let facing = Quat::from_rotation_y(fold.facing.x.atan2(fold.facing.z));
            let transform = Mat4::from_translation(here)
                * Mat4::from_quat(facing)
                * Mat4::from_scale(vec3(wide, high, 1.0));
            let seen = i < 2;
            if seen {
                // Only what is beyond the far end, going the way we look.
                let away = -fold.facing * (eye - here).dot(fold.facing).signum();
                scene.windows.push(Window {
                    through: Mat4::from_translation(here - there),
                    clip: away.extend(-away.dot(there) - 0.03),
                    beyond: false,
                    strength: 1.0,
                    ripple: 0.002 + (1.0 - fold.size) * 0.02,
                });
            }
            scene.instances.push(Instance {
                color: vec3(1.0, 0.93, 0.75),
                glow: 1.0,
                window: seen.then(|| scene.windows.len() as u8 - 1),
                shadow: false,
                ..Instance::new(self.shapes.disc, transform, FOLDS)
            });
            scene.instances.push(Instance {
                color: vec3(1.0, 0.72, 0.30),
                glow: 0.9,
                ..Instance::new(self.shapes.ring, transform, FOLDS + 100_000)
            });
        }
        // It would hide the part of the graph that is under it.
        if self.look.sea.is_some() && self.look.web.is_none() {
            let level = self.sea[0] + (self.sea[1] - self.sea[0]) * self.progress.min(1.0);
            let window = self.future.then(|| {
                scene.windows.push(Window {
                    through: Mat4::from_translation(Vec3::Y * level * 2.0)
                        * Mat4::from_scale(vec3(1.0, -1.0, 1.0)),
                    clip: vec4(0.0, 1.0, 0.0, -level),
                    beyond: true,
                    strength: 0.86,
                    ripple: 0.0012 + self.stir * 0.018,
                });
                scene.windows.len() as u8 - 1
            });
            scene.instances.push(Instance {
                color: vec3(0.60, 0.68, 0.80),
                glow: 1.0,
                window,
                shadow: false,
                ..Instance::new(
                    self.shapes.sea,
                    Mat4::from_translation(vec3(0.0, level, 0.0))
                        * Mat4::from_scale(vec3(400.0, 1.0, 400.0)),
                    SEA,
                )
            });
        }
    }
}

fn centre(feet: Vec3) -> Vec3 {
    feet + Vec3::Y * (BODY.height * 0.5)
}

fn shape(mesh: &Mesh) -> Shape {
    Shape::Mesh {
        points: mesh.vertices.iter().map(|v| v.position.into()).collect(),
        triangles: mesh.indices.as_chunks::<3>().0.to_vec(),
    }
}

fn clod_shape() -> Shape {
    let mut mesh = Mesh::default();
    let edge = |k: usize, radius: f32, y: f32| {
        let at = Vec2::from_angle((k % 8) as f32 / 8.0 * TAU) * radius;
        vec3(at.x, y, at.y)
    };
    let top: Vec<Vec3> = (0..8).rev().map(|k| edge(k, 1.15, 0.0)).collect();
    mesh.face(&top, [0; 4]);
    for k in 0..8 {
        let (a, b) = (edge(k, 1.15, 0.0), edge(k + 1, 1.15, 0.0));
        mesh.face(&[a, b, vec3(0.0, -1.3, 0.0)], [0; 4]);
    }
    shape(&mesh)
}

impl Game for Seasons {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.tuning.refresh();
        self.seconds += tick.seconds;
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(-0.6, 1.4);
        if tick.input.pressed("graph") {
            self.toggle_graph();
        }
        let asked = self.flow(tick);
        // There is one forecast for each tick of the world, if it is waited for.
        if let Some(future) = self.flow.future(self.patient && (asked || !self.future)) {
            let beyond = self.scene.beyond.as_mut().expect("made at the start");
            let (sky, light) = future.sky(self.feet[1]);
            beyond.background = sky;
            beyond.light = light;
            beyond.lamps = future.lights;
            beyond.lamp_color = LAMP;
            beyond.instances = future.instances;
            beyond.shadows = Some((Vec3::ZERO, 50.0));
            beyond.set_mesh(self.shapes.ground, future.ground);
            self.future = true;
            self.stir = self.stir.min(0.4);
        }
        // Calms down once there is something to show.
        self.stir = (self.stir - tick.seconds * 0.12).max(0.0);
        self.walk(tick);
        self.travel();
        self.act(tick);
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let mut at = centre(self.feet[0].lerp(self.feet[1], blend));
        let turn = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch);
        let mut target = at + Vec3::Y * 0.5;
        let mut eye = target + turn * Vec3::Z * self.tuning.camera_distance;
        // Never inside the ground.
        let back = (eye - target).normalize();
        let reach = self.tuning.camera_distance + 0.3;
        if let Some(wall) = self.solid.ray(target, back, reach)
            && wall.object == GROUND
        {
            eye = target + back * ((wall.position - target).length() - 0.3).max(0.6);
        }
        // The camera follows through folds: seen from the end it has not yet
        // gone through, the player is on the other side of the window.
        for fold in &self.look.folds {
            for end in 0..2 {
                if fold.size > 0.55 && fold.crosses(end, target, eye) {
                    let shift = fold.shift(end);
                    (eye, target) = (eye + shift, target + shift);
                    break;
                }
            }
        }
        if let Some(height) = self.look.land.height(eye)
            && eye.y < height + 0.35
            && eye.y > height - 6.0
        {
            eye.y = height + 0.35;
        }
        if self.look.sea.is_some() && at.y > self.sea_now() {
            eye.y = eye.y.max(self.sea_now() + 0.3);
        }
        let (sky, light) = self.look.sky(at);
        let as_graph = self.look.web.is_some();
        self.scene.background = if as_graph { web::BACKGROUND } else { sky };
        self.scene.outlines = !as_graph;
        self.scene.light = light;
        self.scene.time = self.seconds;
        self.scene.shadows = Some((Vec3::ZERO, 50.0));
        at.y = at.y.min(SKY * 2.0);
        self.furnish(at, eye);
        (&self.scene, Camera::new(eye, target))
    }

    fn title(&self) -> Option<String> {
        const NAMES: [&str; 4] = ["spring", "summer", "autumn", "winter"];
        let mut seasons: Vec<_> = self
            .look
            .seasons(self.feet())
            .into_iter()
            .zip(NAMES)
            .collect();
        seasons.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (first, second) = (seasons[0], seasons[1]);
        let mixed = if second.0 > 0.35 {
            format!("{} and {}", first.1, second.1)
        } else {
            first.1.into()
        };
        let mut title = format!("Seasons: {mixed}, year {}", self.look.year as u32 + 1);
        if let Some(web) = &self.look.web {
            title += &format!(" | {} nodes, {} edges", web.nodes, web.edges);
        }
        Some(title)
    }
}

pub fn bindings() -> Bindings {
    let keys = |up, down, left, right| AxisSource::Keys {
        up,
        down,
        left,
        right,
    };
    let (key, pad) = (Button::Key, Button::Pad);
    Bindings::default()
        .axis(
            "move",
            &[
                keys(KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD),
                AxisSource::LeftStick,
            ],
        )
        .motion(
            "look",
            &[MotionSource::Mouse(0.0025), MotionSource::RightStick(2.6)],
        )
        .action("jump", &[key(KeyCode::Space), pad(PadButton::South)])
        .action(
            "lamp",
            &[
                key(KeyCode::KeyE),
                Button::Mouse(MouseButton::Left),
                pad(PadButton::West),
            ],
        )
        .action("gather", &[key(KeyCode::KeyQ), pad(PadButton::North)])
        .action("graph", &[key(KeyCode::KeyG), pad(PadButton::Select)])
        .action("plant", &[key(KeyCode::KeyF), pad(PadButton::East)])
        .action(
            "hurry",
            &[
                key(KeyCode::KeyT),
                pad(PadButton::RightTrigger),
                pad(PadButton::RightTrigger2),
            ],
        )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Config, Script, run_script};

    use super::*;

    fn game(year: f64) -> Seasons {
        game_with(year, 60.0)
    }

    fn game_with(year: f64, length: f64) -> Seasons {
        let mut world = World::new(length).unwrap();
        world.leave();
        while world.year() < year {
            world.tick().unwrap();
        }
        let tuning = concat!(env!("CARGO_MANIFEST_DIR"), "/tuning.toml");
        Seasons::new(world, length, Live::load(tuning).unwrap(), true)
    }

    fn play(game: &mut Seasons, script: &str) {
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(game, &script, Path::new("."), &Config::default()).unwrap();
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn the_mirror_lifts_whoever_it_rises_around() {
        let mut game = game(0.7);
        game.place(16.0, 10.0, 0.0);
        play(&mut game, "2400 end");
        // Less however far standing still has let them sink.
        let surface = game.sea_now() - game.sunk;
        assert!(game.feet().y >= surface - 0.05, "{}", game.describe());
    }

    #[test]
    fn folds_lead_elsewhere_and_back() {
        let mut game = game(0.45);
        let fold = game.look.folds[0];
        let angle = |d: Vec3| (-d.x).atan2(-d.z);
        for end in [0, 1] {
            let way = if end == 0 { fold.facing } else { -fold.facing };
            let from = fold.ends[end] - way * 1.5;
            game.place(from.x, from.z, angle(way));
            play(&mut game, "0 axis move 0 1\n70 end");
            let arrived = game.feet() - fold.ends[1 - end];
            assert!(
                arrived.with_y(0.0).length() < 4.0,
                "{arrived} from the far end"
            );
            assert!(arrived.dot(way) > 0.0, "it comes out on the far side");
        }
    }

    #[test]
    fn a_lamp_can_be_moved() {
        let mut game = game(0.1);
        let lamp = game.look.lamps[0];
        game.place(lamp.at.x + 1.0, lamp.at.z, 0.0);
        play(&mut game, "20 tap lamp\n60 end");
        assert!(game.look.carried_lamp);
        play(
            &mut game,
            "0 axis move 0 1\n110 axis move 0 0\n140 tap lamp\n180 end",
        );
        assert!(!game.look.carried_lamp);
        let moved = game
            .look
            .lamps
            .iter()
            .find(|l| l.node == lamp.node)
            .unwrap();
        assert!(moved.at.distance(lamp.at) > 1.5);
    }

    #[test]
    fn a_seed_can_be_moved_and_grows() {
        let mut game = game(0.1);
        let seed = game.look.seeds[0];
        game.place(seed.at.x, seed.at.z + 1.0, 0.0);
        play(&mut game, "20 tap gather\n60 end");
        assert_eq!(game.look.carried_seeds, 1);
        play(
            &mut game,
            "0 axis move 1 0\n90 axis move 0 0\n120 tap plant\n160 end",
        );
        assert_eq!(game.look.carried_seeds, 0);
        let moved = game
            .look
            .seeds
            .iter()
            .find(|s| s.node == seed.node)
            .unwrap();
        assert!(moved.at.distance(seed.at) > 1.5);
    }

    #[test]
    fn pressing_twice_at_once_picks_one_bulb() {
        // While bulbs are ripe, in a year long enough for plants to have two.
        let mut game = game_with(0.33, 240.0);
        let ripe = game.look.ripe.clone();
        let alone = ripe.iter().any(|bulb| {
            game.place(bulb.at.x + 0.5, bulb.at.z, 0.0);
            let reach = game.tuning.reach;
            game.near(&game.look.seeds, reach).is_none()
                && game.near(&game.look.ripe, reach + 1.0).is_some()
        });
        assert!(alone, "a plant with no seed beside it");
        play(&mut game, "0 tap gather\n3 tap gather\n60 end");
        assert_eq!(game.look.carried_seeds, 1);
    }

    #[test]
    fn the_mirror_bears_only_those_who_move() {
        let mut game = game(0.98);
        // Off the island, where there is nothing else to stand on.
        game.place(0.0, 60.0, 0.0);
        game.feet = [vec3(0.0, game.sea_now() + 0.1, 60.0); 2];
        game.make_solid();
        play(&mut game, "0 axis move 0 -1\n240 end");
        assert_eq!(game.footing, Footing::Mirror);
        assert!(game.sunk < 0.1);
        play(&mut game, "480 end");
        assert_ne!(game.footing, Footing::Mirror);
        // Down through it, and out of the sky onto the island.
        play(&mut game, "1200 end");
        assert_ne!(game.footing, Footing::Air, "{}", game.describe());
        assert!(game.feet().length() < 60.0);
    }

    #[test]
    fn floating_ground_carries_the_player() {
        // Plants need time to grow, so not in a short year.
        let mut game = game_with(0.33, 240.0);
        let top = game
            .look
            .floating
            .iter()
            .map(|(f, _)| f.top)
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        game.place(top.x + 0.5, top.z, 0.0);
        game.feet = [top + vec3(0.5, 0.1, 0.0); 2];
        game.make_solid();
        for _ in 0..4 {
            play(&mut game, "120 end");
            let Footing::Clod(plant) = game.footing else {
                panic!("fell off: {}", game.describe());
            };
            let clod = game.clods.iter().find(|c| c.plant == plant).unwrap();
            assert!((game.feet().y - clod.now).abs() < 0.05);
        }
    }

    #[test]
    fn the_mirror_bears_you_again_after_you_sank_onto_land() {
        // Where the ground has dropped, which it has no time for in a short year.
        let mut game = game_with(0.97, 240.0);
        let cells = game.look.land.cells.iter().map(|c| c.middle);
        let low = cells.min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
        game.place(low.x, low.z, 0.0);
        play(&mut game, "900 end");
        assert_eq!(game.footing, Footing::Ground, "{}", game.describe());
        assert!(game.feet().y < game.sea_now(), "it is under the mirror");
        // Out on the open sea.
        game.place(0.0, 60.0, 0.0);
        play(&mut game, "0 axis move 0 -1\n240 end");
        assert_eq!(game.footing, Footing::Mirror, "{}", game.describe());
    }
}
