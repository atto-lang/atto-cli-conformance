//! Structural metadata validation only; no component discovery or execution.
use serde::Deserialize;
use std::{collections::BTreeSet, fs, path::Path};

const DIRS: &[&str] = &["src", "cli", "mcp", "agent", "web", "proto", "formal", "tests"];
const FILES: &[&str] = &["Cargo.toml", "cli/Cargo.toml", "cli/src/main.rs", ".atto.cli.toml", ".atto.mcp.toml"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CliDescriptor {
    schema_version: Option<String>,
    package: Package,
    cli: Executable,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    name: String,
    version: String,
    kind: Option<String>,
    description: String,
    license: String,
    repository: Repository,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Repository {
    vcs: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Executable {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct McpDescriptor {
    schema_version: String,
    status: String,
    mcp: Mcp,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mcp {
    name: String,
    transport: Option<String>,
    entrypoint: Option<String>,
    args: Option<Vec<String>>,
    required_arguments: Option<Vec<String>>,
}

fn name(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn arg_name(s: &str) -> bool {
    let mut bytes = s.bytes();
    s.len() <= 64 && bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn require(ok: bool, reason: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(reason.to_owned()) }
}

fn regular(root: &Path, rel: &str) -> bool {
    fs::symlink_metadata(root.join(rel)).is_ok_and(|m| m.is_file() && m.len() > 0)
}

fn parse<T: serde::de::DeserializeOwned>(root: &Path, rel: &str) -> Result<T, String> {
    let text = fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    toml::from_str(&text).map_err(|e| format!("{rel}: {e}"))
}

fn validate_cli(desc: &CliDescriptor) -> Result<(), String> {
    let p = &desc.package;
    require(desc.schema_version.as_deref().unwrap_or("1") == "1" && p.kind.as_deref().unwrap_or("cli") == "cli", "invalid CLI descriptor version or kind")?;
    require(name(&p.name) && name(&desc.cli.name), "invalid CLI names")?;
    require(semver::Version::parse(&p.version).is_ok(), "invalid CLI SemVer")?;
    require(!p.description.trim().is_empty() && !p.license.trim().is_empty(), "empty CLI metadata")?;
    require(p.repository.vcs == "git" && p.repository.url.starts_with("https://github.com/atto-lang/"), "invalid CLI repository metadata")
}

fn validate_mcp(desc: &McpDescriptor) -> Result<(), String> {
    let m = &desc.mcp;
    require(desc.schema_version == "1" && name(&m.name) && m.name.len() <= 128, "invalid MCP metadata")?;
    match desc.status.as_str() {
        "unimplemented" => require(m.transport.is_none() && m.entrypoint.is_none() && m.args.is_none() && m.required_arguments.is_none(), "reserved MCP declares executable route"),
        "experimental" => {
            require(m.transport.as_deref() == Some("stdio"), "unsupported MCP transport")?;
            require(m.entrypoint.as_ref().is_some_and(|s| name(s) && s.len() <= 128), "missing or invalid MCP entrypoint")?;
            require(m.args.as_ref().is_some_and(|args| args.len() <= 16 && args.iter().all(|a| (1..=256).contains(&a.chars().count()) && a.chars().all(|c| c as u32 >= 32 && c as u32 != 127))), "invalid MCP literal arguments")?;
            if let Some(args) = &m.required_arguments {
                require(args.len() <= 16 && args.iter().all(|a| arg_name(a)) && args.iter().collect::<BTreeSet<_>>().len() == args.len(), "invalid MCP required argument names")?;
            }
            Ok(())
        }
        _ => Err("unknown MCP inventory status".to_owned()),
    }
}

pub fn check(root: &Path) -> Result<(), String> {
    for dir in DIRS.iter().copied().chain(["cli/src"]) {
        require(fs::symlink_metadata(root.join(dir)).is_ok_and(|m| m.is_dir()), &format!("missing regular directory: {dir}"))?;
    }
    for file in FILES {
        require(regular(root, file), &format!("missing nonempty regular file: {file}"))?;
    }
    for path in ["cli/main.rs", "cli/lib.rs", "cli/src/Cargo.toml", "src/main.rs", ".atto.toml", ".atto.pkg.toml"] {
        match fs::symlink_metadata(root.join(path)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            _ => return Err(format!("obsolete or conflicting path: {path}")),
        }
    }
    let cargo: toml::Value = parse(root, "Cargo.toml")?;
    require(cargo.get("package").is_some_and(toml::Value::is_table) || cargo.get("workspace").is_some_and(toml::Value::is_table), "root manifest must declare a package or workspace")?;
    let cli: toml::Value = parse(root, "cli/Cargo.toml")?;
    let package = cli.get("package").and_then(toml::Value::as_table).ok_or("CLI package missing")?;
    let package_name = package.get("name").and_then(toml::Value::as_str).ok_or("CLI package name missing")?;
    require(name(package_name), "invalid CLI Cargo package name")?;
    let descriptor: CliDescriptor = parse(root, ".atto.cli.toml")?;
    validate_cli(&descriptor)?;
    validate_mcp(&parse(root, ".atto.mcp.toml")?)?;
    let target = &descriptor.cli.name;
    let bins = match cli.get("bin") {
        Some(value) => value.as_array().ok_or("invalid bin array")?.as_slice(),
        None => &[],
    };
    let mut matches = bins.iter().filter(|b| b.get("name").and_then(toml::Value::as_str) == Some(target.as_str()));
    if let Some(bin) = matches.next() {
        require(matches.next().is_none(), "duplicate CLI target")?;
        let path = match bin.get("path") {
            Some(value) => value.as_str().ok_or("invalid CLI target path")?,
            None => "src/main.rs",
        };
        require(path == "src/main.rs" || path == format!("src/bin/{target}.rs"), "CLI target outside canonical source layout")?;
        if path.starts_with("src/bin/") {
            require(fs::symlink_metadata(root.join("cli/src/bin")).is_ok_and(|m| m.is_dir()), "invalid CLI binary directory")?;
        }
        require(regular(root, &format!("cli/{path}")), "CLI target source missing")?;
    } else {
        require(target == package_name && package.get("autobins").and_then(toml::Value::as_bool) != Some(false), "descriptor executable missing from Cargo targets")?;
    }
    Ok(())
}
