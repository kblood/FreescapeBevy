//! Headless CPU rasterizer for **self visual verification**.
//!
//! The workflow rule is "never open the GUI window from an agent shell", which
//! left every visual check with the user. This module renders an area's
//! first-person view to a BMP file with no window, no GPU and no Bevy
//! initialisation, so the agent can literally *look* at its own work (the
//! `read` tool displays BMP/PNG). It is a verification instrument, not the
//! game's render path (the game uses Bevy/wgpu); it shares `geom::Tri`
//! geometry and the `EGA_PALETTE` colours so what it shows matches the data.
//!
//! Flat shading (one colour per triangle), z-buffered, with near-plane
//! clipping — enough to verify camera orientation, geometry, layout and
//! (later) portal placement. Invoked via `freescape-engine --render-view`.

use crate::geom::Tri;
use crate::palette::EGA_PALETTE;

/// 4x4 matrix, row-major `m[row][col]`; column-vector convention (`M * v`).
pub type Mat4 = [[f32; 4]; 4];

fn ident() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// Matrix product `a * b` (apply b first, then a).
fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = ident();
    for i in 0..4 {
        for j in 0..4 {
            let mut s = 0.0;
            for k in 0..4 {
                s += a[i][k] * b[k][j];
            }
            r[i][j] = s;
        }
    }
    r
}

fn translate(x: f32, y: f32, z: f32) -> Mat4 {
    let mut m = ident();
    m[0][3] = x;
    m[1][3] = y;
    m[2][3] = z;
    m
}

/// Right-handed rotation about Y. `yaw = 0` looks down -Z; +yaw turns toward -X.
fn rot_y(t: f32) -> Mat4 {
    let (s, c) = t.sin_cos();
    [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// Right-handed rotation about X. +pitch looks up.
fn rot_x(t: f32) -> Mat4 {
    let (s, c) = t.sin_cos();
    [[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// OpenGL-style perspective projection. `fov_y` in radians.
fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov_y * 0.5).tan();
    let mut m = [[0.0; 4]; 4];
    m[0][0] = f / aspect;
    m[1][1] = f;
    m[2][2] = (far + near) / (near - far);
    m[2][3] = (2.0 * far * near) / (near - far);
    m[3][2] = -1.0;
    m
}

/// World → camera view matrix. Camera at `pos`, looking down -Z at yaw=pitch=0.
fn view(pos: [f32; 3], yaw: f32, pitch: f32) -> Mat4 {
    let t = translate(-pos[0], -pos[1], -pos[2]);
    let ry = rot_y(-yaw);
    let rx = rot_x(-pitch);
    mul(&rx, &mul(&ry, &t))
}

fn xform(m: &Mat4, v: [f32; 4]) -> [f32; 4] {
    let mut r = [0.0; 4];
    for i in 0..4 {
        let mut s = 0.0;
        for j in 0..4 {
            s += m[i][j] * v[j];
        }
        r[i] = s;
    }
    r
}

/// Sutherland–Hodgman clip of a convex polygon against the near plane
/// (`z + w >= 0` in clip space). Returns 3 or 4 clip-space vertices.
fn clip_near(verts: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let n = verts.len();
    let mut out: Vec<[f32; 4]> = Vec::with_capacity(n + 1);
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        let da = a[2] + a[3];
        let db = b[2] + b[3];
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            out.push([
                a[0] + t * (b[0] - a[0]),
                a[1] + t * (b[1] - a[1]),
                a[2] + t * (b[2] - a[2]),
                a[3] + t * (b[3] - a[3]),
            ]);
        }
    }
    out
}

/// An RGB frame buffer with a z-buffer, top-down rows.
pub struct Raster {
    pub w: usize,
    pub h: usize,
    /// `w*h*3` bytes, row 0 = top, BGR order omitted here (stored RGB).
    pub rgb: Vec<u8>,
    /// `w*h` depth (ndc z); larger = farther. Initialised to +inf.
    depth: Vec<f32>,
}

impl Raster {
    pub fn new(w: usize, h: usize) -> Self {
        Raster {
            w,
            h,
            rgb: vec![0; w * h * 3],
            depth: vec![f32::INFINITY; w * h],
        }
    }

    /// Fill with a sky colour; reset the z-buffer.
    pub fn clear(&mut self, sky: [u8; 3]) {
        for px in self.rgb.chunks_mut(3) {
            px[0] = sky[0];
            px[1] = sky[1];
            px[2] = sky[2];
        }
        for d in self.depth.iter_mut() {
            *d = f32::INFINITY;
        }
    }

    #[inline]
    fn pixel(&mut self, x: isize, y: isize, z: f32, colour: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.w as isize || y >= self.h as isize {
            return;
        }
        let idx = y as usize * self.w + x as usize;
        if z < self.depth[idx] {
            self.depth[idx] = z;
            let o = idx * 3;
            self.rgb[o] = colour[0];
            self.rgb[o + 1] = colour[1];
            self.rgb[o + 2] = colour[2];
        }
    }

    /// Draw one triangle given in **clip space** (x, y, z, w) with an RGB colour.
    /// Clips against the near plane, perspective-divides, and rasterises with a
    /// z-buffer. Depth is interpolated linearly in screen space (fine for the
    /// axis-aligned Freescape geometry; good enough for verification).
    pub fn triangle(&mut self, mut clip: [[f32; 4]; 3], colour: [u8; 3]) {
        let clipped = clip_near(&clip);
        if clipped.len() < 3 {
            return;
        }
        // Perspective-divide to screen space; fan-triangulate the polygon.
        let mut scr: Vec<[f32; 3]> = Vec::with_capacity(clipped.len());
        for v in &clipped {
            let w = v[3];
            if w <= 1e-6 {
                return; // degenerate / behind camera after clip
            }
            let ndc_x = v[0] / w;
            let ndc_y = v[1] / w;
            let ndc_z = v[2] / w;
            let sx = (ndc_x + 1.0) * 0.5 * self.w as f32;
            let sy = (1.0 - ndc_y) * 0.5 * self.h as f32;
            scr.push([sx, sy, ndc_z]);
        }
        for i in 1..(scr.len() - 1) {
            self.raster_tri(scr[0], scr[i], scr[i + 1], colour);
        }
    }

    fn raster_tri(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], colour: [u8; 3]) {
        let min_x = a[0].max(0.0).min(b[0]).min(c[0]).floor().max(0.0) as isize;
        let max_x = a[0].max(b[0]).max(c[0]).ceil().min(self.w as f32) as isize;
        let min_y = a[1].max(0.0).min(b[1]).min(c[1]).floor().max(0.0) as isize;
        let max_y = a[1].max(b[1]).max(c[1]).ceil().min(self.h as f32) as isize;
        if min_x >= max_x || min_y >= max_y {
            return;
        }
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 1e-9 {
            return; // degenerate
        }
        let inv_area = 1.0 / area;
        for y in min_y..max_y {
            for x in min_x..max_x {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                // Edge functions (barycentric-ish).
                let w0 = ((b[0] - px) * (c[1] - py) - (c[0] - px) * (b[1] - py)) * inv_area;
                let w1 = ((c[0] - px) * (a[1] - py) - (a[0] - px) * (c[1] - py)) * inv_area;
                let w2 = 1.0 - w0 - w1;
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    self.pixel(x, y, z, colour);
                }
            }
        }
    }

    /// Write a 24-bit BMP (bottom-up rows, 4-byte padded). The `read` tool
    /// displays BMP, so the agent can view its own render.
    pub fn save_bmp(&self, path: &str) -> std::io::Result<()> {
        use std::io::Write;
        let row_bytes = self.w * 3;
        let padded = (row_bytes + 3) / 4 * 4;
        let img_size = padded * self.h as usize;
        let file_size = 54 + img_size;
        let mut f = std::fs::File::create(path)?;
        // BITMAPFILEHEADER (14 bytes).
        f.write_all(b"BM")?;
        f.write_all(&(file_size as u32).to_le_bytes())?;
        f.write_all(&[0u8; 4])?; // reserved
        f.write_all(&(54u32).to_le_bytes())?; // pixel data offset
        // BITMAPINFOHEADER (40 bytes).
        f.write_all(&(40u32).to_le_bytes())?;
        f.write_all(&(self.w as u32).to_le_bytes())?;
        f.write_all(&(self.h as u32).to_le_bytes())?; // positive = bottom-up
        f.write_all(&(1u16).to_le_bytes())?; // planes
        f.write_all(&(24u16).to_le_bytes())?; // bpp
        f.write_all(&(0u32).to_le_bytes())?; // BI_RGB
        f.write_all(&(img_size as u32).to_le_bytes())?;
        f.write_all(&(0u32).to_le_bytes())?; // x ppm
        f.write_all(&(0u32).to_le_bytes())?; // y ppm
        f.write_all(&(0u32).to_le_bytes())?; // colours used
        f.write_all(&(0u32).to_le_bytes())?; // important
        // Pixel data: bottom-up rows, BGR, padded.
        let mut pad = vec![0u8; padded - row_bytes];
        for y in (0..self.h).rev() {
            let mut row = Vec::with_capacity(row_bytes);
            for x in 0..self.w {
                let o = (y * self.w + x) * 3;
                row.push(self.rgb[o + 2]); // B
                row.push(self.rgb[o + 1]); // G
                row.push(self.rgb[o]); // R
            }
            f.write_all(&row)?;
            f.write_all(&pad)?;
        }
        Ok(())
    }
}

/// Build a full model-view-projection matrix from camera parameters.
/// `yaw_deg`/`pitch_deg`/`fov_deg` in degrees; `aspect` = width/height.
/// yaw=0 looks down -Z, +yaw turns toward -X, +pitch looks up.
pub fn camera_mvp(
    pos: [f32; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    fov_deg: f32,
    aspect: f32,
    near: f32,
    far: f32,
) -> Mat4 {
    let proj = perspective(fov_deg.to_radians(), aspect, near, far);
    let view = view(pos, yaw_deg.to_radians(), pitch_deg.to_radians());
    mul(&proj, &view)
}

/// Apply the full MVP to each `Tri` and draw it. `sky` fills the background.
/// Returns the frame buffer.
pub fn render(
    tris: &[Tri],
    mvp: &Mat4,
    sky: [u8; 3],
    w: usize,
    h: usize,
) -> Raster {
    let mut r = Raster::new(w, h);
    r.clear(sky);
    for t in tris {
        let mut clip = [[0.0; 4]; 3];
        for i in 0..3 {
            let v = t.v[i];
            clip[i] = xform(mvp, [v[0], v[1], v[2], 1.0]);
        }
        let c = EGA_PALETTE[(t.colour as usize) % 16];
        let rgb = [
            (c[0].clamp(0.0, 1.0) * 255.0) as u8,
            (c[1].clamp(0.0, 1.0) * 255.0) as u8,
            (c[2].clamp(0.0, 1.0) * 255.0) as u8,
        ];
        r.triangle(clip, rgb);
    }
    r
}

/// Project a world point to screen pixels (x right, y down — same row
/// convention as `Raster::rgb`). `None` when the point is behind the near
/// plane, so callers can reject degenerate/invisible quads.
pub fn project(mvp: &Mat4, p: [f32; 3], w_px: usize, h_px: usize) -> Option<[f32; 2]> {
    let c = xform(mvp, [p[0], p[1], p[2], 1.0]);
    if c[3] <= 0.001 {
        return None;
    }
    let ndc_x = c[0] / c[3];
    let ndc_y = c[1] / c[3];
    let sx = (ndc_x * 0.5 + 0.5) * w_px as f32;
    let sy = (1.0 - (ndc_y * 0.5 + 0.5)) * h_px as f32;
    if !sx.is_finite() || !sy.is_finite() {
        return None;
    }
    // Clamp far-off-screen projections: points hugging the camera plane
    // project to enormous coordinates that made downstream hulls
    // NaN/degenerate (whole-screen aperture measured 0 window px). The
    // clamp keeps the silhouette directionally right for the visible part.
    let lim = 10.0;
    Some([
        sx.clamp(-lim * w_px as f32, (lim + 1.0) * w_px as f32),
        sy.clamp(-lim * h_px as f32, (lim + 1.0) * h_px as f32),
    ])
}