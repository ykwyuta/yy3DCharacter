use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

struct Client {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    next_id: u32,
    modern: bool,
}

impl Client {
    fn start(workspace: &Path, modern: bool) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_yy3dcharacter"))
            .arg("mcp")
            .arg(workspace)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            input,
            output,
            next_id: 1,
            modern,
        }
    }

    fn request(&mut self, method: &str, mut params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        if self.modern {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                "io.modelcontextprotocol/clientInfo":{"name":"workflow-test","version":"1"},
                "io.modelcontextprotocol/clientCapabilities":{}
            });
        }
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        let response: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["id"], id);
        if self.modern && response.get("result").is_some() {
            assert_eq!(response["result"]["resultType"], "complete");
        }
        response
    }

    fn send(&mut self, message: Value) {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{message}").unwrap();
        input.flush().unwrap();
    }

    fn tool(&mut self, name: &str, args: Value) -> Value {
        let response = self.request("tools/call", json!({"name":name,"arguments":args}));
        assert!(response.get("result").is_some(), "{response}");
        response["result"].clone()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

#[test]
fn creates_edits_previews_and_exports_over_stdio() {
    let workspace = tempfile::tempdir().unwrap();
    let mut client = Client::start(workspace.path(), true);
    let discovery = client.request("server/discover", json!({}));
    assert_eq!(discovery["result"]["supportedVersions"][0], "2026-07-28");
    let listed = client.request("tools/list", json!({}));
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 7);

    let created = client.tool("create_character", json!({"preset":"koharu"}));
    let character = &created["structuredContent"]["character"];
    assert_eq!(character["hair"], "petal_bob");
    assert_eq!(character["face_style"], "almond");
    let invalid = client.tool(
        "update_character",
        json!({"character":character,"changes":{"height":999}}),
    );
    assert_eq!(invalid["isError"], true);
    let edit = client.tool(
        "update_character",
        json!({
        "character":character,"changes":{"name":"こはる","eye_color":"#D687AF"}
        }),
    );
    let character = &edit["structuredContent"]["character"];
    assert_eq!(character["name"], "こはる");
    assert_eq!(character["outfit"], "blouse_skirt");
    assert_eq!(character["eye_color"], "#D687AF");

    let payload = json!({"character":character,"filename":"avatar.yychar"});
    let outside = client.tool(
        "save_project",
        json!({"character":character,"filename":"../escape.yychar"}),
    );
    assert_eq!(outside["isError"], true);
    let written = client.tool("save_project", payload.clone());
    assert_eq!(written["structuredContent"]["filename"], "avatar.yychar");
    let duplicate = client.tool("save_project", payload);
    assert_eq!(duplicate["isError"], true);
    let read = client.tool("read_project", json!({"filename":"avatar.yychar"}));
    assert_eq!(read["structuredContent"]["character"], *character);

    let preview = client.tool(
        "preview_character",
        json!({"character":character,"view":"portrait"}),
    );
    let image = &preview["content"][1];
    assert_eq!(image["mimeType"], "image/png");
    let png = STANDARD.decode(image["data"].as_str().unwrap()).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");

    let exported = client.tool(
        "export_glb",
        json!({"character":character,"filename":"avatar.glb"}),
    );
    assert_eq!(exported["structuredContent"]["filename"], "avatar.glb");
    let glb = fs::read(workspace.path().join("avatar.glb")).unwrap();
    assert_eq!(&glb[..8], b"glTF\x02\0\0\0");
    assert_eq!(
        u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize,
        glb.len()
    );
    let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let scene: Value = serde_json::from_slice(&glb[20..20 + json_len]).unwrap();
    assert_eq!(scene["skins"][0]["joints"].as_array().unwrap().len(), 17);
    assert_eq!(scene["meshes"][0]["name"], "こはる");
    let materials = scene["materials"].as_array().unwrap();
    for name in ["Pleated skirt", "Ivory fabric", "Mary Jane leather"] {
        assert!(materials.iter().any(|material| material["name"] == name));
    }
    for part in scene["meshes"][0]["primitives"].as_array().unwrap() {
        let material = &materials[part["material"].as_u64().unwrap() as usize];
        if matches!(
            material["name"].as_str(),
            Some("Clothing" | "Pleated skirt" | "Hair")
        ) {
            let color = part["attributes"]["COLOR_0"].as_u64().unwrap() as usize;
            assert_eq!(scene["accessors"][color]["type"], "VEC3");
        }
        assert!(part["attributes"]["JOINTS_0"].is_u64());
        assert!(part["attributes"]["WEIGHTS_0"].is_u64());
    }
}

#[test]
fn negotiates_legacy_stdio_clients() {
    let workspace = tempfile::tempdir().unwrap();
    for version in ["2025-11-25", "2025-06-18"] {
        let mut client = Client::start(workspace.path(), false);
        let hello = client.request("initialize",json!({
            "protocolVersion":version,"capabilities":{},"clientInfo":{"name":"legacy","version":"1"}
        }));
        assert_eq!(hello["result"]["protocolVersion"], version);
        client.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        let listed = client.tool("list_presets", json!({}));
        assert_eq!(
            listed["structuredContent"]["presets"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
    }
}

#[test]
fn reads_projects_saved_before_face_styles_were_added() {
    let workspace = tempfile::tempdir().unwrap();
    let mut client = Client::start(workspace.path(), true);
    let created = client.tool("create_character", json!({"preset":"atelier"}));
    let mut character = created["structuredContent"]["character"].clone();
    character.as_object_mut().unwrap().remove("face_style");
    let path = workspace.path().join("old.yychar");
    fs::write(
        &path,
        json!({"version":1,"character":character}).to_string(),
    )
    .unwrap();
    let read = client.tool("read_project", json!({"filename":"old.yychar"}));
    assert_eq!(
        read["structuredContent"]["character"]["face_style"],
        "classic"
    );
}
