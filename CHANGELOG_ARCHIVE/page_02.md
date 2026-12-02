# CHANGELOG ARCHIVE — page 2 of 3

- `crates/rhizo-crypt-core/src/store_redb_tests_coverage.rs`
- `crates/rhizo-crypt-core/src/clients/loamspine_http_tests_wiremock.rs`
- `crates/rhizo-crypt-core/src/rhizocrypt_tests_extended.rs`
- `crates/rhizocrypt-service/tests/service_integration/` directory module (4 files)

**Metrics**
- 1,512 tests passing (0 failures)
- 170 `.rs` files, ~48,600 lines
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok (RUSTSEC-2026-0007 resolved)
- Max file: 724 lines (limit 1,000)
- Zero clippy warnings, zero unsafe blocks, zero production unwrap/expect
- 93.88% line coverage (CI gate: 90%)

## [0.14.0-dev] - 2026-04-13 (sessions 38–41)

### Changed

#### S38: Handler Domain Split + Metrics Extraction

- **JSON-RPC handler** (583 lines) refactored into 11 domain modules: `session`, `events`, `vertex`, `merkle`, `slice`, `dehydration`, `health`, `capabilities`, `tools`, `params` + `mod.rs` dispatch (102 lines)
- **Metrics** (530 lines) split into `histogram.rs` (117) + `prometheus.rs` (113) + `metrics.rs` (319)
- Removed overly broad `pub use rhizo_crypt_core;` / `pub use rhizo_crypt_rpc;` from service crate
- `register_with_discovery` now takes `&str` (avoids allocation)

#### S38: Doc Evolution

- Production doc comments evolved from vendor-specific to capability-generic language
- `provenance/client.rs`, `niche.rs`, `config.rs`, `safe_env/mod.rs`, `dehydration_wire.rs`, `integration/mod.rs` — primal names → generic capability language

#### S39: Stale Metrics Reconciliation + Debris Removal

- Deleted stale `showcase/00_START_HERE.md` (duplicate entry point)
- Fixed test counts 1,441 → 1,510 across `DEPLOYMENT_CHECKLIST.md`, `showcase/README.md`
- Corrected showcase demo catalog: 36 local + 29 inter-primal = 65 demo scripts
- Fixed version strings `v0.14.0` → `v0.14.0-dev` in service crate README

#### S40: Canonical EventType Reference

- Created `specs/EVENT_TYPE_REFERENCE.md` — 27-variant wire format reference for domain springs
- Corrected field name inaccuracies from primalSpring downstream docs
- Enhanced `event.rs` module/type rustdoc with wire format and spec cross-reference

#### S41: Supply Chain Tightening

- Removed unmatched license allowances from `deny.toml` (ISC, Zlib, CDLA-Permissive-2.0, AGPL-3.0-only)
- Full audit confirms: zero production files over 800 lines, zero hardcoded primal strings, zero unsafe blocks, zero TODO/FIXME markers

### Added

- **13 new source files** (handler domain modules + histogram + prometheus)
- `specs/EVENT_TYPE_REFERENCE.md` — canonical `dag.event.append` wire format

**Metrics**
- 1,510 tests passing (up from 1,502), 0 failures
- 160 `.rs` files (up from 148), SPDX on all
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok
- Max production file: 664 lines (limit 1,000)

## [0.14.0-dev] - 2026-04-12 (sessions 35–37)

### Changed

#### S36: Provenance Trio Debt Resolution

- Completed provenance stub (full `WireWitnessRef` round-trip)
- TCP hardening for inter-primal IPC (timeout, keep-alive)
- Capability drift guard (verify advertised capabilities match actual handler)

#### S37: UDS Unconditional, TCP Opt-in (LD-06)

- **UDS unconditional** on Unix at `$XDG_RUNTIME_DIR/biomeos/rhizocrypt.sock`
- **TCP opt-in** via `--port` or `RHIZOCRYPT_PORT` env var
- New `has_explicit_tcp_config()` helper for robust TCP activation
- Extracted `serve_with_tcp` to reduce `run_server_with_ready` line count

#### S35: Documentation Cleanup

- Updated all root docs, deployment checklist, deployment graphs
- SPDX compliance to 148/148 `.rs` files (at that point)

### Added

- Witness chain test (`e2e/witness_roundtrip.rs`)
- 8 new tests across provenance and TCP hardening

**Metrics**
- 1,510 tests passing (up from 1,502)
- UDS + TCP dual-transport operational

## [0.14.0-dev] - 2026-04-11 (session 34)

### Changed

#### Deep Debt: Compile Efficiency — Feature Flag Narrowing

- **tokio**: `"full"` → explicit `["rt-multi-thread", "macros", "net", "sync", "time", "io-util", "signal", "fs"]` — drops `io-std`, `parking_lot`, `process`, `tracing` features
- **tarpc**: `"full"` → `["serde-transport-bincode", "tcp"]` — drops unused JSON transport, Unix transport
- **hyper**: `"full"` → `["http1", "client", "server"]` — drops unused HTTP/2
- **bincode**: Deduplicated spec in `rhizo-crypt-core` to use `workspace = true` instead of inline version

#### Deep Debt: Hardcoding Neutralization

- **`loamspine_http.rs`**: Error/log strings neutralized from "LoamSpine" to "permanent storage provider" — primal-agnostic IPC

### Added

- **31 new tests** across 4 previously uncovered modules:
  - `service_types.rs` (8): capability descriptors, OnceLock caching, DTO serialization
  - `btsp/types.rs` (10): protocol constants, cipher serde, handshake messages, error display
  - `songbird/config.rs` (9): defaults, env parsing, address config, capability advertise
  - `discovery/endpoint.rs` (4): empty capabilities, clone, static/owned service IDs

**Metrics**
- 1,502 tests passing (up from 1,471)

## [0.14.0-dev] - 2026-04-11 (session 33)

### Changed

#### Trio IPC Stability Hardening

- **TCP_NODELAY** set on all accepted TCP connections in `handle_tcp_connection` — eliminates Nagle-algorithm latency on small JSON-RPC frames, aligning with sweetGrass flush+NODELAY pattern
- **flush-on-write** audit confirmed: `newline.rs` already flushes after every `write_all`, BTSP framing likewise — no gap
- **Tower Atomic TCP opt-in** audit confirmed: TCP JSON-RPC is always-on by default, no stale branches or unmerged transport work

### Added

- **1 new test**: `test_tcp_nodelay_set_on_connection` in `rpc_integration.rs` — verifies TCP connections receive responses under NODELAY

**Metrics**
- 1,471 tests passing (up from 1,470)

## [0.14.0-dev] - 2026-04-11 (session 32)

### Changed

#### Deep Debt Cleanup: Constants Centralization & Idiomatic Evolution

- **17 new constants** in `constants.rs`: `DEFAULT_GC_INTERVAL`, `DEFAULT_EXPIRATION_GRACE`, `DEFAULT_ATTESTATION_TIMEOUT`, `DEFAULT_DEHYDRATION_RETRY_DELAY`, `DEFAULT_MAX_PAYLOAD_BYTES`, `DEFAULT_SESSION_MAX_DURATION`, `DEFAULT_RETRY_MAX_BACKOFF`, `CIRCUIT_BREAKER_FAILURE_THRESHOLD`, `CIRCUIT_BREAKER_COOLDOWN`, `DEFAULT_HEARTBEAT_INTERVAL`, `DEFAULT_HEALTH_CHECK_INTERVAL`, `ADVERTISED_CAPABILITIES`, `LOCALHOST_HOSTNAME`
- **9 files migrated** from hardcoded literals to constants: `config.rs`, `session.rs`, `loamspine_http.rs`, `adapters/http.rs`, `adapters/unix_socket.rs`, `songbird/config.rs`, `discovery/endpoint.rs`, `resilience.rs` (CircuitBreaker + RetryPolicy)
- **Songbird capability registration** uses `ADVERTISED_CAPABILITIES[0]` instead of hardcoded `"dag-engine"`

#### Large File Refactoring (Cohesion-Based)

- **`service.rs` split** (687 → 485 LOC): Wire types + capability descriptors extracted to `service_types.rs` (222 LOC) — types change independently from RPC behavior, improving compile-time boundaries
- **`store.rs` DagBackend dispatch** (676 → 631 LOC): 114 lines of repetitive `match` arms replaced with `dispatch_backend!` macro

#### Clone Reduction & Zero-Copy

- **`cached_capability_descriptors()`** now returns `&'static [CapabilityDescriptor]` instead of `&'static Vec<_>` — eliminates `.clone()` allocation on every `capabilities.list` call
- **HTTP client constructors** in `loamspine_http.rs` and `adapters/http.rs` now reference `CONNECTION_TIMEOUT` constant

#### Idiomatic Rust 2024

- **`safe_env/mod.rs`**: `.map(…).unwrap_or(false)` → `.is_ok_and(…)`
- **`config.rs`**: `.map(…).unwrap_or(true)` → `.map_or(true, …)`
- **`rhizocrypt/mod.rs`**: `for`/`push` GC sweep loop → `.filter().map().collect()` iterator chain
- **`store.rs`**: Removed redundant double-nesting and unnecessary scope blocks in `put_vertex`/`stats`

#### Dependency Evolution

- **Removed unused `toml` workspace dependency** (not referenced by any crate)
- Dependency audit confirmed: stack is already ecoBin-compliant — zero application C deps, `deny.toml` bans openssl/ring/reqwest/sqlite

### Added

- **9 new tests**: BTSP `mod.rs` (5 — `read_family_seed` env variants, `is_btsp_required` dev mode), UDS (4 — `socket_path` accessor, idempotent cleanup, sequential requests, parent dir creation)

**Metrics**
- 1,470 tests passing (up from 1,456), 147 `.rs` files (up from 146), max file 664 lines (down from 687)
- Zero clippy warnings, zero unsafe blocks, zero TODOs in production code
- ~93% line coverage (`llvm-cov`)

## [0.14.0-dev] - 2026-04-09 (session 31)

### Added

#### BTSP Phase 2: Server-Side Handshake Enforcement
- **`btsp/` module** in `rhizo-crypt-rpc`: types, framing, and server handshake implementation
- **4-step X25519 + HMAC-SHA256 handshake** enforced on every UDS accept when `FAMILY_ID` is set
- **Length-prefixed framing codec** (4-byte BE u32 header, 16 MiB max frame)
- **`BtspServer::accept_handshake()`**: server-side protocol with ephemeral keypairs, challenge-response, cipher negotiation, session key derivation via ECDH + HKDF
- **`BtspSession`**: negotiated cipher, session ID, directional keys with `zeroize(drop)`
- **Environment detection**: `is_btsp_required()` + `read_family_seed()` for production/dev mode dispatch
- **UDS accept wiring**: `handle_uds_connection()` gates all connections — handshake failure → error frame + drop, zero RPC surface
- **11 new BTSP tests**: full round-trip, wrong-seed rejection, error frame, key derivation, framing codec
- **New deps** (Pure Rust, ecoBin-compliant): `x25519-dalek`, `hmac`, `sha2`, `hkdf`, `rand`, `zeroize`

### Changed

#### Deep Debt Cleanup & Evolution
- **Production mocks eliminated**: `SongbirdClient::register` (no `live-clients`) now returns `Err` instead of fake success; `ComputeProviderClient` subscribe/query methods return `Err` instead of empty data; `TarpcAdapter::ensure_connected` returns `Err` instead of caching a dummy connection
- **Hardcoded primal names removed**: Adapter docs now use agnostic `{primal}` templates
- **Rate limiter evolved**: `Arc<RwLock<HashMap<IpAddr, _>>>` → `DashMap<IpAddr, _>` — `check()`, `client_count()`, `cleanup()` are now sync (no async lock contention)
- **Handler DRY-up**: 24 manual `RhizoCryptRpcServer { primal: Arc::clone(...), start_time: ... }` constructions → `server.clone()`
- **Test extraction**: 6 large files refactored via `#[path]` pattern — `client.rs` (692→382), `rate_limit.rs` (549→279), `types.rs` (644→384), `session.rs` (607→436), `error.rs` (673→497), `config.rs` (515→380)
- **Lint hygiene**: Removed `#![allow(unused_imports)]` from test roots; fixed 4 unused imports; aligned all `#[expect]` attributes with actual lint usage
- **`TarpcConnection` stub simplified**: Unit struct replaces `{ _stub: () }`; `allow(dead_code)` suppressions removed

**Metrics**
- 1,456 tests passing (up from 1,441), 146 `.rs` files (up from 136), max file 687 lines (down from 928)
- musl-static binary: 5.7 MB (static-pie, stripped)
- Zero clippy warnings, zero unsafe blocks, `cargo deny` clean

## [0.14.0-dev] - 2026-04-08 (session 30)

### Changed

#### Deep Debt Cleanup: Idiomatic Rust & Sovereignty Evolution

- **`IpcErrorPhase`**: Manual `Display` impl → `#[derive(thiserror::Error)]` with `#[error("...")]` attributes
- **`BtspConfigError`**: New typed error enum replaces `Result<(), String>` for `btsp_env_guard` — proper error variant `FamilyInsecureConflict`
- **Discovery coupling**: Service code now imports `DiscoveryClient`/`DiscoveryConfig` (capability-neutral type aliases) instead of `SongbirdClient`/`SongbirdConfig`
- **Doc comment sovereignty**: Removed primal-name references from generic contexts (constants, RPC lib, service docs); provenance comments and anti-pattern examples preserved
- **`safe_env/mod.rs`** smart refactor: Extracted 427-line test module to `safe_env/tests.rs` (mod.rs: 687 → 260 lines); test strings evolved to capability-neutral IDs
- **Ecosystem file count**: 136 `.rs` files (was 135)

#### Documentation & Debris Cleanup

- **DEPLOYMENT_CHECKLIST.md**: Updated test count (1,425 → 1,441), file count (135 → 136), session reference (28 → 30)
- **Showcase docs**: Updated stale test counts across `00_START_HERE.md`, `README.md`; fixed phantom script tree in `01-inter-primal-live/README.md` to match actual files; fixed `GAPS_DISCOVERED.md` references → wateringHole handoffs; fixed `bins/` → `primalBins/` paths; removed foreign `RootPulse` reference; fixed broken `00_START_HERE.md` path in `QUICK_START.sh`
- **Specs index**: Updated date to April 8, 2026
- **wateringHole**: Fixed rhizoCrypt description (Encrypted Storage → Ephemeral DAG), grade distribution (A not B), test count in Tier 1, wire standard handoff columns, primalSpring gap matrix L2→L3

## [0.14.0-dev] - 2026-04-08 (session 29)

### Changed

#### BTSP Phase 1: Family-Scoped Socket Naming (GAP-MATRIX-12)

- **`FAMILY_ID` env support**: Reads `RHIZOCRYPT_FAMILY_ID` (primal-specific override) or `FAMILY_ID` (ecosystem-wide); `"default"` treated as unset
- **Family-scoped socket**: When `FAMILY_ID` is set, UDS path becomes `rhizocrypt-{family_id}.sock` per BTSP socket naming convention
- **`BIOMEOS_INSECURE` guard**: Refuses to start when both `FAMILY_ID` and `BIOMEOS_INSECURE=1` are set (mutually exclusive production/dev modes)
- **`is_biomeos_insecure()`**: Truthy check for development mode (`1`, `true`, `yes`)
- **Service startup**: Logs BTSP family ID and dev-mode warnings; guard check runs before DAG engine initialization
- **16 new tests**: `read_family_id` (6 tests), `is_biomeos_insecure` (2), `btsp_env_guard` (5), `family_scoped_socket_path` (3)

#### GAP-MATRIX-10: Wire L2 Verified Already Resolved

- `capabilities.list` already returns `{primal, version, methods}` flat array (session 27)
- `identity.get` already implemented (session 26)
- Existing tests at `test_capability_list` and `test_identity_get` confirm compliance

**Metrics**
- 1,441 tests passing (up from 1,425), 0 clippy warnings, 0 fmt issues

## [0.14.0-dev] - 2026-04-08 (session 28)

### Changed

#### reqwest Elimination — ecoBin Full Compliance

- **Banned dependency removed**: Replaced `reqwest` (pulls ring/C deps) with pure Rust `hyper-util` + `http-body-util` client stack across all 5 HTTP client modules
- **New `EcoHttpClient`**: Lightweight HTTP client wrapper in `clients/adapters/http.rs` built on `hyper_util::client::legacy::Client` — provides `post_json()`, `get()`, `validate_url()` with timeout support
- **BearDog HTTP client**: Migrated from `reqwest::Client` to `EcoHttpClient` — signing, verification, health endpoints
- **NestGate HTTP client**: Migrated — blob store/retrieve/exists/metadata/health endpoints; HEAD→GET for `exists()` (hyper HTTP/1.1 client)
- **ToadStool HTTP client**: Migrated — BYOB deploy/health/deployments/usage endpoints; added internal `get_json()`/`post_empty_json()` helpers
- **LoamSpine HTTP client**: Migrated — JSON-RPC 2.0 over HTTP with method negotiation preserved
- **HttpAdapter (generic)**: Migrated — capability-based REST adapter
- **Error types**: `BearDogHttpError`, `NestGateHttpError`, `ToadStoolHttpError` error variants updated from `reqwest::Error` sources to `String` transport errors
- **deny.toml**: Added `reqwest` and `ring` to banned crate list (18 total); removed ring tolerance comments
- **Cargo.toml**: `http-clients` feature now activates `hyper`, `hyper-util`, `http-body-util` instead of `reqwest`
- **hyper-util**: Added to workspace dependencies (`0.1`, features: tokio, client-legacy, http1)

#### Documentation Refresh

- **README.md**: Updated `.rs` file count (130 → 135), domain count, ecoBin dep note, audit crate count
- **CONTEXT.md**: Updated method count (27 → 28), file count, ecoBin compliance note, registry line
- **DEPLOYMENT_CHECKLIST.md**: Updated session reference (26 → 28), file count, last-updated date
- **crate README**: Updated `http-clients` feature description (reqwest → hyper/tower)

**8. Metrics**
- 1,425 tests passing, 0 clippy warnings, 0 fmt issues
- Zero reqwest in dependency tree — fully ecoBin compliant HTTP clients
- 135 `.rs` files, ~46,200 lines

## [0.14.0-dev] - 2026-04-08 (session 27)

### Changed

#### Capability Wire Standard L3, Deep Debt Cleanup, Smart Refactoring

**1. Capability Wire Standard — Full Level 3 Compliance**
- Added flat `methods` string array to `capabilities.list` response (L2 requirement — biomeOS skips format detection when present)
- Added `consumed_capabilities` (10 cross-primal deps) for composition completeness validation
- Added `cost_estimates` (per-method cpu tier + latency_ms) for AI-assisted routing
- Added `operation_dependencies` (method DAG) for execution planners
- Added `protocol` and `transport` array metadata
- Live-validated against CAPABILITY_WIRE_STANDARD.md v1.0

**2. Manual Error Impls → thiserror (Modern Idiomatic Rust)**
- Migrated `BearDogHttpError` from manual `Display`+`Error` to `thiserror::Error` derive
- Migrated `NestGateHttpError` from manual `Display`+`Error` to `thiserror::Error` derive
- Migrated `RateLimitExceeded` from manual `Display`+`Error` to `thiserror::Error` derive
- All error types now consistent with `RhizoCryptError` and `RpcError` patterns

**3. Hardcoded Path Elimination**
- Replaced hardcoded `/tmp/biomeos/rhizocrypt.sock` fallback in UDS module with `temp_dir()/biomeos/rhizocrypt.sock` using ecosystem constants (`BIOMEOS_SOCKET_SUBDIR`, `SOCKET_FILE_EXTENSION`)

**4. Smart Refactoring — `rhizocrypt.rs` (936 → 631 + 325)**
- Converted `rhizocrypt.rs` to directory module `rhizocrypt/mod.rs`
- Extracted dehydration pipeline (summary generation, attestation collection, permanent storage commit) to `rhizocrypt/dehydration_ops.rs`
- Replaced anonymous `(Option<Timestamp>, Option<Timestamp>, u64, AgentRole)` tuple with named `AgentAccumulator` struct

**5. Test Helper Deduplication**
- Consolidated `create_test_store()` from 5 duplicated copies in redb test files into single definition in `store_redb.rs`
- Child test modules access via `use super::*`

**6. Dead Code Removal**
- Removed no-op `Drop` impl on `TestHarness` (cleanup already handled by inner primal's own `Drop`)

**7. Metrics**
- 1,425 tests passing, 0 clippy warnings, 0 fmt issues
- Zero unsafe code (all crates `#![forbid(unsafe_code)]`)

## [0.14.0-dev] - 2026-04-07 (session 26)

### Changed

#### Musl-Static Deployment, Dehydrate Alias Fix, Witness Vocabulary, Doc Cleanup

**1. `dag.dehydrate` Alias (BLOCKING FIX)**
- Added `"dag.dehydrate"` as alias for `"dag.dehydration.trigger"` in JSON-RPC handler dispatch
- Also added in MCP `tools.call` dispatch for AI agent coordination
- Springs calling `capability.call("dag", "dehydrate")` via biomeOS prefix matching now reach the correct handler instead of 404
- New test: `test_dehydrate_alias_routes_to_trigger` verifies identical behavior

**2. Internal Vocabulary: `attested_at` → `witnessed_at`**
- Renamed `Attestation.attested_at` to `Attestation.witnessed_at` across 6 files
- Aligns internal naming with evolved `WireWitnessRef` vocabulary (`witnessed_at` on the wire)
- No downstream break — the wire serialization already mapped to `witnessed_at`

**3. Musl-Static Binary (ecoBin Deployment Compliant)**
- Built `x86_64-unknown-linux-musl` release binary — fully static, stripped
- BLAKE3 checksum computed and harvested to `plasmidBin/checksums.toml`
- `plasmidBin/manifest.toml` updated: `stripped = true`, `static = true`
- `wateringHole/genomeBin/manifest.toml` updated: `0.14.0-dev`, `pie_verified = true`
- Resolves Provenance Trio deployment debt (glibc → musl-static)

**4. Dockerfile Multi-Stage Musl Evolution**
- Builder: `rust:1.87-slim` + `musl-tools` + `x86_64-unknown-linux-musl` target
- Runtime: `alpine:3.20` with dedicated non-root user (UID 1000)
- Binary at `/app/rhizocrypt`, healthcheck via `status` subcommand
- OCI labels, SPDX license identifier

**5. Sovereignty Cleanup**
- Evolved 14 doc comments from primal-specific names to capability-neutral language across 6 files
- Removed misleading "LEGACY: Primal-Specific Traits" section from `integration/mod.rs`
- Evolved test mock IDs from primal names to capability-neutral across 4 test files
- Extracted `beardog_http.rs` inline tests (330 lines) to `beardog_http_tests.rs` via `#[path]` pattern

**6. GAP-MATRIX-05: Live IPC Validation**
- Implemented `identity.get` method — returns primal name, version, domain, description, license
- Changed `capabilities.list` wire format from plain array to biomeOS Format E (`provided_capabilities` wrapper with type + methods flat arrays), preserving detailed `descriptors` array
- Live-validated on release binary: `identity.get`, `health.liveness`, `health.check`, `health.readiness`, `capabilities.list` all respond correctly on TCP newline (9401) and UDS (`rhizocrypt.sock`)
- biomeOS can now discover all 28 rhizoCrypt capabilities via Format E parsing
- New test: `test_identity_get`

**7. Documentation Refresh**
- Updated `crates/rhizocrypt-service/README.md` Docker example (was `rust:1.85` + `debian:bookworm-slim`)
- Updated `docs/DEPLOYMENT_CHECKLIST.md`, `docs/ENV_VARS.md`, `showcase/` metrics and dates
- Updated `wateringHole/ECOSYSTEM_COMPLIANCE_MATRIX.md`: rhizoCrypt musl DEBT → PASS, Tier 10 health/identity/capabilities all PASS, grade D → A
- Cleaned stale glibc references, test counts, and primal-specific hostnames in wateringHole handoffs
- Created new wateringHole handoff for session 26

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-features` — 0 warnings (maximally pedantic)
- `cargo test --workspace --all-features` — **1,425 tests passing**, 0 failures
- `cargo llvm-cov` — **94.34%** lines (CI gate: 90%)
- Dockerfile builds musl-static binary, Alpine runtime, non-root user
- All `.rs` files under 1000 lines (max: 928)
- Zero unsafe, zero production unwrap/expect
- SPDX headers on all 130 `.rs` files

---

## [0.14.0-dev] - 2026-04-02 (session 25)

### Changed

#### Comprehensive Audit: Dependency Hygiene, Pedantic Clippy, Concurrency, Portability

**1. Workspace Dependency Hygiene**
- `tower` 0.4 → 0.5 in workspace; `rhizo-crypt-rpc` now uses `tower.workspace = true` (eliminates version split per `WORKSPACE_DEPENDENCY_STANDARD`)
- Removed direct `hashbrown` dependency — migrated all `hashbrown::{HashMap, HashSet}` to `std::collections` across 8 files; hashbrown 0.14 remains only as transitive dep via `dashmap`

**2. Maximally Pedantic Clippy**
- Fixed 78 clippy pedantic/nursery lints: 58 `doc_markdown`, 10 `significant_drop_tightening`, 7 `must_use_candidate`, 2 `unnecessary_literal_bound`, 1 bare URL
- Removed workspace lint allows for `doc_markdown`, `significant_drop_tightening`, `must_use_candidate`, `unnecessary_literal_bound` — these are now **permanently enforced**
- Zero warnings in both `--all-features` and `--release` builds

**3. Concurrency: Lock Scope Tightening**
- Refactored 10 `significant_drop_tightening` sites across `tarpc.rs`, `unix_socket.rs`, `songbird/client.rs`, `mocks.rs`, `rhizocrypt.rs`, `store.rs` — lock guards now scoped to minimum lifetime
- Real concurrency improvement: `RwLock` guards no longer held across `.await` points in IPC client paths

**4. Tarpc Adapter Semantic Fix**
- `is_healthy()` now returns `false` when `live-clients` feature is disabled (previously returned `true` on stub, misleading monitoring)
- Dead code warnings eliminated with `#[cfg_attr(not(feature = "live-clients"), allow(dead_code))]`

**5. Portability**
- Removed hardcoded `/path/to/.cargo-build/` target-dir from `.cargo/config.toml` — developers use `CARGO_TARGET_DIR` env var

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-features` — 0 warnings (maximally pedantic, `doc_markdown` enforced)
- `cargo clippy --release --workspace` — 0 warnings
- `cargo doc --no-deps` — clean
- `cargo test --workspace --all-features` — **1,423 tests passing**, 0 failures
- `cargo llvm-cov` — **94.34%** lines, **93.41%** functions, **94.81%** branches
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok
- PIE binary verified: 5.4 MB stripped release
- All `.rs` files under 1000 lines (max: 928)
- Zero unsafe, zero production unwrap/expect
- SPDX headers on all 129 `.rs` files

---

## [0.14.0-dev] - 2026-04-01 (session 24)

### Changed

#### Deep Debt: Lock-Free Concurrency, Zero-Sleep Testing, Allocation Elimination

**1. Lock-Free CircuitBreaker**
- Replaced `tokio::sync::Mutex<Option<Instant>>` with `AtomicU64` (nanos since epoch)
- `state()`, `allow_request()`, `record_failure()` now fully synchronous — zero async overhead
- Uses `Ordering::Acquire/Release` for correctness without locks

**2. Zero-Sleep Testing (all non-chaos tests)**
- `JsonRpcServer` + `UdsJsonRpcServer`: added `serve_with_ready(Arc<Notify>)` — deterministic readiness
- Binary integration tests: `wait_for_tcp_ready()` + `wait_for_exit()` replace all `sleep` calls
- Discovery tests: removed 22x serialization lock (`DISCOVERY_MOCK_TCP_LOCK`) — instances already isolated
- Circuit breaker tests: converted to plain `#[test]` with `Duration::ZERO` — no tokio needed

**3. Hot-Path Allocation Elimination**
- `HandlerError::InvalidParams` + `MethodNotFound`: `String` → `Cow<'static, str>` (zero alloc for static messages)
- `list_capabilities`: `OnceLock` cache — computed once, cloned by reference

**4. Dehydration Pipeline Evolution**
- Payload bytes: queries `InMemoryPayloadStore::total_bytes()` with vertex-count fallback
- Agent summaries: walks DAG for real `AgentJoin`/`AgentLeave` events (roles, counts, timestamps)
- Attestation collection: discovers `SigningClient` at runtime, requests real cryptographic attestations
- Deleted orphan `dehydration_ops.rs`

**5. Test Coverage (+21 tests)**
- Handler: health aliases, MCP tools.list/tools.call, capability aliases, RPC error propagation
- Discovery manifest: env resolution, publish/unpublish roundtrip, scan, discover-by-capability

**6. Doc & CI Fixes**
- Fixed broken `[rhizocrypt_service::ServiceError]` intra-doc link (`cargo doc -D warnings` clean)
- Archived 6 stale Dec 2025 session docs from root to `archive/dec-27-2025-session-docs/`

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` — clean
- `cargo test --workspace --all-features` — **1,423 tests passing**, 0 failures
- All `.rs` files under 1000 lines
- Zero unsafe, zero production unwrap/expect
- Zero sleeps in non-chaos tests
- SPDX headers on all 129 `.rs` files

---

## [0.14.0-dev] - 2026-03-31 (session 23)

### Added

#### RC-01 Fix: UDS Transport + Dual-Mode TCP + Deep Debt Evolution

**1. Unix Domain Socket (UDS) JSON-RPC Server [CRITICAL — unblocks provenance trio]**
- New `--unix [PATH]` CLI flag with default `$XDG_RUNTIME_DIR/biomeos/rhizocrypt.sock`
- `UdsJsonRpcServer` in `jsonrpc/uds.rs` with stale socket cleanup and graceful shutdown
- Newline-delimited JSON-RPC 2.0 wire format over UDS (same as `socat`, biomeOS pipeline)
- Gated by `#[cfg(unix)]` for platform safety

**2. Dual-Mode TCP: HTTP POST + Raw Newline Auto-Detection**
- Single TCP port now auto-detects HTTP POST vs raw newline JSON-RPC per connection
- First-byte peek: `{`/`[` → newline handler, otherwise → Axum HTTP router via `hyper-util`
- Generic `handle_newline_connection<S>` works over any `AsyncRead + AsyncWrite` stream

**3. `ecoPrimals` → `biomeos` Socket Path Migration**
- `safe_env::get_socket_path()` now uses `constants::BIOMEOS_SOCKET_SUBDIR` (`biomeos`)
- `discovery::manifest::manifest_dir()` now resolves to `$XDG_RUNTIME_DIR/biomeos/`
- All docs, tests, and adapter examples updated from `ecoPrimals` to `biomeos`

**4. Deep Debt Evolution**
- `OrExit` trait evolved from `std::process::exit(1)` to `Result` propagation
- `handle_tcp_connection` return type: `Box<dyn Error>` → `std::io::Result<()>`
- `SongbirdClient` import moved to function scope; docs use "discovery adapter"
- `niche.rs`, `vertex.rs`, `types.rs` docs: primal names → capability-agnostic
- `discovery/registry.rs` comments: "Songbird" → "discovery adapter"
- `rhizocrypt.rs`: extracted `purge_session_artifacts()` helper (deduplicated cleanup)
- `integration/mod.rs`: extracted provider traits to `integration/traits.rs` (200+ lines)
- `deny.toml`: removed resolved RUSTSEC-2024-0384, RUSTSEC-2025-0057

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `cargo test --workspace --all-features` — **1,402 tests passing**, 0 failures
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok
- All `.rs` files under 1000 lines
- Zero unsafe, zero production unwrap/expect
- SPDX headers on all 129 `.rs` files

---

## [0.14.0-dev] - 2026-03-24 (session 22)

### Fixed

#### Production Deadlock, Test Hang Root Cause, Concurrency & Readiness Patterns

**1. RwLock Deadlock in `refresh_registration()` [PRODUCTION BUG]**
- `refresh_registration()` held a read lock on `our_endpoint`, then called `register()` which tried to write-lock the same field — classic RwLock deadlock
- Fix: clone the endpoint value before releasing the read lock
- This was the **root cause** of the infinite test hang (835 core tests blocked forever)

**2. Rate Limiter: Testable Time Control**
- Switched `TokenBucket` / `ClientState` from `std::time::Instant` to `tokio::time::Instant`
- Test uses `#[tokio::test(start_paused = true)]` + `tokio::time::advance()` — eliminates 1-second real sleep
- Added `test-util` feature to `rhizo-crypt-rpc` dev-dependencies

**3. RpcServer Readiness Notification**
- Added `ready_notify: Arc<Notify>`, `wait_ready()`, `ready_notifier()`, `running_flag()` to `RpcServer`
- Server signals readiness after TCP bind — eliminates all sleep-based readiness polling
- Service integration tests now await `ready.notified()` instead of `sleep(100ms)`

**4. Songbird Heartbeat Interval Configurable**
- Added `heartbeat_interval: Duration` to `SongbirdConfig` (default: 45s)
- Tests use 50ms interval with `start_paused = true` — no real-time waits
- Heartbeat loop uses `client.config.heartbeat_interval` instead of hardcoded 45s

**5. `run_server` Readiness + Idempotent Tracing Init**
- Added `run_server_with_ready()` accepting `Option<Arc<Notify>>` for test readiness
- Changed `tracing_subscriber::fmt().init()` → `.try_init()` (idempotent, no double-init panic)
- `run_server` standalone/discovery tests now use readiness signal instead of 1-2s sleeps

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `cargo doc --no-deps` — clean
- `cargo test --workspace --all-features` — **1,387 tests passing**, 0 failures, **~30s wall time**
- `cargo test --workspace` (default features) — **1,216 tests**, ~14s wall time
- Zero test hangs (previously infinite due to deadlock)

---

## [0.14.0-dev] - 2026-03-24 (session 21)

### Changed

#### Comprehensive Audit & Deep Debt Execution — Clippy, Arc<dyn>, MetadataValue, Store Refactor, Version Alignment

**1. Clippy Clean (CI Gate Fixed)**
- `PlatformKind::current()` → `const fn` (compile-time platform resolution)
- Eliminated `clone_on_copy` on Copy type in transport tests
- Replaced `needless_collect` with iterator `.count()` and `!.any()` in manifest tests
- All 3 crates now pass `cargo clippy --all-targets --all-features -- -D warnings`

**2. Arc<Box<dyn>> → Arc<dyn> (Eliminate Double Indirection)**
- Removed unnecessary `Box` heap allocation in 5 capability clients (signing, storage, provenance, compute, permanent)
- `Arc::new(Box::new(adapter))` → `Arc::from(adapter)` — single indirection, idiomatic Rust

**3. MetadataValue Enum Stack Size Reduction**
- `Array(Vec<Self>)` → `Array(Box<Vec<Self>>)`, `Object(HashMap<...>)` → `Object(Box<HashMap<...>>)`
- Reduces enum size disparity between null/bool variants and collection variants

**4. Smart store.rs Refactor (1042 → 659 + 363 lines)**
- Extracted 363-line test module to `store_tests.rs` using `#[path]` reference
- Follows existing `store_redb_tests*.rs` pattern
- Zero files over 1000 lines (max: 867)

**5. Version Alignment (0.13.0-dev → 0.14.0-dev)**
- Updated Dockerfile OCI label, specs index, capability registry, deploy graph
- Updated showcase README, START_HERE, service README, manifest doc example
- 8 files aligned to workspace version

**6. Production panic!() Audit**
- Verified all 42 `panic!()` calls are in `#[cfg(test)]` modules
- Zero production panics

**7. Documentation & Cleanup**
- Updated SPDX file count (125 → 126 `.rs` files) in README.md and CONTEXT.md
- Root docs refreshed for v0.14.0-dev session 21

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `cargo test --workspace --all-features` — **1,387 tests passing**, 0 failures
- `cargo llvm-cov` — **94.60% line coverage** (CI gate: 90%)
- `RUSTDOCFLAGS="-D warnings" cargo doc` — 0 warnings
- All `.rs` files under 1000 lines (max: 867)
- Zero unsafe, zero production unwrap/expect/panic

---

## [0.14.0-dev] - 2026-03-24 (session 20)

### Changed

#### Deep Debt Execution — Sled Removal, Sovereignty, Coverage, Async Manifest, Arc::clone, Docs

**1. Sled Backend Removal (ecoBin Compliance)**
- Deleted `store_sled.rs`, `store_sled_tests.rs`, `store_sled_tests_advanced.rs` (entire sled impl)
- Removed `StorageBackend::Sled` enum variant from `config.rs`
- Removed `sled` feature from `rhizo-crypt-core/Cargo.toml`
- Removed `SLED_CACHE_SIZE_BYTES` and `SLED_FLUSH_INTERVAL_MS` constants
- Updated `store.rs`, `error.rs`, `lib.rs` to remove sled references
- Storage backends now: `DagBackend::Memory` + `DagBackend::Redb` (both 100% Pure Rust)

**2. Sovereignty — Legacy Vendor Env Vars Removed**
- Removed `BEARDOG_ADDRESS`, `NESTGATE_ADDRESS`, `LOAMSPINE_ADDRESS` fallback branches from `safe_env/capability.rs`
- All capability resolution is now purely capability-based (`SIGNING_ENDPOINT`, `PERMANENT_STORAGE_ENDPOINT`, etc.)
- Primal code only has self-knowledge; discovers other primals at runtime
- Updated `loamspine_http.rs` doc comments to match

**3. Async Manifest Discovery (`discovery/manifest.rs`)**
- Converted all manifest functions (`scan_manifests`, `publish_manifest`, `unpublish_manifest`, `discover_by_capability`) from sync to async using `tokio::fs`
- Refactored tests to use `#[tokio::test]` with `tempfile` directories, eliminating `block_on` nesting and `unsafe { std::env::set_var }` calls
- Maintains `forbid(unsafe_code)` compliance

**4. Explicit `Arc::clone` in JSON-RPC Handler**
- Replaced all 24 `server.clone().method().await` patterns with explicit `Arc::clone(&server.primal)` construction
- Made `primal` and `start_time` fields `pub(crate)` on `RhizoCryptRpcServer`

**5. Test Coverage Push (~94.65% line coverage)**
- Added ~20 tests to `rhizocrypt_tests.rs` covering error paths, lifecycle edge cases, GC sweep, redb backend
- Added 8 tests to `store.rs` covering DAG traversal, batch ops, backend dispatch
- Added 9 tests to `transport.rs` covering all `PlatformKind` branches

**6. Documentation Refresh**
- Updated README.md, CONTEXT.md, DEPLOYMENT_CHECKLIST.md, ENV_VARS.md metrics (1,387 tests, 125 .rs files)
- Removed sled from all active specs (STORAGE_BACKENDS, ARCHITECTURE, RHIZOCRYPT_SPECIFICATION, 00_SPECIFICATIONS_INDEX)
- Removed legacy vendor env var documentation from ENV_VARS.md
- Updated `rhizo-crypt-core/README.md` (storage backends, modules, feature flags)

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `cargo test --workspace --all-features` — **1,387 tests passing**, 0 failures
- `cargo llvm-cov` — **94.65% line coverage** (CI gate: 90%)
- All `.rs` files under 1000 lines (max: 867)
- Zero unsafe, zero production unwrap/expect
- SPDX headers on all 125 `.rs` files

---

## [0.13.0-dev] - 2026-03-23 (session 19)

### Changed

#### Deep Evolution — MCP Tools, DagBackend, GC Sweeper, Redb Wiring, Proptests

**1. MCP Tool Definitions (`tools.list`, `tools.call`)**
- `niche.rs` now exposes `mcp_tools()` returning JSON Schema tool definitions for AI agent coordination
- JSON-RPC handler dispatches `tools.list` → tool catalog, `tools.call` → dynamic method routing
- Aliases `mcp.tools.list`, `mcp.tools.call` for ecosystem compatibility
- New `tools` capability domain added to `CAPABILITIES`, `COST_ESTIMATES`, `SEMANTIC_MAPPINGS`, `CAPABILITY_DOMAINS`

**2. `DagBackend` Enum (Runtime Storage Dispatch)**
- Introduced `DagBackend` enum (`Memory`, `Redb`) for runtime storage backend selection
- `DagStore` trait uses RPITIT (non-object-safe) — enum dispatch is the idiomatic Rust solution
- `RhizoCrypt.dag_store` field evolved from `Arc<RwLock<Option<InMemoryDagStore>>>` to `Arc<RwLock<Option<DagBackend>>>`
- `session_count()`, `total_vertex_count()`, `get_all_vertices()` added as inherent methods

**3. `RedbDagStore` Production Wiring**
- `RhizoCrypt::start()` now instantiates `DagBackend::Redb` behind `#[cfg(feature = "redb")]`
- `RedbDagStore::get_all_vertices()` implemented with topological iteration
- `StorageBackend::Redb` added to config, `Sled` variant explicitly `#[deprecated]`

**4. GC/TTL Background Sweeper**
- `gc_sweep()` identifies and discards expired sessions based on `max_duration`
- `spawn_gc_sweeper()` launches as Tokio background task driven by `config.gc_interval`
- `Timestamp::duration_since()` (const fn) enables age calculations

**5. `normalize_method()` Legacy Prefix Support**
- Handles `rhizocrypt.` and `rhizo_crypt.` prefixes for backward compatibility
- Integrated into JSON-RPC handler dispatch pipeline

**6. Health Response Alignment**
- `health.liveness` → `{"status": "alive"}`, `health.readiness` → `{"status": "ready" | "not_ready"}`
- Aligned with ecosystem Semantic Method Naming Standard

**7. 4-Format Capability Parsing (New Module)**
- `clients::capabilities::parsing::parse_capability_response()` handles flat, nested, wrapper, and double-nested JSON formats
- Sorted, deduplicated output for deterministic comparison

**8. Property-Based Tests for JSON-RPC Handler**
- 5 proptest suites: capability routing completeness, unknown method rejection, normalize_method idempotency, semantic mapping validity, liveness statelessness

**9. Clippy + Lint Cleanup**
- Fixed unused feature-gated variable in tarpc adapter tests
- Fixed redundant clone in toadstool HTTP tests
- `#[allow]` → `#[expect]` for test lint gates
- `unwrap_or` → `unwrap_or_else` for lazy evaluation
- Store sled magic numbers replaced with named constants

**10. Debris Cleanup**
- Removed `llvm-cov-full-output.txt` (build artifact)
- Removed `target-ci-check/` (stale CI check target directory)

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` — 0 warnings
- `cargo test --workspace --all-features` — **1,412 tests passing**, 0 failures
- All `.rs` files under 1000 lines (max: 867)
- Zero unsafe, zero production unwrap/expect, zero TODOs/FIXMEs

---

## [0.13.0-dev] - 2026-03-17 (session 18)

### Changed

#### Deep Debt Execution — Sovereignty, Refactoring, Cross-Compile CI, JSON-RPC Port, Docs Refresh

**1. Primal Sovereignty — `provenance-trio-types` Eliminated**
- Removed compile-time dependency on shared `provenance-trio-types` crate (cross-primal boundary violation)
- Created `dehydration_wire.rs` — rhizoCrypt-owned outbound wire types (`DehydrationWireSummary`, `WireAgentRef`, `WireAttestationRef`, `WireOperationRef`)
- The JSON schema on the wire is the contract, not a shared Rust crate
- Each primal now owns its own serialization types — zero cross-primal compile-time coupling
- Resolves primalSpring coordination issue for all trio workspaces

**2. Smart File Refactoring — `validation.rs` Module Extraction**
- Extracted `ValidationHarness`, `ValidationSink`, `StderrSink`, `StringSink` from `error.rs` (863 → 660 lines) to canonical `validation.rs` (236 lines)
- New module declared in `lib.rs`, re-exported from both `error` and root for backward compatibility

**3. Smart File Refactoring — `registry_tests.rs` Extraction**
- Extracted all `#[cfg(test)]` tests from `discovery/registry.rs` (886 → 399 lines) to `registry_tests.rs` (452 lines)
- Uses `#[path]` attribute for clean separation while preserving module-private access

**4. `RHIZOCRYPT_JSONRPC_PORT` Configuration**
- Added `JSONRPC_PORT_OFFSET` constant to `constants.rs` (default: tarpc port + 1)
- Added `SafeEnv::get_jsonrpc_port(tarpc_port)` to `safe_env/mod.rs` with env override
- `rhizocrypt-service` `run_server` now uses `SafeEnv::get_jsonrpc_port()` instead of hardcoded offset

**5. Cross-Compile CI Job (ecoBin v3.0)**
- Added `cross-compile` matrix job to `.github/workflows/ci.yml`
- Targets: `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `riscv64gc-unknown-linux-gnu`
- Uses `cross` for cross-compilation, validates default-features-only builds

**6. Dependency Evolution Documentation**
- Documented `ring` → `rustls-rustcrypto`, `sled` → `redb`, tarpc transitive debt in `deny.toml`
- Documented `sled` deprecation status in `rhizo-crypt-core/Cargo.toml`

**7. Lint Cleanup**
- Removed unfulfilled `#[expect(clippy::unwrap_used)]` from `songbird/client.rs` test module

**8. `deny.toml` Full ecoBin v3.0 Ban List**
- Expanded from 7 to 16 banned C-sys crates: added `openssl-src`, `cmake`, `cc`, `bindgen`, `bzip2-sys`, `curl-sys`, `libz-sys`, `pkg-config`, `vcpkg`
- `cc` allowed as wrapper for `ring` and `blake3` (build-time only, not runtime)
- Resolved RUSTSEC-2026-0049: updated `rustls-webpki` 0.103.8 → 0.103.10
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok

**9. Smart File Refactoring — 3 More Extractions**
- `nestgate_http.rs`: 729 → 325 lines (tests → `nestgate_http_tests_wiremock.rs`, 407 lines)
- `signing.rs`: 758 → 408 lines (tests → `signing_tests.rs`, 353 lines)
- `niche.rs`: 732 → 514 lines (tests → `niche_tests.rs`, 221 lines)
- All files now well under 1000-line limit (max: 867)

**10. Ecosystem Documentation Updates**
- Updated `PRIMAL_REGISTRY.md`: 1330 tests, 92.32% coverage, 14-crate ban list, cross-compile CI, sovereign wire types
- Updated `genomeBin/manifest.toml`: `pie_verified = true`, UniBin binary description
- Updated README: 128 SPDX files, 14-crate ecoBin ban list
- Cleaned stale `showcase/00_START_HERE.md` stats and dead references
- Wrote wateringHole handoffs for primalSpring resolution and sessions 17–18

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0 warnings
- `cargo doc --workspace --all-features --no-deps` — 0 warnings (`-D warnings`)
- `cargo test --workspace --all-features` — **1,330 tests passing**, 0 failures
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok
- All `.rs` files under 1000 lines (max: 867)

---

## [0.13.0-dev] - 2026-03-17 (session 17)

### Changed

#### Deep Debt Execution — Health Probes, 4-Format Capabilities, ValidationSink, JSON-RPC Fuzz

**1. `health.liveness` + `health.readiness` JSON-RPC Methods** (ecosystem convergence pattern)
- Added zero-cost liveness probe (`{ "alive": true }`) — Kubernetes/biomeOS compatible
- Added readiness probe (checks primal health state, returns version + primal ID)
- Registered in CAPABILITIES, COST_ESTIMATES, SEMANTIC_MAPPINGS, CAPABILITY_DOMAINS
- Wired into JSON-RPC handler dispatch table

**2. `deny.toml` Yanked Crate Hardening** (absorbed from wateringHole standard)
- Added `yanked = "deny"` to `[advisories]` — yanked crates now fail CI

**3. 4-Format Capability Parsing** (absorbed from airSpring v0.8.7)
- Format A: flat string array `["dag.session.create"]`
- Format B: nested objects `[{"name": "dag.session.create"}]`
- Format C: wrapper object `{"capabilities": [...]}` (biomeOS/neuralSpring)
- Format D: double-nested `{"capabilities": [{"name": "..."}]}` (toadStool S155+)
- Also handles `{"methods": [...]}` wrapper (coralReef variant)
- Exported as `discovery::extract_capabilities()`

**4. `ValidationSink` Trait** (absorbed from ludoSpring V22)
- Pluggable output trait for `ValidationHarness` — redirect to JSON, files, buffers
- `StderrSink` (default), `StringSink` (testing)
- `finish_to(sink)` method on `ValidationHarness`
- `checks()` accessor for programmatic inspection

**5. JSON-RPC Proptest Fuzz** (7 new property tests)
- `prop_jsonrpc_request_roundtrip` — valid method/id parsing
- `prop_jsonrpc_error_any_code` — error extraction across full code range
- `prop_jsonrpc_success_no_error` — success responses never extract errors
- `prop_ipc_phase_mutual_exclusion` — retriable and application error are disjoint
- `prop_validation_harness_counts` — pass + fail always equals total
- `prop_validation_sink_captures` — sink output matches harness state

**6. 4-Format Capability Parsing Proptest** (4 new property tests)
- `prop_capabilities_format_a` — flat strings roundtrip
- `prop_capabilities_format_b` — nested object extraction
- `prop_capabilities_format_c` — wrapper object extraction
- `prop_capabilities_format_d` — double-nested extraction

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets -- -D warnings` — 0 warnings
- `cargo doc --workspace --no-deps` — 0 warnings
- `cargo test --workspace` — **1,102 tests passing**, 0 failures
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok

---

## [0.13.0-dev] - 2026-03-16 (session 16)

### Changed

#### Deep Debt Execution — Ecosystem Absorption, Lint Migration, Manifest Discovery, Chaos Framework

**1. `#[expect(reason)]` Lint Migration** (ecosystem-wide standard)
- Migrated all crate-level lint attributes to workspace `Cargo.toml` (`[workspace.lints.clippy]`)
- Removed redundant `#![warn(clippy::all/pedantic/nursery)]` from `lib.rs` (workspace handles these)
- Added `missing_errors_doc`, `missing_panics_doc`, `field_reassign_with_default`, `unnecessary_literal_bound`, `similar_names` to workspace `"allow"` config
- Test/bench files use `#[allow]` (blanket policy), production code uses `#[expect(reason)]` (stale suppressions auto-surface)

**2. Generic Socket/Address Env Var Helpers** (absorbed from sweetGrass V0717)
- `SafeEnv::socket_env_var(primal_name)` → `{PRIMAL}_SOCKET`
- `SafeEnv::address_env_var(primal_name)` → `{PRIMAL}_ADDRESS`
- `SafeEnv::get_socket_path(primal_name)` → checks env, falls back to `$XDG_RUNTIME_DIR/ecoPrimals/{name}.sock`
- Eliminates per-primal constant proliferation

**3. Manifest-Based Discovery** (absorbed from toadStool S156 / barraCuda v0.3.5)
- New `discovery::manifest` module for `$XDG_RUNTIME_DIR/ecoPrimals/*.json` scanning
- `PrimalManifest` struct: primal, version, socket, address, capabilities
- `scan_manifests()`, `discover_by_capability()`, `publish_manifest()`, `unpublish_manifest()`
- Filesystem-based discovery fallback when Songbird is unavailable

**4. `ValidationHarness`** (absorbed from wetSpring V123 `Validator::finish_with_code()`)
- Composable validation harness that collects all failures before deciding exit code
- `check(name, passed)`, `all_passed()`, `pass_count()`, `fail_count()`, `finish()` with summary
- Suitable for `rhizocrypt doctor` and `rhizocrypt validate` subcommands

**5. Chaos Testing Framework** (absorbed from squirrel ChaosEngine pattern)
- New `testing::chaos` module with `ChaosEngine`, `ChaosConfig`, `ChaosScenario` trait
- 7 `FaultClass` variants: `NetworkPartition`, `Latency`, `ProcessCrash`, `ResourceExhaustion`, `ClockSkew`, `ConcurrencyStorm`, `CorruptInput`
- `ChaosMetrics` with survival rate, error/recovery counts, duration tracking
- Engine filters scenarios by enabled fault classes, respects max duration budget

### Quality Gates

- `cargo fmt` — clean
- `cargo clippy --workspace --all-targets -- -D warnings` — 0 warnings
- `cargo doc --workspace --no-deps` — 0 warnings
- `cargo test --workspace` — **1,080 tests passing**, 0 failures
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok

---

