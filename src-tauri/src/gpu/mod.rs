pub mod renderer;
pub mod typography;
pub mod video_bg;

#[derive(Debug, Clone, Copy)]
pub struct GlassLensSpec {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub radius: f32,
    pub bezel: f32,
    pub tint_amt: f32,
    pub opacity: f32,
    pub clip: [f32; 4], // left, top, right, bottom in DIPs
}

impl GlassLensSpec {
    pub fn new(x: f32, y: f32, w: f32, h: f32, radius: f32, bezel: f32, tint_amt: f32, opacity: f32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            radius,
            bezel,
            tint_amt,
            opacity,
            clip: [-1e5, -1e5, 1e5, 1e5],
        }
    }

    pub fn clipped(mut self, clip: [f32; 4]) -> Self {
        self.clip = clip;
        self
    }
}
