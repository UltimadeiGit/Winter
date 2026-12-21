//! Collision for Winter: what is where, what is in the way, and how to travel
//! across surfaces.

mod slide;
mod walk;
mod world;

pub use slide::{Capsule, Contact, Slide};
pub use walk::{Stop, Walk};
pub use world::{ColliderId, Shape, SurfacePoint, World};
