//! The GPU device, and the two places a frame can go: a window or an image.

use std::{fmt, fs::File, io::BufWriter, path::Path};

use crate::{Camera, Renderer};

#[derive(Debug)]
pub struct Error(String);

impl Error {
    pub(crate) fn new(what: &str, cause: impl fmt::Display) -> Self {
        Self(format!("{what}: {cause}"))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

pub struct Gpu {
    adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
}

impl Gpu {
    /// Opens the GPU without a window.
    pub fn headless() -> Result<Self, Error> {
        Self::open(&instance(), None)
    }

    /// Opens the GPU along with a window to draw to.
    pub fn with_window(
        window: impl Into<wgpu::SurfaceTarget<'static>>,
        size: (u32, u32),
    ) -> Result<(Self, WindowTarget), Error> {
        let instance = instance();
        let surface = instance
            .create_surface(window)
            .map_err(|e| Error::new("cannot draw to this window", e))?;
        let gpu = Self::open(&instance, Some(&surface))?;
        let mut config = surface
            .get_default_config(&gpu.adapter, size.0.max(1), size.1.max(1))
            .ok_or_else(|| Error::new("cannot draw to this window", "unsupported by the GPU"))?;
        let formats = surface.get_capabilities(&gpu.adapter).formats;
        if let Some(format) = formats.into_iter().find(|f| f.has_srgb_suffix()) {
            config.format = format;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        // More would only add time between a button and what it does.
        config.desired_maximum_frame_latency = 1;
        surface.configure(&gpu.device, &config);
        Ok((gpu, WindowTarget { surface, config }))
    }

    fn open(instance: &wgpu::Instance, surface: Option<&wgpu::Surface>) -> Result<Self, Error> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        }))
        .map_err(|e| Error::new("no usable GPU", e))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("winter"),
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|e| Error::new("cannot open the GPU", e))?;
        Ok(Self {
            adapter,
            device,
            queue,
        })
    }

    /// The GPU's name and the graphics API in use.
    pub fn describe(&self) -> String {
        let info = self.adapter.get_info();
        format!("{} ({:?})", info.name, info.backend)
    }

    /// Waits until the GPU has finished everything submitted so far.
    pub fn wait(&self) -> Result<(), Error> {
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map(drop)
            .map_err(|e| Error::new("the GPU stopped responding", e))
    }
}

fn instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle())
}

/// A frame that is not drawn yet.
pub struct WindowFrame(wgpu::SurfaceTexture);

pub struct WindowTarget {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl WindowTarget {
    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    pub fn resize(&mut self, gpu: &Gpu, size: (u32, u32)) {
        if size.0 > 0 && size.1 > 0 {
            (self.config.width, self.config.height) = size;
            self.surface.configure(&gpu.device, &self.config);
        }
    }

    /// Waits until the screen can take another frame. None if the window cannot take
    /// one just now, which is normal while it is hidden or being resized.
    ///
    /// Whatever is read after this is as new as it can be when the frame is seen.
    pub fn next(&mut self, gpu: &Gpu) -> Result<Option<WindowFrame>, Error> {
        use wgpu::CurrentSurfaceTexture as Frame;
        match self.surface.get_current_texture() {
            Frame::Success(frame) | Frame::Suboptimal(frame) => Ok(Some(WindowFrame(frame))),
            Frame::Timeout | Frame::Occluded => Ok(None),
            Frame::Outdated => {
                self.surface.configure(&gpu.device, &self.config);
                Ok(None)
            }
            Frame::Lost => Err(Error::new("cannot draw to the window", "surface lost")),
            Frame::Validation => Err(Error::new("cannot draw to the window", "invalid setup")),
        }
    }

    /// Draws and shows a frame.
    pub fn draw(&self, gpu: &Gpu, renderer: &mut Renderer, camera: &Camera, frame: WindowFrame) {
        let WindowFrame(frame) = frame;
        renderer.draw(
            gpu,
            camera,
            &frame.texture.create_view(&Default::default()),
            self.size(),
        );
        gpu.queue.present(frame);
    }
}

/// An 8-bit sRGB image with alpha.
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Image {
    pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

    pub fn save_png(&self, path: &Path) -> Result<(), Error> {
        let fail =
            |e: &dyn fmt::Display| Error::new(&format!("cannot write {}", path.display()), e);
        let file = File::create(path).map_err(|e| fail(&e))?;
        let mut encoder = png::Encoder::new(BufWriter::new(file), self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let mut writer = encoder.write_header().map_err(|e| fail(&e))?;
        writer.write_image_data(&self.pixels).map_err(|e| fail(&e))
    }
}

pub(crate) fn read_texture(gpu: &Gpu, texture: &wgpu::Texture) -> Result<Image, Error> {
    let (width, height) = (texture.width(), texture.height());
    let row = (width * 4) as usize;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: (padded * height as usize) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded as u32),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    // A failed mapping also makes get_mapped_range fail, which is reported below.
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    gpu.wait()?;
    let data = buffer
        .slice(..)
        .get_mapped_range()
        .map_err(|e| Error::new("cannot read the image back", e))?;
    let pixels = data
        .chunks_exact(padded)
        .flat_map(|r| &r[..row])
        .copied()
        .collect();
    Ok(Image {
        width,
        height,
        pixels,
    })
}
