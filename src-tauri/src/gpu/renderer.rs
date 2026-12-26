use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::gpu::GlassLensSpec;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use windows::core::Interface;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_IGNORE, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F,
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_OPEN, D2D1_PIXEL_FORMAT, D2D_RECT_F,
    D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory, ID2D1Factory1, ID2D1Layer,
    ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, D2D1_CAP_STYLE_ROUND,
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP, D2D1_ELLIPSE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_LAYER_PARAMETERS1, D2D1_LINE_JOIN_ROUND,
    D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
    D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader,
    ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11Texture2D,
    ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_RENDER_TARGET,
    D3D11_BIND_SHADER_RESOURCE, D3D11_BUFFER_DESC, D3D11_COMPARISON_NEVER,
    D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_MAP_WRITE_DISCARD, D3D11_SAMPLER_DESC, D3D11_SDK_VERSION, D3D11_SUBRESOURCE_DATA,
    D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_USAGE_DEFAULT,
    D3D11_USAGE_DYNAMIC, D3D11_USAGE_STAGING, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows_numerics::{Matrix3x2, Vector2};

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct SceneConstants {
    pub res_dip: [f32; 2],
    pub img_size: [f32; 2],
    pub dpr: f32,
    pub time: f32,
    pub pointer_dip: [f32; 2],
    pub brightness: f32,
    pub scene_mode: i32,
    pub low_ram: i32,
    pub _pad: f32,
    pub ripples: [[f32; 4]; 8],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct BlurConstants {
    texel_step: [f32; 2],
    _pad: [f32; 2],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct GlassConstants {
    pub rects: [[f32; 4]; 64],
    pub styles: [[f32; 4]; 64],
    pub clips: [[f32; 4]; 64],
    pub pixel_res: [f32; 2],
    pub dpr_glass: f32,
    pub glass_intensity: f32,
    pub pointer_glass: [f32; 2],
    pub blur_scale: f32,
    pub lens_count: i32,
    pub theme_tint: [f32; 4],
    pub theme_rim: [f32; 4],
}

impl Default for GlassConstants {
    fn default() -> Self {
        Self {
            rects: [[0.0; 4]; 64],
            styles: [[0.0; 4]; 64],
            clips: [[-1e5, -1e5, 1e5, 1e5]; 64],
            pixel_res: [1280.0, 720.0],
            dpr_glass: 1.0,
            glass_intensity: 0.55,
            pointer_glass: [500.0, 300.0],
            blur_scale: 1.0,
            lens_count: 0,
            theme_tint: [0.06, 0.09, 0.14, 0.35],
            theme_rim: [1.0, 1.0, 1.0, 1.0],
        }
    }
}

pub struct OffscreenRT {
    pub tex: ID3D11Texture2D,
    pub rtv: ID3D11RenderTargetView,
    pub srv: ID3D11ShaderResourceView,
    pub width: u32,
    pub height: u32,
}

struct CachedBitmap {
    bmp: ID2D1Bitmap1,
}

pub struct GpuCore {
    pub d3d_dev: ID3D11Device,
    pub d3d_ctx: ID3D11DeviceContext,
    pub dxgi_factory: IDXGIFactory2,
    pub d2d_factory: ID2D1Factory1,
    pub d2d_dev: ID2D1Device,
    pub d2d_ctx: ID2D1DeviceContext,
    pub d2d_rt: ID2D1RenderTarget,
    pub typo: TypographyEngine,
    pub assets_root: PathBuf,

    vs_full: ID3D11VertexShader,
    ps_scene: ID3D11PixelShader,
    ps_blur_h: ID3D11PixelShader,
    ps_blur_v: ID3D11PixelShader,
    ps_glass: ID3D11PixelShader,
    sampler: ID3D11SamplerState,
    cb_scene: ID3D11Buffer,
    cb_blur: ID3D11Buffer,
    cb_glass: ID3D11Buffer,

    bg_tex: Option<ID3D11Texture2D>,
    bg_srv: Option<ID3D11ShaderResourceView>,
    pub bg_size: [f32; 2],
    loaded_bg_key: String,

    brush_cache: HashMap<u32, ID2D1SolidColorBrush>,
    pub round_stroke: ID2D1StrokeStyle,
    avatar_cache: HashMap<String, CachedBitmap>,
    avatar_lru: VecDeque<String>,
    thumb_cache: HashMap<String, CachedBitmap>,
    thumb_lru: VecDeque<String>,
    thumb_req_tx: Option<Sender<(String, PathBuf)>>,
    thumb_done_rx: Option<Receiver<(String, u32, u32, Vec<u8>)>>,
    thumb_pending: HashSet<String>,
    thumb_failed: HashSet<String>,
    in_d2d_pass: std::cell::Cell<bool>,
    last_blur_sig: std::cell::Cell<u64>,
}

pub struct SwapChainTarget {
    pub swap_chain: IDXGISwapChain1,
    pub width: u32,
    pub height: u32,
    pub dpr: f32,
    pub back_tex: ID3D11Texture2D,
    pub back_rtv: ID3D11RenderTargetView,
    pub d2d_target: ID2D1Bitmap1,
    pub scene_rt: Option<OffscreenRT>,
    pub blur_rt_a: Option<OffscreenRT>,
    pub blur_rt_b: Option<OffscreenRT>,
}

fn create_dynamic_cb<T>(dev: &ID3D11Device) -> Result<ID3D11Buffer, String> {
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: ((std::mem::size_of::<T>() + 15) & !15) as u32,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        ..Default::default()
    };
    let mut buf = None;
    unsafe { dev.CreateBuffer(&desc, None, Some(&mut buf)) }
        .map_err(|e| format!("CreateBuffer CB failed: {e}"))?;
    buf.ok_or_else(|| "Empty CB buffer".into())
}

fn create_offscreen_rt(dev: &ID3D11Device, w: u32, h: u32) -> Result<OffscreenRT, String> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w.max(1),
        Height: h.max(1),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
        ..Default::default()
    };
    let mut tex = None;
    unsafe { dev.CreateTexture2D(&desc, None, Some(&mut tex)) }
        .map_err(|e| format!("CreateTexture2D RT failed: {e}"))?;
    let tex = tex.ok_or_else(|| "Empty RT tex".to_string())?;
    let mut rtv = None;
    unsafe { dev.CreateRenderTargetView(&tex, None, Some(&mut rtv)) }
        .map_err(|e| format!("CreateRTV failed: {e}"))?;
    let mut srv = None;
    unsafe { dev.CreateShaderResourceView(&tex, None, Some(&mut srv)) }
        .map_err(|e| format!("CreateSRV failed: {e}"))?;
    Ok(OffscreenRT {
        tex,
        rtv: rtv.unwrap(),
        srv: srv.unwrap(),
        width: w.max(1),
        height: h.max(1),
    })
}

impl GpuCore {
    pub fn new(assets_root: &Path) -> Result<Self, String> {
        let levels = [D3D_FEATURE_LEVEL_11_0];
        let mut dev_opt = None;
        let mut ctx_opt = None;

        let res = unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut dev_opt),
                None,
                Some(&mut ctx_opt),
            )
        };
        if res.is_err() {
            unsafe {
                D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_WARP,
                    Default::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    Some(&levels),
                    D3D11_SDK_VERSION,
                    Some(&mut dev_opt),
                    None,
                    Some(&mut ctx_opt),
                )
            }
            .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;
        }

        let d3d_dev = dev_opt.ok_or_else(|| "No ID3D11Device".to_string())?;
        let d3d_ctx = ctx_opt.ok_or_else(|| "No ID3D11DeviceContext".to_string())?;
        let dxgi_dev: IDXGIDevice = d3d_dev.cast().map_err(|e| format!("IDXGIDevice: {e}"))?;
        let adapter = unsafe { dxgi_dev.GetAdapter().map_err(|e| format!("GetAdapter: {e}"))? };
        let dxgi_factory: IDXGIFactory2 =
            unsafe { adapter.GetParent().map_err(|e| format!("IDXGIFactory2: {e}"))? };

        let d2d_factory: ID2D1Factory1 =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }
                .map_err(|e| format!("D2D1CreateFactory: {e}"))?;
        let d2d_dev = unsafe {
            d2d_factory
                .CreateDevice(&dxgi_dev)
                .map_err(|e| format!("D2D CreateDevice: {e}"))?
        };
        let d2d_ctx = unsafe {
            d2d_dev
                .CreateDeviceContext(windows::Win32::Graphics::Direct2D::D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .map_err(|e| format!("CreateDeviceContext: {e}"))?
        };
        let d2d_rt: ID2D1RenderTarget = d2d_ctx.cast().map_err(|e| format!("ID2D1RenderTarget: {e}"))?;
        unsafe {
            d2d_rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }

        let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            ..Default::default()
        };
        let round_stroke = unsafe {
            ID2D1Factory::CreateStrokeStyle(&d2d_factory, &stroke_props, None)
                .map_err(|e| format!("CreateStrokeStyle: {e}"))?
        };

        let vs_bytes: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/fullscreen_vs.cso"));
        let ps_scene_b: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/scene_ps.cso"));
        let ps_bh_b: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/blur_h_ps.cso"));
        let ps_bv_b: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/blur_v_ps.cso"));
        let ps_glass_b: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/glass_ps.cso"));

        let mut vs_full = None;
        unsafe { d3d_dev.CreateVertexShader(vs_bytes, None, Some(&mut vs_full)) }
            .map_err(|e| format!("CreateVS: {e}"))?;
        let mut ps_scene = None;
        unsafe { d3d_dev.CreatePixelShader(ps_scene_b, None, Some(&mut ps_scene)) }
            .map_err(|e| format!("CreatePS scene: {e}"))?;
        let mut ps_blur_h = None;
        unsafe { d3d_dev.CreatePixelShader(ps_bh_b, None, Some(&mut ps_blur_h)) }
            .map_err(|e| format!("CreatePS blur_h: {e}"))?;
        let mut ps_blur_v = None;
        unsafe { d3d_dev.CreatePixelShader(ps_bv_b, None, Some(&mut ps_blur_v)) }
            .map_err(|e| format!("CreatePS blur_v: {e}"))?;
        let mut ps_glass = None;
        unsafe { d3d_dev.CreatePixelShader(ps_glass_b, None, Some(&mut ps_glass)) }
            .map_err(|e| format!("CreatePS glass: {e}"))?;

        let samp_desc = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            ComparisonFunc: D3D11_COMPARISON_NEVER,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        let mut sampler = None;
        unsafe { d3d_dev.CreateSamplerState(&samp_desc, Some(&mut sampler)) }
            .map_err(|e| format!("CreateSamplerState: {e}"))?;

        let cb_scene = create_dynamic_cb::<SceneConstants>(&d3d_dev)?;
        let cb_blur = create_dynamic_cb::<BlurConstants>(&d3d_dev)?;
        let cb_glass = create_dynamic_cb::<GlassConstants>(&d3d_dev)?;

        let typo = TypographyEngine::new(assets_root)?;

        let mut core = Self {
            d3d_dev,
            d3d_ctx,
            dxgi_factory,
            d2d_factory,
            d2d_dev,
            d2d_ctx,
            d2d_rt,
            typo,
            assets_root: assets_root.to_path_buf(),
            vs_full: vs_full.unwrap(),
            ps_scene: ps_scene.unwrap(),
            ps_blur_h: ps_blur_h.unwrap(),
            ps_blur_v: ps_blur_v.unwrap(),
            ps_glass: ps_glass.unwrap(),
            sampler: sampler.unwrap(),
            cb_scene,
            cb_blur,
            cb_glass,
            bg_tex: None,
            bg_srv: None,
            bg_size: [1920.0, 1080.0],
            loaded_bg_key: String::new(),
            brush_cache: HashMap::new(),
            round_stroke,
            avatar_cache: HashMap::new(),
            avatar_lru: VecDeque::new(),
            thumb_cache: HashMap::new(),
            thumb_lru: VecDeque::new(),
            thumb_req_tx: None,
            thumb_done_rx: None,
            thumb_pending: HashSet::new(),
            thumb_failed: HashSet::new(),
            in_d2d_pass: std::cell::Cell::new(false),
            last_blur_sig: std::cell::Cell::new(0),
        };
        core.upload_bg_rgba(2, 2, &[14, 22, 38, 255, 18, 28, 48, 255, 16, 26, 44, 255, 12, 20, 34, 255]);
        Ok(core)
    }

    pub fn create_hwnd_target(&self, hwnd: HWND, w_px: u32, h_px: u32, dpr: f32) -> Result<SwapChainTarget, String> {
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: w_px.max(1),
            Height: h_px.max(1),
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            ..Default::default()
        };
        let sc = unsafe {
            self.dxgi_factory
                .CreateSwapChainForHwnd(&self.d3d_dev, hwnd, &desc, None, None)
                .map_err(|e| format!("CreateSwapChainForHwnd: {e}"))?
        };
        let _ = unsafe { self.dxgi_factory.MakeWindowAssociation(hwnd, windows::Win32::Graphics::Dxgi::DXGI_MWA_NO_ALT_ENTER) };
        self.wrap_swapchain(sc, w_px.max(1), h_px.max(1), dpr, false, true)
    }

    pub fn create_composition_target(&self, w_px: u32, h_px: u32, dpr: f32) -> Result<SwapChainTarget, String> {
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: w_px.max(1),
            Height: h_px.max(1),
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        let sc = unsafe {
            self.dxgi_factory
                .CreateSwapChainForComposition(&self.d3d_dev, &desc, None)
                .map_err(|e| format!("CreateSwapChainForComposition: {e}"))?
        };
        self.wrap_swapchain(sc, w_px.max(1), h_px.max(1), dpr, true, false)
    }

    fn wrap_swapchain(
        &self,
        swap_chain: IDXGISwapChain1,
        w_px: u32,
        h_px: u32,
        dpr: f32,
        premul_alpha: bool,
        with_glass_rts: bool,
    ) -> Result<SwapChainTarget, String> {
        let (back_tex, back_rtv, d2d_target) = self.build_backbuffer_views(&swap_chain, dpr, premul_alpha)?;
        let (scene_rt, blur_rt_a, blur_rt_b) = if with_glass_rts {
            let s = create_offscreen_rt(&self.d3d_dev, w_px, h_px)?;
            let bw = (w_px / 2).max(1);
            let bh = (h_px / 2).max(1);
            let ba = create_offscreen_rt(&self.d3d_dev, bw, bh)?;
            let bb = create_offscreen_rt(&self.d3d_dev, bw, bh)?;
            (Some(s), Some(ba), Some(bb))
        } else {
            (None, None, None)
        };
        Ok(SwapChainTarget {
            swap_chain,
            width: w_px,
            height: h_px,
            dpr,
            back_tex,
            back_rtv,
            d2d_target,
            scene_rt,
            blur_rt_a,
            blur_rt_b,
        })
    }

    fn build_backbuffer_views(
        &self,
        sc: &IDXGISwapChain1,
        dpr: f32,
        premul_alpha: bool,
    ) -> Result<(ID3D11Texture2D, ID3D11RenderTargetView, ID2D1Bitmap1), String> {
        let back_tex: ID3D11Texture2D = unsafe { sc.GetBuffer(0).map_err(|e| format!("GetBuffer: {e}"))? };
        let mut rtv = None;
        unsafe { self.d3d_dev.CreateRenderTargetView(&back_tex, None, Some(&mut rtv)) }
            .map_err(|e| format!("CreateRTV back: {e}"))?;
        let surface: IDXGISurface = back_tex.cast().map_err(|e| format!("IDXGISurface: {e}"))?;
        let bmp_props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: if premul_alpha { D2D1_ALPHA_MODE_PREMULTIPLIED } else { D2D1_ALPHA_MODE_IGNORE },
            },
            dpiX: 96.0 * dpr,
            dpiY: 96.0 * dpr,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let d2d_target = unsafe {
            self.d2d_ctx
                .CreateBitmapFromDxgiSurface(&surface, Some(&bmp_props))
                .map_err(|e| format!("CreateBitmapFromDxgiSurface: {e}"))?
        };
        Ok((back_tex, rtv.unwrap(), d2d_target))
    }

    pub fn resize_target(&self, target: &mut SwapChainTarget, w_px: u32, h_px: u32, dpr: f32, premul_alpha: bool, with_glass_rts: bool) -> Result<(), String> {
        let w = w_px.max(1);
        let h = h_px.max(1);
        if target.width == w && target.height == h && (target.dpr - dpr).abs() < 0.001 {
            return Ok(());
        }
        self.last_blur_sig.set(0);
        unsafe {
            self.d2d_ctx.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            self.d3d_ctx.PSSetShaderResources(0, Some(&[None, None]));
        }
        // Drop old references explicitly before ResizeBuffers
        target.scene_rt = None;
        target.blur_rt_a = None;
        target.blur_rt_b = None;

        // Release all outstanding buffer refs by recreating swapchain wrapper cleanly
        let placeholder_desc = D3D11_TEXTURE2D_DESC {
            Width: 1, Height: 1, MipLevels: 1, ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        let mut ptex = None;
        unsafe { self.d3d_dev.CreateTexture2D(&placeholder_desc, None, Some(&mut ptex)) }.map_err(|e| e.to_string())?;
        let ptex = ptex.unwrap();
        let mut prtv = None;
        unsafe { self.d3d_dev.CreateRenderTargetView(&ptex, None, Some(&mut prtv)) }.map_err(|e| e.to_string())?;
        let psurf: IDXGISurface = ptex.cast().map_err(|e| e.to_string())?;
        let pprops = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
            dpiX: 96.0, dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let pbmp = unsafe { self.d2d_ctx.CreateBitmapFromDxgiSurface(&psurf, Some(&pprops)) }.map_err(|e| e.to_string())?;
        target.back_tex = ptex;
        target.back_rtv = prtv.unwrap();
        target.d2d_target = pbmp;
        unsafe { self.d3d_ctx.Flush(); }

        unsafe {
            target
                .swap_chain
                .ResizeBuffers(2, w, h, DXGI_FORMAT_B8G8R8A8_UNORM, Default::default())
                .map_err(|e| format!("ResizeBuffers({w}x{h}): {e}"))?;
        }
        *target = self.wrap_swapchain(target.swap_chain.clone(), w, h, dpr, premul_alpha, with_glass_rts)?;
        Ok(())
    }

    pub fn load_bg_photo_if_needed(&mut self, key: &str, path: &Path) -> bool {
        if self.loaded_bg_key == key {
            return true;
        }
        if let Some(mut img) = open_image_by_magic(path) {
            if img.width() > 2560 || img.height() > 2560 {
                img = img.resize(2560, 2560, image::imageops::FilterType::Triangle);
            }
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let mut bgra = rgba.into_raw();
            rgba_to_bgra_in_place(&mut bgra);
            self.upload_bg_rgba(w, h, &bgra);
            self.loaded_bg_key = key.to_string();
            true
        } else {
            false
        }
    }

    pub fn set_bg_key_raw(&mut self, key: &str) {
        self.loaded_bg_key = key.to_string();
        self.last_blur_sig.set(0);
    }

    pub fn upload_bg_rgba(&mut self, w: u32, h: u32, bgra: &[u8]) {
        self.last_blur_sig.set(0);
        if w == 0 || h == 0 || bgra.len() < (w * h * 4) as usize {
            return;
        }
        let need_recreate = (self.bg_size[0] as u32 != w) || (self.bg_size[1] as u32 != h) || self.bg_tex.is_none();
        if need_recreate {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..Default::default()
            };
            let init = D3D11_SUBRESOURCE_DATA {
                pSysMem: bgra.as_ptr() as *const c_void,
                SysMemPitch: w * 4,
                SysMemSlicePitch: w * h * 4,
            };
            let mut tex = None;
            if unsafe { self.d3d_dev.CreateTexture2D(&desc, Some(&init), Some(&mut tex)) }.is_ok() {
                if let Some(t) = tex {
                    let mut srv = None;
                    if unsafe { self.d3d_dev.CreateShaderResourceView(&t, None, Some(&mut srv)) }.is_ok() {
                        self.bg_tex = Some(t);
                        self.bg_srv = srv;
                        self.bg_size = [w as f32, h as f32];
                    }
                }
            }
        } else if let Some(tex) = self.bg_tex.as_ref() {
            unsafe {
                self.d3d_ctx.UpdateSubresource(
                    tex,
                    0,
                    None,
                    bgra.as_ptr() as *const c_void,
                    w * 4,
                    0,
                );
            }
        }
    }

    pub fn render_liquid_glass_pass(
        &self,
        target: &SwapChainTarget,
        scene_cb: SceneConstants,
        mut glass_cb: GlassConstants,
        lenses: &[GlassLensSpec],
    ) {
        let (Some(scene_rt), Some(blur_a), Some(blur_b)) = (
            target.scene_rt.as_ref(),
            target.blur_rt_a.as_ref(),
            target.blur_rt_b.as_ref(),
        ) else {
            return;
        };

        let ctx = &self.d3d_ctx;
        let count = lenses.len().min(64);
        glass_cb.lens_count = count as i32;
        glass_cb.pixel_res = [target.width as f32, target.height as f32];
        glass_cb.dpr_glass = target.dpr;
        for (i, l) in lenses.iter().take(count).enumerate() {
            glass_cb.rects[i] = [l.x, l.y, l.w, l.h];
            glass_cb.styles[i] = [l.radius, l.bezel, l.tint_amt, l.opacity];
            glass_cb.clips[i] = l.clip;
        }

        write_cb(ctx, &self.cb_scene, &scene_cb);
        write_cb(ctx, &self.cb_glass, &glass_cb);

        unsafe {
            ctx.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.VSSetShader(&self.vs_full, None);
            ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));

            // Pass 1: ScenePS -> scene_rt
            set_viewport(ctx, scene_rt.width as f32, scene_rt.height as f32);
            ctx.OMSetRenderTargets(Some(&[Some(scene_rt.rtv.clone())]), None);
            ctx.PSSetShader(&self.ps_scene, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_scene.clone())]));
            let bg_srvs = [self.bg_srv.clone()];
            ctx.PSSetShaderResources(0, Some(&bg_srvs));
            ctx.Draw(3, 0);
            ctx.PSSetShaderResources(0, Some(&[None]));

            // Pass 2 & 3: Separable blur when blur_scale > 0.05 and any lens exists.
            // Static-Scene Blur Cache: skip 2-pass Gaussian blur when static photo + calm water + unchanged settings.
            let use_blur = glass_cb.blur_scale > 0.05 && count > 0;
            if use_blur {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                self.loaded_bg_key.hash(&mut hasher);
                target.width.hash(&mut hasher);
                target.height.hash(&mut hasher);
                scene_cb.brightness.to_bits().hash(&mut hasher);
                scene_cb.scene_mode.hash(&mut hasher);
                scene_cb.low_ram.hash(&mut hasher);
                scene_cb.time.to_bits().hash(&mut hasher);
                scene_cb.pointer_dip[0].to_bits().hash(&mut hasher);
                scene_cb.pointer_dip[1].to_bits().hash(&mut hasher);
                let sig = hasher.finish().max(1);
                let is_video = self.loaded_bg_key == "__video_live__";
                let ripples_active = scene_cb
                    .ripples
                    .iter()
                    .any(|r| r[3] > 0.01 && r[2] >= 0.0 && r[2] <= 2.75);
                if is_video || ripples_active || sig != self.last_blur_sig.get() {
                    let bh = BlurConstants {
                        texel_step: [1.0 / blur_a.width as f32, 1.0 / blur_a.height as f32],
                        _pad: [0.0; 2],
                    };
                    write_cb(ctx, &self.cb_blur, &bh);
                    set_viewport(ctx, blur_a.width as f32, blur_a.height as f32);
                    ctx.OMSetRenderTargets(Some(&[Some(blur_a.rtv.clone())]), None);
                    ctx.PSSetShader(&self.ps_blur_h, None);
                    ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
                    ctx.PSSetShaderResources(0, Some(&[Some(scene_rt.srv.clone())]));
                    ctx.Draw(3, 0);
                    ctx.PSSetShaderResources(0, Some(&[None]));

                    ctx.OMSetRenderTargets(Some(&[Some(blur_b.rtv.clone())]), None);
                    ctx.PSSetShader(&self.ps_blur_v, None);
                    ctx.PSSetShaderResources(0, Some(&[Some(blur_a.srv.clone())]));
                    ctx.Draw(3, 0);
                    ctx.PSSetShaderResources(0, Some(&[None]));
                    self.last_blur_sig.set(if is_video || ripples_active { 0 } else { sig });
                }
            }

            // Pass 4: Optical Glass Composite -> backbuffer
            set_viewport(ctx, target.width as f32, target.height as f32);
            ctx.OMSetRenderTargets(Some(&[Some(target.back_rtv.clone())]), None);
            ctx.PSSetShader(&self.ps_glass, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_glass.clone())]));
            ctx.PSSetShaderResources(0, Some(&[Some(scene_rt.srv.clone()), Some(blur_b.srv.clone())]));
            ctx.Draw(3, 0);
            ctx.PSSetShaderResources(0, Some(&[None, None]));
            ctx.OMSetRenderTargets(None, None);
        }
    }

    pub fn begin_d2d(&self, target: &SwapChainTarget, clear_transparent: bool) {
        self.in_d2d_pass.set(true);
        unsafe {
            self.d2d_ctx.SetDpi(96.0 * target.dpr, 96.0 * target.dpr);
            self.d2d_ctx.SetTarget(&target.d2d_target);
            self.d2d_rt.BeginDraw();
            if clear_transparent {
                let zero = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
                self.d2d_rt.Clear(Some(&zero));
            }
        }
    }

    pub fn end_d2d(&self) {
        self.in_d2d_pass.set(false);
        unsafe {
            let _ = self.d2d_rt.EndDraw(None, None);
            self.d2d_ctx.SetTarget(None);
        }
    }

    pub fn brush(&mut self, rgba: [f32; 4]) -> Option<ID2D1SolidColorBrush> {
        let key = ((rgba[0].clamp(0.0, 1.0) * 255.0) as u32)
            | (((rgba[1].clamp(0.0, 1.0) * 255.0) as u32) << 8)
            | (((rgba[2].clamp(0.0, 1.0) * 255.0) as u32) << 16)
            | (((rgba[3].clamp(0.0, 1.0) * 255.0) as u32) << 24);
        if let Some(b) = self.brush_cache.get(&key) {
            return Some(b.clone());
        }
        let col = D2D1_COLOR_F { r: rgba[0], g: rgba[1], b: rgba[2], a: rgba[3] };
        let b = unsafe { self.d2d_rt.CreateSolidColorBrush(&col, None).ok()? };
        if self.brush_cache.len() > 240 {
            self.brush_cache.clear();
        }
        self.brush_cache.insert(key, b.clone());
        Some(b)
    }

    pub fn fill_rounded(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, rgba: [f32; 4]) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(b) = self.brush(rgba) {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                radiusX: r,
                radiusY: r,
            };
            unsafe { self.d2d_rt.FillRoundedRectangle(&rr, &b); }
        }
    }

    pub fn stroke_rounded(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, rgba: [f32; 4]) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(b) = self.brush(rgba) {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                radiusX: r,
                radiusY: r,
            };
            unsafe { self.d2d_rt.DrawRoundedRectangle(&rr, &b, width, Some(&self.round_stroke)); }
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, rgba: [f32; 4]) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(b) = self.brush(rgba) {
            let el = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: r, radiusY: r };
            unsafe { self.d2d_rt.FillEllipse(&el, &b); }
        }
    }

    pub fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, width: f32, rgba: [f32; 4]) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(b) = self.brush(rgba) {
            let el = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: r, radiusY: r };
            unsafe { self.d2d_rt.DrawEllipse(&el, &b, width, Some(&self.round_stroke)); }
        }
    }

    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, rgba: [f32; 4]) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(b) = self.brush(rgba) {
            unsafe {
                self.d2d_rt.DrawLine(
                    Vector2 { X: x1, Y: y1 },
                    Vector2 { X: x2, Y: y2 },
                    &b,
                    width,
                    Some(&self.round_stroke),
                );
            }
        }
    }

    pub fn draw_arc(&mut self, cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32, width: f32, rgba: [f32; 4]) {
        if !self.in_d2d_pass.get() { return; }
        if sweep_deg.abs() < 0.2 || r <= 1.0 {
            return;
        }
        let Ok(geo) = (unsafe { self.d2d_factory.CreatePathGeometry() }) else {
            return;
        };
        let Ok(sink) = (unsafe { geo.Open() }) else {
            return;
        };
        let steps = ((sweep_deg.abs() / 6.0).ceil() as usize).clamp(4, 72);
        let rad0 = (start_deg - 90.0).to_radians();
        unsafe {
            sink.BeginFigure(
                Vector2 { X: cx + r * rad0.cos(), Y: cy + r * rad0.sin() },
                D2D1_FIGURE_BEGIN_FILLED,
            );
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                let ang = (start_deg + sweep_deg * t - 90.0).to_radians();
                sink.AddLine(Vector2 { X: cx + r * ang.cos(), Y: cy + r * ang.sin() });
            }
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            let _ = sink.Close();
        }
        if let Some(b) = self.brush(rgba) {
            unsafe { self.d2d_rt.DrawGeometry(&geo, &b, width, Some(&self.round_stroke)); }
        }
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        role: FontRole,
        size: f32,
        color: [f32; 4],
        h_align: HAlign,
        v_align: VAlign,
        wrap: bool,
        rtl: bool,
    ) {
        if !self.in_d2d_pass.get() || text.is_empty() {
            return;
        }
        let Some(layout) = self.typo.create_layout(text, role, size, h_align, v_align, wrap, rtl, w, h) else {
            return;
        };
        let Some(brush) = self.brush(color) else {
            return;
        };
        unsafe {
            self.d2d_rt.DrawTextLayout(
                Vector2 { X: x, Y: y },
                &layout,
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
            );
        }
    }

    pub fn draw_text_glow(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        role: FontRole,
        size: f32,
        color: [f32; 4],
        h_align: HAlign,
        v_align: VAlign,
    ) {
        // Subtle soft shadow behind display calligraphy for crisp legibility over bright cinema frames
        self.draw_text(
            text,
            x,
            y + 2.0,
            w,
            h,
            role,
            size,
            [0.0, 0.0, 0.0, color[3] * 0.50],
            h_align,
            v_align,
            false,
            true,
        );
        self.draw_text(text, x, y, w, h, role, size, color, h_align, v_align, false, true);
    }

    pub fn push_clip(&self, x: f32, y: f32, w: f32, h: f32) {
        if !self.in_d2d_pass.get() { return; }
        let r = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
        unsafe {
            self.d2d_rt.PushAxisAlignedClip(&r, windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }

    pub fn pop_clip(&self) {
        if !self.in_d2d_pass.get() { return; }
        unsafe { self.d2d_rt.PopAxisAlignedClip(); }
    }

    pub fn draw_circle_avatar(&mut self, rel_path: Option<&str>, cx: f32, cy: f32, radius: f32, rim_color: [f32; 4], rim_width: f32) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(rel) = rel_path {
            if let Some(bmp) = self.get_or_load_cached_bitmap(rel, true) {
                let dest = D2D_RECT_F {
                    left: cx - radius,
                    top: cy - radius,
                    right: cx + radius,
                    bottom: cy + radius,
                };
                unsafe {
                    self.d2d_rt.DrawBitmap(
                        &bmp,
                        Some(&dest),
                        1.0,
                        windows::Win32::Graphics::Direct2D::D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                        None,
                    );
                }
                if rim_width > 0.2 {
                    self.stroke_circle(cx, cy, radius, rim_width, rim_color);
                }
                return;
            }
        }
        self.fill_circle(cx, cy, radius, [0.10, 0.14, 0.22, 0.92]);
        self.stroke_circle(cx, cy, radius, rim_width.max(1.2), rim_color);
    }

    pub fn draw_thumb_rounded(&mut self, rel_path: &str, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if !self.in_d2d_pass.get() { return; }
        if let Some(bmp) = self.get_or_load_cached_bitmap(rel_path, false) {
            if let Ok(geo) = unsafe { self.d2d_factory.CreatePathGeometry() } {
                // Fast axis clip + rounded border look without expensive geometry allocations per frame
                let _ = geo;
            }
            self.push_clip(x, y, w, h);
            let dest = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
            unsafe {
                self.d2d_rt.DrawBitmap(
                    &bmp,
                    Some(&dest),
                    1.0,
                    windows::Win32::Graphics::Direct2D::D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
            self.pop_clip();
            self.stroke_rounded(x, y, w, h, r, 1.0, [1.0, 1.0, 1.0, 0.20]);
        } else {
            self.fill_rounded(x, y, w, h, r, [0.10, 0.15, 0.24, 0.85]);
        }
    }

    pub fn clear_thumb_cache(&mut self) {
        self.thumb_cache.clear();
        self.thumb_lru.clear();
        self.thumb_pending.clear();
        self.thumb_failed.clear();
    }

    pub fn poll_decoded_thumbs(&mut self) -> bool {
        let mut any = false;
        for _ in 0..8 {
            let item = match self.thumb_done_rx.as_ref() {
                Some(rx) => rx.try_recv().ok(),
                None => None,
            };
            let Some((key, w, h, bgra)) = item else {
                break;
            };
            self.thumb_pending.remove(&key);
            if w == 0 || h == 0 || bgra.len() < (w * h * 4) as usize {
                self.thumb_failed.insert(key);
                continue;
            }
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            if let Ok(bmp) = unsafe {
                self.d2d_ctx.CreateBitmap(
                    D2D_SIZE_U { width: w, height: h },
                    Some(bgra.as_ptr() as *const c_void),
                    w * 4,
                    &props,
                )
            } {
                while self.thumb_lru.len() >= 108 {
                    if let Some(old) = self.thumb_lru.pop_front() {
                        self.thumb_cache.remove(&old);
                    }
                }
                self.thumb_lru.push_back(key.clone());
                self.thumb_cache.insert(key, CachedBitmap { bmp });
                any = true;
            }
        }
        any
    }

    fn ensure_thumb_worker(&mut self) {
        if self.thumb_req_tx.is_some() {
            return;
        }
        let (req_tx, req_rx) = std::sync::mpsc::channel::<(String, PathBuf)>();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<(String, u32, u32, Vec<u8>)>();
        std::thread::spawn(move || {
            while let Ok((key, full)) = req_rx.recv() {
                if let Some(img) = open_image_by_magic(&full) {
                    let resized = img.resize_to_fill(260, 148, image::imageops::FilterType::Triangle);
                    let mut bgra = resized.to_rgba8().into_raw();
                    rgba_to_premul_bgra(&mut bgra);
                    if done_tx.send((key, 260, 148, bgra)).is_err() {
                        break;
                    }
                } else if done_tx.send((key, 0, 0, Vec::new())).is_err() {
                    break;
                }
            }
        });
        self.thumb_req_tx = Some(req_tx);
        self.thumb_done_rx = Some(done_rx);
    }

    fn get_or_load_cached_bitmap(&mut self, rel_path: &str, is_avatar: bool) -> Option<ID2D1Bitmap1> {
        if is_avatar {
            if let Some(c) = self.avatar_cache.get(rel_path) {
                return Some(c.bmp.clone());
            }
        } else {
            if let Some(c) = self.thumb_cache.get(rel_path) {
                return Some(c.bmp.clone());
            }
            if self.thumb_pending.contains(rel_path) || self.thumb_failed.contains(rel_path) {
                return None;
            }
            let full = if Path::new(rel_path).is_absolute() {
                PathBuf::from(rel_path)
            } else {
                self.assets_root.join(rel_path)
            };
            self.ensure_thumb_worker();
            if let Some(tx) = &self.thumb_req_tx {
                self.thumb_pending.insert(rel_path.to_string());
                let _ = tx.send((rel_path.to_string(), full));
            }
            return None;
        }

        let full = if Path::new(rel_path).is_absolute() {
            PathBuf::from(rel_path)
        } else {
            self.assets_root.join(rel_path)
        };
        let img = open_image_by_magic(&full)?;
        let (target_w, target_h) = (144u32, 144u32);
        let resized = img.resize_to_fill(target_w, target_h, image::imageops::FilterType::Triangle);
        let mut bgra = resized.to_rgba8().into_raw();
        apply_circular_premul_mask(&mut bgra, target_w, target_h);

        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let bmp = unsafe {
            self.d2d_ctx
                .CreateBitmap(
                    D2D_SIZE_U { width: target_w, height: target_h },
                    Some(bgra.as_ptr() as *const c_void),
                    target_w * 4,
                    &props,
                )
                .ok()?
        };

        while self.avatar_lru.len() >= 36 {
            if let Some(old) = self.avatar_lru.pop_front() {
                self.avatar_cache.remove(&old);
            }
        }
        self.avatar_lru.push_back(rel_path.to_string());
        self.avatar_cache.insert(rel_path.to_string(), CachedBitmap { bmp: bmp.clone() });

        Some(bmp)
    }

    pub fn set_identity_transform(&self) {
        unsafe { self.d2d_rt.SetTransform(&Matrix3x2::identity()); }
    }

    pub fn create_layer(&self) -> Option<ID2D1Layer> {
        unsafe { self.d2d_rt.CreateLayer(None).ok() }
    }

    pub fn push_rounded_layer(&self, layer: &ID2D1Layer, x: f32, y: f32, w: f32, h: f32, _r: f32, opacity: f32) {
        let params = D2D1_LAYER_PARAMETERS1 {
            contentBounds: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
            opacity,
            ..Default::default()
        };
        unsafe { self.d2d_ctx.PushLayer(&params, Some(layer)); }
    }

    pub fn pop_layer(&self) {
        unsafe { self.d2d_ctx.PopLayer(); }
    }

    pub fn capture_backbuffer_png(&self, target: &SwapChainTarget, out_path: &Path) -> Result<(), String> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: target.width,
            Height: target.height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_STAGING,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..Default::default()
        };
        let mut staging = None;
        unsafe { self.d3d_dev.CreateTexture2D(&desc, None, Some(&mut staging)) }
            .map_err(|e| format!("Staging texture failed: {e}"))?;
        let staging = staging.unwrap();
        unsafe {
            self.d3d_ctx.CopyResource(&staging, &target.back_tex);
            self.d3d_ctx.Flush();
        }
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe { self.d3d_ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) }
            .map_err(|e| format!("Map staging failed: {e}"))?;

        let w = target.width as usize;
        let h = target.height as usize;
        let pitch = mapped.RowPitch as usize;
        let mut rgba = vec![0u8; w * h * 4];
        let src_ptr = mapped.pData as *const u8;
        for y in 0..h {
            let src_row = unsafe { std::slice::from_raw_parts(src_ptr.add(y * pitch), w * 4) };
            let dst_row = &mut rgba[y * w * 4..(y + 1) * w * 4];
            for x in 0..w {
                let s = x * 4;
                dst_row[s] = src_row[s + 2];
                dst_row[s + 1] = src_row[s + 1];
                dst_row[s + 2] = src_row[s];
                dst_row[s + 3] = src_row[s + 3];
            }
        }
        unsafe { self.d3d_ctx.Unmap(&staging, 0); }

        if let Some(p) = out_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        image::save_buffer(out_path, &rgba, target.width, target.height, image::ColorType::Rgba8)
            .map_err(|e| format!("PNG save failed: {e}"))?;
        Ok(())
    }
}

fn write_cb<T: Copy>(ctx: &ID3D11DeviceContext, buf: &ID3D11Buffer, val: &T) {
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    if unsafe { ctx.Map(buf, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped)) }.is_ok() {
        unsafe {
            std::ptr::copy_nonoverlapping(val as *const T as *const u8, mapped.pData as *mut u8, std::mem::size_of::<T>());
            ctx.Unmap(buf, 0);
        }
    }
}

fn set_viewport(ctx: &ID3D11DeviceContext, w: f32, h: f32) {
    let vp = D3D11_VIEWPORT {
        TopLeftX: 0.0,
        TopLeftY: 0.0,
        Width: w.max(1.0),
        Height: h.max(1.0),
        MinDepth: 0.0,
        MaxDepth: 1.0,
    };
    unsafe { ctx.RSSetViewports(Some(&[vp])); }
}

fn rgba_to_bgra_in_place(buf: &mut [u8]) {
    for px in buf.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

fn rgba_to_premul_bgra(buf: &mut [u8]) {
    for px in buf.chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.0;
        let r = (px[0] as f32 * a).round() as u8;
        let g = (px[1] as f32 * a).round() as u8;
        let b = (px[2] as f32 * a).round() as u8;
        px[0] = b;
        px[1] = g;
        px[2] = r;
    }
}

fn apply_circular_premul_mask(buf: &mut [u8], w: u32, h: u32) {
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;
    let rad = (w.min(h) as f32 * 0.5) - 1.0;
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let cov = (rad + 0.75 - dist).clamp(0.0, 1.0);
            let a = (buf[idx + 3] as f32 / 255.0) * cov;
            let r = (buf[idx] as f32 * a).round() as u8;
            let g = (buf[idx + 1] as f32 * a).round() as u8;
            let b = (buf[idx + 2] as f32 * a).round() as u8;
            buf[idx] = b;
            buf[idx + 1] = g;
            buf[idx + 2] = r;
            buf[idx + 3] = (a * 255.0).round() as u8;
        }
    }
}

fn open_image_by_magic(path: &Path) -> Option<image::DynamicImage> {
    image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()
}

#[allow(dead_code)]
fn _unused_bezier_keep(_: D2D1_BEZIER_SEGMENT, _: RECT) {}
