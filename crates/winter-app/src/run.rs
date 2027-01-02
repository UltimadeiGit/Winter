//! The two ways to run a game.

use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use glam::Vec2;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{DeviceEvent, DeviceId, ElementState, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};
use winter_render::{Camera, Gpu, Renderer, Scene, Settings, WindowTarget};

use crate::{Bindings, Button, FixedStep, Input, Script, front, input::Devices, time::Pacer};

pub type Error = Box<dyn std::error::Error>;

/// Touchpads say how far to scroll in pixels, and this many make one notch of a wheel.
const PIXELS_PER_NOTCH: f32 = 40.0;

/// One step of game time, always the same length.
pub struct Tick<'a> {
    pub input: &'a Input,
    /// What each device does by itself: the keyboard and mouse, then every gamepad there has
    /// been, in the order they came.
    pub each: &'a [Input],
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

    /// How much of the screen the window should have now. It follows as soon as this changes.
    fn screen(&self) -> Screen {
        Screen::Window
    }

    /// The system has taken the window away, as phones do with whatever isn't in front, or has
    /// given one back. Nothing ticks or is shown in between, but sound goes on by itself.
    fn away(&mut self, _away: bool) {}
}

/// How much of the screen a game has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Window,
    /// All of it, as a window without borders. Other programs are one key away.
    Borderless,
    /// All of it, and nothing else is shown there. Borderless where that can't be had.
    Exclusive,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub title: String,
    pub ticks_per_second: u32,
    pub size: (u32, u32),
    pub render: Settings,
    /// Close after this many frames, for automated checks.
    pub frames: Option<u32>,
    /// What the system hands to `android_main`, without which no window can be opened there.
    #[cfg(target_os = "android")]
    pub android: Option<crate::android::AndroidApp>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "Winter".into(),
            ticks_per_second: 120,
            size: (1280, 720),
            render: Settings::default(),
            frames: None,
            #[cfg(target_os = "android")]
            android: None,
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
    let mut each = vec![input.clone(); script.devices()];
    let seconds = FixedStep::new(config.ticks_per_second).seconds();
    // Only open the GPU if a picture is wanted.
    let mut drawing: Option<(Gpu, Renderer)> = None;
    for number in 0..script.end() {
        let shots = script.play(number, &mut input, &mut each);
        game.tick(&Tick {
            input: &input,
            each: &each,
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
        each: Vec::new(),
        clock: FixedStep::new(config.ticks_per_second),
        pacer: Pacer::default(),
        frames_left: config.frames,
        devices: Devices::new(),
        ticks: 0,
        captured: false,
        away: false,
        open: None,
        failure: None,
        paces: Vec::new(),
        game,
        bindings,
        config,
    };
    let mut events = EventLoop::builder();
    #[cfg(target_os = "android")]
    if let Some(android) = app.config.android.take() {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        events.with_android_app(android);
    }
    events.build()?.run_app(&mut app)?;
    if app.config.frames.is_some() {
        println!("{}", describe(&app.paces));
    }
    app.failure.map_or(Ok(()), Err)
}

struct Open {
    window: Arc<Window>,
    gpu: Gpu,
    target: WindowTarget,
    renderer: Renderer,
    last_frame: Instant,
    title: Option<String>,
    screen: Screen,
}

struct App<G> {
    game: G,
    config: Config,
    bindings: Bindings,
    input: Input,
    each: Vec<Input>,
    devices: Devices,
    clock: FixedStep,
    pacer: Pacer,
    ticks: u64,
    captured: bool,
    away: bool,
    frames_left: Option<u32>,
    open: Option<Open>,
    failure: Option<Error>,
    paces: Vec<Pace>,
}

/// How long one frame took, in milliseconds.
struct Pace {
    /// Since the frame before, by the clock.
    apart: f32,
    /// How long the game takes that to have been.
    seen: f32,
    /// To get it ready, not counting the wait for the screen.
    work: f32,
}

/// Says how even the frames were, leaving out the first few.
fn describe(paces: &[Pace]) -> String {
    let paces = &paces[paces.len().min(30)..];
    if paces.is_empty() {
        return "too few frames to say how even they were".into();
    }
    let sorted = |pick: fn(&Pace) -> f32| {
        let mut all: Vec<f32> = paces.iter().map(pick).collect();
        all.sort_by(f32::total_cmp);
        all
    };
    let (apart, seen) = (sorted(|p| p.apart), sorted(|p| p.seen));
    let work = sorted(|p| p.work);
    let at = |all: &[f32], part: f32| all[((all.len() - 1) as f32 * part) as usize];
    let late = apart.iter().filter(|a| **a > at(&apart, 0.5) * 1.5).count();
    format!(
        "{} frames: {:.1} ms apart in the middle, {:.1} to {:.1} for 98 in 100, {:.1} at most, \
         {late} late. Evened out: {:.1} to {:.1} for 98 in 100. Work: {:.1} ms in the middle, {:.1} at most",
        apart.len(),
        at(&apart, 0.5),
        at(&apart, 0.01),
        at(&apart, 0.99),
        at(&apart, 1.0),
        at(&seen, 0.01),
        at(&seen, 0.99),
        at(&work, 0.5),
        at(&work, 1.0),
    )
}

/// How long the window's screen shows each frame, if the system can say.
fn refresh(window: &Window) -> Option<Duration> {
    let rate = window.current_monitor()?.refresh_rate_millihertz()?;
    Some(Duration::from_secs_f64(1e3 / f64::from(rate)))
}

/// What the system calls it, on the screen that the window is on.
fn fullscreen(window: &Window, screen: Screen) -> Option<Fullscreen> {
    // As many pixels as the screen has now, and as often as it can.
    let mode = || {
        let monitor = window.current_monitor()?;
        let modes = monitor.video_modes().filter(|m| m.size() == monitor.size());
        modes.max_by_key(|m| (m.bit_depth(), m.refresh_rate_millihertz()))
    };
    let borderless = Fullscreen::Borderless(None);
    match screen {
        Screen::Window => None,
        Screen::Borderless => Some(borderless),
        Screen::Exclusive => Some(mode().map_or(borderless, Fullscreen::Exclusive)),
    }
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
        self.pacer = Pacer::new(refresh(&window));
        Ok(Open {
            window,
            gpu,
            target,
            renderer,
            last_frame: Instant::now(),
            title: None,
            screen: Screen::Window,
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
        // The wait comes first, so that what gamepads do meanwhile still counts. Keys and
        // the mouse only get here between frames.
        let Some(frame) = open.target.next(&open.gpu)? else {
            open.window.request_redraw();
            return Ok(false);
        };
        self.devices.poll_pads();
        // Wayland only says which screen a window is on once it can be seen there.
        if !self.pacer.knows_screen() {
            self.pacer = Pacer::new(refresh(&open.window));
        }
        let now = Instant::now();
        let apart = now - open.last_frame;
        let elapsed = self.pacer.even(apart);
        let due = self.clock.advance(elapsed);
        open.last_frame = now;
        for _ in 0..due {
            let seconds = self.clock.seconds();
            self.devices
                .read(&self.bindings, &mut self.input, &mut self.each, seconds);
            self.game.tick(&Tick {
                input: &self.input,
                each: &self.each,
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
        let screen = self.game.screen();
        if screen != open.screen {
            open.window.set_fullscreen(fullscreen(&open.window, screen));
            open.screen = screen;
            let covers = screen == Screen::Borderless && open.window.has_focus();
            front::cover(&open.window, covers);
            // It may show frames at another rate now, which the next frame asks for.
            self.pacer = Pacer::new(None);
        }
        let (scene, camera) = self.game.view(self.clock.blend());
        open.renderer.update(&open.gpu, scene);
        open.target
            .draw(&open.gpu, &mut open.renderer, &camera, frame);
        if self.config.frames.is_some() {
            self.paces.push(Pace {
                apart: apart.as_secs_f32() * 1e3,
                seen: elapsed.as_secs_f32() * 1e3,
                work: now.elapsed().as_secs_f32() * 1e3,
            });
        }
        open.window.request_redraw();
        Ok(true)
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
                if std::mem::take(&mut self.away) {
                    self.game.away(false);
                }
            }
            Err(e) => {
                self.failure = Some(e);
                event_loop.exit();
            }
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        // The window is gone once this returns, and nothing that draws to it may outlive it.
        if self.open.take().is_some() {
            self.devices.release_all();
            self.away = true;
            self.game.away(true);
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
            WindowEvent::Focused(focused) => {
                if let Some(open) = &self.open
                    && open.screen == Screen::Borderless
                {
                    front::cover(&open.window, focused);
                }
                if !focused {
                    self.devices.release_all();
                    self.capture_mouse(false);
                }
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
            WindowEvent::MouseWheel { delta, .. } => {
                // Positive is for content moving right and down, which is the wheel rolled
                // to the left or away from you.
                let notches = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Vec2::new(x, y),
                    MouseScrollDelta::PixelDelta(at) => {
                        Vec2::new(at.x as f32, at.y as f32) / PIXELS_PER_NOTCH
                    }
                };
                self.devices.turn_wheel(notches * Vec2::new(-1.0, 1.0));
            }
            WindowEvent::Touch(touch) => {
                let Some(open) = &self.open else { return };
                let (width, height) = open.target.size();
                let size = Vec2::new(width as f32, height as f32);
                let at = Vec2::new(touch.location.x as f32, touch.location.y as f32);
                let at = (at * 2.0 - size) / size.y * Vec2::new(1.0, -1.0);
                match touch.phase {
                    TouchPhase::Started | TouchPhase::Moved => {
                        self.devices.fingers.touch(touch.id, at);
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.devices.fingers.lift(touch.id);
                    }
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
