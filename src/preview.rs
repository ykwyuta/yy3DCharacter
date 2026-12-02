use crate::{
    mesh::{Mesh, Vec3},
    model::Result,
};

#[derive(Clone, Copy)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub portrait: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.23,
            pitch: 0.065,
            zoom: 1.0,
            portrait: false,
        }
    }
}

pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Frame {
    pub fn png(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, self.width as u32, self.height as u32);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let rgb: Vec<_> = self
                .pixels
                .iter()
                .flat_map(|pixel| [(pixel >> 16) as u8, (pixel >> 8) as u8, *pixel as u8])
                .collect();
            encoder.write_header()?.write_image_data(&rgb)?;
        }
        Ok(bytes)
    }
}

struct Point {
    x: f32,
    y: f32,
    depth: f32,
    light: f32,
}

pub fn render_smooth(mesh: &Mesh, camera: Camera, width: usize, height: usize) -> Frame {
    let source = render(mesh, camera, width * 2, height * 2);
    let mut pixels = Vec::with_capacity(width * height);
    for rows in source.pixels.chunks_exact(width * 4) {
        let (upper, lower) = rows.split_at(width * 2);
        for (a, b) in upper.chunks_exact(2).zip(lower.chunks_exact(2)) {
            let samples = [a[0], a[1], b[0], b[1]];
            let average = |shift: u32| {
                ((samples
                    .iter()
                    .map(|sample| (sample >> shift) & 0xff)
                    .sum::<u32>()
                    + 2)
                    / 4)
                    << shift
            };
            pixels.push(average(16) | average(8) | average(0));
        }
    }
    Frame {
        width,
        height,
        pixels,
    }
}

pub fn render(mesh: &Mesh, camera: Camera, width: usize, height: usize) -> Frame {
    let (sin_yaw, cos_yaw) = camera.yaw.sin_cos();
    let (sin_pitch, cos_pitch) = camera.pitch.sin_cos();
    let view = Vec3(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);
    let right = Vec3(cos_yaw, 0.0, -sin_yaw);
    let up = view.cross(right);
    let max_height = mesh
        .surfaces
        .iter()
        .flat_map(|s| s.vertices.iter().map(|v| v.position.1))
        .fold(0.0, f32::max);
    let target = Vec3(
        0.0,
        max_height * if camera.portrait { 0.883 } else { 0.50 },
        0.0,
    );
    let framing_height = (max_height * 0.63 + 1.67 * 0.37).max(max_height * 0.94);
    let mut scale = (height as f32 * 0.81 / framing_height).min(width as f32 * 0.95);
    if camera.portrait {
        scale = (height as f32 * 2.58 / max_height).min(width as f32 * 2.42 / max_height);
    }
    scale *= camera.zoom;
    let origin_x = width as f32 * 0.5;
    let origin_y = if camera.portrait {
        height as f32 * 0.50
    } else {
        height as f32 * 0.895 - target.1 * cos_pitch * scale / camera.zoom
    };
    let floor_y = origin_y + target.1 * cos_pitch * scale;

    let mut frame = Frame {
        width,
        height,
        pixels: backdrop(
            width,
            height,
            floor_y,
            camera.portrait,
            scale,
            sin_pitch,
            mesh.illustrated,
        ),
    };
    let mut z_buffer = vec![f32::NEG_INFINITY; width * height];
    let key = (right * -0.49 + up * 0.80 + view * 0.59).unit();
    let rim = (right * 0.85 + up * 0.19 - view * 0.50).unit();
    for surface in &mesh.surfaces {
        let points: Vec<_> = surface
            .vertices
            .iter()
            .map(|v| {
                let position = v.position - target;
                let key_light = v.normal.dot(key).max(0.0);
                let rim_light = v.normal.dot(rim).max(0.0);
                let light = if mesh.illustrated {
                    (0.84 + 0.18 * key_light + 0.05 * rim_light) * v.tone
                } else {
                    (0.66 + 0.36 * key_light + 0.13 * rim_light) * v.tone
                };
                Point {
                    x: origin_x + position.dot(right) * scale,
                    y: origin_y - position.dot(up) * scale,
                    depth: position.dot(view),
                    light,
                }
            })
            .collect();
        let rgb = surface.color.0.map(f32::from);
        for triangle in &surface.triangles {
            let [a, b, c] = triangle.map(|i| &points[i as usize]);
            let area = edge(a, b, c.x, c.y);
            if area >= -0.0001 {
                continue;
            }
            let left = a.x.min(b.x).min(c.x).floor().max(0.0) as usize;
            let top = a.y.min(b.y).min(c.y).floor().max(0.0) as usize;
            let right = (a.x.max(b.x).max(c.x).ceil() as usize).min(width);
            let bottom = (a.y.max(b.y).max(c.y).ceil() as usize).min(height);
            let inv_area = area.recip();
            for y in top..bottom {
                for x in left..right {
                    let sample_x = x as f32 + 0.5;
                    let sample_y = y as f32 + 0.5;
                    let wa = edge(b, c, sample_x, sample_y) * inv_area;
                    let wb = edge(c, a, sample_x, sample_y) * inv_area;
                    let wc = 1.0 - wa - wb;
                    if wa >= -0.00001 && wb >= -0.00001 && wc >= -0.00001 {
                        let depth = a.depth * wa + b.depth * wb + c.depth * wc;
                        let i = y * width + x;
                        if depth > z_buffer[i] {
                            z_buffer[i] = depth;
                            let light = a.light * wa + b.light * wb + c.light * wc;
                            frame.pixels[i] = pixel(rgb.map(|channel| channel * light));
                        }
                    }
                }
            }
        }
    }
    if mesh.illustrated {
        ink_edges(&mut frame, &z_buffer);
    }
    frame
}

fn ink_edges(frame: &mut Frame, depth: &[f32]) {
    let (width, height) = (frame.width, frame.height);
    let radius = (height / 730).clamp(1, 3);
    if width <= 2 * radius || height <= 2 * radius {
        return;
    }
    for y in radius..height - radius {
        for x in radius..width - radius {
            let i = y * width + x;
            let depth_here = depth[i];
            if !depth_here.is_finite() {
                continue;
            }
            let other_side = [
                i - radius,
                i + radius,
                i - width * radius,
                i + width * radius,
            ]
            .into_iter()
            .map(|j| depth[j])
            .fold(f32::INFINITY, f32::min);
            let shade = if !other_side.is_finite() {
                0.52
            } else if depth_here - other_side > 0.035 {
                0.80
            } else {
                continue;
            };
            let rgb = frame.pixels[i].to_be_bytes();
            frame.pixels[i] = pixel([
                f32::from(rgb[1]) * shade + 12.0 * (1.0 - shade),
                f32::from(rgb[2]) * shade + 8.0 * (1.0 - shade),
                f32::from(rgb[3]) * shade + 9.0 * (1.0 - shade),
            ]);
        }
    }
}

fn edge(a: &Point, b: &Point, x: f32, y: f32) -> f32 {
    (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x)
}

fn pixel(channels: [f32; 3]) -> u32 {
    let [r, g, b] = channels.map(|c| c.clamp(0.0, 255.0) as u32);
    (r << 16) | (g << 8) | b
}

fn backdrop(
    width: usize,
    height: usize,
    floor: f32,
    portrait: bool,
    scale: f32,
    pitch: f32,
    illustrated: bool,
) -> Vec<u32> {
    let mut pixels = Vec::with_capacity(width * height);
    let grid_width = width as f32;
    let grid_height = height as f32;
    let shadow_width = (scale * 0.31).max(1.0);
    let shadow_depth = (scale * (0.022 + pitch.abs() * 0.12)).max(1.0);
    for y in 0..height {
        let py = y as f32 / grid_height - 0.43;
        let shadow_y = (y as f32 - floor) / shadow_depth;
        for x in 0..width {
            let px = x as f32 / grid_width - 0.5;
            let glow = (1.0 - px * px * 2.7 - py * py * 2.4).max(0.0);
            let shadow_x = px * grid_width / shadow_width;
            let s = (1.0 - shadow_x * shadow_x - shadow_y * shadow_y).max(0.0);
            let shadow = if portrait { 0.0 } else { 26.0 * s * s };
            let backdrop = if illustrated {
                [
                    197.0 + 18.0 * glow,
                    191.0 + 19.0 * glow,
                    189.0 + 19.0 * glow,
                ]
            } else {
                [33.0 + 68.0 * glow, 34.0 + 46.0 * glow, 53.0 + 54.0 * glow]
            };
            pixels.push(pixel(backdrop.map(|channel| channel - shadow)));
        }
    }
    pixels
}
