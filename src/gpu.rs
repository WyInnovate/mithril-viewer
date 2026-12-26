#![allow(unsafe_op_in_unsafe_fn)]

use std::{cell::Cell, num::NonZeroU32, rc::Rc};

use glow::HasContext;
use glutin::{
    config::{Config, ConfigTemplateBuilder},
    context::{ContextApi, ContextAttributesBuilder, PossiblyCurrentContext, Version},
    display::GetGlDisplay,
    prelude::*,
    surface::{Surface, SwapInterval, WindowSurface},
};
use glutin_winit::{ApiPreference, DisplayBuilder, GlWindow, finalize_window};
use image::RgbaImage;
use winit::{
    event_loop::ActiveEventLoop,
    raw_window_handle::HasWindowHandle,
    window::{Window, WindowAttributes},
};

pub const HEADER: usize = 0;
pub const SIDEBAR: usize = 1;
pub const MENU: usize = 2;
pub const TOAST: usize = 3;
pub const BG: usize = 4;
pub const BLACK: usize = 5;
pub const WHITE: usize = 6;
pub const BAR: usize = 7;
pub const DIALOG: usize = 8;
pub const EMPTY: usize = 9;
pub const RATIOS: usize = 10;
pub const LOADING: usize = 11;
const OVERLAYS: usize = 12;

const VERT: &str = r#"#version 300 es
uniform vec4 u_rect;
uniform vec2 u_res;
uniform float u_angle;
uniform vec2 u_xform;
out vec2 v_uv;
void main() {
    vec2 c = vec2(float(gl_VertexID & 1), float((gl_VertexID >> 1) & 1));
    v_uv = c;
    vec2 local = (c - 0.5) * u_rect.zw;
    if (u_xform.x != 0.0) {
        float bcs = cos(u_xform.x);
        float bsn = sin(u_xform.x);
        local = vec2(local.x * bcs - local.y * bsn, local.x * bsn + local.y * bcs);
    }
    if (u_xform.y > 0.5) {
        local.x = -local.x;
    }
    float cs = cos(u_angle);
    float sn = sin(u_angle);
    vec2 rot = vec2(local.x * cs - local.y * sn, local.x * sn + local.y * cs);
    vec2 p = u_rect.xy + 0.5 * u_rect.zw + rot;
    gl_Position = vec4(p.x / u_res.x * 2.0 - 1.0, 1.0 - p.y / u_res.y * 2.0, 0.0, 1.0);
}
"#;

const FRAG: &str = r#"#version 300 es
precision highp float;
uniform sampler2D u_tex;
uniform float u_alpha;
uniform vec2 u_res;
uniform float u_corner;
uniform float u_checker;
uniform float u_bgra;
uniform vec3 u_chk0;
uniform vec3 u_chk1;
in vec2 v_uv;
out vec4 o_color;
void main() {
    vec4 c = texture(u_tex, v_uv);
    if (u_bgra > 0.5) {
        c = c.bgra;
    }
    if (u_checker > 0.5) {
        uvec2 grid = uvec2(gl_FragCoord.xy) / 12u;
        float check = float((grid.x + grid.y) & 1u);
        vec3 chk = mix(u_chk0, u_chk1, check);
        c.rgb = mix(chk, c.rgb, c.a);
        c.a = 1.0;
    }
    float a = c.a * u_alpha;
    if (u_corner > 0.0) {
        vec2 p = vec2(gl_FragCoord.x, u_res.y - gl_FragCoord.y) - 0.5 * u_res;
        vec2 q = abs(p) - (0.5 * u_res - vec2(u_corner));
        float d = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - u_corner;
        a *= clamp(0.5 - d, 0.0, 1.0);
    }
    o_color = vec4(c.rgb, a);
}
"#;

struct Tex {
    id: glow::Texture,
    w: i32,
    h: i32,
    mip: bool,
}

pub struct Gpu {
    gl: glow::Context,
    ctx: PossiblyCurrentContext,
    surface: Surface<WindowSurface>,
    program: glow::Program,
    vao: glow::VertexArray,
    u_rect: Option<glow::UniformLocation>,
    u_res: Option<glow::UniformLocation>,
    u_alpha: Option<glow::UniformLocation>,
    u_angle: Option<glow::UniformLocation>,
    u_xform: Option<glow::UniformLocation>,
    u_corner: Option<glow::UniformLocation>,
    u_checker: Option<glow::UniformLocation>,
    u_chk0: Option<glow::UniformLocation>,
    u_chk1: Option<glow::UniformLocation>,
    u_bgra: Option<glow::UniformLocation>,
    max_tex: u32,
    win: (u32, u32),
    transparent: bool,
    image: Option<Tex>,
    overlays: [Option<Tex>; OVERLAYS],
    #[cfg(not(target_endian = "little"))]
    scratch_rgba: Vec<u8>,
}

fn try_create_surface(
    el: &ActiveEventLoop,
    attrs: WindowAttributes,
    want_alpha: bool,
    pref: ApiPreference,
) -> Result<
    (
        Window,
        Surface<WindowSurface>,
        PossiblyCurrentContext,
        Config,
        bool,
    ),
    String,
> {
    let attrs = attrs.with_transparent(want_alpha);
    let template = if want_alpha {
        ConfigTemplateBuilder::new().with_alpha_size(8)
    } else {
        ConfigTemplateBuilder::new()
    };
    let found_alpha = Cell::new(false);
    let (window, config) = DisplayBuilder::new()
        .with_window_attributes(Some(attrs.clone()))
        .with_preference(pref)
        .build(el, template, |configs| {
            let mut first = None;
            for c in configs {
                if want_alpha && c.supports_transparency().unwrap_or(false) {
                    found_alpha.set(true);
                    return c;
                }
                if first.is_none() {
                    first = Some(c);
                }
            }
            first.expect("no OpenGL configuration available")
        })
        .map_err(|e| e.to_string())?;
    let window = match window {
        Some(w) => w,
        None => finalize_window(el, attrs, &config).map_err(|e| e.to_string())?,
    };

    let display = config.display();
    let raw = window.window_handle().ok().map(|h| h.as_raw());
    let ctx_attrs = ContextAttributesBuilder::new()
        .with_context_api(ContextApi::Gles(Some(Version::new(3, 0))))
        .build(raw);
    let surf_attrs = window
        .build_surface_attributes(Default::default())
        .map_err(|e| e.to_string())?;

    let (surface, ctx) = unsafe {
        let not_current = display
            .create_context(&config, &ctx_attrs)
            .map_err(|e| format!("OpenGL ES 3.0 context: {e}"))?;
        let surface = display
            .create_window_surface(&config, &surf_attrs)
            .map_err(|e| e.to_string())?;
        let ctx = not_current
            .make_current(&surface)
            .map_err(|e| e.to_string())?;
        (surface, ctx)
    };

    let transparent = want_alpha && found_alpha.get();
    Ok((window, surface, ctx, config, transparent))
}

impl Gpu {
    pub fn new(
        el: &ActiveEventLoop,
        attrs: WindowAttributes,
    ) -> Result<(Rc<Window>, Self), String> {
        let attempts = [
            (true, ApiPreference::PreferEgl),
            (false, ApiPreference::PreferEgl),
            (false, ApiPreference::FallbackEgl),
        ];
        let mut last_err = String::new();
        let mut created = None;
        for (want_alpha, pref) in attempts {
            match try_create_surface(el, attrs.clone(), want_alpha, pref) {
                Ok(res) => {
                    created = Some(res);
                    break;
                }
                Err(e) => last_err = e,
            }
        }
        let (window, surface, ctx, config, transparent) = created.ok_or(last_err)?;
        let display = config.display();

        let _ = surface.set_swap_interval(&ctx, SwapInterval::Wait(NonZeroU32::new(1).unwrap()));

        let gl =
            unsafe { glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s)) };
        let (
            program,
            vao,
            u_rect,
            u_res,
            u_alpha,
            u_angle,
            u_xform,
            u_corner,
            u_checker,
            u_chk0,
            u_chk1,
            u_bgra,
            max_tex,
        ) = unsafe {
            let program = build_program(&gl)?;
            let vao = gl.create_vertex_array()?;
            let u_rect = gl.get_uniform_location(program, "u_rect");
            let u_res = gl.get_uniform_location(program, "u_res");
            let u_alpha = gl.get_uniform_location(program, "u_alpha");
            let u_angle = gl.get_uniform_location(program, "u_angle");
            let u_xform = gl.get_uniform_location(program, "u_xform");
            let u_corner = gl.get_uniform_location(program, "u_corner");
            let u_checker = gl.get_uniform_location(program, "u_checker");
            let u_chk0 = gl.get_uniform_location(program, "u_chk0");
            let u_chk1 = gl.get_uniform_location(program, "u_chk1");
            let u_bgra = gl.get_uniform_location(program, "u_bgra");
            let max_tex = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(1024) as u32;
            (
                program, vao, u_rect, u_res, u_alpha, u_angle, u_xform, u_corner, u_checker, u_chk0, u_chk1,
                u_bgra, max_tex,
            )
        };

        let gpu = Self {
            gl,
            ctx,
            surface,
            program,
            vao,
            u_rect,
            u_res,
            u_alpha,
            u_angle,
            u_xform,
            u_corner,
            u_checker,
            u_chk0,
            u_chk1,
            u_bgra,
            max_tex,
            win: (1, 1),
            transparent,
            image: None,
            overlays: Default::default(),
            #[cfg(not(target_endian = "little"))]
            scratch_rgba: Vec::new(),
        };
        Ok((Rc::new(window), gpu))
    }

    pub fn is_transparent(&self) -> bool {
        self.transparent
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if let (Some(w), Some(h)) = (NonZeroU32::new(w), NonZeroU32::new(h)) {
            self.surface.resize(&self.ctx, w, h);
        }
    }

    pub fn max_texture_size(&self) -> u32 {
        self.max_tex
    }

    pub fn set_image(&mut self, img: &RgbaImage) {
        self.upload_image(img, true);
    }

    /// Upload a static image whose texture-size downscale (if any) was already prepared off the UI thread.
    pub fn set_image_prepared(&mut self, img: &RgbaImage, prepared: Option<&RgbaImage>) {
        if let Some(p) = prepared {
            unsafe {
                upload(
                    &self.gl,
                    &mut self.image,
                    p.width() as i32,
                    p.height() as i32,
                    p.as_raw(),
                    true,
                );
            }
        } else {
            self.set_image(img);
        }
    }

    pub fn set_anim_frame(&mut self, img: &RgbaImage) {
        self.upload_image(img, false);
    }

    fn upload_image(&mut self, img: &RgbaImage, mip: bool) {
        let (w, h) = img.dimensions();
        let tmp;
        let img = if w.max(h) > self.max_tex {
            let k = self.max_tex as f32 / w.max(h) as f32;
            tmp = downsample_rgba(
                img,
                ((w as f32 * k) as u32).max(1),
                ((h as f32 * k) as u32).max(1),
            );
            &tmp
        } else {
            img
        };
        unsafe {
            upload(
                &self.gl,
                &mut self.image,
                img.width() as i32,
                img.height() as i32,
                img.as_raw(),
                mip,
            );
        }
    }

    pub fn set_overlay(&mut self, slot: usize, px: &[u32], w: u32, h: u32) {
        #[cfg(target_endian = "little")]
        unsafe {
            // On little-endian, 0xAARRGGBB lays out as [BB, GG, RR, AA]; shader swaps .bgra when u_bgra > 0.5.
            let bytes = std::slice::from_raw_parts(px.as_ptr().cast::<u8>(), px.len() * 4);
            upload(&self.gl, &mut self.overlays[slot], w as i32, h as i32, bytes, false);
        }
        #[cfg(not(target_endian = "little"))]
        {
            self.scratch_rgba.clear();
            self.scratch_rgba.reserve(px.len() * 4);
            for &p in px {
                self.scratch_rgba.extend_from_slice(&[
                    (p >> 16) as u8,
                    (p >> 8) as u8,
                    p as u8,
                    (p >> 24) as u8,
                ]);
            }
            unsafe {
                upload(
                    &self.gl,
                    &mut self.overlays[slot],
                    w as i32,
                    h as i32,
                    &self.scratch_rgba,
                    false,
                )
            }
        }
    }

    pub fn overlay_size(&self, slot: usize) -> Option<(i32, i32)> {
        self.overlays[slot].as_ref().map(|t| (t.w, t.h))
    }

    pub fn begin(&mut self, w: u32, h: u32, corner: f32) {
        self.win = (w, h);
        let eff_corner = if self.transparent { corner } else { 0.0 };
        unsafe {
            let gl = &self.gl;
            gl.viewport(0, 0, w as i32, h as i32);
            gl.disable(glow::SCISSOR_TEST);
            gl.clear_color(0.0, 0.0, 0.0, if self.transparent { 0.0 } else { 1.0 });
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.enable(glow::BLEND);
            gl.blend_func_separate(
                glow::SRC_ALPHA,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
            );
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            gl.active_texture(glow::TEXTURE0);
            gl.uniform_2_f32(self.u_res.as_ref(), w as f32, h as f32);
            gl.uniform_1_f32(self.u_corner.as_ref(), eff_corner);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_image(
        &self,
        rect: (f32, f32, f32, f32),
        clip: (i32, i32, u32, u32),
        alpha: f32,
        angle: f32,
        base_rot: f32,
        flipped: bool,
        checker: bool,
        is_light: bool,
    ) {
        let Some(tex) = &self.image else { return };
        unsafe {
            self.gl.enable(glow::SCISSOR_TEST);
            self.gl.scissor(
                clip.0,
                self.win.1 as i32 - (clip.1 + clip.3 as i32),
                clip.2 as i32,
                clip.3 as i32,
            );
            if checker {
                self.gl.uniform_1_f32(self.u_checker.as_ref(), 1.0);
                if is_light {
                    self.gl
                        .uniform_3_f32(self.u_chk0.as_ref(), 0.86, 0.88, 0.92);
                    self.gl
                        .uniform_3_f32(self.u_chk1.as_ref(), 0.94, 0.95, 0.98);
                } else {
                    self.gl
                        .uniform_3_f32(self.u_chk0.as_ref(), 0.18, 0.20, 0.24);
                    self.gl
                        .uniform_3_f32(self.u_chk1.as_ref(), 0.24, 0.26, 0.31);
                }
            } else {
                self.gl.uniform_1_f32(self.u_checker.as_ref(), 0.0);
            }
            self.gl.bind_texture(glow::TEXTURE_2D, Some(tex.id));
            self.gl
                .uniform_4_f32(self.u_rect.as_ref(), rect.0, rect.1, rect.2, rect.3);
            self.gl.uniform_1_f32(self.u_alpha.as_ref(), alpha);
            self.gl.uniform_1_f32(self.u_angle.as_ref(), angle);
            self.gl.uniform_2_f32(self.u_xform.as_ref(), base_rot, if flipped { 1.0 } else { 0.0 });
            self.gl.uniform_1_f32(self.u_bgra.as_ref(), 0.0);
            self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            self.gl.uniform_1_f32(self.u_checker.as_ref(), 0.0);
            self.gl.disable(glow::SCISSOR_TEST);
        }
    }

    pub fn draw_overlay(&self, slot: usize, x: i32, y: i32, alpha: f32) {
        if let Some(tex) = &self.overlays[slot] {
            self.quad(
                tex,
                (x as f32, y as f32, tex.w as f32, tex.h as f32),
                alpha,
                0.0,
            );
        }
    }

    pub fn draw_overlay_scaled(&self, slot: usize, rect: (f32, f32, f32, f32), alpha: f32) {
        if let Some(tex) = &self.overlays[slot] {
            self.quad(tex, rect, alpha, 0.0);
        }
    }

    pub fn present(&self) {
        let _ = self.surface.swap_buffers(&self.ctx);
    }

    fn quad(&self, tex: &Tex, r: (f32, f32, f32, f32), alpha: f32, angle: f32) {
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(tex.id));
            self.gl
                .uniform_4_f32(self.u_rect.as_ref(), r.0, r.1, r.2, r.3);
            self.gl.uniform_1_f32(self.u_alpha.as_ref(), alpha);
            self.gl.uniform_1_f32(self.u_angle.as_ref(), angle);
            self.gl.uniform_2_f32(self.u_xform.as_ref(), 0.0, 0.0);
            self.gl.uniform_1_f32(self.u_bgra.as_ref(), if cfg!(target_endian = "little") { 1.0 } else { 0.0 });
            self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
    }
}

unsafe fn upload(
    gl: &glow::Context,
    slot: &mut Option<Tex>,
    w: i32,
    h: i32,
    rgba: &[u8],
    mip: bool,
) {
    let reuse = matches!(slot, Some(t) if t.w == w && t.h == h && t.mip == mip);
    if reuse {
        let t = slot.as_ref().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(t.id));
        gl.tex_sub_image_2d(
            glow::TEXTURE_2D,
            0,
            0,
            0,
            w,
            h,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(rgba)),
        );
    } else {
        if let Some(old) = slot.take() {
            gl.delete_texture(old.id);
        }
        let id = gl.create_texture().expect("failed to create texture");
        gl.bind_texture(glow::TEXTURE_2D, Some(id));
        let min = if mip {
            glow::LINEAR_MIPMAP_LINEAR
        } else {
            glow::LINEAR
        };
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, min as i32);
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(rgba)),
        );
        *slot = Some(Tex { id, w, h, mip });
    }
    if mip {
        gl.generate_mipmap(glow::TEXTURE_2D);
    }
}

unsafe fn build_program(gl: &glow::Context) -> Result<glow::Program, String> {
    let program = gl.create_program()?;
    let mut shaders = Vec::new();
    for (kind, src) in [(glow::VERTEX_SHADER, VERT), (glow::FRAGMENT_SHADER, FRAG)] {
        let sh = gl.create_shader(kind)?;
        gl.shader_source(sh, src);
        gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh) {
            return Err(gl.get_shader_info_log(sh));
        }
        gl.attach_shader(program, sh);
        shaders.push(sh);
    }
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        return Err(gl.get_program_info_log(program));
    }
    for sh in shaders {
        gl.detach_shader(program, sh);
        gl.delete_shader(sh);
    }
    Ok(program)
}

// Row-streaming area box downsampler into RGBA8 so >max_tex images avoid imageops::resize's f32 full-frame buffer.
// Fast path: precomputed area weights, per-pixel 4-channel SIMD, and row-parallel workers.
struct FastTaps {
    start: Vec<u32>,
    w: Vec<[f32; 3]>,
    span: Vec<f32>,
}

impl FastTaps {
    fn new(src: u32, dst: u32) -> Option<Self> {
        let srcf = src as f32;
        let scale = srcf / dst as f32;
        let mut start = Vec::with_capacity(dst as usize);
        let mut w = Vec::with_capacity(dst as usize);
        let mut span = Vec::with_capacity(dst as usize);
        for d in 0..dst {
            let s0 = d as f32 * scale;
            let s1 = ((d + 1) as f32 * scale).min(srcf);
            let i0 = (s0.floor() as u32).min(src - 1);
            let i1 = (s1.ceil() as u32).clamp(i0 + 1, src);
            let taps = (i1 - i0) as usize;
            if taps > 3 {
                return None;
            }
            let mut weights = [0.0f32; 3];
            for (k, slot) in weights.iter_mut().enumerate().take(taps) {
                let i = i0 + k as u32;
                let hi = s1.min((i + 1) as f32);
                let lo = s0.max(i as f32);
                *slot = (hi - lo).max(0.0);
            }
            start.push(i0);
            w.push(weights);
            span.push((s1 - s0).max(f32::EPSILON));
        }
        Some(Self { start, w, span })
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn add_row_scalar(row: &[u8], xt: &FastTaps, acc: &mut [f32], wy: f32) {
    let last_px = row.len() - 4;
    for dx in 0..xt.start.len() {
        let p0 = xt.start[dx] as usize * 4;
        let p1 = (p0 + 4).min(last_px);
        let p2 = (p0 + 8).min(last_px);
        let w = xt.w[dx];
        let mut s0 = row[p0] as f32 * w[0];
        let mut s1 = row[p0 + 1] as f32 * w[0];
        let mut s2 = row[p0 + 2] as f32 * w[0];
        let mut s3 = row[p0 + 3] as f32 * w[0];
        s0 += row[p1] as f32 * w[1];
        s1 += row[p1 + 1] as f32 * w[1];
        s2 += row[p1 + 2] as f32 * w[1];
        s3 += row[p1 + 3] as f32 * w[1];
        s0 += row[p2] as f32 * w[2];
        s1 += row[p2 + 1] as f32 * w[2];
        s2 += row[p2 + 2] as f32 * w[2];
        s3 += row[p2 + 3] as f32 * w[2];
        let o = dx * 4;
        acc[o] += s0 * wy;
        acc[o + 1] += s1 * wy;
        acc[o + 2] += s2 * wy;
        acc[o + 3] += s3 * wy;
    }
}

#[cfg(target_arch = "x86_64")]
fn add_row_sse2(row: &[u8], xt: &FastTaps, acc: &mut [f32], wy: f32) {
    use std::arch::x86_64::*;
    let last_px = row.len() - 4;
    let row_ptr = row.as_ptr();
    let acc_ptr = acc.as_mut_ptr();
    // SAFETY: `start` entries are clamped to `src - 1` and `p1`/`p2` are clamped to `last_px`,
    // so every 4-byte pixel load and 4-float acc access stays inside the row/acc slices.
    unsafe {
        let zero = _mm_setzero_si128();
        let wyv = _mm_set1_ps(wy);
        for dx in 0..xt.start.len() {
            let p0 = *xt.start.get_unchecked(dx) as usize * 4;
            let p1 = (p0 + 4).min(last_px);
            let p2 = (p0 + 8).min(last_px);
            let w = *xt.w.get_unchecked(dx);
            let mut sum = _mm_setzero_ps();
            for (p, wk) in [(p0, w[0]), (p1, w[1]), (p2, w[2])] {
                let px = (row_ptr.add(p) as *const i32).read_unaligned();
                let v = _mm_cvtsi32_si128(px);
                let lo = _mm_unpacklo_epi8(v, zero);
                let u32v = _mm_unpacklo_epi16(lo, zero);
                let f = _mm_cvtepi32_ps(u32v);
                sum = _mm_add_ps(sum, _mm_mul_ps(f, _mm_set1_ps(wk)));
            }
            let ap = acc_ptr.add(dx * 4);
            let a = _mm_loadu_ps(ap);
            _mm_storeu_ps(ap, _mm_add_ps(a, _mm_mul_ps(sum, wyv)));
        }
    }
}

#[inline]
fn add_row(row: &[u8], xt: &FastTaps, acc: &mut [f32], wy: f32) {
    #[cfg(target_arch = "x86_64")]
    add_row_sse2(row, xt, acc, wy);
    #[cfg(not(target_arch = "x86_64"))]
    add_row_scalar(row, xt, acc, wy);
}

pub(crate) fn downsample_rgba(src: &RgbaImage, dst_w: u32, dst_h: u32) -> RgbaImage {
    let (sw, sh) = src.dimensions();
    let dst_w = dst_w.max(1);
    let dst_h = dst_h.max(1);
    let (Some(xt), Some(yt)) = (FastTaps::new(sw, dst_w), FastTaps::new(sh, dst_h)) else {
        return downsample_rgba_generic(src, dst_w, dst_h);
    };

    let raw = src.as_raw();
    let row_stride = sw as usize * 4;
    let width4 = dst_w as usize * 4;
    let dst_rows = dst_h as usize;
    let mut out = vec![0u8; width4 * dst_rows];
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(dst_rows)
        .max(1);
    let rows_per = dst_rows.div_ceil(threads);

    let process = |base_row: usize, out_chunk: &mut [u8]| {
        let mut acc = vec![0.0f32; width4];
        for (i, dst_row) in out_chunk.chunks_exact_mut(width4).enumerate() {
            let dy = base_row + i;
            acc.fill(0.0);
            let ys = yt.start[dy] as usize;
            let yw = yt.w[dy];
            for (k, &wy) in yw.iter().enumerate() {
                if wy == 0.0 {
                    continue;
                }
                let y = (ys + k).min(sh as usize - 1);
                let row = &raw[y * row_stride..(y + 1) * row_stride];
                add_row(row, &xt, &mut acc, wy);
            }
            let yspan = yt.span[dy];
            for dx in 0..dst_w as usize {
                let inv = 1.0 / (xt.span[dx] * yspan);
                let o = dx * 4;
                dst_row[o] = (acc[o] * inv).round().clamp(0.0, 255.0) as u8;
                dst_row[o + 1] = (acc[o + 1] * inv).round().clamp(0.0, 255.0) as u8;
                dst_row[o + 2] = (acc[o + 2] * inv).round().clamp(0.0, 255.0) as u8;
                dst_row[o + 3] = (acc[o + 3] * inv).round().clamp(0.0, 255.0) as u8;
            }
        }
    };

    if threads == 1 {
        process(0, &mut out);
    } else {
        std::thread::scope(|s| {
            for (chunk_idx, chunk) in out.chunks_mut(rows_per * width4).enumerate() {
                let base_row = chunk_idx * rows_per;
                let p = &process;
                s.spawn(move || p(base_row, chunk));
            }
        });
    }

    RgbaImage::from_raw(dst_w, dst_h, out).expect("downsample buffer size mismatch")
}

// Fallback for downscale ratios above 2x (more than 3 taps per axis).
fn downsample_rgba_generic(src: &RgbaImage, dst_w: u32, dst_h: u32) -> RgbaImage {
    let (sw, sh) = src.dimensions();
    let dst_w = dst_w.max(1);
    let dst_h = dst_h.max(1);
    let sx = sw as f32 / dst_w as f32;
    let sy = sh as f32 / dst_h as f32;

    let x_spans: Vec<(u32, u32, f32, f32)> = (0..dst_w)
        .map(|dx| {
            let x0 = dx as f32 * sx;
            let x1 = ((dx + 1) as f32 * sx).min(sw as f32);
            let ix0 = (x0.floor() as u32).min(sw - 1);
            let ix1 = (x1.ceil() as u32).clamp(ix0 + 1, sw);
            (ix0, ix1, x0, x1)
        })
        .collect();

    let raw = src.as_raw();
    let row_stride = sw as usize * 4;
    let mut out = vec![0u8; dst_w as usize * dst_h as usize * 4];
    let mut acc = vec![[0.0f32; 4]; dst_w as usize];

    for dy in 0..dst_h {
        let y0 = dy as f32 * sy;
        let y1 = ((dy + 1) as f32 * sy).min(sh as f32);
        let iy0 = (y0.floor() as u32).min(sh - 1);
        let iy1 = (y1.ceil() as u32).clamp(iy0 + 1, sh);
        let dy_span = (y1 - y0).max(f32::EPSILON);
        acc.fill([0.0; 4]);

        for y in iy0..iy1 {
            let wy = (y1.min((y + 1) as f32) - y0.max(y as f32)).max(0.0);
            let row = &raw[y as usize * row_stride..(y as usize + 1) * row_stride];
            for (dx, &(ix0, ix1, x0, x1)) in x_spans.iter().enumerate() {
                let mut sum = [0.0f32; 4];
                for x in ix0..ix1 {
                    let wx = (x1.min((x + 1) as f32) - x0.max(x as f32)).max(0.0);
                    let o = x as usize * 4;
                    sum[0] += row[o] as f32 * wx;
                    sum[1] += row[o + 1] as f32 * wx;
                    sum[2] += row[o + 2] as f32 * wx;
                    sum[3] += row[o + 3] as f32 * wx;
                }
                let a = &mut acc[dx];
                a[0] += sum[0] * wy;
                a[1] += sum[1] * wy;
                a[2] += sum[2] * wy;
                a[3] += sum[3] * wy;
            }
        }

        let dst_row =
            &mut out[dy as usize * dst_w as usize * 4..(dy as usize + 1) * dst_w as usize * 4];
        for (dx, a) in acc.iter().enumerate() {
            let &(_, _, x0, x1) = &x_spans[dx];
            let inv = 1.0 / ((x1 - x0).max(f32::EPSILON) * dy_span);
            let o = dx * 4;
            dst_row[o] = (a[0] * inv).round().clamp(0.0, 255.0) as u8;
            dst_row[o + 1] = (a[1] * inv).round().clamp(0.0, 255.0) as u8;
            dst_row[o + 2] = (a[2] * inv).round().clamp(0.0, 255.0) as u8;
            dst_row[o + 3] = (a[3] * inv).round().clamp(0.0, 255.0) as u8;
        }
    }

    RgbaImage::from_raw(dst_w, dst_h, out).expect("downsample buffer size mismatch")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_downsample_rgba_preserves_color_and_edges() {
        let solid = RgbaImage::from_pixel(135, 241, image::Rgba([200, 120, 40, 180]));
        let ds = downsample_rgba(&solid, 93, 163);
        assert_eq!(ds.dimensions(), (93, 163));
        for p in ds.pixels() {
            assert_eq!(p.0, [200, 120, 40, 180]);
        }

        let mut split = RgbaImage::new(4, 2);
        for x in 0..4 {
            let c = if x < 2 { [255, 0, 0, 255] } else { [0, 0, 255, 128] };
            for y in 0..2 {
                split.put_pixel(x, y, image::Rgba(c));
            }
        }
        let ds2 = downsample_rgba(&split, 2, 1);
        assert_eq!(ds2.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(ds2.get_pixel(1, 0).0, [0, 0, 255, 128]);
    }

    #[test]
    fn test_downsample_rgba_fast_matches_generic() {
        let mut img = RgbaImage::new(97, 131);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgba([(x * 7) as u8, (y * 13) as u8, (x ^ y) as u8, 255 - x as u8]);
        }
        for (w, h) in [(60, 80), (33, 47), (97, 131), (4, 3)] {
            let fast = downsample_rgba(&img, w, h);
            let generic = downsample_rgba_generic(&img, w, h);
            assert_eq!(fast.as_raw(), generic.as_raw(), "mismatch at {w}x{h}");
        }
    }
}
