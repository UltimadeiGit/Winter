//! The two ways to run a game.

use std::{path::Path, sync::Arc, time::Instant};

use glam::Vec2;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{DeviceEvent, DeviceId, ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};
use winter_render::{Camera, Gpu, Renderer, Scene, Settings, WindowTarget};

use crate::{Bindings, Button, FixedStep, Input, Script, input::Devices};

pub type Error = Box<dyn std::error::Error>;

/// One step of game time, always the same length.
pub struct Tick<'a> {
    pub input: &'a Input,
    pub seconds: f32,
    /// Ticks since the game began.
    pub number: u64,
}

pub trait Game {
    fn bindings(&self) -> Bindings;

    /// Moves the game on by one tick.
    fn tick(&mut self, tick: &Tick);

    /// Says what to show. `blend` runs from 0 at the last tick to 1 at the next;
    /// easing between the two keeps motion smooth at any frame rate.
    fn view(&mut self, blend: f32) -> (&Scene, Camera);

    /// What the window's title should say now, if not simply its usual one.
    fn title(&self) -> Option<String> {
        None
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub title: String,
    pub ticks_per_second: u32,
    pub size: (u32, u32),
    pub render: Settings,
    /// Close after this many frames, for automated checks.
    pub frames: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "Winter".into(),
            ticks_per_second: 120,
            size: (1280, 720),
            render: Settings::default(),
            frames: None,
        }
    }
}

/// Plays a script as fast as possible without a window, saving the pictures it
/// asks for in `folder`.
pub fn run_script(
    game: &mut impl Game,
    script: &Script,
    folder: &Path,
    config: &Config,
) -> Result<(), Error> {
    let mut input = Input::new(&game.bindings());
    let seconds = FixedStep::new(config.ticks_per_second).seconds();
    // Only open the GPU if a picture is wanted.
    let mut drawing: Option<(Gpu, Renderer)> = None;
    for number in 0..script.end() {
        let shots = script.play(number, &mut input);
        game.tick(&Tick {
            input: &input,
            seconds,
            number,
        });
        for shot in shots {
            let (scene, camera) = game.view(1.0);
            if drawing.is_none() {
                let gpu = Gpu::headless()?;
                let mut renderer = Renderer::for_images(&gpu, scene);
                renderer.settings = config.render;
                drawing = Some((gpu, renderer));
            }
            let (gpu, renderer) = drawing.as_mut().expect("just opened");
            renderer.update(gpu, scene);
            renderer
                .capture(gpu, &camera, config.size)?
                .save_png(&folder.join(shot))?;
        }
    }
    Ok(())
}

/// Plays in a window until it is closed. Clicking captures the mouse; Escape
/// lets it go, and a second Escape closes the window.
pub fn run_window(game: impl Game, config: Config) -> Result<(), Error> {
    let bindings = game.bindings();
    let mut app = App {
        input: Input::new(&bindings),
        clock: FixedStep::new(config.ticks_per_second),
        frames_left: config.frames,
        devices: Devices::new(),
        ticks: 0,
        captured: false,
        open: None,
        failure: None,
        game,
        bindings,
        config,
    };
    EventLoop::new()?.run_app(&mut app)?;
    app.failure.map_or(Ok(()), Err)
}

struct Open {
    window: Arc<Window>,
    gpu: Gpu,
    target: WindowTarget,
    renderer: Renderer,
    last_frame: Instant,
    title: Option<String>,
}

struct App<G> {
    game: G,
    config: Config,
    bindings: Bindings,
    input: Input,
    devices: Devices,
    clock: FixedStep,
    ticks: u64,
    captured: bool,
    frames_left: Option<u32>,
    open: Option<Open>,
    failure: Option<Error>,
}

impl<G: Game> App<G> {
    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<Open, Error> {
        let (width, height) = self.config.size;
        let attributes = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(LogicalSize::new(width, height));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let (gpu, target) = Gpu::with_window(window.clone(), window.inner_size().into())?;
        let mut renderer = Renderer::new(&gpu, self.game.view(1.0).0, target.format());
        renderer.settings = self.config.render;
        Ok(Open {
            window,
            gpu,
            target,
            renderer,
            last_frame: Instant::now(),
            title: None,
        })
    }

    fn capture_mouse(&mut self, capture: bool) {
        let Some(open) = &self.open else { return };
        let modes: &[_] = if capture {
            // Not every system supports locking the pointer in place.
            &[CursorGrabMode::Locked, CursorGrabMode::Confined]
        } else {
            &[CursorGrabMode::None]
        };
        if modes
            .iter()
            .any(|&mode| open.window.set_cursor_grab(mode).is_ok())
        {
            open.window.set_cursor_visible(!capture);
            self.captured = capture;
        }
    }

    /// Returns whether a frame was shown.
    fn frame(&mut self) -> Result<bool, Error> {
        let Some(open) = &mut self.open else {
            return Ok(false);
        };
        self.devices.poll_pads();
        let now = Instant::now();
        let due = self.clock.advance(now - open.last_frame);
        open.last_frame = now;
        for _ in 0..due {
            let seconds = self.clock.seconds();
            self.devices.read(&self.bindings, &mut self.input, seconds);
            self.game.tick(&Tick {
                input: &self.input,
                seconds,
                number: self.ticks,
            });
            self.ticks += 1;
        }
        let title = self.game.title();
        if title != open.title {
            open.window
                .set_title(title.as_deref().unwrap_or(&self.config.title));
            open.title = title;
        }
        let (scene, camera) = self.game.view(self.clock.blend());
        open.renderer.update(&open.gpu, scene);
        let shown = open.target.draw(&open.gpu, &mut open.renderer, &camera)?;
        open.window.request_redraw();
        Ok(shown)
    }
}

impl<G: Game> ApplicationHandler for App<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.open.is_some() {
            return;
        }
        match self.open(event_loop) {
            Ok(open) => {
                open.window.request_redraw();
                self.open = Some(open);
            }
            Err(e) => {
                self.failure = Some(e);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(open) = &mut self.open {
                    open.target.resize(&open.gpu, size.into());
                }
            }
            WindowEvent::Focused(false) => {
                self.devices.release_all();
                self.capture_mouse(false);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                if key == KeyCode::Escape && down && !event.repeat {
                    if self.captured {
                        self.capture_mouse(false);
                    } else {
                        event_loop.exit();
                    }
                }
                self.devices.button(Button::Key(key), down);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                if down && !self.captured {
                    // The click that captures the mouse is not also an action.
                    self.capture_mouse(true);
                } else {
                    self.devices.button(Button::Mouse(button), down);
                }
            }
            WindowEvent::RedrawRequested => match self.frame() {
                Ok(true) => {
                    if let Some(left) = &mut self.frames_left {
                        *left = left.saturating_sub(1);
                        if *left == 0 {
                            event_loop.exit();
                        }
                    }
                }
                Ok(false) => {}
                Err(e) => {
                    self.failure = Some(e);
                    event_loop.exit();
                }
            },
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = event
            && self.captured
        {
            self.devices.move_mouse(Vec2::new(x as f32, y as f32));
        }
    }
}
