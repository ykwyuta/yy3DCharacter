use crate::{
    export,
    mesh::Mesh,
    model::{self, Character, Preset, Result},
    preview::{self, Camera},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
};

const MODERN: &str = "2026-07-28";
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18"];
const SERVER_INFO: &str = "yy3DCharacter";
const INSTRUCTIONS: &str = "Create or read a character, pass the returned character to update_character or preview_character, then save it as .yychar or export it to Blender as .glb. File operations are relative to the configured workspace.";

pub fn serve(root: &Path) -> Result<()> {
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err("MCP workspace must be an existing directory".into());
    }
    let mut server = Server {
        root,
        handshake: Handshake::Waiting,
    };
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut line = Vec::new();
    const LIMIT: u64 = 128 * 1024;
    loop {
        line.clear();
        if (&mut input).take(LIMIT + 1).read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if line.len() as u64 > LIMIT {
            send(
                &mut output,
                &rpc_error(Value::Null, -32600, "Request is too large"),
            )?;
            break;
        }
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let response = match serde_json::from_slice(&line) {
            Ok(value) => server.handle(value),
            Err(_) => Some(rpc_error(Value::Null, -32700, "Parse error")),
        };
        if let Some(response) = response {
            send(&mut output, &response)?;
        }
    }
    Ok(())
}

fn send(output: &mut impl Write, response: &Value) -> Result<()> {
    serde_json::to_writer(&mut *output, response)?;
    output.write_all(b"\n")?;
    output.flush()?;
    Ok(())
}

enum Handshake {
    Waiting,
    Negotiated,
    Ready,
}

struct Server {
    root: PathBuf,
    handshake: Handshake,
}

impl Server {
    fn handle(&mut self, message: Value) -> Option<Value> {
        let id = message.get("id").cloned();
        let method = message["method"].as_str();
        if message["jsonrpc"] != "2.0"
            || method.is_none()
            || id
                .as_ref()
                .is_some_and(|id| !id.is_string() && !id.is_i64() && !id.is_u64())
        {
            return Some(rpc_error(Value::Null, -32600, "Invalid request"));
        }
        let method = method.unwrap();
        let params = &message["params"];
        if id.is_none()
            && method == "notifications/initialized"
            && matches!(self.handshake, Handshake::Negotiated)
        {
            self.handshake = Handshake::Ready;
        }
        let id = id?;
        if message.get("params").is_some() && !params.is_object() {
            return Some(rpc_error(id, -32602, "params must be an object"));
        }
        let protocol = params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
        let modern = protocol.is_some() || method == "server/discover";
        if modern && protocol != Some(MODERN) {
            let mut error = rpc_error(id, -32022, "Unsupported protocol version");
            error["error"]["data"] =
                json!({"supported":[MODERN],"requested":protocol.unwrap_or("")});
            return Some(error);
        }
        let info = json!({"name":SERVER_INFO,"version":env!("CARGO_PKG_VERSION")});
        let capabilities = json!({"tools":{}});
        let mut result = match method {
            "server/discover" => json!({
                "supportedVersions":[MODERN], "capabilities":capabilities, "instructions":INSTRUCTIONS,
                "_meta":{"io.modelcontextprotocol/serverInfo":info}
            }),
            "initialize" if !modern => {
                if !matches!(self.handshake, Handshake::Waiting) {
                    return Some(rpc_error(id, -32600, "Already initialized"));
                }
                let Some(requested) = params["protocolVersion"].as_str() else {
                    return Some(rpc_error(id, -32602, "protocolVersion is required"));
                };
                let version = LEGACY
                    .iter()
                    .find(|&&version| version == requested)
                    .unwrap_or(&LEGACY[0]);
                self.handshake = Handshake::Negotiated;
                json!({"protocolVersion":version,"capabilities":capabilities,"serverInfo":info,"instructions":INSTRUCTIONS})
            }
            "ping" => json!({}),
            _ if !modern && !matches!(self.handshake, Handshake::Ready) => {
                return Some(rpc_error(id, -32002, "Initialize the MCP session first"));
            }
            "tools/list" => json!({"tools": tools()}),
            "tools/call" => {
                let Some(name) = params["name"].as_str() else {
                    return Some(rpc_error(id, -32602, "Tool name is required"));
                };
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                match self.call(name, args) {
                    None => return Some(rpc_error(id, -32602, "Unknown tool")),
                    Some(Ok(result)) => result,
                    Some(Err(error)) => {
                        json!({"isError":true,"content":[{"type":"text","text":error.to_string()}]})
                    }
                }
            }
            _ => return Some(rpc_error(id, -32601, "Method not found")),
        };
        if modern {
            result["resultType"] = json!("complete");
        }
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }

    fn call(&self, name: &str, args: Value) -> Option<Result<Value>> {
        Some(match name {
            "list_presets" => parsed(args, |_: Empty| {
                Ok(data(json!({
                    "presets": Preset::ALL.iter().map(|&id| json!({"id":id.key(),"character":Character::from_preset(id)})).collect::<Vec<_>>()
                })))
            }),
            "create_character" => parsed(args, |input: Create| {
                let character = Character::from_preset(input.preset.unwrap_or(Preset::Atelier))
                    .patched(input.changes)?;
                Ok(data(json!({"character":character})))
            }),
            "update_character" => parsed(args, |input: Update| {
                let character = input.character.patched(input.changes)?;
                Ok(data(json!({"character":character})))
            }),
            "read_project" => parsed(args, |input: FileName| {
                let path = checked_path(&self.root, &input.filename, "yychar")?;
                Ok(data(json!({"character":model::load(&path)?})))
            }),
            "save_project" => parsed(args, |input: FileWrite| {
                let path = checked_path(&self.root, &input.filename, "yychar")?;
                model::save(&path, &input.character, input.overwrite)?;
                Ok(data(json!({"filename":input.filename})))
            }),
            "export_glb" => parsed(args, |input: FileWrite| {
                let path = checked_path(&self.root, &input.filename, "glb")?;
                export(&path, &input.character, input.overwrite)?;
                Ok(data(json!({"filename":input.filename})))
            }),
            "preview_character" => parsed(args, |input: Preview| {
                input.character.validate()?;
                let mut camera = Camera::default();
                match input.view {
                    View::Front => camera.yaw = 0.0,
                    View::Side => camera.yaw = std::f32::consts::FRAC_PI_2,
                    View::Back => camera.yaw = std::f32::consts::PI,
                    View::Portrait => camera.portrait = true,
                    View::Studio => {}
                }
                let png = preview::render_smooth(&Mesh::build(&input.character), camera, 512, 576)
                    .png()?;
                Ok(json!({"content":[
                    {"type":"text","text":format!("Preview of {}", input.character.name)},
                    {"type":"image","mimeType":"image/png","data":STANDARD.encode(png)}
                ]}))
            }),
            _ => return None,
        })
    }
}

fn rpc_error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn data(value: Value) -> Value {
    json!({"content":[{"type":"text","text":value.to_string()}],"structuredContent":value})
}

fn parsed<T: DeserializeOwned>(
    args: Value,
    call: impl FnOnce(T) -> Result<Value>,
) -> Result<Value> {
    call(serde_json::from_value(args)?)
}

fn checked_path(root: &Path, filename: &str, extension: &str) -> Result<PathBuf> {
    let Some((stem, actual)) = filename.rsplit_once('.') else {
        return Err(format!("Use a workspace filename ending in .{extension}").into());
    };
    if !actual.eq_ignore_ascii_case(extension)
        || filename.len() > 200
        || stem.trim().is_empty()
        || stem.starts_with('.')
        || stem.ends_with(['.', ' '])
        || filename
            .chars()
            .any(|ch| ch.is_control() || "/\\:?*<>|\"".contains(ch))
    {
        return Err(format!("Use a single workspace filename ending in .{extension}").into());
    }
    let device = stem
        .split('.')
        .next()
        .unwrap()
        .trim_end()
        .to_ascii_uppercase();
    if matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            device
                .strip_prefix(prefix)
                .is_some_and(|n| n.chars().count() == 1 && "123456789¹²³".contains(n))
        })
    {
        return Err("Reserved filename".into());
    }
    let path = root.join(filename);
    match fs::symlink_metadata(&path) {
        Ok(metadata)
            if !metadata.file_type().is_file() || !path.canonicalize()?.starts_with(root) =>
        {
            Err("The workspace path must be a regular file".into())
        }
        Ok(_) => Ok(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(path),
        Err(error) => Err(error.into()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Create {
    preset: Option<Preset>,
    #[serde(default = "object")]
    changes: Value,
}

fn object() -> Value {
    json!({})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Update {
    character: Character,
    changes: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileName {
    filename: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileWrite {
    character: Character,
    filename: String,
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    character: Character,
    #[serde(default)]
    view: View,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum View {
    #[default]
    Studio,
    Front,
    Side,
    Back,
    Portrait,
}

fn tools() -> Vec<Value> {
    let patch = Character::schema();
    let mut character = patch.clone();
    character["required"] = json!(
        patch["properties"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|key| *key != "face_style")
            .collect::<Vec<_>>()
    );
    let filename = |ext: &str| {
        json!({
            "type":"string","description":format!("Single workspace filename with a .{ext} extension"),"maxLength":200
        })
    };
    let overwrite = json!({"type":"boolean","default":false,"description":"Replace the named file if it exists"});
    let tool = |name: &str,
                description: &str,
                properties: Value,
                required: &[&str],
                writes_files: bool| {
        json!({
            "name":name,"description":description,
            "inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},
            "annotations":{"readOnlyHint":!writes_files,"destructiveHint":writes_files,"openWorldHint":false}
        })
    };
    vec![
        tool(
            "list_presets",
            "List built-in designs and their character parameters.",
            json!({}),
            &[],
            false,
        ),
        tool(
            "create_character",
            "Create a character from a preset and optional parameter overrides. Returns a character object.",
            json!({"preset":{"type":"string","enum":Preset::ALL.iter().map(|item| item.key()).collect::<Vec<_>>()},"changes":patch}),
            &[],
            false,
        ),
        tool(
            "update_character",
            "Apply only the supplied fields to a previously returned character object.",
            json!({"character":character,"changes":patch}),
            &["character", "changes"],
            false,
        ),
        tool(
            "read_project",
            "Read an editable .yychar project from the MCP workspace.",
            json!({"filename":filename("yychar")}),
            &["filename"],
            false,
        ),
        tool(
            "save_project",
            "Write a character as an editable project that the desktop studio can open.",
            json!({"character":character,"filename":filename("yychar"),"overwrite":overwrite}),
            &["character", "filename"],
            true,
        ),
        tool(
            "preview_character",
            "Render a PNG from a full-body angle or a face close-up.",
            json!({"character":character,"view":{"type":"string","enum":["studio","front","side","back","portrait"]}}),
            &["character"],
            false,
        ),
        tool(
            "export_glb",
            "Write a GLB with materials and a weighted humanoid skeleton for Blender.",
            json!({"character":character,"filename":filename("glb"),"overwrite":overwrite}),
            &["character", "filename"],
            true,
        ),
    ]
}
