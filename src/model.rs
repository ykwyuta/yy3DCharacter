use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fmt,
    fs::File,
    io::{BufReader, Write},
    path::Path,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const VERSION: u32 = 1;
const MAX_PROJECT_BYTES: u64 = 32 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color(pub [u8; 3]);

impl Color {
    pub const fn hex(rgb: u32) -> Self {
        Self([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
    }

    pub fn linear(self) -> [f32; 3] {
        self.0
            .map(|channel| srgb_to_linear(f32::from(channel) / 255.0))
    }
}

pub(crate) fn srgb_to_linear(x: f32) -> f32 {
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02X}{g:02X}{b:02X}")
    }
}

impl From<Color> for String {
    fn from(color: Color) -> Self {
        color.to_string()
    }
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        if let Some(hex) = value.strip_prefix('#') {
            if hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Ok(Color::hex(u32::from_str_radix(hex, 16).unwrap()));
            }
        }
        Err(format!("Expected a color in #RRGGBB format, got '{value}'"))
    }
}

macro_rules! choices {
    ($(#[$enum_attr:meta])* $name:ident {
        $($(#[$variant_attr:meta])* $value:ident => ($key:literal, $label:literal)),+ $(,)?
    }) => {
        $(#[$enum_attr])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $($(#[$variant_attr])* #[serde(rename = $key)] $value),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$value),+];
            pub fn key(self) -> &'static str { match self { $(Self::$value => $key),+ } }
            #[cfg(windows)]
            pub fn label(self) -> &'static str { match self { $(Self::$value => $label),+ } }
        }
    };
}

choices!(Hair { Bob => ("bob", "Bob"), Sweep => ("swept", "Swept"),
    Buns => ("buns", "Buns"), Long => ("long", "Long"), PetalBob => ("petal_bob", "Petal Bob") });
choices!(Outfit { Jacket => ("jacket", "Jacket"), Tunic => ("tunic", "Tunic"),
    Sport => ("sport", "Sport"), BlouseSkirt => ("blouse_skirt", "Blouse & Skirt") });
choices!(#[derive(Default)] FaceStyle {
    #[default]
    Classic => ("classic", "Classic"),
    Almond => ("almond", "Almond"),
});
choices!(Preset { Atelier => ("atelier", "Atelier"), Courier => ("courier", "Courier"),
    Solstice => ("solstice", "Solstice"), Harbor => ("harbor", "Harbor"), Koharu => ("koharu", "Koharu") });

#[derive(Clone, Copy, Debug)]
pub enum Swatch {
    Skin,
    Hair,
    Eyes,
    Top,
    Bottom,
    Accent,
}

impl Swatch {
    pub const ALL: [Self; 6] = [
        Self::Skin,
        Self::Hair,
        Self::Eyes,
        Self::Top,
        Self::Bottom,
        Self::Accent,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Skin => "skin",
            Self::Hair => "hair_color",
            Self::Eyes => "eye_color",
            Self::Top => "top_color",
            Self::Bottom => "bottom_color",
            Self::Accent => "accent_color",
        }
    }

    #[cfg(windows)]
    pub fn label(self) -> &'static str {
        match self {
            Self::Skin => "Skin",
            Self::Hair => "Hair",
            Self::Eyes => "Iris",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Accent => "Accent",
        }
    }
}

macro_rules! character {
    ($($field:ident : $member:ident => ($label:literal, $min:literal, $max:literal, $default:literal)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug)]
        pub enum Field { $($field),+ }
        impl Field {
            pub const ALL: &'static [Self] = &[$(Self::$field),+];
            pub fn spec(self) -> (&'static str, &'static str, f32, f32) {
                match self { $(Self::$field => (stringify!($member), $label, $min, $max)),+ }
            }
            #[cfg(windows)]
            pub fn get(self, c: &Character) -> f32 { match self { $(Self::$field => c.$member),+ } }
            #[cfg(windows)]
            pub fn set(self, c: &mut Character, value: f32) {
                let (_, _, min, max) = self.spec();
                match self { $(Self::$field => c.$member = value.clamp(min, max)),+ }
            }
        }

        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Character {
            pub name: String,
            $(pub $member: f32,)+
            pub hair: Hair,
            pub outfit: Outfit,
            #[serde(default)]
            pub face_style: FaceStyle,
            pub skin: Color,
            pub hair_color: Color,
            pub eye_color: Color,
            pub top_color: Color,
            pub bottom_color: Color,
            pub accent_color: Color,
        }

        impl Default for Character {
            fn default() -> Self {
                Self {
                    name: "Atelier".into(),
                    $($member: $default,)+
                    hair: Hair::Bob, outfit: Outfit::Jacket, face_style: FaceStyle::Classic,
                    skin: Color::hex(0xf0b49b), hair_color: Color::hex(0x39334d),
                    eye_color: Color::hex(0x8775e2), top_color: Color::hex(0xb3a4ee),
                    bottom_color: Color::hex(0x252d49), accent_color: Color::hex(0xffd2a4),
                }
            }
        }

        impl Character {
            pub fn validate(&self) -> Result<()> {
                if self.name.trim().is_empty() || self.name.chars().count() > 64 || self.name.chars().any(char::is_control) {
                    return Err("Name must contain 1–64 characters without control characters".into());
                }
                $(
                    if !($min..=$max).contains(&self.$member) {
                        return Err(format!("{} must be between {} and {}", stringify!($member), $min, $max).into());
                    }
                )+
                Ok(())
            }
        }
    };
}

character! {
    Height: height => ("Height", 1.25, 2.05, 1.65),
    Head: head => ("Head size", 0.83, 1.18, 1.0),
    Shoulders: shoulders => ("Shoulder width", 0.82, 1.22, 1.0),
    Waist: waist => ("Waist width", 0.80, 1.22, 1.0),
    Hips: hips => ("Hip width", 0.82, 1.22, 1.0),
    Legs: legs => ("Leg length", 0.88, 1.13, 1.0),
    Jaw: jaw => ("Jaw width", 0.77, 1.23, 1.0),
    Eyes: eyes => ("Eye size", 0.75, 1.22, 1.0),
    Spacing: eye_spacing => ("Eye spacing", 0.86, 1.15, 1.0),
    Smile: smile => ("Smile", 0.0, 1.0, 0.48),
}

impl Character {
    pub fn from_preset(preset: Preset) -> Self {
        let mut c = Self::default();
        let colors = match preset {
            Preset::Atelier => return c,
            Preset::Courier => {
                c.name = "Courier".into();
                c.height = 1.78;
                c.head = 0.90;
                c.shoulders = 1.16;
                c.jaw = 1.13;
                c.eyes = 0.89;
                c.hair = Hair::Sweep;
                c.outfit = Outfit::Sport;
                [0xc88461, 0x473240, 0x9cdec5, 0x328875, 0x20313b, 0xf3c876]
            }
            Preset::Solstice => {
                c.name = "Solstice".into();
                c.height = 1.55;
                c.head = 1.07;
                c.hips = 1.09;
                c.smile = 0.77;
                c.hair = Hair::Buns;
                c.outfit = Outfit::Tunic;
                [0xa66753, 0x261e39, 0xe2a669, 0xba566b, 0x332641, 0xf4b78a]
            }
            Preset::Harbor => {
                c.name = "Harbor".into();
                c.height = 1.69;
                c.legs = 1.07;
                c.eyes = 1.10;
                c.jaw = 0.90;
                c.hair = Hair::Long;
                c.outfit = Outfit::Jacket;
                [0xf1c5a9, 0xae674a, 0x60a3b4, 0x526792, 0x242b49, 0xbce4df]
            }
            Preset::Koharu => {
                c.name = "Koharu".into();
                c.height = 1.60;
                c.head = 0.85;
                c.shoulders = 0.88;
                c.waist = 0.80;
                c.hips = 1.01;
                c.legs = 1.08;
                c.jaw = 0.87;
                c.eyes = 0.95;
                c.eye_spacing = 0.99;
                c.smile = 0.51;
                c.hair = Hair::PetalBob;
                c.outfit = Outfit::BlouseSkirt;
                c.face_style = FaceStyle::Almond;
                [0xffcdb0, 0xb37354, 0xc78a36, 0x7b9393, 0x414252, 0xf4cc80]
            }
        };
        [
            c.skin,
            c.hair_color,
            c.eye_color,
            c.top_color,
            c.bottom_color,
            c.accent_color,
        ] = colors.map(Color::hex);
        c
    }

    #[cfg(windows)]
    pub fn color(&self, swatch: Swatch) -> Color {
        match swatch {
            Swatch::Skin => self.skin,
            Swatch::Hair => self.hair_color,
            Swatch::Eyes => self.eye_color,
            Swatch::Top => self.top_color,
            Swatch::Bottom => self.bottom_color,
            Swatch::Accent => self.accent_color,
        }
    }

    #[cfg(windows)]
    pub fn set_color(&mut self, swatch: Swatch, value: Color) {
        *match swatch {
            Swatch::Skin => &mut self.skin,
            Swatch::Hair => &mut self.hair_color,
            Swatch::Eyes => &mut self.eye_color,
            Swatch::Top => &mut self.top_color,
            Swatch::Bottom => &mut self.bottom_color,
            Swatch::Accent => &mut self.accent_color,
        } = value;
    }

    pub fn patched(&self, patch: Value) -> Result<Self> {
        let patch = patch.as_object().ok_or("Changes must be a JSON object")?;
        let mut character = serde_json::to_value(self)?;
        character.as_object_mut().unwrap().extend(patch.clone());
        let candidate: Self = serde_json::from_value(character)?;
        candidate.validate()?;
        Ok(candidate)
    }

    pub fn schema() -> Value {
        let mut schema = json!({
            "type": "object", "additionalProperties": false, "properties": {
                "name": {"type":"string","minLength":1,"maxLength":64},
                "hair": {"type":"string","enum": Hair::ALL.iter().map(|item| item.key()).collect::<Vec<_>>()},
                "outfit": {"type":"string","enum": Outfit::ALL.iter().map(|item| item.key()).collect::<Vec<_>>()},
                "face_style": {"type":"string","default":"classic","enum": FaceStyle::ALL.iter().map(|item| item.key()).collect::<Vec<_>>()}
            }
        });
        for field in Field::ALL {
            let (key, label, min, max) = field.spec();
            schema["properties"][key] =
                json!({"type":"number", "description":label, "minimum":min, "maximum":max});
        }
        for swatch in Swatch::ALL {
            schema["properties"][swatch.key()] =
                json!({"type":"string","pattern":"^#[0-9a-fA-F]{6}$"});
        }
        schema
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    version: u32,
    character: Character,
}

pub fn load(path: &Path) -> Result<Character> {
    let file = File::open(path)?;
    if file.metadata()?.len() > MAX_PROJECT_BYTES {
        return Err("Project file is too large".into());
    }
    use std::io::Read;
    let mut bytes = Vec::new();
    BufReader::new(file)
        .take(MAX_PROJECT_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_PROJECT_BYTES {
        return Err("Project file is too large".into());
    }
    let document: Project = serde_json::from_slice(&bytes)?;
    if document.version != VERSION {
        return Err(format!("Unsupported project version {}", document.version).into());
    }
    document.character.validate()?;
    Ok(document.character)
}

pub fn save(path: &Path, character: &Character, overwrite: bool) -> Result<()> {
    character.validate()?;
    let mut bytes = serde_json::to_vec_pretty(&Project {
        version: VERSION,
        character: character.clone(),
    })?;
    bytes.push(b'\n');
    write_file(path, &bytes, overwrite)
}

pub fn write_file(path: &Path, bytes: &[u8], overwrite: bool) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    if overwrite {
        file.persist(path)?;
    } else {
        file.persist_noclobber(path)?;
    }
    Ok(())
}
