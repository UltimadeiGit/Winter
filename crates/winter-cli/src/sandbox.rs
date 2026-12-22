//! A stand-in game for trying the engine out.
//!
//! The character here exists to exercise collision and surface travel. It makes
//! no attempt to feel good, and is not a base for a real one.

use glam::{Mat3, Mat4, Quat, Vec3, vec3};
use serde::Deserialize;
use winter_app::{
    AxisSource, Bindings, Button, Game, KeyCode, Live, MotionSource, MouseButton, PadButton, Tick,
};
use winter_physics::{Capsule, SurfacePoint, World};
use winter_render::{Camera, Instance, Mesh, MeshId, Scene};

use crate::test_room;

const BODY: Capsule = Capsule {
    radius: 0.35,
    height: 1.7,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    walk_speed: f32,
    /// How quickly walking speed is reached, per second.
    grip: f32,
    jump_speed: f32,
    gravity: f32,
    swim_speed: f32,
    emerge_speed: f32,
    /// Surfaces that can be submerged into.
    soft_surfaces: Vec<u8>,
    camera_distance: f32,
}

#[derive(Clone, Copy)]
enum State {
    Walking {
        feet: Vec3,
        velocity: Vec3,
        grounded: bool,
    },
    Submerged(SurfacePoint),
}

pub struct Sandbox {
    scene: Scene,
    world: World,
    pub tuning: Live<Tuning>,
    standing: MeshId,
    submerged: MeshId,
    object: u32,
    state: State,
    /// Where the character was drawn from at the last tick and the one before.
    centre: [Vec3; 2],
    yaw: f32,
    pitch: f32,
}

impl Sandbox {
    pub fn new(tuning: Live<Tuning>) -> Self {
        let mut room = test_room::build();
        let standing = room
            .scene
            .add_mesh(Mesh::capsule(BODY.radius, BODY.height, 32));
        let submerged = room.scene.add_mesh(Mesh::sphere(32));
        room.scene.instances.push(Instance {
            mesh: standing,
            transform: Mat4::IDENTITY,
            color: Vec3::splat(0.95),
            object: room.next_object,
            surface: 0,
            glow: 0.0,
            shadow: true,
            window: None,
            wash: None,
        });
        let feet = vec3(1.2, 0.5, 3.2);
        Self {
            scene: room.scene,
            world: room.world,
            tuning,
            standing,
            submerged,
            object: room.next_object,
            state: State::Walking {
                feet,
                velocity: Vec3::ZERO,
                grounded: false,
            },
            centre: [centre(feet); 2],
            yaw: 1.03,
            pitch: 0.35,
        }
    }

    /// Turns a stick direction into one lying in the surface: up the stick is
    /// away from the camera on floors, and upwards on walls facing it.
    fn heading(&self, stick: glam::Vec2, normal: Vec3) -> Vec3 {
        let level = Quat::from_rotation_y(self.yaw) * vec3(stick.x, 0.0, -stick.y);
        (Quat::from_rotation_arc(Vec3::Y, normal) * level).reject_from_normalized(normal)
    }

    fn walk(&self, tick: &Tick, feet: Vec3, mut velocity: Vec3, grounded: bool) -> State {
        let tuning = &*self.tuning;
        if tick.input.pressed("submerge")
            && let Some(near) = self.world.closest(centre(feet), BODY.height * 0.5 + 0.1)
            && tuning.soft_surfaces.contains(&near.surface)
        {
            return State::Submerged(near);
        }
        let wanted = self.heading(tick.input.axis("move"), Vec3::Y) * tuning.walk_speed;
        let ease = 1.0 - (-tuning.grip * tick.seconds).exp();
        velocity.x += (wanted.x - velocity.x) * ease;
        velocity.z += (wanted.z - velocity.z) * ease;
        velocity.y -= tuning.gravity * tick.seconds;
        if grounded && tick.input.pressed("jump") {
            velocity.y = tuning.jump_speed;
        }
        let slide = self.world.slide(BODY, feet, velocity * tick.seconds);
        for contact in &slide.contacts {
            if velocity.dot(contact.normal) < 0.0 {
                velocity = velocity.reject_from_normalized(contact.normal);
            }
        }
        let grounded = slide.contacts.iter().any(|c| c.normal.y > 0.7);
        State::Walking {
            feet: slide.position,
            velocity,
            grounded,
        }
    }

    fn swim(&self, tick: &Tick, at: SurfacePoint) -> State {
        if tick.input.pressed("submerge") || tick.input.pressed("jump") {
            // Clear of the surface, whichever way it faces.
            let feet = at.position + at.normal * (BODY.radius + 0.02)
                - Vec3::Y * (BODY.height * 0.5 * (1.0 - at.normal.y));
            let velocity = at.normal * self.tuning.emerge_speed;
            return State::Walking {
                feet,
                velocity,
                grounded: false,
            };
        }
        let heading = self.heading(tick.input.axis("move"), at.normal);
        let distance = heading.length() * self.tuning.swim_speed * tick.seconds;
        let can_enter = |p: &SurfacePoint| self.tuning.soft_surfaces.contains(&p.surface);
        State::Submerged(self.world.walk(&at, heading, distance, can_enter).point)
    }

    /// One line about the character, for scripted runs.
    pub fn describe(&self) -> String {
        match self.state {
            State::Walking { feet, grounded, .. } => {
                format!(
                    "walking at {feet:.3}{}",
                    if grounded {
                        ", on the ground"
                    } else {
                        ", in the air"
                    }
                )
            }
            State::Submerged(p) => format!(
                "submerged at {:.3} in object {}, facing {:.2}",
                p.position, p.object, p.normal
            ),
        }
    }
}

fn centre(feet: Vec3) -> Vec3 {
    feet + Vec3::Y * (BODY.height * 0.5)
}

impl Game for Sandbox {
    fn bindings(&self) -> Bindings {
        let keys = |up, down, left, right| AxisSource::Keys {
            up,
            down,
            left,
            right,
        };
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
                &[MotionSource::Mouse(0.0025), MotionSource::RightStick(2.5)],
            )
            .action(
                "jump",
                &[Button::Key(KeyCode::Space), Button::Pad(PadButton::South)],
            )
            .action(
                "submerge",
                &[
                    Button::Key(KeyCode::ShiftLeft),
                    Button::Mouse(MouseButton::Left),
                    Button::Pad(PadButton::RightTrigger2),
                ],
            )
    }

    fn tick(&mut self, tick: &Tick) {
        self.tuning.refresh();
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(-0.2, 1.4);
        self.state = match self.state {
            State::Walking {
                feet,
                velocity,
                grounded,
            } => self.walk(tick, feet, velocity, grounded),
            State::Submerged(at) => self.swim(tick, at),
        };
        let now = match self.state {
            State::Walking { feet, .. } => centre(feet),
            State::Submerged(at) => at.position,
        };
        self.centre = [self.centre[1], now];
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let at = self.centre[0].lerp(self.centre[1], blend);
        let me = self
            .scene
            .instances
            .iter_mut()
            .find(|i| i.object == self.object)
            .expect("added at the start");
        match self.state {
            State::Walking { .. } => {
                me.mesh = self.standing;
                me.transform = Mat4::from_translation(at - Vec3::Y * (BODY.height * 0.5));
            }
            State::Submerged(p) => {
                me.mesh = self.submerged;
                let flat = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Y, p.normal));
                me.transform = Mat4::from_translation(at)
                    * Mat4::from_mat3(flat)
                    * Mat4::from_scale(vec3(0.45, 0.08, 0.45));
            }
        }
        let back = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch) * Vec3::Z;
        (
            &self.scene,
            Camera::new(at + back * self.tuning.camera_distance, at),
        )
    }
}
