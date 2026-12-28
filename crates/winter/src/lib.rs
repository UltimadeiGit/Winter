//! Winter: a headless-first game engine built around typed graph rewriting.
//!
//! This crate is the facade that games depend on. It must stay free of
//! concepts that belong to any particular game.

pub use winter_app as app;
pub use winter_audio as audio;
pub use winter_graph as graph;
pub use winter_mesh as mesh;
pub use winter_physics as physics;
pub use winter_render as render;
