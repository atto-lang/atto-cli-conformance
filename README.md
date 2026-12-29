# Atto CLI conformance

This repository tests CLI transport behavior, distinct from language semantics and executed guest parity in atto-platform-conformance and atto-compilers-parity-testing. The launcher and shared contracts remain atto-cli, atto-cli-core.rs and atto-cli-spec.md.

Initial required lane: `bash ci/qualify.sh`. It checks the exact public source commit/tree of JS and Forge, builds the actual Forge scalar executable, invokes both existing restricted diagnostic JSONL transports, and validates five cases per backend (accepted, unresolved, UTF-8 byte-offset unresolved, unsupported profile and absent input). It checks exact structured unresolved diagnostic equivalence, exit states and stdout isolation. No mock compiler is used. The integration test is deliberately ignored by ordinary Cargo tests; the explicit required lane must execute it, and a missing backend is a failure rather than a skip. These are real compiler checks, not compiled guest execution or full-language type checking.

Initial scope: JS 475778d7555cdc4bc0f1980f798ecae26dbbbea7 and Forge 92e14cb0d3be4b68f1a054df50cd204223884b50, their closed scalar JSONL diagnostic profile. LLVM, Java, .NET, Rust, Cranelift, HDL, realtime and other source backends remain NOT_EXECUTED here. Wasm and Wasmtime are execution hosts, not independent source compilers. The normal launcher adapter is not yet qualified by this direct transport test. Do not promote this bounded profile to a full parity claim.

Follow organization governance. A zero-step workflow is NOT_EXECUTED.

## CLI contract

The v1 candidate requires exact spec/component/toolchain identities, actual direct and launcher-mediated operations, meaningful output/exit/side-effect checks and negative cases. Coverage must include manifest validation, target projection, routing combinations, local fallback, managed failure and structured stdout. The JS/Forge lane described above is limited to direct diagnostic transports; it does not satisfy the remaining full CLI or backend qualification obligations.

### Specification and qualification

Candidate v1 sources: [commands](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [manifest/distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md), [Rust repository layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md), [check verdicts](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/check-verdict-v1.md). Record unsupported and not-executed cases explicitly; requirements are not release evidence.

## Five-backend expansion candidate

The new matrix pins five public source trees and reuses the same Rust fixture contract for each selected backend. The separate public-source carrier run [49146925000](https://github.com/memebank/atto-ci/actions/runs/49146925000) executed equivalent cases on the actual compiler entry points: LLVM, Java, .NET and Cranelift each passed five cases; Rust main c72c97a failed compilation with 32 errors before check execution. The new private conformance candidate has not itself been qualified. Keep Rust required and red until the compiler build is recovered; no skips or fabricated parity. The earlier JS and Forge lane is retained.

### Requalified public Rust baseline (failure, not a runner-admission failure)

Alternate carrier [run 49151213446](https://github.com/memebank/atto-ci/actions/runs/49151213446), [job 151198288349](https://github.com/memebank/atto-ci/actions/runs/49151213446/job/151198288349), verified public atto-source.rs head `9822b2e21861e6f03dc761e8f59af82ecefcf5f9`, tree `9c94cd57ba809ca7d5fd05e747ca45cbbce2575b`. Cargo build of the real attoc failed with exit 101 and 88 compiler errors, including missing scoped actor-slab handles, checker and parser interfaces, task runtime and AST constructor mismatches. No diagnostic fixture executed. Keep the Rust lane required and the previous immutable pin unchanged until a corrected source revision builds and passes all five cases. Existing recovery candidates [checker #2015](https://github.com/atto-lang/atto-source.rs/pull/2015), [AST #2016](https://github.com/atto-lang/atto-source.rs/pull/2016), [arithmetic #2017](https://github.com/atto-lang/atto-source.rs/pull/2017), [struct #2019](https://github.com/atto-lang/atto-source.rs/pull/2019), [diagnostic provenance #2022](https://github.com/atto-lang/atto-source.rs/pull/2022) require coordinated integration rather than skipping a backend. The four earlier public backend passes remain scoped to their exact prior trees and carrier harness.

The Rust harness now checks all five fixtures in an isolated temporary directory, requires identical directory names and fixture bytes before and after each invocation, and checks all nine required JSONL fields. It has not been executed at this updated head. The private conformance repository was not exported to the carrier; the carrier fetched only public Rust source at the recorded immutable revision.

### Seven-backend public baseline refresh

[Alternate carrier run 49154126772](https://github.com/memebank/atto-ci/actions/runs/49154126772) used seven exact public compiler snapshots, verified both source commit and tree, and exercised the carrier's independent five-case transport harness (including unchanged directory entries and fixture bytes). Six backends passed all five cases, 30 successful actual compiler invocations. This is not the exact private Rust harness execution and is not full-language or guest execution parity.

| Backend | Public source head | Tree | Carrier job |
|---|---|---|---|
| js | `9e57110c89af2fc95e742abf689f2facdb425b1e` | `38f032534a4ef052b93bf99acc459a6439f85252` | [5/5](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569672) |
| forge | `d22dbb6100f75df30647dac2e36d2f469478a195` | `23ddc68b4afb25b6ecb9ee262afaa224d1a4cfa7` | [5/5](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569653) |
| llvm | `b0659e7f95fa98889b060bfd67de60431e5b92fb` | `7f574d0a69c4bc3f5750734c6a38937eeb5fe798` | [5/5](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569435) |
| net | `56232adcf5fb9c95024eedf2fc133d85c8b6001a` | `5728578c9c043fc19baa863b71835713431d6deb` | [5/5](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569525) |
| java | `e0034b3d1dc8b9469b0d8813aead254892d338c6` | `9f9da97b424d31dd3703c0c66a54221a4e3b4fff` | [5/5](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569685) |
| cranelift | `d2456cd6f21473a2d02369a68b296fac06f35d20` | `fccf1b2881d26b21d6a60ed4ba72cc4d87f7a9cd` | [5/5](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569292) |
| Rust | `6ced90bca6592d3863f5ce44694f08484dcc37d4` | `e96de1e5e23141ec82b5c7b6ab161372695ae89f` | [build failure, 55 errors](https://github.com/memebank/atto-ci/actions/runs/49154126772/job/151207569625) |

The six successful pins were refreshed in the candidate scripts; the required Rust pin remains unchanged pending a genuinely passing revision. Rust diagnostic execution remains NOT_EXECUTED. All seven carrier jobs had real runner steps. The private source repository was not copied to the carrier, and no private credentials were used. Exact-head native execution of this updated conformance PR remains pending.

### Rust atomic recovery candidate

[Public carrier 49155478514](https://github.com/memebank/atto-ci/actions/runs/49155478514/job/151211892264) independently verified [Rust #2006](https://github.com/atto-lang/atto-source.rs/pull/2006) at commit `d463df04f814074eb532e757c0ee33b1a1353943`, tree `3a4b0304870322cc4eaaf049fa4a6b58a7a07184`, built real attoc and passed all five restricted diagnostic cases. The separate current-main five-module registration probe `f778ab38c0a82bb70c797f3f610bc4deb05547c8` failed build with 21 errors (previous main: 55); see [job 151211892574](https://github.com/memebank/atto-ci/actions/runs/49155478514/job/151211892574). Run `bash ci/qualify-five.sh rust-recovery` to exercise the immutable candidate with the private Rust harness in an authorized environment. This explicit lane does not substitute for the required Rust mainline lane, whose existing pin is unchanged. Seven backend candidates now have five direct-check passes each across independent public carrier runs; this is not seven-backend mainline, full-language or guest execution parity. The updated private harness remains unexecuted.

### Real launcher extension and graph-qualified Rust recovery

[Carrier run 49158037662](https://github.com/memebank/atto-ci/actions/runs/49158037662) qualified exact Rust recovery head `c4dde8a10dbdb5347d1aa55b964de06e9fefa126`, tree `bb7cf07e66ff68c122a06acad045a2047e31462d`: 371 library tests (one ignored), 10 lockfile tests each in debug/release, 4096-graph oracle in each mode, five direct diagnostic fixtures. The same head is now on Rust #2006 and the explicit `rust-recovery` lane; mainline pin remains separate.

[Carrier run 49158553332](https://github.com/memebank/atto-ci/actions/runs/49158553332) verified exact public launcher `02652ce54ce2610961f610aa0fa802a7e8314008` / tree `9bb733d112326ef41f7e6f06b5f1c92f69bf59fa` and four public compiler candidates: .NET `56232adcf5fb9c95024eedf2fc133d85c8b6001a`, Java `e0034b3d1dc8b9469b0d8813aead254892d338c6`, Forge `d22dbb6100f75df30647dac2e36d2f469478a195`, Rust recovery `c4dde8a10dbdb5347d1aa55b964de06e9fefa126`. Each passed 5 direct + 5 real launcher cases, including both orders of mixed rejected/no-verdict batches. Together with JS, LLVM and Cranelift in [49154609180](https://github.com/memebank/atto-ci/actions/runs/49154609180), all seven compiler candidates now have restricted real-launcher evidence across exact recorded launcher revisions. This is not same-revision seven-backend mainline or guest parity. The carrier wrappers only supply platform interpreter/classpath arguments; no mocks and no private source exported. Private conformance harness not executed on this head.

### Single-revision seven-candidate matrix

[Public carrier run 49159940323](https://github.com/memebank/atto-ci/actions/runs/49159940323) passed all seven jobs using launcher `02652ce54ce2610961f610aa0fa802a7e8314008` / tree `9bb733d112326ef41f7e6f06b5f1c92f69bf59fa`. Each job verified exact source commit/tree, executed five direct checks and five actual launcher checks (accepted, rejected, absent, mixed and reversed mixed). All 70 executions passed. The compiler pins are Java `e0034b3d1dc8b9469b0d8813aead254892d338c6`, LLVM `96d8a7bf4d8d2f9a9a19f4bf27cb393444baa9bd`, .NET `56232adcf5fb9c95024eedf2fc133d85c8b6001a`, Forge `d22dbb6100f75df30647dac2e36d2f469478a195`, Cranelift `b6a416ff17f1935cf55e77771b4dfac006f2e009`, JS `e82abbb83f894f8db74c6fd7bc586ff6e420539c`, and Rust recovery `8fbcdfb7f799092906ec212481bc566343f49b3f` (tree `546122eff4c1d6faeb9197a995d34420ae1c6780`). This closes the earlier launcher-revision mismatch, not the Rust mainline or full-language/guest-execution gap. The exact private conformance harness was not executed; no private source exported.

## Full component layout gate (candidate)

Run `cargo run --locked --bin atto-cli-layout -- /explicit/component/checkout` to inspect the full profile in atto-cli-spec.md #5 and candidate MCP inventory in #4. Run `cargo test --locked --test layout` for positive/negative controls. The CLI and validator are Rust; the previous Python candidate is removed. Structural metadata, strict descriptor fields and SemVer are checked; Cargo build acceptance, interface readiness, release identity, registration authority and actual command behavior are independent. No components are discovered or executed. Cargo acceptance of the combined candidate lock and source CI remain unverified.

The diagnostic and layout suites are independent gates. This stacked candidate preserves both; exact combined native CI is required.
