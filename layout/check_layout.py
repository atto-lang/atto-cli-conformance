"""Structural layout gate. No discovery, installation or execution."""
import argparse
import pathlib
import re
import tomllib

NAME = re.compile(r"[a-z0-9][a-z0-9-]*\Z")
ARG_NAME = re.compile(r"[a-z][a-z0-9_]{0,63}\Z")
DIRECTORIES = ("src", "cli", "mcp", "agent", "web", "proto", "formal", "tests")
REQUIRED = ("Cargo.toml", "cli/Cargo.toml", "cli/src/main.rs", ".atto.cli.toml", ".atto.mcp.toml")


def table(value, required, optional=()):
    if not isinstance(value, dict):
        return False
    return set(required) <= value.keys() <= set(required) | set(optional)


def name(value, maximum=None):
    return isinstance(value, str) and (maximum is None or len(value) <= maximum) and bool(NAME.fullmatch(value))


def string(value):
    return isinstance(value, str) and bool(value.strip())


def read_toml(root, path):
    return tomllib.loads((root / path).read_text(encoding="utf-8"))


def check(root):
    errors = []
    root = pathlib.Path(root)
    for p in DIRECTORIES:
        if not (root / p).is_dir() or (root / p).is_symlink():
            errors.append(f"required directory: {p}")
    for p in REQUIRED:
        f = root / p
        if not f.is_file() or f.is_symlink() or f.stat().st_size == 0:
            errors.append(f"required nonempty regular file: {p}")
    for p in ("cli/main.rs", "cli/lib.rs", "cli/src/Cargo.toml", "src/main.rs"):
        if (root / p).exists() or (root / p).is_symlink():
            errors.append(f"obsolete source path: {p}")
    if errors:
        return errors
    try:
        cargo = read_toml(root, "Cargo.toml")
        cli = read_toml(root, "cli/Cargo.toml")
        descriptor = read_toml(root, ".atto.cli.toml")
        mcp = read_toml(root, ".atto.mcp.toml")
    except (OSError, UnicodeError, ValueError) as exc:
        return [f"invalid TOML or unavailable manifest: {exc}"]
    if not isinstance(cargo.get("package"), dict) and not isinstance(cargo.get("workspace"), dict):
        errors.append("root Cargo must declare package or workspace")
    package = cli.get("package")
    if not isinstance(package, dict) or not string(package.get("name")):
        errors.append("CLI Cargo must declare named package")
        package = {}
    if not table(descriptor, ("package", "cli"), ("schema_version",)):
        errors.append("invalid CLI descriptor fields")
    elif descriptor.get("schema_version", "1") != "1":
        errors.append("invalid CLI schema version")
    pkg = descriptor.get("package")
    exe = descriptor.get("cli")
    if not table(pkg, ("name", "version", "description", "license", "repository"), ("kind",)):
        errors.append("invalid CLI package fields")
    else:
        if not name(pkg["name"]) or pkg.get("kind", "cli") != "cli":
            errors.append("invalid CLI package name or kind")
        if not all(string(pkg[k]) for k in ("version", "description", "license")):
            errors.append("invalid CLI package metadata")
        repo = pkg["repository"]
        if not table(repo, ("vcs", "url")) or repo["vcs"] != "git" or not isinstance(repo["url"], str) or not repo["url"].startswith("https://github.com/atto-lang/"):
            errors.append("invalid CLI repository metadata")
    if not table(exe, ("name",)) or not name(exe["name"]):
        errors.append("invalid CLI executable name")
    else:
        target = exe["name"]
        bins = cli.get("bin", [])
        if not isinstance(bins, list):
            errors.append("invalid CLI binary target array")
        else:
            matches = [b for b in bins if isinstance(b, dict) and b.get("name") == target]
            if matches:
                if len(matches) != 1:
                    errors.append("ambiguous CLI target")
                else:
                    raw = matches[0].get("path", "src/main.rs")
                    allowed = {"src/main.rs", f"src/bin/{target}.rs"}
                    if not isinstance(raw, str) or raw not in allowed or not (root / "cli" / raw).is_file():
                        errors.append("CLI target outside canonical source layout")
            elif target != package.get("name") or package.get("autobins", True) is False:
                errors.append("descriptor executable missing from CLI Cargo targets")
    for filename in (".atto.toml", ".atto.pkg.toml"):
        if (root / filename).exists():
            errors.append(f"ambiguous CLI packaging manifest: {filename}")
    if not table(mcp, ("schema_version", "status", "mcp")) or mcp.get("schema_version") != "1":
        errors.append("invalid MCP descriptor fields or schema")
    else:
        info = mcp["mcp"]
        status = mcp["status"]
        if status == "unimplemented":
            if not table(info, ("name",)) or not name(info["name"], 128):
                errors.append("reserved MCP cannot declare executable route")
        elif status == "experimental":
            if not table(info, ("name", "transport", "entrypoint", "args"), ("required_arguments",)):
                errors.append("invalid experimental MCP fields")
            else:
                if not name(info["name"], 128) or not name(info["entrypoint"], 128) or info["transport"] != "stdio":
                    errors.append("invalid experimental MCP identity or transport")
                args = info["args"]
                if not isinstance(args, list) or len(args) > 16 or any(not isinstance(a, str) or not 1 <= len(a) <= 256 or any(ord(c) < 32 or ord(c) == 127 for c in a) for a in args):
                    errors.append("invalid MCP literal arguments")
                required = info.get("required_arguments", [])
                if not isinstance(required, list) or len(required) > 16 or any(not isinstance(a, str) or not ARG_NAME.fullmatch(a) for a in required) or len(set(required)) != len(required):
                    errors.append("invalid MCP required argument names")
        else:
            errors.append("unknown MCP inventory status")
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=pathlib.Path)
    args = parser.parse_args()
    errors = check(args.checkout)
    for error in errors:
        print(error)
    if errors:
        return 1
    print("LAYOUT_ONLY_PASS: no compilation, release or interface authorization implied")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
