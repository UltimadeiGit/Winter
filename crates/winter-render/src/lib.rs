//! Winter's renderer: flat-toned 3D with ink outlines, to a window or to memory.

mod flat;
mod gpu;
mod media;
mod mesh;
mod renderer;
mod scene;

pub use flat::{
    Effect, Flat, FlatLamp, Grid, GridId, MAX_EFFECTS, MAX_FLAT_LAMPS, Mask, Over, Picture,
    PictureId, ShaderId, Sprite, Vignette,
};
pub use gpu::{Error, Gpu, Image, WindowFrame, WindowTarget};
pub use media::{Media, Medium};
pub use mesh::{Mesh, Motion, Patch, Vertex};
pub use renderer::{Renderer, Settings, View};
pub use scene::{Camera, Hole, Instance, Lamp, MAX_LAMPS, MAX_WINDOWS, MeshId, Scene, Window};
