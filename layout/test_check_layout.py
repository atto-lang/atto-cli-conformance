import pathlib
import tempfile
import unittest
from check_layout import check


class LayoutTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)
        for d in ("src", "cli/src", "mcp", "agent", "web", "proto", "formal", "tests"):
            (self.root / d).mkdir(parents=True)
        self.put("Cargo.toml", '[workspace]\nmembers=["cli"]\n')
        self.put("cli/Cargo.toml", '[package]\nname="atto-probe"\nversion="0.1.0"\n')
        self.put("cli/src/main.rs", "fn main() {}\n")
        self.put(".atto.cli.toml", 'schema_version="1"\n[package]\nname="atto-probe"\nversion="0.1.0"\nkind="cli"\ndescription="probe"\nlicense="MIT"\n[package.repository]\nvcs="git"\nurl="https://github.com/atto-lang/atto-probe.rs"\n[cli]\nname="atto-probe"\n')
        self.put(".atto.mcp.toml", 'schema_version="1"\nstatus="unimplemented"\n[mcp]\nname="atto-probe"\n')

    def put(self, p, text):
        (self.root / p).write_text(text, encoding="utf-8")

    def test_valid_virtual_workspace(self):
        self.assertEqual(check(self.root), [])

    def test_explicit_standalone_target(self):
        self.put("cli/Cargo.toml", '[package]\nname="atto-probe-cli"\nversion="0.1.0"\n[[bin]]\nname="atto-probe"\npath="src/main.rs"\n')
        self.assertEqual(check(self.root), [])

    def test_flat_source(self):
        self.put("cli/main.rs", "fn main() {}\n")
        self.assertTrue(check(self.root))

    def test_empty_manifest(self):
        self.put("cli/Cargo.toml", "")
        self.assertTrue(check(self.root))

    def test_target_mismatch(self):
        self.put("cli/Cargo.toml", '[package]\nname="another"\nversion="0.1.0"\n')
        self.assertTrue(check(self.root))

    def test_reserved_route(self):
        self.put(".atto.mcp.toml", 'schema_version="1"\nstatus="unimplemented"\n[mcp]\nname="atto-probe"\nentrypoint="atto-probe"\n')
        self.assertTrue(check(self.root))

    def test_experimental_route(self):
        self.put(".atto.mcp.toml", 'schema_version="1"\nstatus="experimental"\n[mcp]\nname="atto-probe"\ntransport="stdio"\nentrypoint="atto-probe"\nargs=["mcp"]\nrequired_arguments=["database"]\n')
        self.assertEqual(check(self.root), [])

    def test_unknown_field(self):
        self.put(".atto.mcp.toml", 'schema_version="1"\nstatus="unimplemented"\n[mcp]\nname="atto-probe"\nunknown=true\n')
        self.assertTrue(check(self.root))

    def test_ambiguous_package_manifest(self):
        self.put(".atto.pkg.toml", "[package]\n")
        self.assertTrue(check(self.root))

    def test_missing_directory(self):
        (self.root / "agent").rmdir()
        self.assertTrue(check(self.root))

    def test_disabled_automatic_binary(self):
        self.put("cli/Cargo.toml", '[package]\nname="atto-probe"\nversion="0.1.0"\nautobins=false\n')
        self.assertTrue(check(self.root))

    def test_duplicate_toml_key(self):
        self.put(".atto.mcp.toml", 'schema_version="1"\nstatus="unimplemented"\nstatus="experimental"\n[mcp]\nname="atto-probe"\n')
        self.assertTrue(check(self.root))


if __name__ == "__main__":
    unittest.main()
