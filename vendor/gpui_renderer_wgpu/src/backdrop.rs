// Changed for TripView: see TripView's Cargo.toml. Apache-2.0, see LICENSE-APACHE.
//! TripView test: lets another renderer (the map) draw on GPUI's own device, and puts the
//! texture it drew under the interface, with no copy through the CPU.
use parking_lot::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone)]
pub struct SharedGpu { pub instance: wgpu::Instance, pub adapter: wgpu::Adapter, pub device: wgpu::Device, pub queue: wgpu::Queue }

/// In a browser what belongs to the graphics device may not go to another thread.
struct Here<T>(T);
// SAFETY: there is one thread there: `gpui_platform` is built without `multithreaded` for the browser.
#[cfg(all(target_family = "wasm", not(target_feature = "atomics")))]
unsafe impl<T> Send for Here<T> {}
static GPU: Mutex<Here<Option<SharedGpu>>> = Mutex::new(Here(None));
static BACKDROP: Mutex<Here<Option<(wgpu::TextureView, [f32; 4])>>> = Mutex::new(Here(None));
static VERSION: AtomicU64 = AtomicU64::new(0);

/// GPUI's GPU, once its first window has one.
pub fn shared_gpu() -> Option<SharedGpu> { GPU.lock().0.clone() }
pub(crate) fn share(gpu: SharedGpu) { BACKDROP.lock().0 = None; GPU.lock().0 = Some(gpu); }
static SAVES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// In a browser: the card that saves power, instead of the fastest.
pub fn save_power(yes: bool) { SAVES.store(yes, Ordering::Relaxed) }
#[cfg(target_family = "wasm")]
pub(crate) fn power() -> wgpu::PowerPreference { if SAVES.load(Ordering::Relaxed) { wgpu::PowerPreference::LowPower } else { wgpu::PowerPreference::HighPerformance } }
static WHEN_LOST: Mutex<Option<fn()>> = Mutex::new(None);
/// Called when the graphics device is gone for good, such as after a fault of the driver.
pub fn when_lost(call: fn()) { *WHEN_LOST.lock() = Some(call) }
pub(crate) fn lost() { let call = *WHEN_LOST.lock(); if let Some(call) = call { call() } }
/// The texture to show under the interface, at x, y, width, height in device pixels.
pub fn set_backdrop(view: wgpu::TextureView, rect: [f32; 4]) {
    BACKDROP.lock().0 = Some((view, rect));
    VERSION.fetch_add(1, Ordering::Relaxed);
}

const SHADER: &str = "
@group(0) @binding(0) var image: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
struct Rect { origin: vec4<f32> }
@group(0) @binding(1) var<uniform> rect: Rect;
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4(textureLoad(image, vec2<i32>(at.xy - rect.origin.xy), 0).rgb, 1.0);
}";

pub(crate) struct Backdrop { pipeline: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, uniform: wgpu::Buffer, format: wgpu::TextureFormat, group: Option<(u64, wgpu::BindGroup, [f32; 4])> }

impl Backdrop {
    pub fn prepare(this: &mut Option<Self>, device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, depth: wgpu::TextureFormat) {
        let current = BACKDROP.lock();
        let current = &current.0;
        let Some((view, rect)) = current.as_ref() else { *this = None; return };
        if this.as_ref().is_none_or(|b| b.format != format) { *this = Some(Self::new(device, format, depth)) }
        let Some(backdrop) = this else { return };
        let version = VERSION.load(Ordering::Relaxed);
        if backdrop.group.as_ref().is_some_and(|g| g.0 == version) { return }
        queue.write_buffer(&backdrop.uniform, 0, bytemuck::cast_slice(rect));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("backdrop"), layout: &backdrop.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 1, resource: backdrop.uniform.as_entire_binding() },
            ],
        });
        backdrop.group = Some((version, group, *rect));
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, width: u32, height: u32) {
        let Some((_, group, [x, y, w, h])) = &self.group else { return };
        let (x, y) = ((*x as u32).min(width), (*y as u32).min(height));
        let (w, h) = ((*w as u32).min(width - x), (*h as u32).min(height - y));
        if w == 0 || h == 0 { return }
        pass.set_scissor_rect(x, y, w, h);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
        pass.set_scissor_rect(0, 0, width, height);
    }

    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, depth: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("backdrop"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, count: None,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false } },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, count: None,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None } },
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("backdrop"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("backdrop"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("backdrop"), layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState { format: depth, depth_write_enabled: Some(false), depth_compare: Some(wgpu::CompareFunction::Always), stencil: Default::default(), bias: Default::default() }),
            multisample: Default::default(), multiview_mask: None, cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("backdrop"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        Self { pipeline, layout, uniform, format, group: None }
    }
}

/// Test aid: when the file named by GPUI_SHOT + ".want" exists, the next frame is also written there.
pub(crate) fn shot_wanted() -> Option<String> {
    let path = std::env::var("GPUI_SHOT").ok()?;
    std::fs::remove_file(format!("{path}.want")).ok()?;
    Some(path)
}
pub(crate) fn save(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture, path: &str) {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * 4).next_multiple_of(256);
    let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut e = device.create_command_encoder(&Default::default());
    e.copy_texture_to_buffer(texture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, texture.size());
    queue.submit([e.finish()]);
    out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    if let Ok(data) = out.slice(..).get_mapped_range() {
        let pixels: Vec<u8> = data.chunks(row as usize).flat_map(|r| r[..(w * 4) as usize].to_vec()).collect();
        let _ = std::fs::write(format!("{path}-{w}x{h}-{:?}.raw", texture.format()), pixels);
    }
}
