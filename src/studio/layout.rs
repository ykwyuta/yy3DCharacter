use super::{Action, Area, Canvas, State, Tab, canvas::Font};
use crate::{
    mesh::Mesh,
    model::{Character, FaceStyle, Field, Hair, Outfit, Preset, Swatch},
    preview,
};

const BACK: u32 = 0x161722;
const PANEL: u32 = 0x1d1f2c;
const INPUT: u32 = 0x272938;
const BORDER: u32 = 0x323548;
const TEXT: u32 = 0xf0eef8;
const MUTED: u32 = 0xb0b3c7;
const QUIET: u32 = 0x9599b1;
const ACCENT: u32 = 0xd0baff;
const SELECTED: u32 = 0x3b304e;
const VIEW_CHROME: u32 = 0x27263a;

pub fn draw(c: &Canvas, s: &mut State, w: i32, h: i32) {
    s.actions.clear();
    c.fill(Area::new(0, 0, w, h), BACK);
    let left = 192;
    let right = w - 292;
    let top = 61;
    let foot = h - 31;
    c.fill(Area::new(0, 0, w, top), PANEL);
    c.fill(Area::new(0, top, left, foot - top), PANEL);
    c.fill(Area::new(right, top, w - right, foot - top), PANEL);
    c.fill(Area::new(0, top - 1, w, 1), BORDER);
    c.fill(Area::new(left - 1, top, 1, foot - top), BORDER);
    c.fill(Area::new(right, top, 1, foot - top), BORDER);
    c.fill(Area::new(0, foot, w, 1), BORDER);
    header(c, s, w);
    presets(c, s);
    let viewport = Area::new(left + 12, top + 12, right - left - 24, foot - top - 24);
    stage(c, s, viewport);
    inspector(c, s, right);
    let file = match &s.file {
        Some(path) => path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned(),
        None => "Untitled project".into(),
    };
    let project = if s.dirty() {
        format!("{file}  •  Unsaved changes")
    } else {
        file
    };
    c.text(
        Area::new(16, foot + 1, left + 225, 30),
        &project,
        MUTED,
        Font::Tiny,
    );
    if !s.status.is_empty() {
        c.centered(
            Area::new(left + 225, foot + 1, (right - left - 235).max(105), 30),
            &s.status,
            ACCENT,
            Font::Button,
        );
    }
    c.centered(
        Area::new(w - 145, foot + 1, 145, 30),
        "GLB  /  glTF 2.0",
        QUIET,
        Font::Tiny,
    );
}

fn header(c: &Canvas, s: &mut State, w: i32) {
    c.rounded(Area::new(17, 15, 31, 31), ACCENT, ACCENT, 8);
    c.centered(Area::new(17, 15, 31, 31), "yy", 0x312442, Font::Title);
    c.text(
        Area::new(58, 14, 145, 32),
        "yy3DCharacter",
        TEXT,
        Font::Title,
    );
    let top = 14;
    for (x, label, action) in [
        (214, "New", Action::New),
        (272, "Open", Action::Open),
        (330, "Save", Action::Save),
    ] {
        button(
            c,
            s,
            Area::new(x, top, 54, 32),
            label,
            action,
            Button::Plain,
        );
    }
    c.fill(Area::new(402, 19, 1, 22), BORDER);
    button(
        c,
        s,
        Area::new(415, top, 52, 32),
        "Undo",
        Action::Undo,
        if s.undo.is_empty() {
            Button::Disabled
        } else {
            Button::Plain
        },
    );
    button(
        c,
        s,
        Area::new(470, top, 52, 32),
        "Redo",
        Action::Redo,
        if s.redo.is_empty() {
            Button::Disabled
        } else {
            Button::Plain
        },
    );
    button(
        c,
        s,
        Area::new(w - 151, top, 132, 32),
        "Export GLB   ↗",
        Action::Export,
        Button::Primary,
    );
}

fn presets(c: &Canvas, s: &mut State) {
    c.text(Area::new(18, 79, 155, 24), "Presets", TEXT, Font::Title);
    c.text(
        Area::new(18, 106, 155, 18),
        "Choose a starting look",
        MUTED,
        Font::Label,
    );
    for (i, &preset) in Preset::ALL.iter().enumerate() {
        let area = Area::new(13, 140 + 70 * i as i32, 165, 64);
        let template = Character::from_preset(preset);
        let selected = s.character == template;
        c.rounded(
            area,
            if selected { SELECTED } else { INPUT },
            if selected { 0x9b80c5 } else { BORDER },
            9,
        );
        c.image(&s.thumbnails[i], Area::new(area.x + 6, area.y + 6, 53, 52));
        c.text(
            Area::new(area.x + 70, area.y + 10, 92, 22),
            preset.label(),
            TEXT,
            Font::Button,
        );
        for (j, color) in [
            template.hair_color,
            template.top_color,
            template.accent_color,
        ]
        .into_iter()
        .enumerate()
        {
            let [r, g, b] = color.0;
            let rgb = u32::from_be_bytes([0, r, g, b]);
            c.rounded(
                Area::new(area.x + 70 + j as i32 * 15, area.y + 37, 10, 10),
                rgb,
                rgb,
                5,
            );
        }
        s.actions.push((area, Action::Preset(preset)));
    }
}

fn stage(c: &Canvas, s: &mut State, area: Area) {
    if area.w <= 0 || area.h <= 0 {
        return;
    }
    let mesh = s.mesh.get_or_insert_with(|| Mesh::build(&s.character));
    let (width, height) = if s.drag.is_some() {
        (area.w as usize, area.h as usize)
    } else {
        c.render_size(area)
    };
    if s.frame
        .as_ref()
        .is_none_or(|frame| frame.width != width || frame.height != height)
    {
        let render = if s.drag.is_none() && width * height <= 420_000 {
            preview::render_smooth
        } else {
            preview::render
        };
        s.frame = Some(render(mesh, s.camera, width, height));
    }
    c.image(s.frame.as_ref().unwrap(), area);
    s.actions.push((area, Action::Orbit));
    c.rounded(
        Area::new(area.x + 13, area.y + 13, 109, 27),
        VIEW_CHROME,
        0x554766,
        8,
    );
    c.fill(Area::new(area.x + 23, area.y + 24, 5, 5), ACCENT);
    c.text(
        Area::new(area.x + 34, area.y + 13, 85, 27),
        "3D VIEWPORT",
        TEXT,
        Font::Tiny,
    );
    let strip = Area::new(area.x + area.w / 2 - 134, area.y + area.h - 50, 268, 33);
    c.rounded(strip, VIEW_CHROME, 0x51455e, 9);
    let close = |radians: f32, target: f32| {
        let distance = (radians - target).rem_euclid(std::f32::consts::TAU);
        distance.min(std::f32::consts::TAU - distance) < 0.02 && s.camera.zoom == 1.0
    };
    let selected = [
        !s.camera.portrait && close(s.camera.yaw, 0.0),
        !s.camera.portrait && close(s.camera.yaw, preview::Camera::default().yaw),
        !s.camera.portrait && close(s.camera.yaw, std::f32::consts::FRAC_PI_2),
        s.camera.portrait,
    ];
    let views = [
        ("Front", Action::Front),
        ("Angle", Action::Angle),
        ("Side", Action::Side),
        ("Face", Action::Portrait),
    ];
    for (i, (label, action)) in views.into_iter().enumerate() {
        let area = Area::new(strip.x + 4 + 65 * i as i32, strip.y + 4, 65, 26);
        button(
            c,
            s,
            area,
            label,
            action,
            if selected[i] {
                Button::Selected
            } else {
                Button::Ghost
            },
        );
    }
    c.centered(
        Area::new(area.x, area.y + area.h - 16, area.w, 14),
        "DRAG TO ORBIT    ·    SCROLL TO ZOOM",
        MUTED,
        Font::Tiny,
    );
}

fn inspector(c: &Canvas, s: &mut State, right: i32) {
    let x = right + 16;
    c.text(
        Area::new(x, 77, 250, 19),
        "CHARACTER NAME",
        QUIET,
        Font::Tiny,
    );
    let name = Area::new(x, 101, 260, 36);
    c.rounded(name, INPUT, BORDER, 7);
    c.text(
        Area::new(x + 10, 101, 208, 36),
        &s.character.name,
        TEXT,
        Font::Project,
    );
    c.centered(Area::new(x + 218, 101, 46, 36), "Edit", MUTED, Font::Button);
    s.actions.push((name, Action::Rename));
    c.fill(Area::new(x, 154, 260, 1), BORDER);
    for (i, (label, tab)) in [
        ("Body", Tab::Body),
        ("Face", Tab::Face),
        ("Style", Tab::Style),
        ("Palette", Tab::Palette),
    ]
    .into_iter()
    .enumerate()
    {
        button(
            c,
            s,
            Area::new(x + i as i32 * 65, 168, 62, 31),
            label,
            Action::Tab(tab),
            if tab == s.tab {
                Button::Selected
            } else {
                Button::Plain
            },
        );
    }
    match s.tab {
        Tab::Body => sliders(
            c,
            s,
            x,
            "Proportions",
            &[
                Field::Height,
                Field::Head,
                Field::Shoulders,
                Field::Waist,
                Field::Hips,
                Field::Legs,
            ],
        ),
        Tab::Face => {
            sliders(
                c,
                s,
                x,
                "Facial features",
                &[Field::Jaw, Field::Eyes, Field::Spacing, Field::Smile],
            );
            c.text(Area::new(x, 444, 260, 22), "Eye shape", TEXT, Font::Label);
            for (i, &style) in FaceStyle::ALL.iter().enumerate() {
                button(
                    c,
                    s,
                    Area::new(x + i as i32 * 132, 471, 126, 34),
                    style.label(),
                    Action::FaceStyle(style),
                    if s.character.face_style == style {
                        Button::Selected
                    } else {
                        Button::Plain
                    },
                );
            }
        }
        Tab::Style => {
            c.text(Area::new(x, 215, 260, 35), "Hair", TEXT, Font::Title);
            for (i, &hair) in Hair::ALL.iter().enumerate() {
                let area = Area::new(x + 132 * (i as i32 % 2), 261 + 43 * (i as i32 / 2), 126, 36);
                button(
                    c,
                    s,
                    area,
                    hair.label(),
                    Action::Hair(hair),
                    if s.character.hair == hair {
                        Button::Selected
                    } else {
                        Button::Plain
                    },
                );
            }
            let outfit_y = 261 + 43 * Hair::ALL.len().div_ceil(2) as i32 + 10;
            c.text(Area::new(x, outfit_y, 260, 35), "Outfit", TEXT, Font::Title);
            for (i, &outfit) in Outfit::ALL.iter().enumerate() {
                let area = Area::new(
                    x + 132 * (i as i32 % 2),
                    outfit_y + 40 + 43 * (i as i32 / 2),
                    126,
                    36,
                );
                button(
                    c,
                    s,
                    area,
                    outfit.label(),
                    Action::Outfit(outfit),
                    if s.character.outfit == outfit {
                        Button::Selected
                    } else {
                        Button::Plain
                    },
                );
            }
        }
        Tab::Palette => {
            c.text(Area::new(x, 215, 260, 35), "Colors", TEXT, Font::Title);
            for (i, swatch) in Swatch::ALL.into_iter().enumerate() {
                let area = Area::new(x, 257 + 44 * i as i32, 260, 38);
                c.rounded(area, INPUT, BORDER, 7);
                let color = s.character.color(swatch);
                let [r, g, b] = color.0;
                let rgb = u32::from_be_bytes([0, r, g, b]);
                c.rounded(Area::new(x + 7, area.y + 7, 24, 24), rgb, rgb, 6);
                c.text(
                    Area::new(x + 42, area.y, 121, area.h),
                    swatch.label(),
                    TEXT,
                    Font::Button,
                );
                c.text(
                    Area::new(x + 179, area.y, 76, area.h),
                    &color.to_string(),
                    MUTED,
                    Font::Button,
                );
                s.actions.push((area, Action::Color(swatch)));
            }
        }
    }
}

fn sliders(c: &Canvas, s: &mut State, x: i32, title: &str, fields: &[Field]) {
    c.text(Area::new(x, 215, 260, 35), title, TEXT, Font::Title);
    for (i, &field) in fields.iter().enumerate() {
        let y = 251 + i as i32 * 46;
        let (_, label, min, max) = field.spec();
        let value = field.get(&s.character);
        let display = if matches!(field, Field::Height) {
            format!("{value:.2} m")
        } else {
            format!("{:.0}%", value * 100.0)
        };
        c.text(Area::new(x + 1, y, 184, 22), label, TEXT, Font::Label);
        c.centered(
            Area::new(x + 202, y, 58, 22),
            &display,
            ACCENT,
            Font::Button,
        );
        let area = Area::new(x, y + 20, 260, 24);
        let length = area.w - 14;
        let amount = (length as f32 * (value - min) / (max - min)).round() as i32;
        c.rounded(
            Area::new(area.x + 7, area.y + 10, length, 4),
            BORDER,
            BORDER,
            3,
        );
        if amount > 0 {
            c.rounded(
                Area::new(area.x + 7, area.y + 10, amount, 4),
                0x967bc5,
                0x967bc5,
                3,
            );
        }
        c.rounded(
            Area::new(area.x + amount, area.y + 5, 14, 14),
            ACCENT,
            ACCENT,
            15,
        );
        s.actions.push((area, Action::Slider(field)));
    }
}

enum Button {
    Plain,
    Primary,
    Selected,
    Ghost,
    Disabled,
}

fn button(c: &Canvas, s: &mut State, area: Area, label: &str, action: Action, look: Button) {
    let (fill, border, text) = match look {
        Button::Plain => (INPUT, BORDER, TEXT),
        Button::Primary => (ACCENT, ACCENT, 0x292039),
        Button::Selected => (SELECTED, 0x9478bd, ACCENT),
        Button::Ghost => (VIEW_CHROME, VIEW_CHROME, MUTED),
        Button::Disabled => (PANEL, BORDER, QUIET),
    };
    c.rounded(area, fill, border, 7);
    c.centered(area, label, text, Font::Button);
    if !matches!(look, Button::Disabled) {
        s.actions.push((area, action));
    }
}
