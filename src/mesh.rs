mod anime;

use crate::model::{Character, Color, FaceStyle, Hair, Outfit};
use std::{
    f32::consts::TAU,
    ops::{Add, Mul, Sub},
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3(pub f32, pub f32, pub f32);

impl Vec3 {
    pub const X: Self = Self(1.0, 0.0, 0.0);
    pub const Y: Self = Self(0.0, 1.0, 0.0);
    pub const Z: Self = Self(0.0, 0.0, 1.0);

    pub fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn unit(self) -> Self {
        let length = self.dot(self).sqrt();
        if length > 1e-10 {
            self * length.recip()
        } else {
            Self::Y
        }
    }
    pub fn array(self) -> [f32; 3] {
        [self.0, self.1, self.2]
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self(self.0 * b, self.1 * b, self.2 * b)
    }
}
#[derive(Clone, Copy)]
pub struct Bind(pub [u16; 4], pub [f32; 4]);

impl Bind {
    fn one(joint: u16) -> Self {
        Self([joint, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
    }
    fn blend(a: u16, b: u16, t: f32) -> Self {
        Self([a, b, 0, 0], [1.0 - t, t, 0.0, 0.0])
    }
}

#[derive(Clone, Copy)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub bind: Bind,
    pub tone: f32,
}

pub struct Surface {
    pub name: &'static str,
    pub color: Color,
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
}

pub struct Joint {
    pub name: &'static str,
    pub parent: Option<u16>,
    pub center: Vec3,
}

pub struct Mesh {
    pub surfaces: Vec<Surface>,
    pub joints: Vec<Joint>,
    pub illustrated: bool,
}

const SKIN: usize = 0;
const HAIR: usize = 1;
const HAIR_DETAIL: usize = 2;
const IRIS: usize = 3;
const TOP: usize = 4;
const TOP_DARK: usize = 5;
const BOTTOM: usize = 6;
const ACCENT: usize = 7;
const SOLE: usize = 8;
const WHITE: usize = 9;
const INK: usize = 10;
const LIP: usize = 11;
const BLUSH: usize = 12;
const SHINE: usize = 13;
const IVORY: usize = 14;
const LEATHER: usize = 15;
const LEATHER_SOLE: usize = 16;
const SKIRT: usize = 17;

const PELVIS: u16 = 0;
const SPINE: u16 = 1;
const CHEST: u16 = 2;
const NECK: u16 = 3;
const HEAD: u16 = 4;

fn tinted(color: Color, tints: [i16; 3]) -> Color {
    Color(std::array::from_fn(|i| {
        (i16::from(color.0[i]) + tints[i]).clamp(0, 255) as u8
    }))
}

impl Mesh {
    pub fn build(c: &Character) -> Self {
        let blouse_skirt = c.outfit == Outfit::BlouseSkirt;
        let mut mesh = Self {
            surfaces: [
                ("Skin", c.skin),
                ("Hair", c.hair_color),
                ("Hair detail", tinted(c.hair_color, [13, 10, 17])),
                ("Iris", c.eye_color),
                ("Clothing", c.top_color),
                ("Clothing trim", tinted(c.top_color, [-38, -36, -31])),
                ("Trousers", c.bottom_color),
                ("Accent", c.accent_color),
                ("Soles", Color::hex(0xe2d5d0)),
                ("Eye white", Color::hex(0xffeee4)),
                ("Eye line", Color::hex(0x211a30)),
                ("Lips", tinted(c.skin, [-52, -83, -63])),
                ("Blush", tinted(c.skin, [8, -32, -22])),
                ("Catchlight", Color::hex(0xffffff)),
                ("Ivory fabric", Color::hex(0xf1ddc4)),
                ("Mary Jane leather", Color::hex(0x604035)),
                ("Mary Jane sole", Color::hex(0x3a2927)),
                ("Pleated skirt", c.bottom_color),
            ]
            .map(|(name, color)| Surface {
                name,
                color,
                vertices: Vec::new(),
                triangles: Vec::new(),
            })
            .into(),
            joints: Vec::new(),
            illustrated: blouse_skirt,
        };

        let hip_y = 0.76 * c.legs;
        let shoulder_y = hip_y + (if blouse_skirt { 1.327 } else { 1.22 } - hip_y) * 0.98;
        let shoulder_x = if blouse_skirt { 0.145 } else { 0.176 } * c.shoulders;
        let hip_x = if blouse_skirt { 0.070 } else { 0.082 } * c.hips;
        let waist = if blouse_skirt { 0.109 } else { 0.130 } * c.waist;
        let hip = 0.153 * c.hips;
        let head_base = if blouse_skirt { 1.361 } else { 1.293 };
        let chest_y = if blouse_skirt { 1.187 } else { 1.10 };
        let neck_y = if blouse_skirt { 1.335 } else { 1.255 };
        mesh.joints = vec![
            Joint {
                name: "Hips",
                parent: None,
                center: Vec3(0.0, hip_y, 0.0),
            },
            Joint {
                name: "Spine",
                parent: Some(PELVIS),
                center: Vec3(0.0, hip_y + 0.13, 0.0),
            },
            Joint {
                name: "Chest",
                parent: Some(SPINE),
                center: Vec3(0.0, chest_y, 0.0),
            },
            Joint {
                name: "Neck",
                parent: Some(CHEST),
                center: Vec3(0.0, neck_y, 0.0),
            },
            Joint {
                name: "Head",
                parent: Some(NECK),
                center: Vec3(0.0, head_base, 0.0),
            },
        ];
        let (knee_width, ankle_width, knee_height) = if blouse_skirt {
            (0.002, -0.004, 0.59)
        } else {
            (0.018, 0.028, 0.55)
        };
        for (side, s) in [("L", 1.0), ("R", -1.0)] {
            let arm_id = mesh.joints.len() as u16;
            let shoulder = Vec3(s * shoulder_x, shoulder_y - 0.024, 0.0);
            let (elbow, wrist) = if blouse_skirt {
                (
                    Vec3(s * (shoulder_x + 0.066), 1.083, 0.022),
                    Vec3(s * (shoulder_x + 0.216), 0.807, 0.043),
                )
            } else {
                (
                    Vec3(s * (shoulder_x + 0.123), 0.966, 0.003),
                    Vec3(s * (shoulder_x + 0.197), 0.772, 0.023),
                )
            };
            let names = if side == "L" {
                [
                    "UpperArm.L",
                    "Forearm.L",
                    "Hand.L",
                    "Thigh.L",
                    "Shin.L",
                    "Foot.L",
                ]
            } else {
                [
                    "UpperArm.R",
                    "Forearm.R",
                    "Hand.R",
                    "Thigh.R",
                    "Shin.R",
                    "Foot.R",
                ]
            };
            let leg_id = arm_id + 3;
            let upper = Vec3(s * hip_x, hip_y, if blouse_skirt { 0.017 } else { 0.0 });
            let knee = Vec3(
                s * (hip_x + knee_width),
                hip_y * knee_height,
                if blouse_skirt { 0.030 } else { 0.016 },
            );
            let ankle = Vec3(s * (hip_x + ankle_width), 0.12, 0.0);
            mesh.joints.extend([
                Joint {
                    name: names[0],
                    parent: Some(CHEST),
                    center: shoulder,
                },
                Joint {
                    name: names[1],
                    parent: Some(arm_id),
                    center: elbow,
                },
                Joint {
                    name: names[2],
                    parent: Some(arm_id + 1),
                    center: wrist,
                },
                Joint {
                    name: names[3],
                    parent: Some(PELVIS),
                    center: upper,
                },
                Joint {
                    name: names[4],
                    parent: Some(leg_id),
                    center: knee,
                },
                Joint {
                    name: names[5],
                    parent: Some(leg_id + 1),
                    center: ankle,
                },
            ]);
            mesh.arm(c, arm_id, shoulder, elbow, wrist, s);
            if blouse_skirt {
                mesh.sock_leg(leg_id, upper, knee, ankle, s);
            } else {
                mesh.leg(leg_id, upper, knee, ankle);
            }
        }

        let chest = shoulder_x * 1.03;
        if blouse_skirt {
            mesh.blouse_skirt(hip_y, hip, waist, chest, shoulder_y);
        } else {
            mesh.standard_clothes(c, hip_y, hip, waist, chest, shoulder_y);
        }
        let neck = if blouse_skirt {
            [
                (1.274, 0.049, 0.047, CHEST),
                (neck_y, 0.038, 0.043, NECK),
                (head_base + 0.038, 0.045, 0.044, NECK),
            ]
        } else {
            [
                (1.193, 0.057, 0.052, CHEST),
                (1.252, 0.049, 0.049, NECK),
                (head_base + 0.035, 0.055, 0.049, NECK),
            ]
        };
        mesh.profile(SKIN, &neck);
        mesh.face(c, head_base);
        let sole = Vec3::Y * 0.005;
        let scale = c.height / (head_base + 0.319 * c.head - sole.1);
        for surface in &mut mesh.surfaces {
            for vertex in &mut surface.vertices {
                vertex.position = (vertex.position - sole) * scale;
            }
        }
        for joint in &mut mesh.joints {
            joint.center = (joint.center - sole) * scale;
        }
        mesh
    }

    fn standard_clothes(
        &mut self,
        c: &Character,
        hip_y: f32,
        hip: f32,
        waist: f32,
        chest: f32,
        shoulder_y: f32,
    ) {
        let (lower, hem_x, hem_z) = if c.outfit == Outfit::Tunic {
            // The tunic falls over both thighs, including the widest hip setting.
            (hip_y - 0.085, hip * 1.33, 0.137)
        } else {
            (hip_y + 0.042, hip * 1.03, 0.100)
        };
        self.profile(
            BOTTOM,
            &[
                (hip_y - 0.100, 0.096 * c.hips, 0.068, PELVIS),
                (hip_y - 0.068, hip * 0.87, 0.088, PELVIS),
                (hip_y + 0.010, hip, 0.099, PELVIS),
                (hip_y + 0.105, waist, 0.085, PELVIS),
            ],
        );
        self.profile(
            TOP,
            &[
                (lower, hem_x, hem_z, PELVIS),
                (lower + 0.035, hem_x, hem_z, PELVIS),
                (hip_y + 0.107, waist, 0.089, SPINE),
                (1.015, waist + 0.008, 0.092, SPINE),
                (1.117, chest * 0.98, 0.103, CHEST),
                (shoulder_y - 0.038, chest, 0.092, CHEST),
                (shoulder_y + 0.005, chest * 0.84, 0.069, CHEST),
                (shoulder_y + 0.017, 0.067, 0.063, CHEST),
            ],
        );
        self.profile(
            TOP_DARK,
            &[
                (lower - 0.011, hem_x * 1.005, hem_z + 0.003, PELVIS),
                (lower + 0.023, hem_x * 1.013, hem_z + 0.006, PELVIS),
            ],
        );
        match c.outfit {
            Outfit::Jacket => {
                self.profile(
                    TOP_DARK,
                    &[(1.211, 0.073, 0.066, CHEST), (1.246, 0.061, 0.060, CHEST)],
                );
                self.line(
                    ACCENT,
                    &[
                        (Vec3(0.0, lower + 0.018, 0.108), 0.004, PELVIS),
                        (Vec3(0.0, hip_y + 0.107, 0.094), 0.004, SPINE),
                        (Vec3(0.0, 1.015, 0.098), 0.004, SPINE),
                        (Vec3(0.0, 1.116, 0.110), 0.004, CHEST),
                        (Vec3(0.0, 1.170, 0.101), 0.004, CHEST),
                        (Vec3(0.0, 1.232, 0.066), 0.004, CHEST),
                    ],
                );
                self.ellipsoid(
                    ACCENT,
                    Vec3(0.0, 1.210, 0.085),
                    Vec3(0.009, 0.016, 0.007),
                    Vec3::Y,
                    CHEST,
                );
                for s in [-1.0, 1.0] {
                    self.line(
                        TOP_DARK,
                        &[
                            (Vec3(s * waist * 0.39, 0.995, 0.093), 0.006, SPINE),
                            (Vec3(s * waist * 0.75, 1.031, 0.075), 0.006, SPINE),
                        ],
                    );
                }
            }
            Outfit::Tunic => {
                self.profile(
                    ACCENT,
                    &[
                        (hip_y + 0.081, waist + 0.019, 0.100, SPINE),
                        (hip_y + 0.111, waist + 0.005, 0.094, SPINE),
                    ],
                );
                self.ellipsoid(
                    TOP_DARK,
                    Vec3(0.0, hip_y + 0.095, 0.101),
                    Vec3(0.035, 0.013, 0.010),
                    Vec3::Y,
                    SPINE,
                );
                self.ellipsoid(
                    ACCENT,
                    Vec3(0.0, 1.144, 0.103),
                    Vec3(0.022, 0.029, 0.008),
                    Vec3::Y,
                    CHEST,
                );
            }
            Outfit::Sport => {
                for y in [1.067, 1.091] {
                    self.line(
                        ACCENT,
                        &(0..=8)
                            .map(|i| {
                                let x = chest * 0.080 * (i as f32 - 4.0);
                                (Vec3(x, y + 0.18 * x, 0.104 - 0.19 * x.abs()), 0.007, CHEST)
                            })
                            .collect::<Vec<_>>(),
                    );
                }
            }
            Outfit::BlouseSkirt => unreachable!("Blouse and skirt have their own geometry"),
        }
    }

    fn arm(&mut self, c: &Character, id: u16, shoulder: Vec3, elbow: Vec3, wrist: Vec3, side: f32) {
        let arm = shoulder - wrist;
        let upper = shoulder - elbow;
        let fore = elbow - wrist;
        let short = c.outfit == Outfit::Sport;
        let blouse = c.outfit == Outfit::BlouseSkirt;
        let cuff = if blouse {
            elbow + upper * 0.065
        } else if short {
            elbow + upper * 0.45
        } else {
            wrist + fore * 0.13
        };
        let cuff_bind = if blouse {
            Bind::blend(id, id + 1, 0.35)
        } else {
            Bind::one(if short { id } else { id + 1 })
        };
        let mut sleeve = vec![Ring::new(cuff, 0.041, 0.039, cuff_bind)];
        if blouse {
            sleeve.push(Ring::new(elbow + upper * 0.21, 0.048, 0.050, Bind::one(id)));
        } else if !short {
            sleeve.extend([
                Ring::new(wrist + fore * 0.47, 0.044, 0.043, Bind::one(id + 1)),
                Ring::new(
                    elbow - fore * 0.15,
                    0.052,
                    0.045,
                    Bind::blend(id + 1, id, 0.23),
                ),
                Ring::new(
                    elbow + upper * 0.08,
                    0.054,
                    0.046,
                    Bind::blend(id, id + 1, 0.39),
                ),
            ]);
        }
        sleeve.push(Ring::new(
            shoulder - upper * 0.32,
            if blouse { 0.052 } else { 0.058 },
            if blouse { 0.052 } else { 0.056 },
            Bind::one(id),
        ));
        if blouse {
            sleeve.extend([
                Ring::new(
                    shoulder - upper * 0.09,
                    0.046,
                    0.054,
                    Bind::blend(id, CHEST, 0.20),
                ),
                Ring::new(
                    shoulder + Vec3(-side * 0.020, 0.009, 0.0),
                    0.042,
                    0.055,
                    Bind::blend(id, CHEST, 0.46),
                ),
                Ring::new(
                    shoulder + Vec3(-side * 0.049, 0.014, 0.0),
                    0.031,
                    0.035,
                    Bind::blend(id, CHEST, 0.73),
                ),
                Ring::new(
                    shoulder + Vec3(-side * 0.065, 0.019, 0.0),
                    0.016,
                    0.022,
                    Bind::blend(id, CHEST, 0.86),
                ),
            ]);
        } else {
            sleeve.extend([
                Ring::new(shoulder, 0.065, 0.065, Bind::blend(id, CHEST, 0.20)),
                Ring::new(
                    shoulder + upper * 0.16,
                    0.050,
                    0.050,
                    Bind::blend(id, CHEST, 0.4),
                ),
            ]);
        }
        self.tube(TOP, &sleeve, arm, 20);
        self.tube(
            if blouse { IVORY } else { TOP_DARK },
            &[
                Ring::new(cuff - arm.unit() * 0.012, 0.040, 0.039, cuff_bind),
                Ring::new(cuff + arm.unit() * 0.012, 0.046, 0.041, cuff_bind),
            ],
            arm,
            20,
        );
        let (wrist_x, wrist_z) = if blouse {
            (0.019, 0.017)
        } else {
            (0.029, 0.027)
        };
        let mut arm_skin = vec![Ring::new(
            wrist,
            wrist_x,
            wrist_z,
            Bind::blend(id + 1, id + 2, 0.42),
        )];
        if blouse {
            arm_skin.push(Ring::new(
                wrist + fore * 0.16,
                0.021,
                0.020,
                Bind::one(id + 1),
            ));
        }
        arm_skin.extend([
            Ring::new(elbow - fore * 0.56, 0.035, 0.034, Bind::one(id + 1)),
            Ring::new(elbow, 0.039, 0.037, Bind::blend(id + 1, id, 0.5)),
            Ring::new(elbow + upper * 0.69, 0.042, 0.042, Bind::one(id)),
        ]);
        self.tube(SKIN, &arm_skin, arm, 20);
        if blouse {
            self.slim_hand(id + 2, wrist, arm.unit(), side);
        } else {
            self.ellipsoid(
                SKIN,
                wrist - arm.unit() * 0.043,
                Vec3(0.034, 0.058, 0.024),
                arm,
                id + 2,
            );
            self.ellipsoid(
                SKIN,
                wrist + Vec3(-side * 0.026, -0.037, 0.015),
                Vec3(0.014, 0.030, 0.018),
                Vec3(side * 0.4, 1.0, -0.22),
                id + 2,
            );
        }
    }

    fn leg(&mut self, id: u16, upper: Vec3, knee: Vec3, ankle: Vec3) {
        self.tube(
            BOTTOM,
            &[
                Ring::new(
                    ankle - Vec3::Y * 0.018,
                    0.047,
                    0.045,
                    Bind::blend(id + 1, id + 2, 0.4),
                ),
                Ring::new(ankle + Vec3::Y * 0.105, 0.055, 0.054, Bind::one(id + 1)),
                Ring::new(
                    knee - Vec3::Y * 0.064,
                    0.061,
                    0.057,
                    Bind::blend(id + 1, id, 0.16),
                ),
                Ring::new(knee, 0.063, 0.063, Bind::blend(id + 1, id, 0.50)),
                Ring::new(knee + Vec3::Y * 0.10, 0.075, 0.076, Bind::one(id)),
                Ring::new(
                    upper - Vec3::Y * 0.070,
                    0.087,
                    0.085,
                    Bind::blend(id, PELVIS, 0.10),
                ),
                Ring::new(
                    upper + Vec3::Y * 0.013,
                    0.079,
                    0.086,
                    Bind::blend(id, PELVIS, 0.65),
                ),
            ],
            Vec3::Y,
            24,
        );
        let foot = ankle.0;
        self.tube(
            SOLE,
            &[
                Ring::new(Vec3(foot, 0.005, 0.040), 0.066, 0.108, Bind::one(id + 2)),
                Ring::new(Vec3(foot, 0.025, 0.041), 0.071, 0.113, Bind::one(id + 2)),
                Ring::new(Vec3(foot, 0.041, 0.040), 0.068, 0.110, Bind::one(id + 2)),
            ],
            Vec3::Y,
            24,
        );
        self.tube(
            TOP_DARK,
            &[
                Ring::new(Vec3(foot, 0.031, 0.041), 0.068, 0.110, Bind::one(id + 2)),
                Ring::new(Vec3(foot, 0.066, 0.039), 0.065, 0.105, Bind::one(id + 2)),
                Ring::new(Vec3(foot, 0.089, 0.030), 0.060, 0.080, Bind::one(id + 2)),
                Ring::new(
                    Vec3(foot, 0.135, 0.005),
                    0.051,
                    0.054,
                    Bind::blend(id + 2, id + 1, 0.36),
                ),
            ],
            Vec3::Y,
            24,
        );
        for j in 0..3 {
            let z = 0.057 + 0.019 * j as f32;
            self.line(
                ACCENT,
                &[
                    (Vec3(foot - 0.030, 0.094, z), 0.0035, id + 2),
                    (Vec3(foot, 0.098, z), 0.0035, id + 2),
                    (Vec3(foot + 0.030, 0.094, z), 0.0035, id + 2),
                ],
            );
        }
    }

    fn face(&mut self, c: &Character, base: f32) {
        let h = c.head;
        let almond = c.face_style == FaceStyle::Almond;
        let width = if almond { 0.93 } else { 1.0 };
        let at = |x: f32, y: f32, z: f32| Vec3(x * h * width, base + y * h, z * h);
        let profile = [
            (0.014, 0.025 * c.jaw, 0.025, 0.027),
            (0.027, 0.056 * c.jaw, 0.060, 0.021),
            (0.050, 0.090 * c.jaw, 0.087, 0.012),
            (0.078, 0.117 * c.jaw, 0.110, 0.003),
            (0.112, 0.139, 0.122, 0.0),
            (0.151, 0.149, 0.125, 0.0),
            (0.194, 0.149, 0.128, -0.004),
            (0.238, 0.139, 0.123, -0.008),
            (0.279, 0.113, 0.101, -0.013),
            (0.308, 0.070, 0.061, -0.020),
            (0.319, 0.022, 0.023, -0.025),
        ];
        self.tube(
            SKIN,
            &profile.map(|(y, x, z, center)| {
                Ring::new(at(0.0, y, center), x * h * width, z * h, Bind::one(HEAD))
            }),
            Vec3::Y,
            48,
        );
        let front = |x: f32, y: f32| {
            let p = profile
                .windows(2)
                .find(|w| y >= w[0].0 && y <= w[1].0)
                .unwrap();
            let t = (y - p[0].0) / (p[1].0 - p[0].0);
            let interpolate = |a, b| a + (b - a) * t;
            let rx: f32 = interpolate(p[0].1, p[1].1);
            interpolate(p[0].3, p[1].3)
                + interpolate(p[0].2, p[1].2) * (1.0 - (x / rx).powi(2)).max(0.0).sqrt()
        };
        for s in [-1.0, 1.0] {
            self.ellipsoid(
                SKIN,
                at(s * 0.145, 0.137, -0.006),
                Vec3(0.021, 0.041, 0.030) * h,
                Vec3(s * 0.24, 1.0, 0.0),
                HEAD,
            );
            self.ellipsoid(
                BLUSH,
                at(s * 0.159, 0.137, 0.009),
                Vec3(0.009, 0.023, 0.016) * h,
                Vec3(s * 0.20, 1.0, 0.0),
                HEAD,
            );
            if c.hair == Hair::Buns || c.hair == Hair::Sweep {
                self.ellipsoid(
                    ACCENT,
                    at(s * 0.156, 0.107, 0.013),
                    Vec3(0.009, 0.010, 0.007) * h,
                    Vec3::Y,
                    HEAD,
                );
            }
            let x = s * 0.064 * c.eye_spacing;
            if c.face_style == FaceStyle::Almond {
                self.almond_eye(c, s, at, front);
                continue;
            }
            let z = front(x, 0.150);
            let eye = c.eyes;
            let slope = Vec3(-s * 0.17, 1.0, 0.0);
            self.ellipsoid(
                INK,
                at(x, 0.154, z - 0.001),
                Vec3(0.043 * eye, 0.034 * eye, 0.016) * h,
                slope,
                HEAD,
            );
            self.ellipsoid(
                WHITE,
                at(x, 0.150, z + 0.006),
                Vec3(0.038 * eye, 0.029 * eye, 0.014) * h,
                slope,
                HEAD,
            );
            let ix = x - s * 0.004;
            self.ellipsoid(
                IRIS,
                at(ix, 0.150, z + 0.017),
                Vec3(0.022 * eye, 0.026 * eye, 0.009) * h,
                Vec3::Y,
                HEAD,
            );
            self.ellipsoid(
                INK,
                at(ix, 0.151, z + 0.025),
                Vec3(0.010 * eye, 0.016 * eye, 0.0045) * h,
                Vec3::Y,
                HEAD,
            );
            self.ellipsoid(
                SHINE,
                at(ix - 0.007, 0.160, z + 0.029),
                Vec3(0.006, 0.007, 0.003) * h,
                Vec3::Y,
                HEAD,
            );
            self.ellipsoid(
                SHINE,
                at(ix + 0.008, 0.142, z + 0.028),
                Vec3(0.0035, 0.0035, 0.002) * h,
                Vec3::Y,
                HEAD,
            );
            self.line(
                HAIR,
                &(0..5)
                    .map(|i| {
                        let t = i as f32 / 4.0;
                        let x = x + s * (t - 0.5) * 0.066;
                        let y = 0.197 + 0.012 * (1.0 - (2.0 * t - 1.0).powi(2)) + 0.004 * t;
                        (
                            at(x, y, front(x, y) + 0.004),
                            (0.002 + 0.004 * (1.0 - t)) * h,
                            HEAD,
                        )
                    })
                    .collect::<Vec<_>>(),
            );
        }
        self.ellipsoid(
            SKIN,
            at(0.0, 0.115, if almond { 0.121 } else { 0.124 }),
            if almond {
                Vec3(0.011, 0.016, 0.012)
            } else {
                Vec3(0.018, 0.023, 0.020)
            } * h,
            Vec3(0.0, 1.0, -0.18),
            HEAD,
        );
        self.line(
            LIP,
            &(0..=10)
                .map(|i| {
                    let t = i as f32 / 5.0 - 1.0;
                    let x = t * if almond {
                        0.020 + 0.010 * c.smile
                    } else {
                        0.023 + 0.016 * c.smile
                    };
                    let y = 0.070 + 0.016 * c.smile * t * t;
                    (
                        at(x, y, front(x, y) + 0.003),
                        (0.0017 + if almond { 0.0015 } else { 0.0031 } * (1.0 - t * t)) * h,
                        HEAD,
                    )
                })
                .collect::<Vec<_>>(),
        );
        self.hair(c.hair, base, h, width);
    }

    fn hair(&mut self, style: Hair, base: f32, h: f32, width: f32) {
        if style == Hair::PetalBob {
            self.petal_bob(base, h, width);
            return;
        }
        let at = |x: f32, y: f32, z: f32| Vec3(x * h, base + y * h, z * h);
        let cap = |theta: f32, t: f32| {
            let (z, x) = theta.sin_cos();
            let front = z.max(0.0).powf(0.55);
            let back = match style {
                Hair::Buns => 1.78,
                Hair::Sweep => 1.73,
                Hair::Bob => 2.15,
                Hair::Long => 2.22,
                Hair::PetalBob => unreachable!(),
            };
            let bangs = match style {
                Hair::Bob => 1.13 + 0.16 * (-x).max(0.0) + 0.07 * (theta * 7.0).sin(),
                Hair::Sweep => 1.04 + 0.20 * x + 0.035 * (theta * 8.0).sin(),
                Hair::Buns => 0.88 + 0.08 * (theta * 5.0).sin(),
                Hair::Long => 0.99 + 0.20 * x + 0.08 * (theta * 4.0).sin(),
                Hair::PetalBob => unreachable!(),
            };
            let phi = (back + (bangs - back) * front) * t;
            at(
                0.165 * phi.sin() * x,
                0.188 + 0.151 * phi.cos(),
                -0.017 + 0.157 * phi.sin() * z,
            )
        };
        self.surfaces[HAIR].hair_shell(cap, at(0.0, 0.185, -0.017));
        for s in [-1.0, 1.0] {
            match style {
                Hair::Bob => {
                    self.ellipsoid(
                        HAIR,
                        at(s * 0.145, 0.144, -0.019),
                        Vec3(0.037, 0.121, 0.071) * h,
                        Vec3(-s * 0.16, 1.0, 0.0),
                        HEAD,
                    );
                    self.ellipsoid(
                        HAIR_DETAIL,
                        at(s * 0.151, 0.148, 0.033),
                        Vec3(0.021, 0.096, 0.028) * h,
                        Vec3(-s * 0.23, 1.0, 0.09),
                        HEAD,
                    );
                }
                Hair::Sweep => {
                    self.ellipsoid(
                        HAIR,
                        at(s * 0.141, 0.182, -0.041),
                        Vec3(0.025, 0.081, 0.081) * h,
                        Vec3(-s * 0.30, 1.0, 0.01),
                        HEAD,
                    );
                }
                Hair::Buns => {
                    self.ellipsoid(
                        HAIR,
                        at(s * 0.136, 0.297, -0.059),
                        Vec3(0.069, 0.073, 0.067) * h,
                        Vec3(s * 0.32, 1.0, 0.0),
                        HEAD,
                    );
                    self.ellipsoid(
                        HAIR_DETAIL,
                        at(s * 0.168, 0.307, -0.044),
                        Vec3(0.040, 0.050, 0.052) * h,
                        Vec3(s * 0.32, 1.0, 0.0),
                        HEAD,
                    );
                    self.ellipsoid(
                        ACCENT,
                        at(s * 0.113, 0.269, -0.011),
                        Vec3(0.035, 0.012, 0.019) * h,
                        Vec3(s * 0.46, 1.0, 0.0),
                        HEAD,
                    );
                }
                Hair::Long => {
                    let axis = Vec3(-s * 0.26, 1.0, 0.10);
                    self.tube(
                        HAIR,
                        &[
                            Ring::new(
                                at(s * 0.194, -0.223, -0.114),
                                0.008 * h,
                                0.010 * h,
                                Bind::blend(HEAD, CHEST, 0.8),
                            ),
                            Ring::new(
                                at(s * 0.178, -0.186, -0.113),
                                0.049 * h,
                                0.037 * h,
                                Bind::blend(HEAD, CHEST, 0.7),
                            ),
                            Ring::new(
                                at(s * 0.145, -0.086, -0.122),
                                0.068 * h,
                                0.053 * h,
                                Bind::blend(HEAD, NECK, 0.5),
                            ),
                            Ring::new(
                                at(s * 0.130, 0.045, -0.091),
                                0.067 * h,
                                0.064 * h,
                                Bind::one(HEAD),
                            ),
                            Ring::new(
                                at(s * 0.123, 0.187, -0.068),
                                0.043 * h,
                                0.060 * h,
                                Bind::one(HEAD),
                            ),
                        ],
                        axis,
                        24,
                    );
                    self.ellipsoid(
                        HAIR_DETAIL,
                        at(s * 0.145, 0.095, 0.019),
                        Vec3(0.024, 0.129, 0.030) * h,
                        Vec3(-s * 0.18, 1.0, 0.20),
                        HEAD,
                    );
                }
                Hair::PetalBob => unreachable!(),
            }
        }
        // Raised sections follow the curved fringe and stay part of the head skin.
        let guides: &[f32] = match style {
            Hair::Bob => &[0.37, 0.77, 1.16, 1.61, 2.12, 2.54],
            Hair::Sweep => &[0.20, 0.60, 1.03, 1.52, 2.10],
            Hair::Buns => &[0.65, 1.14, 1.78, 2.36],
            Hair::Long => &[0.46, 0.87, 1.28, 1.85, 2.44],
            Hair::PetalBob => unreachable!(),
        };
        for &theta in guides {
            let path = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let twist = if style == Hair::Sweep { -0.55 } else { 0.18 };
                    let p = cap(theta + twist * t, 0.19 + 0.78 * t);
                    let radial = (p - at(0.0, 0.188, -0.017)).unit();
                    let radius = (0.002 + 0.007 * (std::f32::consts::PI * t).sin()) * h;
                    (p + radial * radius * 0.20, radius, HEAD)
                })
                .collect::<Vec<_>>();
            self.line(HAIR_DETAIL, &path);
        }
    }

    fn profile(&mut self, material: usize, profile: &[(f32, f32, f32, u16)]) {
        let rings = profile
            .iter()
            .map(|&(y, rx, rz, joint)| Ring::new(Vec3(0.0, y, 0.0), rx, rz, Bind::one(joint)))
            .collect::<Vec<_>>();
        self.tube(material, &rings, Vec3::Y, 32);
    }

    fn line(&mut self, material: usize, path: &[(Vec3, f32, u16)]) {
        let rings = path
            .iter()
            .map(|&(p, radius, joint)| Ring::new(p, radius, radius, Bind::one(joint)))
            .collect::<Vec<_>>();
        self.tube(
            material,
            &rings,
            (rings.last().unwrap().center - rings[0].center).unit(),
            10,
        );
    }

    fn ellipsoid(&mut self, material: usize, center: Vec3, scale: Vec3, axis: Vec3, joint: u16) {
        let axis = axis.unit();
        let rings = (1..16)
            .map(|i| {
                let phi = std::f32::consts::PI * i as f32 / 16.0;
                Ring::new(
                    center - axis * (phi.cos() * scale.1),
                    scale.0 * phi.sin(),
                    scale.2 * phi.sin(),
                    Bind::one(joint),
                )
            })
            .collect::<Vec<_>>();
        self.surfaces[material].tube(
            &rings,
            axis,
            28,
            center - axis * scale.1,
            center + axis * scale.1,
        );
    }

    fn tube(&mut self, material: usize, rings: &[Ring], axis: Vec3, sections: u32) {
        self.surfaces[material].tube(
            rings,
            axis.unit(),
            sections,
            rings[0].center,
            rings[rings.len() - 1].center,
        );
    }
}

struct Ring {
    center: Vec3,
    rx: f32,
    rz: f32,
    bind: Bind,
}

impl Ring {
    fn new(center: Vec3, rx: f32, rz: f32, bind: Bind) -> Self {
        Self {
            center,
            rx,
            rz,
            bind,
        }
    }
}

impl Surface {
    fn push(&mut self, position: Vec3, bind: Bind) {
        self.vertices.push(Vertex {
            position,
            normal: Vec3::default(),
            bind,
            tone: 1.0,
        });
    }

    fn hair_shell(&mut self, cap: impl Fn(f32, f32) -> Vec3, inside: Vec3) {
        const COLUMNS: u32 = 48;
        const RINGS: u32 = 13;
        let angle = |column| TAU * column as f32 / COLUMNS as f32;
        let offset = self.vertices.len() as u32;
        let bind = Bind::one(HEAD);
        self.push(cap(0.0, 0.0), bind);
        for r in 1..=RINGS {
            for col in 0..COLUMNS {
                self.push(cap(angle(col), r as f32 / RINGS as f32), bind);
            }
        }
        for col in 0..COLUMNS {
            let a = offset + 1 + col;
            let b = offset + 1 + (col + 1) % COLUMNS;
            self.triangles.push([offset, b, a]);
            for row in 1..RINGS {
                let low_a = a + row * COLUMNS;
                let low_b = b + row * COLUMNS;
                self.triangles.extend([
                    [low_a, low_a - COLUMNS, low_b],
                    [low_b, low_a - COLUMNS, low_b - COLUMNS],
                ]);
            }
        }
        // Fold the visible rim inward before closing the underside.
        let rim = offset + 1 + (RINGS - 1) * COLUMNS;
        let inner = self.vertices.len() as u32;
        for col in 0..COLUMNS {
            self.push(inside * 0.08 + cap(angle(col), 1.0) * 0.92, bind);
        }
        let middle = self.vertices.len() as u32;
        self.push(inside, bind);
        for col in 0..COLUMNS {
            let next = (col + 1) % COLUMNS;
            self.triangles.extend([
                [rim + col, rim + next, inner + col],
                [inner + col, rim + next, inner + next],
                [inner + col, inner + next, middle],
            ]);
        }
        self.finish_normals(offset);
    }

    fn tube(&mut self, rings: &[Ring], axis: Vec3, sections: u32, start: Vec3, end: Vec3) {
        let reference = if axis.dot(Vec3::Z).abs() < 0.90 {
            Vec3::Z
        } else {
            Vec3::X
        };
        let right = axis.cross(reference).unit();
        let front = right.cross(axis).unit();
        let offset = self.vertices.len() as u32;
        for ring in rings {
            for i in 0..sections {
                let (sin, cos) = (TAU * i as f32 / sections as f32).sin_cos();
                self.push(
                    ring.center + right * (ring.rx * cos) + front * (ring.rz * sin),
                    ring.bind,
                );
            }
        }
        let bottom = self.vertices.len() as u32;
        let top = bottom + 1;
        let last = offset + (rings.len() as u32 - 1) * sections;
        self.push(start, rings[0].bind);
        self.push(end, rings[rings.len() - 1].bind);
        for i in 0..sections {
            let next = (i + 1) % sections;
            self.triangles.extend([
                [bottom, offset + i, offset + next],
                [top, last + next, last + i],
            ]);
            for r in 0..(rings.len() as u32 - 1) {
                let a = offset + r * sections;
                let b = a + sections;
                self.triangles
                    .extend([[a + i, b + i, a + next], [a + next, b + i, b + next]]);
            }
        }
        self.finish_normals(offset);
    }

    fn finish_normals(&mut self, offset: u32) {
        for &[a, b, c] in self.triangles.iter().rev() {
            if a < offset {
                break;
            }
            let [a, b, c] = [a, b, c].map(|i| i as usize);
            let [pa, pb, pc] = [a, b, c].map(|i| self.vertices[i].position);
            let normal = (pb - pa).cross(pc - pa);
            for i in [a, b, c] {
                self.vertices[i].normal = self.vertices[i].normal + normal;
            }
        }
        for vertex in &mut self.vertices[offset as usize..] {
            vertex.normal = vertex.normal.unit();
        }
    }
}
