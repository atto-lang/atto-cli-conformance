# Atto CLI conformance

This repository tests CLI transport behavior, distinct from language semantics and executed guest parity in atto-platform-conformance and atto-compilers-parity-testing. The launcher and shared contracts remain atto-cli, atto-cli-core.rs and atto-cli-spec.md.

Initial required lane: `bash ci/qualify.sh`. It checks the exact public source commit/tree of JS and Forge, builds the actual Forge scalar executable, invokes both existing restricted diagnostic JSONL transports, and validates five cases per backend (accepted, unresolved, UTF-8 byte-offset unresolved, unsupported profile and absent input). It checks exact structured unresolved diagnostic equivalence, exit states and stdout isolation. No mock compiler is used. The integration test is deliberately ignored by ordinary Cargo tests; the explicit required lane must execute it, and a missing backend is a failure rather than a skip. These are real compiler checks, not compiled guest execution or full-language type checking.

Initial scope: JS 475778d7555cdc4bc0f1980f798ecae26dbbbea7 and Forge 92e14cb0d3be4b68f1a054df50cd204223884b50, their closed scalar JSONL diagnostic profile. LLVM, Java, .NET, Rust, Cranelift, HDL, realtime and other source backends remain NOT_EXECUTED here. Wasm and Wasmtime are execution hosts, not independent source compilers. The normal launcher adapter is not yet qualified by this direct transport test. Do not promote this bounded profile to a full parity claim.

Follow organization governance. A zero-step workflow is NOT_EXECUTED.

## Full component layout gate (candidate)

Run `python3 layout/check_layout.py /explicit/component/checkout` to inspect the full profile described in atto-cli-spec.md #5 and candidate MCP inventory in #4. Run `python3 -m unittest discover -s layout -v` for positive/negative controls. Python 3.11+ required. This checks structural metadata only, not complete SemVer validation, Cargo build acceptance, interface readiness, release identity, registration authority or actual command behavior. No components are auto-discovered or executed.
