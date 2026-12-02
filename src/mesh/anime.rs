use super::{
    ACCENT, Bind, CHEST, HAIR, HAIR_DETAIL, HEAD, INK, IRIS, IVORY, LEATHER, LEATHER_SOLE, Mesh,
    NECK, PELVIS, Ring, SHINE, SKIN, SKIRT, SPINE, TOP, TOP_DARK, Vec3, WHITE,
};
use crate::model::Character;
use std::f32::consts::{PI, TAU};

mod fabric;

impl Mesh {
    pub(super) fn petal_bob(&mut self, base: f32, h: f32, width: f32) {
        let point = |x, y, z| Vec3(x * h * width, base + y * h, z * h);
        let interior = point(0.0, 0.175, -0.023);
        let fringe = |theta: f32| {
            let (z, x) = theta.sin_cos();
            let front = z.max(0.0).powf(0.52);
            let bangs = 1.28 - 0.45 * x + 0.043 * (theta * 7.0).sin();
            let ends = 2.67 + 0.043 * (theta * 11.0 + 0.25).cos();
            ends + (bangs - ends) * front
        };
        let cap = |theta: f32, t: f32| {
            let phi = fringe(theta) * t;
            let (r, y) = phi.sin_cos();
            let (z, x) = (theta + 0.15 * t * (1.0 - t)).sin_cos();
            let curve = 1.0 + 0.44 * (-y).max(0.0);
            let sections = 1.0 + 0.046 * (theta * 11.0).cos() * (PI * t * 0.87).sin();
            let radius = r * curve * sections;
            point(
                0.018 * (1.0 - t).powi(2) + 0.177 * x * radius,
                0.181 + 0.173 * y + 0.006 * r * (theta * 9.0).cos() * t,
                -0.023 + 0.166 * z * radius,
            )
        };
        let cap_start = self.surfaces[HAIR].vertices.len();
        self.surfaces[HAIR].hair_shell(cap, interior);
        for vertex in &mut self.surfaces[HAIR].vertices[cap_start..] {
            let Vec3(x, y, z) = vertex.position - interior;
            let angle = z.atan2(x);
            let level = (y / (0.18 * h)).clamp(-1.0, 1.0);
            let reflection = (-(level - 0.39).powi(2) * 16.0).exp();
            let locks = (angle * 11.0 + 2.2 * level).cos().abs();
            vertex.tone = 0.74 + 0.17 * reflection + 0.08 * locks;
        }

        // Short raised locks follow the scalp to carry the part and silhouette around the head.
        let detail_start = self.surfaces[HAIR_DETAIL].vertices.len();
        for strand in 0..22 {
            let angle = TAU * strand as f32 / 22.0;
            let front = angle.sin().max(0.0);
            let path: Vec<_> = (0..=12)
                .map(|step| {
                    let t = step as f32 / 12.0;
                    let sweep = (0.10 + front * 0.39) * (1.0 - t).powi(2);
                    let p = cap(angle - sweep, 0.13 + 0.80 * t);
                    let radial = (p - interior).unit();
                    let radius = (0.0008 + 0.0018 * (PI * t).sin()) * h;
                    (p - radial * (radius * 0.43), radius, HEAD)
                })
                .collect();
            self.line(HAIR_DETAIL, &path);
        }
        for vertex in &mut self.surfaces[HAIR_DETAIL].vertices[detail_start..] {
            vertex.tone = if vertex.position.1 > base + 0.215 * h {
                0.77
            } else {
                0.72
            };
        }

        // The pair is on her anatomical left: positive X in the front view.
        for row in [0.94, 1.075] {
            let pin: Vec<_> = (0..=4)
                .map(|step| {
                    let t = step as f32 / 4.0;
                    let theta = 0.57 + 0.27 * t;
                    let p = cap(theta, ((row + 0.12 * t) / fringe(theta)).min(0.96));
                    let toward_surface = (p - interior).unit();
                    (p + toward_surface * (0.0022 * h), 0.0041 * h, HEAD)
                })
                .collect();
            self.line(ACCENT, &pin);
        }
    }

    pub(super) fn almond_eye(
        &mut self,
        c: &Character,
        side: f32,
        point: impl Fn(f32, f32, f32) -> Vec3,
        front: impl Fn(f32, f32) -> f32,
    ) {
        let h = c.head;
        let size = c.eyes;
        let center = 0.063 * c.eye_spacing;
        let outline = |x: f32, y: f32| {
            (
                side * (center + 0.043 * size * x),
                0.153 + (0.009 * x + y * if y > 0.0 { 0.025 } else { 0.016 }) * size,
            )
        };
        let sclera = &mut self.surfaces[WHITE];
        let offset = sclera.vertices.len() as u32;
        const SECTIONS: u32 = 32;
        const RINGS: u32 = 5;
        let (x, y) = outline(0.0, 0.0);
        sclera.push(point(x, y, front(x, y) + 0.012), Bind::one(HEAD));
        for ring in 1..=RINGS {
            let r = ring as f32 / RINGS as f32;
            for step in 0..SECTIONS {
                let (sin, cos) = (TAU * step as f32 / SECTIONS as f32).sin_cos();
                let (x, y) = outline(r * cos, r * sin);
                sclera.push(
                    point(x, y, front(x, y) + 0.002 + 0.010 * (1.0 - r * r)),
                    Bind::one(HEAD),
                );
            }
        }
        let mut add = |a, b, d| {
            sclera
                .triangles
                .push(if side > 0.0 { [a, b, d] } else { [a, d, b] });
        };
        for i in 0..SECTIONS {
            let a = offset + 1 + i;
            let b = offset + 1 + (i + 1) % SECTIONS;
            add(offset, a, b);
            for ring in 1..RINGS {
                let outer_a = a + ring * SECTIONS;
                let outer_b = b + ring * SECTIONS;
                add(outer_a - SECTIONS, outer_a, outer_b);
                add(outer_a - SECTIONS, outer_b, outer_b - SECTIONS);
            }
        }
        sclera.finish_normals(offset);

        let lash: Vec<_> = (0..=12)
            .map(|i| {
                let t = i as f32 / 12.0;
                let theta = PI * (1.0 - t);
                let (mut x, mut y) = outline(theta.cos(), theta.sin());
                x += side * 0.010 * t.powi(10);
                y += 0.007 * t.powi(10);
                let thickness =
                    (0.0018 + 0.0030 * (PI * t).sin() + 0.0025 * t) * (1.0 - 0.75 * t.powi(10));
                (point(x, y, front(x, y) + 0.004), thickness * h, HEAD)
            })
            .collect();
        self.line(INK, &lash);
        let x = side * (center - 0.004);
        let y = 0.155;
        let z = front(x, y);
        self.ellipsoid(
            INK,
            point(x, y, z + 0.012),
            Vec3(0.018 * size, 0.020 * size, 0.005) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            IRIS,
            point(x, y - 0.001, z + 0.015),
            Vec3(0.016 * size, 0.018 * size, 0.005) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            INK,
            point(x, y + 0.001, z + 0.019),
            Vec3(0.007 * size, 0.011 * size, 0.003) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            SHINE,
            point(x - 0.005, y + 0.008, z + 0.022),
            Vec3(0.0042, 0.0046, 0.002) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            SHINE,
            point(x + 0.006, y - 0.009, z + 0.020),
            Vec3(0.0028, 0.0028, 0.0018) * h,
            Vec3::Y,
            HEAD,
        );

        let brow: Vec<_> = (0..=7)
            .map(|i| {
                let t = i as f32 / 7.0;
                let x = side * (center + 0.007 + (t - 0.5) * 0.068);
                let y = 0.198 + 0.012 * (PI * t).sin() + 0.003 * t;
                (
                    point(x, y, front(x, y) + 0.0028),
                    (0.0012 + 0.0029 * (1.0 - t)) * h,
                    HEAD,
                )
            })
            .collect();
        self.line(HAIR, &brow);
    }

    pub(super) fn slim_hand(&mut self, joint: u16, wrist: Vec3, up: Vec3, side: f32) {
        let across = up.cross(Vec3::Z).unit();
        self.ellipsoid(
            SKIN,
            wrist - up * 0.028,
            Vec3(0.021, 0.037, 0.017),
            up,
            joint,
        );
        for (i, length) in [0.036, 0.042, 0.040, 0.030].into_iter().enumerate() {
            let x = side * (i as f32 * 0.0085 - 0.0128);
            let axis = (up - across * (x * 3.0)).unit();
            let root = wrist - up * 0.050 + across * x;
            self.ellipsoid(
                SKIN,
                root - axis * (length * 0.38),
                Vec3(0.0052, length * 0.62, 0.0063),
                axis,
                joint,
            );
        }
        let thumb = wrist - up * 0.032 - across * (side * 0.017) + Vec3::Z * 0.003;
        self.ellipsoid(
            SKIN,
            thumb,
            Vec3(0.007, 0.024, 0.009),
            up + across * (side * 0.39),
            joint,
        );
    }

    pub(super) fn blouse_skirt(
        &mut self,
        hips_y: f32,
        hip: f32,
        waist: f32,
        chest: f32,
        shoulder_y: f32,
    ) {
        let blouse_y = (hips_y + 0.238).min(1.076);
        let collar_y = shoulder_y + 0.024;
        // The front and back depths come from the profile drawing. Skewing the ring
        // centers keeps the shirt above the waist ahead of the spine.
        let blouse = [
            (blouse_y - 0.016, waist * 0.97, 0.105, 0.055, SPINE),
            (blouse_y + 0.025, waist * 1.075, 0.114, 0.061, SPINE),
            (1.117, (waist + chest) * 0.50, 0.139, 0.070, SPINE),
            (1.178, chest * 0.865, 0.168, 0.075, CHEST),
            (1.227, chest * 0.99, 0.150, 0.074, CHEST),
            (shoulder_y - 0.023, chest * 0.93, 0.097, 0.067, CHEST),
            (shoulder_y + 0.002, chest * 0.69, 0.072, 0.062, CHEST),
            (collar_y, 0.050, 0.048, 0.046, CHEST),
        ];
        let cross_section = |y: f32| {
            let rx = garment_depth(y, &blouse, |row| row.1);
            let front = garment_depth(y, &blouse, |row| row.2);
            let back = garment_depth(y, &blouse, |row| row.3);
            (rx, (front - back) * 0.5, (front + back) * 0.5)
        };
        let front = |x: f32, y: f32| {
            let (rx, center, rz) = cross_section(y);
            center + rz * (1.0 - (x / rx).powi(2)).max(0.0).sqrt()
        };
        let cloth_start = self.surfaces[TOP].vertices.len();
        let steps = 36;
        let rings: Vec<_> = (0..=steps)
            .map(|i| {
                let y = blouse[0].0 + (collar_y - blouse[0].0) * i as f32 / steps as f32;
                let (rx, center, rz) = cross_section(y);
                let bind = Bind::blend(SPINE, CHEST, ((y - 1.125) / 0.065).clamp(0.0, 1.0));
                Ring::new(Vec3(0.0, y, center), rx, rz, bind)
            })
            .collect();
        self.tube(TOP, &rings, Vec3::Y, 60);
        for v in &mut self.surfaces[TOP].vertices[cloth_start..] {
            let (rx, center, rz) = cross_section(v.position.1);
            let u = v.position.0 / rx;
            let depth = (v.position.2 - center) / rz;
            let row = (collar_y - v.position.1) / (collar_y - blouse[0].0);
            v.tone = fabric::blouse_tone(u, row, depth);
        }

        let placket: Vec<_> = blouse
            .iter()
            .skip(1)
            .map(|&(y, _, z, _, joint)| (Vec3(0.0, y, z + 0.001), 0.0018, joint))
            .collect();
        self.line(TOP_DARK, &placket);
        for i in 0..5 {
            let y = blouse_y + 0.018 + (collar_y - blouse_y - 0.038) * i as f32 / 4.0;
            self.ellipsoid(
                IVORY,
                Vec3(0.0, y, front(0.0, y) + 0.003),
                Vec3(0.0047, 0.0047, 0.0034),
                Vec3::Y,
                if y > 1.17 { CHEST } else { SPINE },
            );
        }
        self.profile(
            IVORY,
            &[
                (collar_y - 0.010, 0.063, 0.063, CHEST),
                (collar_y + 0.007, 0.043, 0.048, NECK),
            ],
        );
        for side in [-1.0, 1.0] {
            let center = Vec3(side * 0.045, collar_y - 0.020, 0.0);
            let coords = |p: Vec3, rise| Vec3(p.0, p.1, front(p.0, p.1) + rise);
            let outline = [
                (0.005, -0.002),
                (0.021, 0.000),
                (0.043, 0.013),
                (0.058, 0.016),
                (0.074, 0.009),
                (0.080, -0.006),
                (0.069, -0.018),
                (0.052, -0.024),
                (0.036, -0.024),
                (0.021, -0.019),
                (0.010, -0.010),
            ];
            let collar = &mut self.surfaces[IVORY];
            let offset = collar.vertices.len() as u32;
            let count = outline.len() as u32;
            let bind = Bind::one(CHEST);
            collar.push(coords(center, 0.011), bind);
            const RINGS: u32 = 5;
            for row in 1..=RINGS {
                let t = row as f32 / RINGS as f32;
                for (x, y) in outline {
                    let edge = Vec3(side * x, center.1 + y, 0.0);
                    collar.push(
                        coords(center + (edge - center) * t, 0.011 - 0.004 * t * t),
                        bind,
                    );
                }
            }
            let mut face = |a, b, c| {
                collar
                    .triangles
                    .push(if side > 0.0 { [a, c, b] } else { [a, b, c] })
            };
            for i in 0..count {
                let a = offset + 1 + i;
                let b = offset + 1 + (i + 1) % count;
                face(offset, a, b);
                for ring in 0..RINGS - 1 {
                    let u = a + ring * count;
                    let v = b + ring * count;
                    face(u, u + count, v + count);
                    face(u, v + count, v);
                }
            }
            collar.finish_normals(offset);
        }

        let skirt = &mut self.surfaces[SKIRT];
        let hem = hips_y * 0.75 + 0.026;
        let hip_radius = (hip + 0.039).max(0.168);
        let width = (hip * 1.42).max(hip_radius + 0.034);
        let rows = [
            (hem, width, 0.183, 1.0, PELVIS),
            (hem + 0.013, width * 0.997, 0.178, 1.0, PELVIS),
            (
                hem + (hips_y - hem) * 0.60,
                width * 0.44 + hip_radius * 0.56,
                0.154,
                0.79,
                PELVIS,
            ),
            (hips_y + 0.025, hip_radius, 0.129, 0.47, PELVIS),
            (
                blouse_y - 0.060,
                hip_radius * 0.62 + waist * 0.38,
                0.105,
                0.19,
                SPINE,
            ),
            (blouse_y - 0.017, waist * 1.042, 0.092, 0.022, SPINE),
            (blouse_y + 0.007, waist * 1.036, 0.091, 0.0, SPINE),
        ];
        const SECTIONS: u32 = 96;
        let offset = skirt.vertices.len() as u32;
        // Inner and outer rings join at the waist and hem, so the underside is also real geometry.
        for (inner, (y, rx, rz, ripple, joint)) in rows
            .into_iter()
            .map(|row| (false, row))
            .chain(rows.into_iter().rev().map(|row| (true, row)))
        {
            for i in 0..SECTIONS {
                let theta = TAU * (i as f32 + 0.5) / SECTIONS as f32;
                let (sin, cos) = theta.sin_cos();
                let scallop = [0.044, 0.025, 0.005, -0.017, -0.037, -0.063, -0.079, -0.034];
                let pleat = ripple * scallop[(i % 8) as usize];
                let thickness = if inner { 0.0028 } else { 0.0 };
                let hem_curve = (0.046 * cos.powi(4) + 0.005 * (theta * 12.0).cos())
                    * (1.0 - (y - hem) / 0.090).max(0.0);
                skirt.push(
                    Vec3(
                        cos * (rx * (1.0 + pleat) - thickness),
                        y + hem_curve,
                        (0.022 * ripple + 0.012) + sin * (rz * (1.0 + pleat * 1.25) - thickness),
                    ),
                    Bind::one(joint),
                );
                let fold = [0.99, 0.98, 0.97, 0.95, 0.91, 0.76, 0.62, 0.82];
                skirt.vertices.last_mut().unwrap().tone = if inner {
                    0.73
                } else {
                    0.96 + (fold[(i % 8) as usize] - 0.96) * ripple
                };
            }
        }
        let rings = rows.len() as u32 * 2;
        for row in 0..rings {
            let a = offset + row * SECTIONS;
            let b = offset + ((row + 1) % rings) * SECTIONS;
            for i in 0..SECTIONS {
                let next = (i + 1) % SECTIONS;
                skirt
                    .triangles
                    .extend([[a + i, b + i, a + next], [a + next, b + i, b + next]]);
            }
        }
        skirt.finish_normals(offset);
    }

    pub(super) fn sock_leg(&mut self, id: u16, upper: Vec3, knee: Vec3, ankle: Vec3, side: f32) {
        let x = ankle.0;
        let shin = Bind::one(id + 1);
        let foot = Bind::one(id + 2);
        let joint = Bind::blend(id + 1, id + 2, 0.44);
        let sock_y = knee.1 * 0.565;
        let calf = Vec3(x, sock_y, 0.004);
        let instep = [
            (0.049, 0.038, 0.048, 0.082),
            (0.080, 0.036, 0.032, 0.071),
            (0.111, 0.031, 0.005, 0.043),
        ];
        let sock_ring = |i: usize, bind| {
            let (y, rx, center, rz) = instep[i];
            Ring::new(Vec3(x, y, center), rx, rz, bind)
        };
        self.tube(
            SKIN,
            &[
                Ring::new(calf - Vec3::Y * 0.018, 0.036, 0.042, shin),
                Ring::new(calf + Vec3::Y * 0.052, 0.048, 0.051, shin),
                Ring::new(
                    knee - Vec3::Y * 0.076,
                    0.047,
                    0.044,
                    Bind::blend(id + 1, id, 0.12),
                ),
                Ring::new(knee, 0.044, 0.045, Bind::blend(id + 1, id, 0.50)),
                Ring::new(knee + Vec3::Y * 0.096, 0.057, 0.057, Bind::one(id)),
                Ring::new(
                    upper - Vec3::Y * 0.082,
                    0.076,
                    0.073,
                    Bind::blend(id, PELVIS, 0.08),
                ),
                Ring::new(
                    upper + Vec3::Y * 0.021,
                    0.074,
                    0.074,
                    Bind::blend(id, PELVIS, 0.64),
                ),
            ],
            Vec3::Y,
            28,
        );
        self.tube(
            IVORY,
            &[
                sock_ring(0, foot),
                sock_ring(1, foot),
                sock_ring(2, joint),
                Ring::new(Vec3(x, 0.153, -0.001), 0.030, 0.038, shin),
                Ring::new(calf - Vec3::Y * 0.048, 0.032, 0.041, shin),
                Ring::new(calf - Vec3::Y * 0.014, 0.041, 0.048, shin),
                Ring::new(calf, 0.041, 0.048, shin),
            ],
            Vec3::Y,
            28,
        );
        self.tube(
            LEATHER_SOLE,
            &[
                Ring::new(Vec3(x, 0.005, 0.060), 0.044, 0.107, foot),
                Ring::new(Vec3(x, 0.018, 0.060), 0.046, 0.109, foot),
                Ring::new(Vec3(x, 0.023, 0.060), 0.045, 0.108, foot),
            ],
            Vec3::Y,
            32,
        );
        self.tube(
            LEATHER,
            &[
                Ring::new(Vec3(x, 0.020, 0.060), 0.044, 0.107, foot),
                Ring::new(Vec3(x, 0.044, 0.061), 0.043, 0.102, foot),
                Ring::new(Vec3(x, 0.056, 0.061), 0.041, 0.093, foot),
            ],
            Vec3::Y,
            32,
        );
        self.ellipsoid(
            LEATHER,
            Vec3(x, 0.049, 0.116),
            Vec3(0.041, 0.030, 0.050),
            Vec3::Y,
            id + 2,
        );
        self.ellipsoid(
            LEATHER,
            Vec3(x, 0.060, -0.021),
            Vec3(0.036, 0.038, 0.022),
            Vec3::Y,
            id + 2,
        );
        let strap_point = |t: f32| {
            let dx = 0.040 * t;
            let y = 0.046 + 0.046 * (1.0 - t.abs().powf(1.7));
            let i = usize::from(y > instep[1].0);
            let (a, b) = (instep[i], instep[i + 1]);
            let u = ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            let mix = |a, b| a + (b - a) * u;
            let rx = mix(a.1, b.1);
            let curve = (1.0 - (dx / rx).powi(2)).max(0.0).sqrt();
            Vec3(x + dx, y, mix(a.2, b.2) + mix(a.3, b.3) * curve + 0.002)
        };
        let strap: Vec<_> = (0..=12)
            .map(|i| {
                let t = i as f32 / 6.0 - 1.0;
                (strap_point(t), 0.0068, id + 2)
            })
            .collect();
        self.line(LEATHER, &strap);
        self.ellipsoid(
            ACCENT,
            strap_point(0.76 * side) + Vec3(0.002 * side, 0.005, 0.004),
            Vec3(0.0075, 0.005, 0.0038),
            Vec3(side * 0.48, 1.0, 0.0),
            id + 2,
        );
    }
}

type GarmentRow = (f32, f32, f32, f32, u16);

fn garment_depth(y: f32, rows: &[GarmentRow], value: impl Fn(GarmentRow) -> f32) -> f32 {
    let i = rows
        .windows(2)
        .position(|w| y <= w[1].0)
        .unwrap_or(rows.len() - 2);
    let slope = |i: usize| (value(rows[i + 1]) - value(rows[i])) / (rows[i + 1].0 - rows[i].0);
    let tangent = |i: usize| {
        if i == 0 {
            return slope(0);
        }
        if i == rows.len() - 1 {
            return slope(i - 1);
        }
        let (left, right) = (slope(i - 1), slope(i));
        // A horizontal tangent at each extremum avoids bulging between measured rows.
        if left * right <= 0.0 {
            0.0
        } else {
            2.0 * left * right / (left + right)
        }
    };
    let span = rows[i + 1].0 - rows[i].0;
    let t = ((y - rows[i].0) / span).clamp(0.0, 1.0);
    let u = 1.0 - t;
    (1.0 + 2.0 * t) * u * u * value(rows[i])
        + t * t * (3.0 - 2.0 * t) * value(rows[i + 1])
        + span * t * u * (u * tangent(i) - t * tangent(i + 1))
}
