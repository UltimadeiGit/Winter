//! Winter's renderer: flat-toned 3D with ink outlines, to a window or to memory.

mod gpu;
mod mesh;
mod renderer;
mod scene;

pub use gpu::{Error, Gpu, Image, WindowTarget};
pub use mesh::{Mesh, Vertex};
pub use renderer::{Renderer, Settings, View};
pub use scene::{Camera, Instance, Lamp, MAX_LAMPS, MAX_WINDOWS, MeshId, Scene, Window};
