use serde_json::Value;
use std::{ffi::OsString, fs, path::{Path, PathBuf}, process::{Command, Output}, sync::atomic::{AtomicU64, Ordering}};

struct Backend { name: &'static str, program: PathBuf, prefix: Vec<OsString> }
impl Backend {
    fn run(&self, path: &Path) -> Output {
        let mut command = Command::new(&self.program);
        command.args(&self.prefix);
        command.args(["--diagnostic-format=jsonl", "--check"]).arg(path);
        command.current_dir(path.parent().expect("fixture has a parent"));
        let out = command.output().expect("qualified backend must start");
        assert!(out.stdout.is_empty(), "{} polluted stdout", self.name);
        out
    }
}

fn absolute_env(name: &str) -> PathBuf {
    let p = PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("missing required {name}")));
    assert!(p.is_absolute() && p.is_file(), "{name} must be an existing absolute file");
    p
}
fn record(out: &Output) -> Value {
    let raw = std::str::from_utf8(&out.stderr).expect("UTF-8 stderr");
    assert_eq!(raw.lines().count(), 1, "exactly one JSONL record");
    assert!(raw.ends_with('\n'));
    let v: Value = serde_json::from_str(raw).expect("valid JSON diagnostic");
    let object = v.as_object().expect("diagnostic must be an object");
    assert_eq!(object.len(), 9, "v1 diagnostic must have exactly the declared fields");
    for key in ["schemaVersion","code","severity","phase","message","subject","primary","related","fixes"] {
        assert!(object.contains_key(key), "missing required diagnostic field {key}");
    }
    assert!(v["message"].as_str().is_some_and(|s| !s.trim().is_empty()), "diagnostic message must be nonempty");
    assert_eq!(v["schemaVersion"], 1);
    assert_eq!(v["severity"], "error");
    assert_eq!(v["related"], serde_json::json!([]));
    assert_eq!(v["fixes"], serde_json::json!([]));
    v
}

#[test]
#[ignore = "requires exact public backend builds; run ci/qualify.sh"]
fn actual_js_and_forge_diagnostic_transport() {
    let backends = [
        Backend { name:"js", program:absolute_env("ATTO_NODE"), prefix:vec![absolute_env("ATTO_JS_CHECK").into_os_string()] },
        Backend { name:"forge", program:absolute_env("ATTO_FORGE_CHECK"), prefix:vec![] },
    ];
    let a=exercise(&backends[0]);
    let b=exercise(&backends[1]);
    assert_eq!(a,b,"portable structured diagnostic mismatch");
}

#[test]
#[ignore = "requires exact public backend build; run ci/qualify-five.sh"]
fn actual_selected_backend_diagnostic_transport() {
    let name=match std::env::var("ATTO_SELECTED_BACKEND").as_deref(){
        Ok("llvm")=>"llvm",Ok("rust")=>"rust",Ok("cranelift")=>"cranelift",
        Ok("net")=>"net",Ok("java")=>"java",_=>panic!("unknown selected backend"),
    };
    let prefix=match name {
        "net"=>vec![absolute_env("ATTO_NET_DLL").into_os_string()],
        "java"=>vec![OsString::from("-cp"),std::env::var_os("ATTO_JAVA_CP").expect("Java classpath"),OsString::from("dev.oreslang.compiler.PortableDiagnosticCheckV1")],
        _=>vec![],
    };
    exercise(&Backend{name,program:absolute_env("ATTO_BACKEND_PROGRAM"),prefix});
}

// A private temporary fixture directory ensures check-mode cannot silently create
// artifacts beside the repository fixtures. Each call compares names and bytes.
static NEXT: AtomicU64 = AtomicU64::new(0);
struct FixtureDir(PathBuf);
impl FixtureDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("atto-cli-check-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).expect("create new fixture directory");
        let fixture = Self(fs::canonicalize(&path).expect("canonical fixture directory"));
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        for name in ["accepted.atto","unresolved.atto","unicode_offset.atto","unsupported.atto"] {
            fs::copy(source.join(name), fixture.0.join(name)).expect("copy immutable fixture");
        }
        fixture
    }
    fn snapshot(&self) -> Vec<(OsString, Vec<u8>)> {
        let mut result = Vec::new();
        for entry in fs::read_dir(&self.0).expect("read fixture directory") {
            let entry = entry.expect("read directory entry");
            assert!(entry.file_type().unwrap().is_file(), "unexpected non-regular artifact");
            result.push((entry.file_name(), fs::read(entry.path()).expect("read fixture bytes")));
        }
        result.sort_by(|a,b| a.0.cmp(&b.0));
        result
    }
    fn run(&self, backend: &Backend, name: &str) -> Output {
        let before = self.snapshot();
        let output = backend.run(&self.0.join(name));
        assert_eq!(self.snapshot(), before, "{} check must not mutate fixtures or create artifacts", backend.name);
        output
    }
}
impl Drop for FixtureDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn exercise(backend:&Backend)->Vec<Value> {
    let root = FixtureDir::new();
    assert!(!root.0.join("missing_input.atto").exists());
    let out=root.run(backend, "accepted.atto");
    assert_eq!(out.status.code(), Some(0), "{} positive: {:?}",backend.name,out);
    assert!(out.stderr.is_empty());
    let mut records=Vec::new();
    for name in ["unresolved.atto","unicode_offset.atto"] {
        let bytes=fs::read(root.0.join(name)).unwrap();
        let start=std::str::from_utf8(&bytes).unwrap().find("missing").unwrap();
        let out=root.run(backend, name);
        assert_eq!(out.status.code(),Some(1),"{} {name}: {:?}",backend.name,out);
        let v=record(&out);
        assert_eq!(v,serde_json::json!({"schemaVersion":1,"code":"ATTO-E-NAME-UNRESOLVED","severity":"error","phase":"resolve","message":"Cannot resolve name 'missing'.","subject":"missing","primary":{"file":name,"startByte":start,"endByte":start+7},"related":[],"fixes":[]}));
        records.push(v);
    }
    for (name,code,phase) in [("unsupported.atto","ATTO-E-CAPABILITY-UNSUPPORTED","capability"),("missing_input.atto","ATTO-E-IO","io")] {
        let out=root.run(backend, name);
        assert_eq!(out.status.code(),Some(2),"{}: {:?}",backend.name,out);
        let v=record(&out);
        assert_eq!(v["code"],code);
        assert_eq!(v["phase"],phase);
        assert!(v["primary"].is_null() && v["subject"].is_null());
    }
    println!("{}: 5 actual compiler check transport cases passed", backend.name);
    records
}
