use atto_cli_conformance::layout::check;
use std::{fs, path::PathBuf, sync::atomic::{AtomicUsize, Ordering}};

struct Fixture(PathBuf);
static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("atto-layout-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        let fixture = Self(path);
        for dir in ["src", "cli/src", "mcp", "agent", "web", "proto", "formal", "tests"] {
            fs::create_dir_all(fixture.0.join(dir)).unwrap();
        }
        fixture.put("Cargo.toml", "[workspace]\nmembers=[\"cli\"]\n");
        fixture.put("cli/Cargo.toml", "[package]\nname=\"atto-probe\"\nversion=\"0.1.0\"\n");
        fixture.put("cli/src/main.rs", "fn main() {}\n");
        fixture.put(".atto.cli.toml", "schema_version=\"1\"\n[package]\nname=\"atto-probe\"\nversion=\"0.1.0\"\nkind=\"cli\"\ndescription=\"probe\"\nlicense=\"MIT\"\n[package.repository]\nvcs=\"git\"\nurl=\"https://github.com/atto-lang/atto-probe.rs\"\n[cli]\nname=\"atto-probe\"\n");
        fixture.put(".atto.mcp.toml", "schema_version=\"1\"\nstatus=\"unimplemented\"\n[mcp]\nname=\"atto-probe\"\n");
        fixture
    }
    fn put(&self, path: &str, text: &str) {
        fs::write(self.0.join(path), text).unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn correct_virtual_and_explicit_binary_layouts() {
    let f = Fixture::new();
    assert!(check(&f.0).is_ok());
    f.put("cli/Cargo.toml", "[package]\nname=\"atto-probe-cli\"\nversion=\"0.1.0\"\n[[bin]]\nname=\"atto-probe\"\npath=\"src/main.rs\"\n");
    assert!(check(&f.0).is_ok());
    f.put(".atto.mcp.toml", "schema_version=\"1\"\nstatus=\"experimental\"\n[mcp]\nname=\"atto-probe\"\ntransport=\"stdio\"\nentrypoint=\"atto-probe\"\nargs=[\"mcp\"]\nrequired_arguments=[\"database\"]\n");
    assert!(check(&f.0).is_ok());
}

#[test]
fn layout_failures_are_rejected() {
    for (path, content) in [
        ("cli/main.rs", "fn main() {}"),
        ("cli/Cargo.toml", ""),
        ("cli/Cargo.toml", "[package]\nname=\"wrong\""),
        ("cli/Cargo.toml", "[package]\nname=\"atto-probe\"\nautobins=false"),
        (".atto.pkg.toml", "[package]"),
        (".atto.mcp.toml", "schema_version=\"1\"\nstatus=\"unimplemented\"\n[mcp]\nname=\"atto-probe\"\nentrypoint=\"atto-probe\""),
        (".atto.mcp.toml", "schema_version=\"1\"\nstatus=\"unimplemented\"\n[mcp]\nname=\"atto-probe\"\nunknown=true"),
        (".atto.mcp.toml", "schema_version=\"1\"\nstatus=\"unimplemented\"\nstatus=\"experimental\"\n[mcp]\nname=\"atto-probe\""),
        (".atto.mcp.toml", "schema_version=\"1\"\nstatus=\"experimental\"\n[mcp]\nname=\"atto-probe\"\ntransport=\"stdio\"\nentrypoint=\"atto-probe\"\nargs=[]\nrequired_arguments=[\"db\",\"db\"]"),
    ] {
        let f = Fixture::new();
        f.put(path, content);
        assert!(check(&f.0).is_err(), "{path}: {content}");
    }
    let f = Fixture::new();
    fs::remove_dir(f.0.join("agent")).unwrap();
    assert!(check(&f.0).is_err());
}

#[test]
fn command_reports_structure_only() {
    let f = Fixture::new();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_atto-cli-layout")).arg(&f.0).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("LAYOUT_ONLY_PASS"));
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_atto-cli-layout")).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
