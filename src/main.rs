mod glb;
mod mcp;
mod mesh;
mod model;
mod preview;
#[cfg(windows)]
mod studio;

use mesh::Mesh;
use model::{Character, Preset, Result};
use preview::Camera;
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
};

const HELP: &str = "yy3DCharacter

  yy3dcharacter [studio [PROJECT.yychar]]        Open the Windows editor
  yy3dcharacter new PRESET PROJECT.yychar        Create a project
  yy3dcharacter inspect PROJECT.yychar           Print character parameters as JSON
  yy3dcharacter export PROJECT.yychar MODEL.glb Write a rigged glTF binary
  yy3dcharacter preview PROJECT.yychar IMAGE.png Render a studio preview
  yy3dcharacter mcp [WORKSPACE]                  Serve MCP over stdio

Append --force to new, export or preview to replace an existing file.";

fn main() -> std::process::ExitCode {
    match run(env::args_os().skip(1).collect()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("yy3dcharacter: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(mut args: Vec<OsString>) -> Result<()> {
    let first = args.first().and_then(|arg| arg.to_str());
    let overwrite = matches!(first, Some("new" | "export" | "preview"))
        && args.last().is_some_and(|arg| arg == "--force");
    if overwrite {
        args.pop();
    }
    let command = args.first().and_then(|arg| arg.to_str());
    match (command, args.as_slice()) {
        (None, []) | (Some("studio"), [_]) => open_studio(None),
        (Some("studio"), [_, project]) => open_studio(Some(PathBuf::from(project))),
        (Some("--help" | "-h"), [_]) => {
            println!("{HELP}");
            println!("Presets: {}", preset_ids());
            Ok(())
        }
        (Some("--version" | "-V"), [_]) => {
            println!("yy3dcharacter {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        (Some("mcp"), [_]) => mcp::serve(&env::current_dir()?),
        (Some("mcp"), [_, root]) => mcp::serve(Path::new(root)),
        (Some("new"), [_, preset, output]) => {
            let preset = Preset::ALL
                .iter()
                .find(|item| item.key() == preset)
                .ok_or_else(|| format!("Unknown preset. Choose {}.", preset_ids()))?;
            model::save(
                Path::new(output),
                &Character::from_preset(*preset),
                overwrite,
            )
        }
        (Some("inspect"), [_, project]) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&model::load(Path::new(project))?)?
            );
            Ok(())
        }
        (Some("export"), [_, project, output]) => export(
            Path::new(output),
            &model::load(Path::new(project))?,
            overwrite,
        ),
        (Some("preview"), [_, project, output]) => {
            let mesh = Mesh::build(&model::load(Path::new(project))?);
            model::write_file(
                Path::new(output),
                &preview::render_smooth(&mesh, Camera::default(), 720, 800).png()?,
                overwrite,
            )
        }
        _ => Err("Invalid arguments. Run yy3dcharacter --help for usage.".into()),
    }
}

fn preset_ids() -> String {
    Preset::ALL
        .iter()
        .map(|preset| preset.key())
        .collect::<Vec<_>>()
        .join(", ")
}

fn open_studio(path: Option<PathBuf>) -> Result<()> {
    #[cfg(windows)]
    return studio::run(path);
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("The editor uses Win32. Use CLI or MCP on this platform.".into())
    }
}

pub(crate) fn export(path: &Path, c: &Character, overwrite: bool) -> Result<()> {
    c.validate()?;
    model::write_file(path, &glb::encode(&Mesh::build(c), &c.name)?, overwrite)
}
