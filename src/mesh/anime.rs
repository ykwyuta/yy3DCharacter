use super::{
    ACCENT, Bind, CHEST, HAIR, HAIR_DETAIL, HEAD, INK, IRIS, IVORY, LEATHER, LEATHER_SOLE, Mesh,
    NECK, PELVIS, Ring, SHINE, SKIN, SKIRT, SPINE, TOP, TOP_DARK, Vec3, WHITE,
};
use crate::model::Character;
use std::f32::consts::{PI, TAU};

impl Mesh {
    pub(super) fn petal_bob(&mut self, base: f32, h: f32) {
        let point = |x, y, z| Vec3(x * h, base + y * h, z * h);
        let interior = point(0.0, 0.175, -0.023);
        let fringe = |theta: f32| {
            let (z, x) = theta.sin_cos();
            let front = z.max(0.0).powf(0.62);
            let bangs = 1.42 - 0.53 * x + 0.071 * (theta * 7.0).sin();
            2.71 + (bangs - 2.71) * front
        };
        let cap = |theta: f32, t: f32| {
            let phi = fringe(theta) * t;
            let (r, y) = phi.sin_cos();
            let (z, x) = (theta + 0.15 * t * (1.0 - t)).sin_cos();
            let curve = 1.0 + 0.54 * (-y).max(0.0);
            let sections = 1.0 + 0.034 * (theta * 11.0).cos() * (PI * t * 0.87).sin();
            let radius = r * curve * sections;
            point(
                0.018 * (1.0 - t).powi(2) + 0.177 * x * radius,
                0.181 + 0.173 * y + 0.006 * r * (theta * 9.0).cos() * t,
                -0.023 + 0.166 * z * radius,
            )
        };
        self.surfaces[HAIR].hair_shell(cap, interior);

        // Short raised locks follow the scalp to carry the part and silhouette around the head.
        for strand in 0..14 {
            let angle = TAU * strand as f32 / 14.0;
            let front = angle.sin().max(0.0);
            let path: Vec<_> = (0..=12)
                .map(|step| {
                    let t = step as f32 / 12.0;
                    let sweep = (0.10 + front * 0.39) * (1.0 - t).powi(2);
                    let p = cap(angle - sweep, 0.13 + 0.80 * t);
                    let radial = (p - interior).unit();
                    let radius = (0.0016 + 0.0041 * (PI * t).sin()) * h;
                    (p - radial * (radius * 0.43), radius, HEAD)
                })
                .collect();
            self.line(HAIR_DETAIL, &path);
        }

        // The pair is on her anatomical left: positive X in the front view.
        for row in [0.96, 1.16] {
            let pin: Vec<_> = (0..=4)
                .map(|step| {
                    let t = step as f32 / 4.0;
                    let theta = 0.57 + 0.32 * t;
                    let p = cap(theta, (row + 0.13 * t) / fringe(theta));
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
        sclera.push(point(x, y, front(x, y) + 0.016), Bind::one(HEAD));
        for ring in 1..=RINGS {
            let r = ring as f32 / RINGS as f32;
            for step in 0..SECTIONS {
                let (sin, cos) = (TAU * step as f32 / SECTIONS as f32).sin_cos();
                let (x, y) = outline(r * cos, r * sin);
                sclera.push(
                    point(x, y, front(x, y) + 0.002 + 0.014 * (1.0 - r * r)),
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
            point(x, y, z + 0.016),
            Vec3(0.018 * size, 0.020 * size, 0.005) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            IRIS,
            point(x, y - 0.001, z + 0.019),
            Vec3(0.016 * size, 0.018 * size, 0.005) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            INK,
            point(x, y + 0.001, z + 0.023),
            Vec3(0.007 * size, 0.011 * size, 0.003) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            SHINE,
            point(x - 0.005, y + 0.008, z + 0.026),
            Vec3(0.0042, 0.0046, 0.002) * h,
            Vec3::Y,
            HEAD,
        );
        self.ellipsoid(
            SHINE,
            point(x + 0.006, y - 0.009, z + 0.024),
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
            Vec3(0.026, 0.037, 0.018),
            up,
            joint,
        );
        for (i, length) in [0.036, 0.042, 0.040, 0.030].into_iter().enumerate() {
            let x = side * (i as f32 * 0.011 - 0.016);
            let axis = (up - across * (x * 3.0)).unit();
            let root = wrist - up * 0.050 + across * x;
            self.ellipsoid(
                SKIN,
                root - axis * (length * 0.38),
                Vec3(0.0062, length * 0.62, 0.007),
                axis,
                joint,
            );
        }
        let thumb = wrist - up * 0.032 - across * (side * 0.023) + Vec3::Z * 0.003;
        self.ellipsoid(
            SKIN,
            thumb,
            Vec3(0.009, 0.024, 0.010),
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
        let blouse_y = (hips_y + 0.166).min(0.985);
        let collar_y = shoulder_y + 0.023;
        let blouse = [
            (blouse_y - 0.018, waist, 0.085, SPINE),
            (blouse_y + 0.032, waist * 1.045, 0.088, SPINE),
            (1.066, (waist + chest) * 0.49, 0.101, SPINE),
            (1.126, chest * 0.965, 0.113, CHEST),
            (shoulder_y - 0.026, chest, 0.087, CHEST),
            (shoulder_y + 0.002, chest * 0.77, 0.068, CHEST),
            (collar_y, 0.055, 0.051, CHEST),
        ];
        self.profile(TOP, &blouse);
        let front = |x: f32, y: f32| {
            let span = blouse.windows(2).find(|w| y <= w[1].0).unwrap();
            let t = (y - span[0].0) / (span[1].0 - span[0].0);
            let rx = span[0].1 + (span[1].1 - span[0].1) * t;
            let rz = span[0].2 + (span[1].2 - span[0].2) * t;
            rz * (1.0 - (x / rx).powi(2)).max(0.0).sqrt()
        };

        let placket: Vec<_> = blouse
            .iter()
            .skip(1)
            .map(|&(y, _, z, joint)| (Vec3(0.0, y, z + 0.001), 0.0028, joint))
            .collect();
        self.line(TOP_DARK, &placket);
        for i in 0..5 {
            let y = blouse_y + 0.018 + (collar_y - blouse_y - 0.038) * i as f32 / 4.0;
            self.ellipsoid(
                IVORY,
                Vec3(0.0, y, front(0.0, y) + 0.003),
                Vec3(0.0055, 0.0055, 0.0034),
                Vec3::Y,
                if y > 1.103 { CHEST } else { SPINE },
            );
        }
        self.profile(
            IVORY,
            &[
                (collar_y - 0.010, 0.063, 0.063, CHEST),
                (collar_y + 0.012, 0.052, 0.053, NECK),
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
            collar.push(coords(center, 0.0105), Bind::one(CHEST));
            for (x, y) in outline {
                collar.push(
                    coords(Vec3(side * x, center.1 + y, 0.0), 0.0065),
                    Bind::one(CHEST),
                );
            }
            for i in 0..outline.len() as u32 {
                let a = offset + 1 + i;
                let b = offset + 1 + (i + 1) % outline.len() as u32;
                collar.triangles.push(if side > 0.0 {
                    [offset, b, a]
                } else {
                    [offset, a, b]
                });
            }
            collar.finish_normals(offset);
        }

        let skirt = &mut self.surfaces[SKIRT];
        let hem = hips_y * 0.73 + 0.008;
        let hip_radius = (hip + 0.039).max(0.168);
        let width = (hip * 1.42).max(hip_radius + 0.034);
        let rows = [
            (hem, width, 0.153, 1.0, PELVIS),
            (hem + 0.013, width * 0.997, 0.153, 1.0, PELVIS),
            (
                hem + (hips_y - hem) * 0.60,
                width * 0.44 + hip_radius * 0.56,
                0.141,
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
                skirt.push(
                    Vec3(
                        cos * (rx * (1.0 + pleat) - thickness),
                        y,
                        sin * (rz * (1.0 + pleat * 1.25) - thickness),
                    ),
                    Bind::one(joint),
                );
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
        let sock_y = knee.1 * 0.63;
        let calf = Vec3(x, sock_y, 0.004);
        self.tube(
            SKIN,
            &[
                Ring::new(calf - Vec3::Y * 0.018, 0.045, 0.046, shin),
                Ring::new(
                    knee - Vec3::Y * 0.076,
                    0.052,
                    0.048,
                    Bind::blend(id + 1, id, 0.12),
                ),
                Ring::new(knee, 0.050, 0.049, Bind::blend(id + 1, id, 0.50)),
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
                Ring::new(Vec3(x, 0.049, 0.042), 0.046, 0.080, foot),
                Ring::new(Vec3(x, 0.080, 0.029), 0.044, 0.069, foot),
                Ring::new(Vec3(x, 0.111, 0.005), 0.038, 0.043, joint),
                Ring::new(Vec3(x, 0.153, -0.001), 0.037, 0.038, shin),
                Ring::new(calf - Vec3::Y * 0.048, 0.040, 0.042, shin),
                Ring::new(calf - Vec3::Y * 0.014, 0.048, 0.048, shin),
                Ring::new(calf, 0.048, 0.048, shin),
            ],
            Vec3::Y,
            28,
        );
        self.tube(
            LEATHER_SOLE,
            &[
                Ring::new(Vec3(x, 0.005, 0.054), 0.052, 0.098, foot),
                Ring::new(Vec3(x, 0.018, 0.054), 0.054, 0.100, foot),
                Ring::new(Vec3(x, 0.023, 0.054), 0.053, 0.099, foot),
            ],
            Vec3::Y,
            32,
        );
        self.tube(
            LEATHER,
            &[
                Ring::new(Vec3(x, 0.020, 0.054), 0.052, 0.098, foot),
                Ring::new(Vec3(x, 0.044, 0.055), 0.051, 0.094, foot),
                Ring::new(Vec3(x, 0.056, 0.055), 0.048, 0.087, foot),
            ],
            Vec3::Y,
            32,
        );
        self.ellipsoid(
            LEATHER,
            Vec3(x, 0.049, 0.105),
            Vec3(0.048, 0.030, 0.046),
            Vec3::Y,
            id + 2,
        );
        self.ellipsoid(
            LEATHER,
            Vec3(x, 0.060, -0.021),
            Vec3(0.043, 0.038, 0.022),
            Vec3::Y,
            id + 2,
        );
        let strap: Vec<_> = (0..=10)
            .map(|i| {
                let t = i as f32 / 5.0 - 1.0;
                (
                    Vec3(
                        x + 0.048 * t,
                        0.062 + 0.047 * (1.0 - t * t),
                        0.080 + 0.005 * t * side,
                    ),
                    0.008,
                    id + 2,
                )
            })
            .collect();
        self.line(LEATHER, &strap);
        self.ellipsoid(
            ACCENT,
            Vec3(x + side * 0.036, 0.086, 0.084),
            Vec3(0.009, 0.006, 0.0045),
            Vec3(side * 0.48, 1.0, 0.0),
            id + 2,
        );
    }
}
