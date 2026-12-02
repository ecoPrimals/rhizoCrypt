# Changelog

All notable changes to rhizoCrypt will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.14.17] - 2026-06-16

### Wave 157k — Deep Interstadial: rootPulse Activation + Deep Debt (Aug 14, 2026)
- **rootPulse step handlers**: implement `rootpulse.record_build` (harvest graph) and `rootpulse.dehydrate_state` (commit graph) — biomeOS trio graph activation for rhizoCrypt
- **Semantic aliases**: `dag.append` → `dag.event.append`, `dehydrate` / `dehydration.execute` → `dag.dehydration.trigger` — registered in handler dispatch + `PROVENANCE_ALIASES` + `primal.announce`
- **Zero-copy vertex hot path**: `canonical_bytes` cache on `Vertex`, `BytesMut::freeze()` for CBOR encoding, `resolved_id()` + `with_known_id()` to skip re-hashing on store reads
- **BTSP wire types activated**: `ServerHello.version` validated, `server_ephemeral_pub` stored on session, `HandshakeError.error` logged — zero dead code
- **Hardcoded port elimination**: RPC integration tests + binary integration tests evolved to port-0 (OS-assigned) — zero CI collision risk
- **Capability-based comments**: ~30 hardcoded primal name references in production comments → capability-based language
- **Clippy suppressions evolved**: all `#[allow]` → `#[expect]` in production code, zero production `#[allow]` remaining
- **Coverage improvement**: new tests for `shutdown.rs` (SIGTERM/SIGINT), `client.rs` (error paths), `neural_api.rs` (announce lifecycle)
- **Songbird docs fix**: removed contradictory "localhost fallback" references in client + connection
- **Metrics removed**: `LATENCY_BUCKETS` re-export eliminated (unused downstream)
- Registry: 42 methods across 8 domains (was 40/7). Deploy graph updated. `CONTRIBUTING.md` added.
- Tests: 1,858, 231 `.rs` files, ~62,620 lines, 92.69% line coverage

### Deep Debt Sweep — Code Evolution (Aug 10, 2026)
- **P0 — Extract `build_signed_vertex()`**: eliminate 4× duplicated vertex builder in `service_vertex_ops.rs` (~60 lines removed)
- **P0 — Standardize handlers on `impl_*`**: branch handlers (`dispatch_branch`, `dispatch_diff`, `dispatch_merge`, `dispatch_federate`) now call `impl_*` directly, bypassing tarpc self-clone + context overhead
- **P1 — Zero-copy federate**: `dispatch_federate` consumes `Value::Array` via `into_iter()` instead of cloning each vertex `Value`
- **P1 — PresenceVerifier doc**: update stale "pre-JH-11 placeholder" doc → accurate description as permissive-mode degradation fallback
- **P2 — `#[inline]` hot paths**: add `#[inline]` to `MerkleRoot::compute`, `MerkleProof::verify` (dehydration/verification hot paths)
- **P2 — Test split**: split `method_gate_tests.rs` (856L) into 3 focused modules: `classification`, `verifier_tests`, `gate` + shared helpers. No file >800L.
- **Survey results**: zero `unsafe` in production, zero mocks outside `cfg(test|test-utils)`, zero hardcoded IPs in production, zero stubs/placeholders
- Tests: 1,832, 229 `.rs` files, ~61,850 lines

### Wave 157g — G72 Dependency Pandemic Tier 1 (Aug 10, 2026)
- **G72 dep audit**: systematic dependency review — tokio features already explicit (no `"full"`), tarpc features already explicit
- **Dead dep removal**: remove `wiremock` (dev-dep, 0 usage) — cascades to **46 crates removed** (14.6% reduction: 316 → 270 unique deps)
- Removed transitive chain: wiremock → url → idna → icu_* → deadpool → indexmap → h2 → hashbrown duplicate
- **Patch alignment**: `cargo update` bumps 6 crates to latest patch (async-trait, cc, thiserror, wasm-bindgen, etc.)
- **hashbrown duplicate resolved**: was 0.14.5 (dashmap) + 0.17.1 (indexmap→h2→wiremock). Now only 0.14.5.
- Remaining duplicates all transitive: cpufeatures (crypto), getrandom/rand (0.8→0.9 Tier 2), syn (proc-macro)
- `cargo deny check` clean: advisories ok, bans ok, licenses ok, sources ok
- Tests: 1,835, 226 `.rs` files, ~61,800 lines

### Wave 157e — Gossip Injection Points (Aug 10, 2026)
- **Gossip mesh integration**: implement swarmVine gossip emission at 3 DAG lifecycle injection points
- Add `GossipEmitter` + `GossipEvent` types in `types_ecosystem/gossip/` — follows `ProvenanceNotifier` pattern
- Add `Capability::GossipRelay` variant for runtime discovery of any `gossip:relay` provider
- **Injection point 1**: `dehydrate()` → `SessionDehydrated` (session_id, merkle_root, vertex_count)
- **Injection point 2**: `dehydrate_batch()` → `BatchDehydrated` (session_count, session_ids)
- **Injection point 3**: `impl_federate()` → `Federated` (session_id, imported_count, source_gate)
- Wire `GossipEmitter` into `RhizoCrypt` struct + `PrimalLifecycle::start()` connect (non-fatal)
- `GOSSIP_RELAY_ENDPOINT` env var for direct endpoint configuration
- `gossip.spread` JSON-RPC wire method with `{ source_primal, domain, event }` payload
- 10 new tests: event serialization roundtrips, emitter lifecycle, env-based connect, no-server resilience
- Tests: 1,835, 226 `.rs` files, ~61,800 lines

### Wave 157a — Vertebrate Self-Audit (Aug 9, 2026)
- **RPC surface self-audit**: 3-way comparison — capability_registry.toml vs METHOD_CATALOG vs handler dispatch
- **Fix**: add missing `dag.session.tree_hash` to capability_registry.toml — was implemented (handler + tarpc + METHOD_CATALOG) but undeclared in registry
- **Fix**: remove phantom `lifecycle.status` from method_gate PUBLIC_METHODS and BTSP-exempt allowlist — had no handler dispatch (returned `-32601 Method not found`), classic phantom API (exactly the pattern westGate flagged)
- Registry now declares **40 methods** = METHOD_CATALOG (40) = handler dispatch (40). Zero phantoms, zero gaps.
- Tests: 1,825, 223 `.rs` files, ~61,400 lines

### Wave 157a — G68 Platform Substrate Convergence (Aug 7, 2026)
- **G68 L1 fix**: add `platform_link()` + `is_symlink_to()` to `transport/platform.rs` — replace all raw `std::os::unix::fs::symlink` calls in production (`uds/symlinks.rs`) and tests (`uds_tests.rs`, `uds_tests_errors.rs`)
- **G68 L2 fix**: add `PlatformAccess` enum + `set_platform_permissions()` — replace raw `PermissionsExt`/`from_mode()` in `store_redb_tests_error_paths.rs`
- **G68 L3**: zero violations (no `rustix`, `libc`, `mmap`, `ioctl`, `VFIO`, `DRM`)
- All raw platform APIs now confined to `transport/platform.rs` — callers use abstractions
- **Transport module refactor**: split 697-line `transport.rs` monolith into `transport/` module directory — `mod.rs` (195), `endpoint.rs` (197), `connect.rs` (148), `listener.rs` (95), `stream.rs` (90), `platform.rs` (96)
- **cargo fmt**: fix G66 formatting drift
- Tests: 1,825, 223 `.rs` files, ~61,400 lines

### Wave 156s — G66 Transport Abstraction (Aug 6, 2026)
- **G66 transport abstraction**: eliminate silicon deism — all IPC operates on transport-agnostic streams
- Add `TransportListener` (G66) — server-side transport abstraction with `bind()` and `accept()` for UDS/TCP
- Add `TransportEndpoint::platform_default()` — UDS on Unix, TCP localhost on non-Unix
- Add `TransportEndpoint::from_env_or_default()` — `TRANSPORT_ENDPOINT` JSON env injection (G66 transport injection)
- Add `TransportEndpoint::is_local()` — G63 local-trust integration (UDS/localhost detection)
- Add `TransportStream::is_local()` + `supports_peer_cred()` — runtime transport capability queries
- Genericize G65 `try_negotiate()` + `negotiate_client()`: now `S: AsyncRead + AsyncWrite + Unpin` (was `UnixStream`)
- Genericize `serve_tarpc_on_stream()`: `S: AsyncRead + AsyncWrite + Unpin + Send + 'static`
- Add `RpcClient::connect_negotiated_transport()` — G65+G66 composed: negotiate protocol on any `TransportEndpoint`
- Move UDS stream tests behind `#[cfg(unix)]`; add TCP-based negotiation test (platform-agnostic proof)
- `cargo check --target x86_64-pc-windows-gnu` passes: zero silicon deism in protocol negotiation
- 18 new tests: `is_local` (UDS, IPv4, IPv6, hostname, remote, mesh), `platform_default`, `from_env_or_default` (JSON, address, fallback), `TransportStream` capability queries, `TransportListener` (TCP accept, UDS bind+accept, TCP bind, mesh fail, debug)
- Tests: 1,825, 218 `.rs` files, ~61,200 lines

### Wave 156m — G65 Protocol Negotiation (Aug 6, 2026)
- **G65 protocol negotiation**: single-socket protocol selection replaces C2 dual-socket (`PROTOCOLS: tarpc,jsonrpc\n` → `PROTOCOL: tarpc\n`)
- Add `protocol_negotiation` module with `IpcProtocol` enum, wire format parser, and client/server negotiation functions
- Integrate into `handle_uds_connection`: check for `PROTOCOLS:` before BTSP/mito-beacon detection
- Add `serve_tarpc_on_stream()` — serves tarpc binary (bincode + length-delimited) on an already-connected UDS stream
- Add `RpcClient::connect_negotiated()` — G65 client: negotiate protocol then upgrade to tarpc binary framing
- Extract `extract_peer_caller()` and `dispatch_g65()` helpers to keep `handle_uds_connection` under 100-line clippy limit
- Add `tokio-serde` + `tokio-util` workspace dependencies for direct transport framing
- Backward-compatible: no negotiation = JSON-RPC (existing clients work unchanged)
- 13 new tests: wire name roundtrip, protocol selection, parse/format, negotiation roundtrip (tarpc, jsonrpc, not-negotiation, with-leftover), 4 E2E (tarpc, jsonrpc, backward compat, tarpc+session ops)
- Tests: 1,807, 217 `.rs` files, ~60,800 lines

### Wave 156j — G64 C2 Dual-Socket Pattern (Aug 6, 2026)
- **G64 C2 dual-socket**: add tarpc binary UDS listener on `{primal}.tarpc.sock` alongside JSON-RPC on `{primal}.sock`
- Add `TarpcUdsServer` in `rhizo-crypt-rpc` — mirrors `RpcServer` (TCP) but over `tarpc::serde_transport::unix`
- Enable tarpc `unix` feature in workspace `Cargo.toml`
- Add `TARPC_SOCKET_FILE_EXTENSION` (`.tarpc.sock`) constant + `family_scoped_tarpc_socket_path()` helper
- Add `default_tarpc_socket_path()` for ecosystem-standard path resolution
- Add `RpcClient::connect_uds()` for sub-ms intra-gate tarpc binary composition over UDS
- Wire both listeners into service startup: `start_uds_listener` now spawns JSON-RPC + tarpc UDS, returns dual shutdown senders
- Add `resolve_tarpc_uds_path()` to derive tarpc socket path from JSON-RPC path
- 3 new tests: socket path validation, tarpc UDS roundtrip, multi-operation tarpc UDS session
- Tests: 1,794, 215 `.rs` files, ~60,000 lines

### Wave 156e — G63 BTSP Local-Trust via SO_PEERCRED (Aug 4, 2026)
- **G63 SO_PEERCRED**: extract kernel-verified peer credentials (UID/GID/PID) from every UDS connection via `UnixStream::peer_cred()`
- Add `PeerCredentials` struct to `CallerContext` — kernel-verified identity without BTSP key exchange
- Add `CallerContext::unix_with_peer()` and `btsp_authenticated_with_peer()` constructors
- Wire peer credential extraction at `handle_uds_connection` accept time, propagated through BTSP handshake paths
- `auth.peer_info` response now includes `peer_uid`, `peer_gid`, `peer_pid` when available
- Preserve `peer_cred` through `process_single_request` (was dropped during per-request `CallerContext` rebuild)
- Add `btsp_caller_with_peer()` helper (const fn) for BTSP paths to carry peer creds
- 6 new tests: `PeerCredentials` struct tests, `auth.peer_info` with/without peer creds, E2E UDS peer cred verification
- Tests: 1,791, 214 `.rs` files, ~59,700 lines

### Wave 156c — RPC Integration Port Isolation + Deep Debt Gate (Aug 4, 2026)
- Fix RPC integration test port collision: live `rhizocrypt` on port 19501 caused `test_rpc_server_client_connection` to connect to wrong server (BTSP-enforcing gate instance)
- Remap all 10 tarpc integration test ports from 195xx/196xx → 197xx range to avoid gate service port conflicts
- Add `BTSP_CLEAR_ENV` + `temp_env::with_vars` isolation to all tarpc integration tests (same pattern as UDS/service tests)
- Convert 10 tarpc tests from `#[tokio::test]` to `#[test]` + manual runtime for reliable environment isolation
- `cargo update`: regex-automata 0.4.16 → 0.4.17
- Full deep debt gate: zero clippy warnings, fmt clean, cargo deny clean, 0 unsafe blocks, 0 debt markers, 0 hardcoded values, all mocks test-gated, cross-compile clean (windows-gnu, musl)
- Tests: 1,785, 214 `.rs` files, ~59,500 lines

### Wave 156b — Batch Notify Wire + Dead Code Purge (Aug 4, 2026)
- **Wire `notify_dehydration_batch`** into `dehydrate_batch()`: N sessions → 1 sweetGrass RPC (was N per-session RPCs)
- Extract `dehydrate_core()` private method: dehydration pipeline without notification, enables batch callers to collect summaries before batch-notifying
- Add `dehydrate_batch()` + `pipeline_ingest()` to high-level `RpcClient` (tarpc typed)
- Deploy graph: add `dag.dehydration.trigger_batch`, `dag.pipeline.ingest`, `dag.partial_dehydrate` capabilities
- MCP tools: add `dag.event.append_batch`, `dag.dehydration.trigger_batch`, `dag.pipeline.ingest` tool schemas
- **Dead vendor HTTP purge**: remove 5 unused vendor-specific HTTP/RPC modules (beardog_http, nestgate_http, toadstool_http, loamspine_http, loamspine_rpc) — 11 files, ~4,100 lines, 132 tests that tested code with zero production callers
- Tests: 1,782 (-132 dead vendor), 214 `.rs` files (-11), ~59,500 lines (-4,000)

### Wave 155n — Deep Debt + BTSP Test Isolation (Aug 3, 2026)
- Fix 12 pre-existing test failures: UDS and service lifecycle tests leaked `FAMILY_ID` from gate env
- Root cause: production `FAMILY_ID=e8b62b6e` set on eastGate caused listener to enforce BTSP, rejecting plain JSON-RPC connections in tests
- All `temp_env::with_vars` blocks in service lifecycle and startup tests now clear `FAMILY_ID` / `RHIZOCRYPT_FAMILY_ID`
- UDS roundtrip tests converted to socket-pair pattern (env-independent, matching uds_tests_errors.rs pattern)
- Integration tests converted to `#[test]` + manual runtime + `temp_env::with_vars(BTSP_CLEAR_ENV)` for listener-based tests
- `cargo update`: 7 deps to latest patches (aho-corasick, clap, enum-ordinalize, http, tokio-macros)
- `cargo clippy --pedantic`: zero warnings (full sweep including nursery lints)
- `#[allow]` audit: 11 `#[allow]` + 7 prod `#[expect]` all verified with reason strings
- Debt markers: zero TODO/FIXME/HACK/STUB/PLACEHOLDER in `.rs` files
- Hardcoding: zero hardcoded IPs/ports/primal names in production code
- Mocks: all mock impls gated behind `#[cfg(test)]` or `test-utils` feature
- External deps: only C dep is `libc` (tokio/signal-hook-registry, unavoidable); crypto stack pure Rust; `cargo deny` CLEAN
- Tests: 1,914, 225 `.rs` files, ~63,520 lines

### Wave 155n — G31 Batch Provenance Pipeline (Aug 3, 2026)
- `append_vertices_batch()`: single-lock batch append for N vertices (10× less lock contention)
- `dehydrate_batch()`: concurrent multi-session dehydration via JoinSet (per-session error isolation)
- `dag.dehydration.trigger_batch`: JSON-RPC + tarpc for multi-session batch dehydration
- `dag.pipeline.ingest`: coordinated create + batch append + optional dehydrate in one RPC call
- `notify_dehydration_batch()`: single JSON-RPC with array of summaries to sweetGrass (N→1)
- `append_batch` RPC auto-routes to `append_vertices_batch` when all events target same session
- 2 new methods in METHOD_CATALOG (39 total), 2 new capabilities, provenance wire aliases
- Tests: 1,914 (+14), 225 `.rs` files, ~63,410 lines

### Wave 155i — Cross-Compile Hygiene + NUCLEUS Readiness (Jul 29, 2026)
- Zero-warning cross-compile for all 4 genomeBin targets: x86_64-linux, x86_64-windows-gnu, x86_64-linux-musl, aarch64-linux-musl
- Fix unused `tracing::{info, warn}` imports on Windows (discovery.rs, shutdown.rs — gated behind `#[cfg(unix)]`)
- Fix unused_mut warning on Windows: `cfg_attr(not(unix), allow(unused_mut))` on transport.rs stream (mut needed for BTSP handshake on Unix)
- Add `--bind` as visible alias for `--host` CLI flag (forward-compatible with ecosystem CLI standardization P2)
- NUCLEUS readiness verified: Neural API announce, capability manifest, biomeOS integration surface all clean
- Tests: 1,900, 225 `.rs` files, ~62,665 lines

### Wave 155d — Dep Hygiene + Test Consolidation (Jul 28, 2026)
- `cargo update`: all workspace deps to latest compatible patches (zeroize 1.9, zerocopy 0.8.55, hyper 1.11, axum 0.7.9)
- `cargo deny`: CLEAN — no advisories, bans, or license violations
- Consolidate BTSP origin identity tests → `method_gate_tests.rs` trimmed 803→799 lines (under 800L limit)
- Tests: 1,900, 225 `.rs` files, ~62,665 lines

### Wave 155b — Cross-Gate Provenance Chain (Jul 27, 2026)
- Wire federate → sweetGrass provenance push: `notify_provenance()` now called after successful federation
- Build `ProvenanceChain` from imported vertices with `VertexRef` entries for each federated vertex
- Expose `provenance_notifier()` getter on `RhizoCrypt` — notifier now accessible from RPC layer
- Enrich dehydration with gateway-tier witnesses: `collect_gateway_witnesses()` scans for `source_gate` metadata
- New `notify_dehydration_enriched()` on `ProvenanceNotifier` — appends `tier: "gateway"` witnesses to wire summary
- `WireWitnessRef` entries with `kind: "federation"`, `context: "federated:<gate>"` for cross-gate content
- 8 new tests (provenance chain building, gateway witnesses, enriched dehydration, notifier accessibility)
- Tests: 1,901 (+8), 225 `.rs` files, ~62,665 lines

### Wave 155b — BTSP-DAG Bridge + Federate Hardening (Jul 27, 2026)
- Bridge BTSP transport auth into DAG authorization: new `ConnectionOrigin::BtspAuthenticated`
- BTSP-authenticated callers auto-granted all method scopes (family membership = DAG access)
- `CallerContext::btsp_authenticated()` constructor; all post-handshake paths propagate identity
- Mesh poller now signs trust event vertices via `SigningClient` when available
- Federate hardening: `verify_signatures` flag for vertex signature verification on import
- Cross-repo provenance: `source_gate` metadata stamped on federated vertices
- `FederateResponse.rejected` field for invalid-signature vertex count
- 10 new tests (BTSP bridge, federate source_gate, verify_signatures, rejected field)
- Tests: 1,893 (+10), 225 `.rs` files, ~62,282 lines

### Wave 151b — BTSP Client-Side Handshake (Jul 26, 2026)
- Implement BTSP `ClientHello` 4-step handshake for outbound bearDog UDS connections
- New `btsp_client` module: `perform_client_handshake()`, `BtspClientSession`, `BtspClientError`
- New `BtspUnixAdapter`: NDJSON JSON-RPC over BTSP-authenticated UDS connections
- `AdapterFactory::from_transport()` auto-selects BTSP adapter when `BEARDOG_UDS_REQUIRE_BTSP=1`
- Strict-mode detection: `btsp_strict_mode_expected()` checks `BEARDOG_UDS_REQUIRE_BTSP` / `BTSP_STRICT_MODE`
- Family seed resolution: `RHIZOCRYPT_FAMILY_SEED` → `FAMILY_SEED` → `BEARDOG_FAMILY_SEED`
- Fix BTSP in `send_jsonrpc_request` to fail-closed (error, not warn+proceed)
- Add `hmac`, `sha2`, `getrandom` to `rhizo-crypt-core` dependencies
- 6 new tests (handshake wire types, HMAC, strict-mode env, adapter lifecycle)
- Tests: 1,886 (+8), 225 `.rs` files, ~61,967 lines

### Wave 149b — Deprecation Purge + Dead Code Removal + Architecture Splits (Jul 18, 2026)
- Fix RUSTSEC-2026-0204: update crossbeam-epoch 0.9.18→0.9.20 (dev-only)
- Delete deprecated API surface: `with_endpoint`, `AdapterFactory::create`, `SongbirdClient`/`SongbirdConfig` aliases, `READ_TIMEOUT`/`WRITE_TIMEOUT`
- Delete unused `CircuitBreaker`/`RetryPolicy` (dead code since introduction)
- Split `uds.rs` (623L) → `uds/` module (mod.rs 229L + connection.rs 361L + symlinks.rs 53L)
- Split `lib.rs` (622L) → 7 modules (lib.rs 126L + startup.rs 290L + discovery.rs + client.rs + uds.rs + config.rs + shutdown.rs)
- Migrate deprecated constructor tests to `discover()` pattern
- Coverage: 93.83%

### Wave 143b — SessionTreeHash L5 Full Wire + Transport Cleanup (Jul 16, 2026)
- Wire `SessionTreeHash` through full RPC stack (tarpc + JSON-RPC + DashMap cache)
- Register `dag.session.tree_hash` in METHOD_CATALOG, MCP tools, method gate
- Delete deprecated `TransportHint` + `preferred_transport` (dead code removal)
- Deprecate `AdapterFactory::create(&str)` and `with_endpoint(&str)` on 5 capability clients
- Add 3 new tests (RPC handler, client transport, method classification)
- Coverage: 93.86% (+0.16%)

#### Wave 142b-2: Integration Trait Wiring + Legacy Deprecation (Jul 16, 2026)

- **Integration trait wiring (P0 architectural debt)**: `SigningClient` now implements `SigningProvider` (6 methods), `StorageClient` implements `PayloadStorageProvider` (3 methods), `PermanentStorageClient` implements `PermanentStorageProvider` (5 methods). All delegate to existing adapter-based methods. Enables `dyn` dispatch and mock injection for production paths.
- **Dead constant deprecation**: `READ_TIMEOUT` and `WRITE_TIMEOUT` in `ipc.rs` marked `#[deprecated]` — unused by any adapter; will be removed in 0.14.18.
- **`TransportHint` deprecation**: Legacy `TransportHint` enum and `preferred_transport()` function deprecated in favor of `TransportEndpoint` + `AdapterFactory::from_transport()`.
- **Visibility narrowing**: Vendor HTTP wire types (`beardog_http.rs`, `nestgate_http.rs`, `toadstool_http.rs`, `loamspine_rpc.rs`) narrowed from `pub` to `pub(crate)` — all are internal DTOs, not part of the public API.

#### Wave 142b: Transport Phase 2 + SessionTreeHash + Clone Optimization (Jul 16, 2026)

- **`AdapterFactory::from_transport(TransportEndpoint)`**: New structured dispatch method eliminates the `Display` → re-parse round-trip in capability clients. All 5 discovery-based clients (signing, permanent, storage, compute, provenance) now create adapters directly from `TransportEndpoint` instead of string intermediaries.
- **`SessionTreeHash` newtype (CAC primitive)**: Content-addressable cache key wrapping `MerkleRoot` for entire session DAG state. `RhizoCrypt::session_tree_hash()` computes the fingerprint. Enables duplicate detection and cache keying without full vertex comparison.
- **Clone optimization**: `service_branch_ops.rs` destructures `MergeRequest` to iterate metadata by value, eliminating unnecessary `String` clones on the merge hot path.
- **Test count 1,911 → 1,919 (+8)**: 4 adapter `from_transport` tests + 4 `SessionTreeHash` tests.

#### Wave 141b: Architecture Split + Magic Numbers + Branch/Vertex Coverage (Jul 15, 2026)

- **method_gate.rs split (790L → 468L + 334L)**: Extracted `CapabilityVerifier`, `TokenVerifier` trait, `PresenceVerifier`, `NoopVerifier`, and supporting types/functions into `method_gate_verifier.rs`. Public API unchanged via `pub use verifier::*`.
- **Magic numbers → named constants**: 5 production magic numbers replaced with `constants::*` — `DEFAULT_PROVENANCE_CACHE_TTL_SECS` (300), `PROMETHEUS_BUFFER_CAPACITY` (4096), `DEFAULT_RATE_LIMIT_DEV_{READ,WRITE,EXPENSIVE}_RPS` (10k/1k/100). `DEFAULT_EVENT_BUFFER_SIZE` already existed (reused).
- **permanent.rs inline test extraction (650L → 260L)**: 22 tests + 5 test-only DTOs moved to `permanent_tests.rs`.
- **provenance/client.rs inline test extraction (589L → 268L)**: 17 tests moved to `client_tests.rs`.
- **Branch/vertex core-layer tests (+17)**: New `rhizocrypt_tests_branch_vertex.rs` with 11 branch_ops tests (branch, diff, merge, federate paths) and 6 vertex_ops tests (query filters, limit, merkle root/proof).
- **Test count 1,894 → 1,911 (+17)**. Zero files over 800L. Zero clippy warnings.

#### Wave 133e-b: Vendor Decoupling + Transport Split + Niche Coverage (Jul 7, 2026)

- **Songbird → DiscoveryClient decoupling**: `SongbirdClient` → `DiscoveryClient`, `SongbirdConfig` → `DiscoveryConfig`, `SongbirdRpc` → `DiscoveryRpc`, `MockSongbirdServer` → `MockDiscoveryServer`. Deprecated type aliases added for backward compat. Module docs updated to capability-neutral language. `songbird_rpc`/`songbird_types` re-exported as `discovery_rpc`/`discovery_types` via `#[path]`.
- **Vendor HTTP client type renames**: `BearDogHttpClient` → `SigningHttpClient`, `ToadStoolHttpClient` → `ComputeHttpClient`, `NestGateHttpClient` → `StorageHttpClient`, `LoamSpineHttpClient` → `PermanentHttpClient`, `LoamSpineRpc` → `PermanentStorageRpc`. All error types renamed accordingly.
- **`transport_tests.rs` split (823L → 6 submodules)**: Socket paths, platform hints, family/BTSP, endpoint, connect/liveness, error display — each in a focused file under `transport_tests/`.
- **Niche derived coverage (+25 tests)**: `normalize_method`, `cost_tier`, `health_liveness`, `health_readiness`, `identity_get`, `announce_payload`, `mcp_tools`, `capability_list`, `method_locality_counts`, `SEMANTIC_MAPPINGS`, `CONSUMED_CAPABILITIES`, `DEPENDENCIES`.
- **Test count 1,869 → 1,894 (+25)**. Zero files over 800L. Zero clippy warnings.

#### Wave 128c: Fail-Closed Auth + Mesh Hardening + Constants Split (Jun 28, 2026)

- **CapabilityVerifier fail-closed in Enforced mode**: `fail_open` parameter wired from `EnforcementMode`. In Enforced mode, tokens are treated as unverified when no `crypto:signing` provider exists — previously fell back to `PresenceVerifier` granting wildcard `*` scope. Permissive mode retains backward-compatible fallback.
- **Mesh listener error escalation**: Transport errors in `poll_events` tracked via `AtomicU32`. First 3 failures log at `debug`, then escalate to `warn` ("signing provider may be unavailable"). Counter resets on successful poll.
- **Dehydration fallback visibility**: "No signing provider" skip upgraded from `debug` to `warn`. Local-only commit reference message clarifies data will not reach the ledger.
- **Adapter-agnostic docs**: All "bearDog" references in `mesh/types.rs` and `mesh/listener.rs` replaced with "signing provider" / "crypto:signing provider". Discovery config warning leads with `DISCOVERY_ENDPOINT`.
- **`constants.rs` split**: 662-line monolith → `constants/` module with 5 submodules (network, ipc, methods, mesh, crypto). Flat re-exports preserve `crate::constants::NAME` API.

#### Wave 128: Coverage Expansion + CI Gate + Clippy 1.94 Fixes (Jun 28, 2026)

- **Coverage expansion (1,825 → 1,866, +41)**: `method_gate.rs` (+10 tests: mock signing provider TCP server, verify_with_provider success/transport-error/invalid-response/discovery-failed/cache-TTL, sync verify, CallerContext async verify, end-to-end gate). `uds.rs` (+12 tests: capability symlink lifecycle, BTSP production mode, length-prefixed handshake, EOF edges). `lib.rs` service (+19 tests: bind addr, TCP conflict, discovery register, graceful shutdown, run_client ops).
- **CI coverage gate**: Wired `cargo-llvm-cov --fail-under-lines 90` into `.github/workflows/ci.yml`.
- **Clippy 1.94 compliance**: `byte_str`, `items_after_statements`, `expect_used`, `redundant_clone`, `err_expect`, `cast_possible_wrap`.
- **Adapter-agnostic**: Last `SongbirdConfig::with_address()` reference in `connection.rs` error message replaced with generic wording.

#### Wave 120: Adapter-Agnostic Messaging + Coverage Expansion + Env Tuning (Jun 20, 2026)

- **Adapter-agnostic runtime messaging**: All hardcoded "Songbird" error/log strings replaced with "discovery service/mesh" across client.rs, connection.rs, discovery.rs, transport.rs. ToadStool runtime messages replaced with "compute provider" / "BYOB compute server". Primal adapter names remain in type names and doc comments (correct for adapter modules), but runtime-facing strings are now capability-based.
- **Coverage expansion (1,748 → 1,825 tests, +77)**: method_gate.rs (+27 tests covering all parse_verify_ionic error branches, scope extraction, expires_in_from_claims, CapabilityVerifier sync path, EnforcementMode::from_env), transport.rs (+30 tests for try_parse_address, Display, serde roundtrip, connect_transport UDS/MeshRelay, socket_is_alive, JsonRpcTransportError), neural_api.rs (+6 tests for pid=None, NoResult, send failures), safe_env (+3 tests for get_duration_secs).
- **Env-configurable operational tuning**: New `SafeEnv::get_duration_secs` helper. 4 new env vars: `RHIZOCRYPT_MESH_POLL_INTERVAL_SECS` (30s), `RHIZOCRYPT_HEARTBEAT_INTERVAL_SECS` (45s), `RHIZOCRYPT_CB_FAILURE_THRESHOLD` (5), `RHIZOCRYPT_CB_COOLDOWN_SECS` (30s).
- **Test isolation**: 3 `temp_env` tests in discovery/manifest.rs converted from `#[tokio::test]` to `#[test]` — eliminates env-var race under parallel execution.
- **TransportStream** now derives `Debug`. Module-level docs added to `histogram.rs`, `prometheus.rs`.

#### Wave 119: Connect-Probe Liveness + Capability Symlinks (Jun 19, 2026)

- **Connect-probe liveness**: New `transport::socket_is_alive()` replaces `Path::exists` for UDS detection — distinguishes live listeners from stale socket files (ecosystem standard v1.1.5). Wired into neural_api discovery.
- **Capability domain symlinks**: UDS server creates `dag.sock` symlink → `rhizocrypt.sock` on bind, removes on cleanup (ecosystem standard v1.3.0 capability-domain discovery).
- **Adapter-agnostic service errors**: "songbird connect/register/heartbeat" → "discovery adapter connect/register/heartbeat" in service lib.rs.
- **Flaky test fix**: `rpc_integration.rs` retry loops changed from `yield_now()` to `sleep(10ms)` with 100 attempts (up from 50).

#### Wave 118: Deep Debt — Zero-Copy Audit + Coverage + Dep Evolution (Jun 19, 2026)

- **Zero-copy audit**: 7 unnecessary `.clone()` calls eliminated (5 in method_gate.rs, 1 in songbird/client.rs, 1 in mesh/listener.rs via new `to_event_type(&self)`).
- **Coverage expansion (1,689 → 1,748)**: mesh handler 100% coverage (+15 tests), neural_api coverage (+16 tests), songbird coverage tests (+6).
- **Dependency evolution**: tokio, bytes, blake3, rand, hyper, clap, tempfile, serde_json, h2 bumped to latest stable.
- **CapabilityVerifier**: Evolved from PresenceVerifier to full capability-discovered verifier with DiscoveryRegistry, signing provider cache, and PresenceVerifier fallback.
- **Test file refactoring**: `uds_tests.rs` split into 5 domain-focused test modules.

#### Wave 117: Doc Links + Test Coverage + Mesh Handler (Jun 19, 2026)

- **Broken intra-doc links fixed**: `mesh/mod.rs` and `mesh/listener.rs` doc links corrected.
- **Reason strings**: Added to all `#[allow(dead_code)]` and `#[allow(clippy::too_many_lines)]` attributes.
- **Mesh handler 100% coverage**: 15 new tests in `handler_tests_mesh.rs`.
- **Neural API testability**: Refactored for injectable predicates, 13 new tests.
- **License completion**: `LICENSE-ORC` and `LICENSE-CC-BY-SA` files created for scyBorg triple-copyleft.

#### Wave 116: Genetics-Layer Mito-Beacon + SSOT Completion (Jun 16, 2026)

- **Mito-beacon signal acceptance (genetics-layer wiring)**: Evolved `riboCipher` prefix handling from exact `[0xEC, 0x01]` match to full mito-beacon signal family. Now accepts any 2-byte prefix starting with `0xEC` (mito-beacon) or `0xED` (mito-beacon extended). Signal constants (`MITO_BEACON_SIGNAL`, `MITO_BEACON_EXTENDED`, `NUCLEAR_LINEAGE_SIGNAL`, `is_genetics_signal()`) centralized in `constants.rs` for ecosystem SSOT. `0xEE` (nuclear lineage) recognized but not yet acted on (Wave 115+ evolution). Addresses Wave 114 "BTSP reject" status — rhizoCrypt now accepts mito-beacon signals per the eukaryotic genetics model.
- **JSONRPC_VERSION SSOT completed**: Wired `constants::JSONRPC_VERSION` into all remaining 9 production hardcoding sites: `types.rs` (success/error response construction), `mod.rs` (protocol validation), `phase3.rs` (3 BTSP negotiate responses), `registry.rs` (discovery resolve), `loamspine_http/mod.rs` + `wire_types.rs` (HTTP adapter), `unix_socket.rs` (UDS adapter), and `neural_api.rs` (primal announce). Only exception: inline fallback error JSON in `newline.rs` (panic-path, intentionally self-contained).
- **Health method SSOT**: Added `HEALTH_CHECK`, `HEALTH_LIVENESS`, `HEALTH_READINESS`, `HEALTH_METRICS`, and `HEALTH_METHOD_PREFIX` constants. Wired into handler dispatch (`handler/mod.rs`, `handler/tools.rs`), method gating (`method_gate.rs::PUBLIC_METHOD_PREFIXES`), unauthenticated allowlist (`newline.rs::UNAUTHENTICATED_METHODS`), and health probe (`unix_socket.rs::is_healthy`).
- **Test terminology evolved**: Renamed `test_ribocipher_*` test functions and comments to `test_mito_beacon_*` across `uds_tests.rs` to match production naming. Added 2 new tests: `test_mito_beacon_extended_signal_accepted` (`0xED`) and `test_mito_beacon_subtype_02_accepted` (`0xEC, 0x02`).

## [0.14.16] - 2026-06-15

### Changed

#### Wave 115: Dead Code Removal + SSOT Sweep + Typed Slice Errors + DRY Provenance (Jun 15, 2026)

- **Dead `MeshEventListener::spawn_poller` removed**: ~30 lines of duplicate polling logic eliminated. `RhizoCrypt::spawn_mesh_poller()` is the sole poll driver. Dead `ListenerState::Polling` variant also removed.
- **JSON-RPC wire constants centralized**: Added `JSONRPC_VERSION`, `PROVENANCE_RECORD_SESSION_METHOD`, `PROVENANCE_RECORD_DEHYDRATION_METHOD`, `PROVENANCE_RECORD_PROVENANCE_METHOD`, `MESH_TRUST_DOMAIN`, `MESH_TRUST_SESSION_NAME`, `METRICS_PATH`, and `DEFAULT_RATE_LIMIT_{READ,WRITE,EXPENSIVE}_RPS` to `constants.rs`. Wired into provenance client, mesh listener, rate limiter, config, and discovery registry (HTTP path now uses `JSON_RPC_PATH`).
- **`SliceNotFound` / `SliceAlreadyResolved` accept `SliceId`**: Error variants changed from `String` to `SliceId` (which is `Copy`), eliminating `.to_string()` allocation on every slice lookup error. Clippy-driven `ok_or_else` → `ok_or` simplification applied.
- **Provenance notifier DRYed**: Triplicated `match Self::send_jsonrpc(...)` blocks (session/dehydration/provenance) collapsed into a single `log_notify_result()` helper.
- **`#[inline]` on hot cross-crate accessors**: Added to `uptime_secs()`, `session_for_vertex()`, `session_count()`, `total_vertex_count()`, `is_running()`.

## [0.14.15] - 2026-06-14

### Changed

#### Wave 114: Arc-Wrap DagBackend + BTSP Test Extraction + SSOT Hardcoding Sweep (Jun 14, 2026)

- **`DagBackend` Arc-wrapped**: `dag_store()` and `payload_store()` now return `Arc<DagBackend>` and `Arc<InMemoryPayloadStore>` respectively instead of cloning the full enum on every vertex operation. Reduces per-operation overhead from 3-4 atomic increments to 1 (single Arc clone). All callers work unchanged via auto-deref.
- **BTSP server tests extracted**: Moved 333 lines of handshake tests from inline `mod tests` in `btsp/server.rs` to `btsp/server_tests.rs` via `#[path]` reference. Production code is now 317 lines (down from 650).
- **SSOT hardcoding sweep**: `RpcConfig::from_env_reader` now reads env vars via `SafeEnv::RHIZOCRYPT_RPC_HOST` / `RHIZOCRYPT_RPC_PORT` / `RHIZOCRYPT_RPC_ENABLED` constants instead of raw string literals. `EnforcementMode::from_env` uses `SafeEnv::RHIZOCRYPT_AUTH_MODE`. Added `RHIZOCRYPT_RPC_ENABLED` and `RHIZOCRYPT_AUTH_MODE` to `SafeEnv`. Default redb filename (`"rhizocrypt.redb"`) and manifest filename (`"rhizocrypt.json"`) centralized as `constants::DEFAULT_REDB_FILENAME` and `constants::DEFAULT_MANIFEST_FILENAME`.

## [0.14.14] - 2026-06-14

### Changed

#### Wave 113: loamspine_http Module Extraction (Jun 14, 2026)

- **`loamspine_http.rs` split into directory module**: Extracted 198 lines of wire types — JSON-RPC 2.0 protocol types (`JsonRpcRequest`, `JsonRpcResponse`, `JsonRpcError`), method negotiation state (`MethodSupport`, `NegotiableError`), and LoamSpine-specific DTOs (`CommitSessionRequest`, `CheckoutSliceResponse`, etc.) — into `loamspine_http/wire_types.rs`. Client logic remains in `loamspine_http/mod.rs` at 477 lines (down from 669). Existing test paths adjusted for the directory layout.

## [0.14.13] - 2026-06-14

### Changed

#### Wave 112: Dead Async Removal + Typed Transport Propagation + Dep Hygiene (Jun 14, 2026)

- **3 `unused_async` suppressions eliminated**: `dispatch_liveness` (now returns `Value` directly, no future), `impl_get_frontier`, `impl_get_genesis` (now sync `fn`). Zero `#[allow(clippy::unused_async)]` remaining in production code.
- **`send_jsonrpc` wrappers return typed errors**: Both `MeshEventListener::send_jsonrpc` and `ProvenanceNotifier::send_jsonrpc` now return `Result<String, JsonRpcTransportError>` instead of `Result<String, String>`, eliminating `.map_err(|e| e.to_string())` indirection. Callers use `Display` via tracing `%e` — no API change needed.
- **`tempfile` feature-gated under `redb`**: `tempfile` dependency in `rhizocrypt-service` is now `optional = true` and pulled only when the `redb` feature is active (default). `--no-default-features` builds shed the dependency entirely.

## [0.14.12] - 2026-06-14

### Changed

#### Wave 111: Magic Numbers → Constants + Typed Doctor Error (Jun 14, 2026)

- **Magic numbers centralized into `constants.rs`**: Moved 9 scattered literals into named SSOT constants — `READINESS_NOTIFY_DELAY` (50ms server bind notification), `MESH_AUTH_EVENTS_POLL_METHOD` (cross-gate trust poll RPC method), and 6 announce payload hints (`ANNOUNCE_COST_DAG/INTEGRITY/MERKLE`, `ANNOUNCE_LATENCY_DAG/INTEGRITY/MERKLE_MS`). All prior call sites updated to use the constants.
- **`DoctorCheckError` typed enum**: Replaced `Result<(), String>` in `check_discovery_connectivity` with a structured `DoctorCheckError` enum with `InvalidAddress` and `Unreachable` variants. Implements `Display`, `Debug`, and `Error` with `#[source]` chaining via `thiserror`. Eliminates the last high-priority untyped error chain identified in the deep debt audit.
- **Capability method SSOT**: Hardcoded `"auth.events.poll"` string literal in `MeshEventListener::poll_events()` replaced with `constants::MESH_AUTH_EVENTS_POLL_METHOD`, removing cross-primal method name coupling from production code.

## [0.14.11] - 2026-06-14

### Changed

#### Wave 110: DRY JSON-RPC Transport + Typed Error (Jun 14, 2026)

- **`send_jsonrpc_request` shared helper**: Extracted the duplicate `send_jsonrpc` implementations from `provenance/client.rs` and `mesh/listener.rs` into a single `transport::send_jsonrpc_request()` free function with configurable timeouts. Both callers now delegate to it, eliminating ~60 lines of duplicated transport code.
- **`JsonRpcTransportError` typed enum**: The shared helper returns a structured error with 6 variants (`ConnectTimeout`, `ConnectFailed`, `Serialize`, `Write`, `ResponseTimeout`, `Read`) instead of `Result<_, String>`. Implements `Display`, `Debug`, and `Error` with proper `source()` chaining. Callers convert to `String` at their own boundary for now.

## [0.14.10] - 2026-06-14

### Added

#### Wave 109: riboCipher Prefix Acceptance (Jun 14, 2026)

- **riboCipher `[0xEC, 0x01]` prefix accepted on UDS**: cellMembrane health probes may prepend a 2-byte riboCipher signal before JSON-RPC. The UDS connection handler (`handle_uds_connection`) now reads the first 2 bytes from every connection: if they match `[0xEC, 0x01]` they are silently consumed; otherwise they are chained back into the stream for normal protocol detection (BTSP or plaintext JSON-RPC). Works in both dev mode and BTSP-enforced mode.
- **`detect_btsp_or_jsonrpc` extracted**: The JSON-line BTSP vs. plain JSON-RPC detection logic was extracted from `handle_uds_connection` into a dedicated helper, bringing the main handler under the 100-line clippy limit.
- **3 new integration tests**: `test_ribocipher_prefix_jsonrpc_over_uds` (dev mode), `test_ribocipher_prefix_btsp_uds_plain_jsonrpc` (BTSP mode), `test_no_ribocipher_prefix_still_works` (regression guard).

## [0.14.9] - 2026-06-11

### Changed

#### Wave 108: Typed Discovery Errors (Jun 11, 2026)

- **`DiscoveryQueryError` typed enum**: Replaced `Result<_, String>` in `query_discovery_source` with a structured `DiscoveryQueryError` enum. Seven `format!`/`to_string()` error sites now use typed variants (`SerializeRequest`, `ConnectTimeout`, `ConnectFailed`, `WriteFailed`, `ReadTimeout`, `ReadFailed`, `ParseResponse`). Implements `Display`, `Debug`, and `Error` with proper `source()` chaining. Converts to `String` only at the `DiscoveryStatus::Failed` boundary.

## [0.14.8] - 2026-06-11

### Changed

#### Wave 107: HEALTH-RC-01 — Health Contract Compliance (Jun 11, 2026)

- **`health_liveness()` enriched (HEALTH-01 contract)**: Liveness probe now returns `{status, primal, version, uptime_s}` per the ecosystem-wide health contract. Previously returned only `{"status":"alive"}`. All three aliases (`health.liveness`, `ping`, `health`) now route through `dispatch_liveness` which reads uptime from the shared `RhizoCryptRpcServer` start time.
- **`RhizoCryptRpcServer::start_time()` accessor**: New `const fn` exposing the server's start instant for uptime calculation outside the tarpc trait impl.
- **Health tests tightened**: Handler tests for `ping` and `health` aliases now validate the full HEALTH-01 schema (`status`, `primal`, `version`, `uptime_s`). Property test updated to check structural fields.

## [0.14.7] - 2026-06-10

### Changed

#### Wave 105: Socket/Manifest SSOT + ENV_PREFIX + Visibility (Jun 10, 2026)

- **`manifest_dir()` now delegates to `socket_dir()`**: Manifest discovery uses the same 3-tier fallback chain as socket binding (XDG → `/run/biomeos` → `temp_dir/biomeos`). Previously, `manifest_dir()` only checked `XDG_RUNTIME_DIR` and returned `None` without it — causing `publish_manifest()` to fail even when the service had a working UDS.
- **`default_socket_path()` simplified**: Removed duplicate fallback logic that re-implemented `family_scoped_socket_path()`; now delegates directly. Only falls back to `temp_dir` on platforms where `socket_dir()` returns `None`.
- **`niche::ENV_PREFIX` constant**: Added `"RHIZOCRYPT"` as a centralized constant. All production callers of `btsp_env_guard`, `read_family_id`, `read_family_seed`, and `family_scoped_socket_path` now use `niche::ENV_PREFIX` instead of hardcoded string literals.
- **Songbird service ID uses `PRIMAL_ID`**: Registration service ID prefix changed from hardcoded `"rhizocrypt-"` to `format!("{}-...", niche::PRIMAL_ID)`.
- **`cleanup_socket_at` visibility tightened**: Changed from `pub` to `pub(crate)` — only used within `rhizo-crypt-rpc`.
- **Module doc updates**: `manifest.rs` doc comments updated to reflect the fallback-tier discovery flow instead of XDG-only.

## [0.14.6] - 2026-06-09

### Changed

#### Wave 104: Discovery Fix + Module Extraction + Live Clients (Jun 9, 2026)

- **Discovery registration now connects first**: `register_with_discovery` calls `client.connect()` before `register()`, checks `result.success`, and propagates rejection as `ServiceError::Discovery`. Previously, registration was silently dead (never connected, `register()` would fail immediately).
- **`live-clients` feature enabled by default**: `rhizocrypt-service` now enables `live-clients` on `rhizo-crypt-core`, activating real tarpc transport for Songbird mesh registration, heartbeat, and capability discovery in production builds.
- **`rhizocrypt/mod.rs` extraction**: Vertex CRUD, query, and Merkle operations (append, get, get_all, query, compute_merkle_root, generate_merkle_proof) extracted to `vertex_ops.rs`. Core module reduced from 671 → 523 production lines.
- **Tarpc dispatch clone reduction**: Removed redundant `method_owned.clone()` in `TarpcAdapter::call` — method string was being cloned once for the RPC call and again unnecessarily; now consumed by `client.call()` directly.

## [0.14.5] - 2026-06-08

### Changed

#### Wave 103: Server Lifecycle + Discovery Bootstrap + SSOT (Jun 8, 2026)

- **Discovery bootstrap now parses `TransportEndpoint`**: `lib.rs` service startup uses `TransportEndpoint::try_parse_address` instead of `SocketAddr`-only parsing for the discovery source, enabling UDS-based discovery.
- **Shared `RhizoCryptRpcServer` per transport**: JSON-RPC (HTTP + newline), UDS, and tarpc servers now create a single `RhizoCryptRpcServer` at startup and share it across all connections. Previously, a new server was constructed per request/connection, resetting `start_time` on each — `health.check` and `health.metrics` now report correct uptime.
- **`handle_request` takes `&RhizoCryptRpcServer`**: Handler dispatch no longer requires `Arc<RhizoCrypt>` — receives a shared server reference. Eliminates per-request `Arc::clone` + `Instant::now()` overhead.
- **`RhizoCryptRpcServer::primal()` accessor**: New public method to access the underlying `RhizoCrypt` instance without field access.
- **SSOT string cleanup**: Hardcoded `"rhizocrypt"` literals in `lib.rs` (manifest + unpublish), `uds.rs` (socket path) replaced with `niche::PRIMAL_ID`. Hardcoded `"ecoPrimal"` default in `neural_api.rs` replaced with `constants::DEFAULT_FAMILY_ID`.
- **New constant `DEFAULT_FAMILY_ID`**: Centralizes the fallback family identifier for neural API socket discovery.

## [0.14.4] - 2026-06-08

### Changed

#### Wave 102: Deep Debt — Transport Pervasion + Service Extraction (Jun 8, 2026)

- **`ServiceEndpoint.addr` → `ServiceEndpoint.endpoint`**: Evolved from `SocketAddr` to `TransportEndpoint` across discovery, integration, and all capability clients. Every outbound client now resolves addresses via transport abstraction.
- **`DiscoveryRegistry::discovery_source`**: Evolved from `SocketAddr` to `TransportEndpoint`. Discovery adapter queries now use `connect_transport()` with conditional `TCP_NODELAY`.
- **`ComputeProviderClient`**: Probe connection evolved from raw `TcpStream::connect` to `connect_transport()`. Endpoint stored as `TransportEndpoint`.
- **`AdapterFactory`**: Supports `tcp://` protocol scheme (maps to tarpc adapter like `tarpc://`).
- **`TransportEndpoint`**: Added `From<SocketAddr>`, `uds()`, `parse_address()`, `try_parse_address()` helpers. Backward-compatible with existing `SocketAddr` callers.
- **`service.rs` extraction**: Split from 686L to 589L by extracting vertex/event ops (154L) and branch/federate ops (89L) into `service_vertex_ops.rs` and `service_branch_ops.rs`.
- **`doctor.rs`**: Health-check probe uses `connect_transport()` instead of raw `TcpStream`.
- **Neural API**: `/tmp` fallback path centralized as `constants::POSIX_FALLBACK_TMPDIR`.

## [0.14.3] - 2026-06-08

### Added

#### Wave 100–101: Transport Evolution — Local TransportEndpoint (Jun 8, 2026)

- **Transport injection**: `TransportEndpoint`, `TransportStream`, and `connect_transport()` implemented locally in `transport.rs` (~170 lines). Wire-compatible with ecosystem standard (sourDough, songBird, cellMembrane tagged JSON format). **No cross-primal dep** — the wire format is the contract.
- **`TRANSPORT_ENDPOINT` env var**: Parsed as JSON-encoded `TransportEndpoint` from launcher. Logged at startup. `SafeEnv::transport_endpoint()` helper added.
- **Re-exports**: `TransportEndpoint`, `TransportStream`, `connect_transport` re-exported from `rhizo-crypt-core` root.
- **Provenance notifier**: `connect()` fallback now accepts both legacy `host:port` strings and JSON `TransportEndpoint` format. Endpoint field evolved from `SocketAddr` to `TransportEndpoint`.
- **Mesh event listener**: `send_jsonrpc()` uses `connect_transport()`. `TCP_NODELAY` applied only when transport is TCP (correct per transport type).
- **Niche**: `transport` added to `DEPENDENCIES` as optional capability domain.

### Fixed

- **Removed `sourdough-core` path dep** (Wave 101): Cross-primal path dependency violated primal self-knowledge. Replaced with local wire-compatible implementation. Zero cross-primal compile deps restored.

## [0.14.2] - 2026-06-05

### Added

#### Wave 78: Mesh-Trust DAG Append + Lifecycle Wiring (Jun 5, 2026)

- **Mesh-trust session auto-provision**: `spawn_mesh_poller()` on `RhizoCrypt` creates a `SessionType::Custom { domain: "mesh-trust" }` session on the first polled trust event, then reuses it for all subsequent events.
- **DAG vertex append**: Each `MeshTrustEvent` polled from bearDog's `auth.events.poll` is converted to an `EventType` variant via `into_event_type()` and appended to the mesh-trust session as a `Vertex` via `append_vertex()`.
- **Service-layer lifecycle wiring**: `spawn_mesh_poller()` is called from the service layer after `Arc::new(primal)`, running as a background task alongside `spawn_gc_sweeper()`. Non-fatal — runs silently when no signing provider is available.
- **`config/capability_registry.toml`**: Moved from project root to `config/` for ecosystem convention consistency (biomeOS, petalTongue, sweetGrass pattern).
- Updated all doc references (`README.md`, `CONTEXT.md`, `validation-summary.md`, `constants.rs`) to reflect the new `config/` path.

## [0.14.1] - 2026-06-01

### Fixed

#### Wave 67: Provenance Trio Wire Alignment (Jun 1–2, 2026)

- **Permanent commit method names fixed**: `PermanentStorageClient` adapter calls now use ecosystem-standard dot-notation (`commit.session`, `commit.verify`, `commit.get`, `slice.checkout`, `slice.resolve`) instead of underscore-separated names. Aligns with LoamSpine's native method negotiation — trio wiring would have failed on live commit path.
- Wire constants centralized in `permanent.rs::wire` module for single-source-of-truth method naming.
- **ProvenanceNotifier connected at startup**: `connect()` was never called — all push notifications to sweetGrass were silent no-ops. Now called during `PrimalLifecycle::start()` with graceful failure (provenance trio is optional).
- **Session commit notification hooked**: `notify_session_commit()` now fires after successful dehydration commit, notifying attribution providers of finalized sessions.
- **Workspace dependency hygiene**: Hoisted `chacha20poly1305`, `clap`, `tempfile`, `proptest`, and `wiremock` from crate-local pins to `[workspace.dependencies]`. Unified `tempfile` version (was `"3"` in rpc, `"3.15"` in core/service — now `"3.15"` everywhere).
- **Discovery `resolve` wire bug fixed**: `query_discovery_source` used `format!("{capability:?}")` (Debug: `"Signing"`) instead of `capability.to_string()` (Display: `"crypto:signing"`). Songbird/biomeOS expect colon-delimited names — live peer resolution would have missed all matches.
- **Discovery source bootstrapped at startup**: Engine's `DiscoveryRegistry` now receives `set_discovery_source` when Songbird address is configured. Capability clients (signing, permanent storage, provenance) can now resolve peers at runtime instead of staying empty.
- **Eager peer population**: `register_with_discovery` now returns the connected `DiscoveryClient`. `serve_with_tcp` calls `populate_registry()` at startup to eagerly seed the engine's registry with peer endpoints — capability clients no longer wait for their first lazy query.
- **Neural API announce extracted**: `announce_to_biomeos`, `discover_neural_api_socket`, and `send_jsonrpc_uds` moved from `lib.rs` (712→589 lines) into `neural_api.rs` (141 lines). All production files remain under 700 lines.
- **Handler tests refactored (1419→722 lines)**: Extracted gates/auth (194L), composition (213L), provenance aliases (153L), and partial dehydrate (133L) into focused test modules. Zero files over 800 lines remain.
- **Version reconciliation**: Aligned `0.14.0` → `0.14.1` across README, CONTEXT, DEPLOYMENT_CHECKLIST, ENV_VARS, Dockerfile, k8s, capability_registry, deploy graph, specs index, and service README. Archived `CONTENT_INDEX_EXPERIMENT.md` (unimplemented draft → `specs/archive/`).

#### Wave 69: Discovery Fallback Hardening + Test Coverage (Jun 2, 2026)

- **Lazy discovery fallback tests**: Added `test_lazy_fallback_after_eager_population_failure` — verifies that when eager `populate_registry()` fails, the lazy `query_discovery_source` path resolves peers on first capability query. Also: `test_standalone_mode_no_source_no_population`, `test_lazy_source_unreachable_returns_failed`.
- **Dehydrate edge cases**: `test_partial_dehydrate_missing_session_id`, `test_partial_dehydrate_nonexistent_session`, `test_partial_dehydrate_idempotent`.
- **Readiness gate coverage**: `test_readiness_gate_allows_health_prefix_when_not_running` (all `health.*`), `test_readiness_gate_allows_exact_public_methods_when_not_running` (`primal.capabilities`, `capabilities.list`, `identity.get`, `tools.list`).
- **sled→redb audit**: Confirmed zero sled references in active code/deps. redb 2.6.3 is the sole persistent backend. `DagStore` trait + `DagBackend` enum provide clean migration abstraction for downstream primals.
- **Wave 68 FRAGO acked**: `wave68-dependency-evolution-coordination` — rhizoCrypt has no action (sled fully removed since s20, redb is default). southGate owns Songbird+BearDog sled→redb migration.
- **Stadial gate**: 1,663 tests, 0 clippy warnings, 180 `.rs` files, max 686L production file, zero `unsafe` blocks.

#### Wave 76: Cross-Gate Mesh Event Types (Jun 3, 2026)

- **Cross-gate DAG event types**: Added 5 new `EventType` variants in the `mesh` domain for recording trust establishment and mesh lifecycle across gate boundaries:
  - `TrustIssuerRegistered` — Ed25519 issuer registered in gate's trusted issuer registry (aligns with bearDog w135 `TrustedIssuerRegistry`).
  - `KeyExchangeCompleted` — cross-gate Ed25519 key exchange completed with method specification.
  - `FamilyEnrollment` — primal family enrolled in mesh through a gate.
  - `MeshJoin` — gate joined mesh network.
  - `MeshLeave` — gate left mesh network (with `MeshLeaveReason`: `Graceful`, `Disconnected`, `Evicted`, `TrustRevoked`).
- **Event tests extracted**: Moved 390 lines of event tests from `event.rs` (was 922L) to `event_tests.rs`. Production file now 539 lines.
- **`MeshLeaveReason` re-exported** from `rhizo-crypt-core` lib root for consumer access.
- **EVENT_TYPE_REFERENCE.md updated**: Variant count 27→32, 8 domains (added mesh), domain mapping table updated, wire format examples for all new types.
- **Wave 76 FRAGO acked**: `wave76-parity-sprint-provenance` — schemas defined and serialization tested. Not yet wired to bearDog.
- **Stadial gate**: 1,670 tests, 0 clippy warnings, 181 `.rs` files, max 698L production file (rpc_integration.rs), zero `unsafe` blocks.

#### Wave 77e: MeshEventListener Polling — RC-POLL-01 Complete (Jun 4, 2026)

- **Polling wired**: `MeshEventListener::poll_events()` sends `auth.events.poll` JSON-RPC to bearDog with incremental `since_timestamp`, deserializes `MeshTrustEvent` entries from response, records each via `record_event()`. Newline-delimited TCP transport (same as `ProvenanceNotifier`).
- **Background poller**: `spawn_poller()` runs a `tokio::spawn` task polling every 30s (`MESH_POLL_INTERVAL`). Non-fatal — poll failures logged and retried. Tracks `ListenerState::Polling`.
- **Constants added**: `MESH_POLL_INTERVAL` (30s), `MESH_CONNECTION_TIMEOUT` (5s), `MESH_RESPONSE_TIMEOUT` (10s).
- **bearDog ACK received**: FRAGO `wave76c-beardog-auth-events-subscribe` answered — bearDog Wave 139 delivered Option C (`auth.events.poll`) with `AuthEventBus`, wire format matching our DTOs exactly. `TrustIssuerRegistered` and `KeyExchangeCompleted` actively emitted.
- **RC-POLL-01 resolved**: Provenance chain now completable: bearDog → rhizoCrypt → loamSpine → sweetGrass.
- **Stadial gate**: 1,683 tests, 0 clippy warnings (including `--tests`), 186 `.rs` files, zero `unsafe` blocks.

#### Wave 77d: Lifecycle Extraction + mesh.events.record Handler + Niche Wiring (Jun 4, 2026)

- **Lifecycle extracted**: `PrimalLifecycle` + `PrimalHealth` impls moved from `rhizocrypt/mod.rs` (701→579 lines) to `rhizocrypt/lifecycle.rs` (137 lines). Production code well under 700L limit.
- **`mesh.events.record` handler**: New JSON-RPC method wired end-to-end — handler dispatches to `MeshEventListener::record_event()`, returns mapped `EventType` name and event count. Protected by method gate (requires auth token).
- **Niche catalog updated**: `mesh.events.record` added to `METHOD_CATALOG` (37 methods, 7 domains). `mesh` domain added to `DOMAIN_DESCRIPTIONS`. `crypto.trust_events` added to `CONSUMED_CAPABILITIES`. `mesh` dependency added to `DEPENDENCIES` (optional, graceful fallback).
- **`capability_registry.toml`**: `mesh_events_record` entry added (domain: `mesh`, stability: `evolving`).
- **`cargo-deny`**: advisories ok, bans ok, licenses ok, sources ok.
- **Stadial gate**: 1,681 tests, 0 clippy warnings (including `--tests`), 186 `.rs` files, max 686L production file (`service.rs`), zero `unsafe` blocks.

#### Wave 76b: MeshEventListener + IPC Trigger Path Design (Jun 4, 2026)

- **`MeshEventListener` module**: New `types_ecosystem::mesh` module with listener, wire DTOs, and event mapping. Mirrors `ProvenanceNotifier` architecture (inverted — inbound from bearDog instead of outbound to sweetGrass).
  - `MeshEventListener` — discovers signing provider, connects at startup (non-fatal), provides `record_event()` for mapping trust events to DAG vertices.
  - `MeshTrustEvent` / `MeshTrustEventKind` — wire DTOs for bearDog w137 `auth.trust_issuer` payloads with 1:1 mapping to `EventType` mesh variants.
  - IPC trigger path designed: bearDog `auth.trust_issuer` → rhizoCrypt listener → `EventType::TrustIssuerRegistered` → DAG append.
- **`RhizoCrypt` struct wired**: `mesh_listener` field added, created in `new()`, connected in `PrimalLifecycle::start()` (non-fatal, after provenance notifier). `mesh_listener()` accessor exposed.
- **Re-exports**: `MeshEventListener`, `MeshTrustEvent`, `MeshTrustEventKind` re-exported from `lib.rs`.
- **11 new tests**: Wire DTO roundtrip, `into_event_type` mapping for all 5 event kinds, listener state machine, drain, discovery connection.

#### Deep Debt Hygiene: Clippy Guard Consistency + Provenance Wire Fix (Jun 3–4, 2026)

- **Clippy `#[expect]` full migration**: Migrated 29 test files from `#![allow(clippy::unwrap_used)]` to `#![expect(clippy::unwrap_used, reason = "test code")]`. Removed unfulfilled guards where test files only use `expect()` (not `unwrap()`). Added guards to 2 additional inline test modules (`dehydration_wire.rs`, `integration/mocks.rs::capability_mock_tests`). Zero unfulfilled-expect warnings with `--tests`.
- **Provenance wire fix**: `ProvenanceNotifier::send_jsonrpc` used `unwrap_or_default()` for serialization — would silently send empty line on failure. Evolved to `map_err(|e| format!("Serialize failed: {e}"))?` for proper error propagation.
- **Audit findings**: Zero `.unwrap()`/`.expect()` in production code across all 184 `.rs` files. All test `unwrap()`/`expect()` properly guarded. Zero `unsafe` blocks. Zero TODO/FIXME markers.
- **Stadial gate**: 1,681 tests, 0 clippy warnings (including `--tests`), 184 `.rs` files, max 701L (production 693L), zero `unsafe` blocks.

## [0.14.0] - 2026-05-29

### Added

#### Deep Debt S70: Structural Refactoring (May 29, 2026)

- **`rhizocrypt/mod.rs` refactored (858→676 lines)**: Branch/diff/merge/federate ops extracted to `branch_ops.rs` submodule. All production files now under 700 lines.
- **`niche.rs` refactored (800→435 lines)**: PROVENANCE_ALIASES, derived accessors, response builders, MCP tools, and normalize_method extracted to `niche_derived.rs`. METHOD_CATALOG remains the SSOT in `niche.rs`.
- **`BearDogVerifier` → `PresenceVerifier`**: Decoupled primal name from method gate security path. Verifier is now generically named per its actual behavior (presence-only check until JH-11).
- **biomeOS path centralized**: `/tmp/biomeos` hardcoded string in `lib.rs` replaced with `constants::BIOMEOS_SOCKET_SUBDIR` helper.
- **`register_with_discovery` fixed**: Added `connect()` before `register()` and `RegistrationResult.success` check. Registration was always hitting "Not connected" error.
- **Handler tests refactored (1731→1419 lines)**: Wave 60 branching tests extracted to `handler_tests_branching.rs`.
- **Stale test fix**: Songbird scaffolded registration tests updated to match actual `success: false` behavior without `live-clients` feature.
- **`serde` `rc` feature restored**: Required by `Did(Arc<str>)` serialization.
- **Stadial gate**: 1,654 tests, 0 clippy warnings, 175 `.rs` files, ~54,294 lines.

#### Wave 60: DAG Evolution — Branch/Diff/Merge/Federate (May 29, 2026)

- **4 new DAG methods** for rootPulse signal graphs (version control over graph composition):
  - `dag.branch` — Fork a session at a checkout vertex, copying the ancestor subgraph into a new session. Enables named branch points in the DAG.
  - `dag.diff` — Compute structural diff between two DAG session frontiers. Returns vertex sets unique to each side plus common count.
  - `dag.merge` — Create a merge vertex joining 2+ frontier tips (3-way merge semantics). Validates all parents are current frontier vertices.
  - `dag.federate` — Import vertices from a remote peer into a local session. Diff-based: vertices already present are skipped. Cross-gate ready.
- **Full stack implementation**: Core types (`BranchRequest/Response`, `DiffRequest/Response`, `MergeRequest`, `FederateRequest/Response`), core logic on `RhizoCrypt`, tarpc trait methods, JSON-RPC handler dispatch (`handler/branch.rs`), `METHOD_CATALOG` entries (36 total), `PROVENANCE_ALIASES`, `capability_registry.toml` (4 capabilities, stability: evolving), deploy graph updated.
- **Vertex::clone_for_branch()**: Clones a vertex with cleared cached ID for use in branched sessions.
- **8 new handler tests**: Branch lifecycle, invalid vertex rejection, diff between sessions, merge frontier collapse, merge single-parent rejection, federate import, federate duplicate skip, provenance.branch alias.
- **Niche test coverage**: `normalize_method` tests for `provenance.branch/diff/merge/federate` aliases.
- **Stadial gate**: 1,654 tests, 0 clippy warnings, 0 fmt diffs. 175 `.rs` files, ~54,294 lines.

### Changed

#### Root Docs & Version Reconciliation (May 25, 2026)

- **Version `-dev` suffix dropped**: `0.14.0-dev` → `0.14.0` across workspace Cargo.toml, docs, capability_registry, deploy graph, Dockerfile, manifest.rs. Resolves Wave 22 version hygiene item.
- **Metrics reconciled**: 175 → 171 `.rs` files, ~53,852 → ~53,341 lines (post-showcase fossilization). Updated across README, CONTEXT, DEPLOYMENT_CHECKLIST, sporeprint, specs.
- **DEPLOYMENT_CHECKLIST Docker section**: Aligned with root `Dockerfile` (`FROM scratch`, `/rhizocrypt` path). Fixed duplicate "Option 2/3" numbering. Updated date and CHANGELOG reference.
- **Service README Docker example**: Aligned with root `Dockerfile` (`FROM scratch` instead of Alpine).
- **ARCHITECTURE.md**: Updated showcase and specs descriptions for Wave 49.

#### Wave 49: Ecosystem Tightening (May 25, 2026)

- **Showcase fossilized**: `showcase/` (72 demo scripts, crypto primitive showcases, key rotation demos) archived to `fossilRecord/primals/rhizoCrypt/showcase_wave49/`. Replaced with README pointer.
- **Startup latency fixed**: `announce_to_biomeos()` moved from blocking critical path to `tokio::spawn()` background task. Eliminates up to 7s of UDS timeout on startup when biomeOS is unavailable. Service reports ready after `primal.start()` + UDS bind + manifest publish — announce continues in background.
- **Stale deployment patterns removed**: `target/release/rhizocrypt` references replaced with `plasmidBin` depot pattern (`rhizocrypt` via PATH) in `DEPLOYMENT_CHECKLIST.md` and `rhizocrypt-service/README.md`. No `which rhizocrypt` references found.
- **`notify-plasmidbin.yml` verified active**: Workflow dispatches rebuild to `ecoPrimals/plasmidBin` on every push to `main`.

#### Deep Debt Audit — S70 (May 24, 2026)

- **`Box<dyn Error>` eliminated**: `send_jsonrpc_uds` return type changed from `Box<dyn std::error::Error + Send + Sync>` to `ServiceError`. Zero `Box<dyn Error>` in production code.
- **Songbird scaffolded registration honesty**: `register()` with `live-clients` disabled now returns `success: false` with a clear message instead of faking `success: true` with a synthetic service ID. Discovery `discover()` was already honest (returns empty Vec).
- **Method gate tests extracted**: `method_gate.rs` dropped from 825 to 489 production lines — tests moved to `method_gate_tests.rs` via `#[path]`.
- **Handler test harness deduplicated**: Shared helpers (`test_gate`, `test_caller`, `create_test_primal`, `make_request`) extracted to `handler_test_support.rs`, eliminating duplication between `handler_tests.rs` and `handler_tests_validation.rs`.
- **Magic numbers to constants**: Inline timeouts (2s connect, 5s read) → `NEURAL_API_CONNECT_TIMEOUT_SECS`/`NEURAL_API_READ_TIMEOUT_SECS` in `constants.rs`. Storage cap (1 GiB) → `DEFAULT_MAX_MEMORY_BYTES`.
- **Workspace dependency hygiene**: `base64` and `hex` hoisted to `[workspace.dependencies]` (resolves `0.4` vs `0.4.3` pin inconsistency).
- **Deep debt audit (12-category)**: Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK/XXX, zero `&Vec`/`&String` params, zero `#[allow(dead_code)]` in production.
- **Files >800L**: Only test files exceed the threshold. All production files under 700 lines.
- **Stadial gate**: 1,646 tests, 0 clippy warnings, 0 fmt diffs. 175 `.rs` files, ~53,852 lines.

#### Wave 47: Deployment Behavior Convergence (May 24, 2026)

- **`--socket` CLI alias**: Added `visible_alias = "socket"` on the `--unix` clap flag so `rhizocrypt server --socket /path/to/sock` works identically to `--unix /path/to/sock`. Lets `plasmidBin/start_primal.sh` pass `--socket` uniformly across all primals without per-primal workaround blocks. Compliance matrix: `--socket` PASS.
- **No other action required**: `health.liveness` already returns `{"status":"alive"}`, `lifecycle.status` already exists, `primal.announce` ships since Wave 43, socket cleanup compliant since S23, SIGTERM/SIGINT handled.

#### Wave 43: Neural API `primal.announce` Adoption (May 23, 2026)

- **`primal.announce` outbound handler**: On startup after UDS bind, rhizoCrypt now sends a `primal.announce` JSON-RPC call to biomeOS's Neural API socket, registering capabilities (`dag`, `integrity`, `merkle`), all 32+ methods, `provenance.*` semantic mappings, cost hints, latency estimates, and signal tier (`nest`).
- **Socket discovery**: Tiered lookup for biomeOS neural-api socket — `$NEURAL_API_SOCKET` override, `$XDG_RUNTIME_DIR/biomeos/neural-api-{family}.sock`, `/tmp/biomeos/neural-api-{family}.sock`. Non-fatal if biomeOS is unavailable (standalone mode).
- **`announce_payload()` in niche.rs**: Builds the full Wire Schema payload per `WAVE42_NEURAL_API_DEPLOYMENT_GUIDE.md`, including `primal`, `socket`, `pid`, `capabilities`, `methods`, `semantic_mappings`, `signal_tiers`, `cost_hints`, `latency_estimates`, `version`.
- **4 new tests**: `announce_payload_has_required_fields`, `announce_payload_has_cost_and_latency_hints`, `announce_payload_includes_semantic_mappings`, `announce_payload_pid_optional`.
- **Wave 22 checklist item resolved**: `primal.announce` was one of 2 remaining FAIL items in the stadial checklist — now PASS.
- **Deep debt audit**: 12-category scan clean. Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK.
- **Stadial gate**: 1,646 tests, 0 clippy warnings, 0 fmt diffs. 173 `.rs` files, ~53,839 lines.

#### Stale Socket Cleanup Audit (May 18, 2026) — ALREADY COMPLIANT

- **primalSpring stale socket audit**: wetSpring observed 50+ stale sockets on southGate causing 21 failed connections per Barrick clone run. All primals asked to implement `unlink()` before `bind()` and cleanup on shutdown.
- **rhizoCrypt status**: Already fully compliant since S23. `prepare_socket_path()` removes any pre-existing socket before `UnixListener::bind()`. `cleanup()` removes the socket on shutdown signal. Existing tests: `test_uds_stale_socket_removed`, `test_uds_cleanup_removes_file`, `test_uds_cleanup_nonexistent_noop`, `test_uds_server_cleanup_idempotent`.
- **No code changes required**.

#### S69: Wave 22 Stadial Gate — `dag.partial_dehydrate` + Composition Readiness

- **UPSTREAM ASK: `dag.partial_dehydrate`** (wetSpring sovereign pipeline): Computes a Merkle root over current (or specified subset of) vertices without closing the session. Enables cryptographically valid partial braids as LTEE clones complete in long-running computations (Tenaillon 2016, 264 clones). Response: `{ merkle_root, sealed_count, open_count, session_open }`. Accepts optional `vertex_ids` filter for subset roots. `provenance.partial_dehydrate` wire-name alias included.
- **`capabilities.list` format compliance**: Response now includes `capabilities` (array) and `count` (integer) fields per `CAPABILITY_WIRE_STANDARD.md`, alongside existing `methods` for backward compatibility.
- **Stability tier annotations**: All 32 registered capabilities in `capability_registry.toml` now have `stability = "stable"` or `stability = "evolving"` (`dag.partial_dehydrate` only). Addresses stadial checklist requirement.
- **Composition readiness documentation**: README now includes downstream pairing table (wetSpring, lithoSpore, projectFOUNDATION, healthSpring), degradation behavior when rhizoCrypt is unavailable, and stability tier summary.
- **Hex string acceptance (composition gap #6)**: Verified closed — `parse_hash32` in `params.rs` accepts both hex strings and `[u8; 32]` byte arrays with 7 unit tests, resolving the shared gap with loamSpine.
- **4 new tests**: `test_partial_dehydrate_all_vertices` (validates match with `merkle_root`), `test_partial_dehydrate_subset` (vertex filter), `test_partial_dehydrate_does_not_close_session` (session remains open), `test_partial_dehydrate_via_provenance_alias`.
- **Universal standards checklist**: Self-audited against Wave 22 checklist. 15/20 PASS (runtime, security, build all green), 3 PARTIAL (BTSP enforcement, method naming aliases, degradation docs — now addressed), 2 FAIL (primal.announce and btsp.capabilities — ecosystem-wide patterns not yet adopted by any primal).
- **Deep debt audit**: 12-category scan clean. Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK.
- **Stadial gate**: 1,642 tests, 0 clippy warnings, 0 fmt diffs. 173 `.rs` files, ~53,623 lines.

#### S68: GAP-36 Resolution — Wire-Name Aliases + Enriched Session Summary

- **GAP-36 root cause**: Downstream springs (primalSpring `domain_contract_sweep`, healthSpring Nest atomic) call `provenance.session.create` / `provenance.event.append` — rhizoCrypt previously only dispatched `dag.*` methods, returning `MethodNotFound` (-32601) for `provenance.*` calls. This was incorrectly reported as "UDS handlers accept connections but return no JSON-RPC payloads" — the handlers did respond, but with error payloads that downstream interpreted as non-functional.
- **Wire-name alias layer**: `normalize_method()` in `niche.rs` now maps all 21 `provenance.*` methods to their `dag.*` canonical equivalents at the normalization layer, transparent to dispatch, readiness gate, and method gate. `SEMANTIC_ALIASES` updated for biomeOS capability routing.
- **GAP-34/35 reconciliation**: Confirmed `dag.*` is canonical for rhizoCrypt; `provenance.*` is the downstream wire name used by springs exercising the DAG surface through the provenance trio lens. Both are now valid. Documented the full alias table in `capability_registry.toml`.
- **Enriched `dag.session.get` (projectNUCLEUS `dag_summary` proposal)**: `SessionInfo` now includes `agents` (all participant DIDs), `genesis` (root vertex IDs), and `frontier` (tip vertex IDs) — covers the event count, participants, and topology summary that CATHEDRAL needs for lithoSpore provenance chains. No new method needed; `dag.session.get` serves as the canonical session summary. Wire-compatible: new fields use `#[serde(default)]` so existing JSON consumers are unaffected.
- **7 new tests**: `normalize_method_maps_provenance_to_dag` (17 alias assertions), `normalize_method_preserves_non_aliased` (3 assertions), `test_provenance_session_create_alias`, `test_provenance_event_append_alias`, `test_provenance_dehydrate_alias`, `test_provenance_full_pipeline_via_aliases`, `test_session_get_returns_summary_fields` (agents, genesis, frontier verified after multi-agent event append).
- **Deep debt audit**: 12-category scan clean. Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK, zero `&Vec<`/`&String`, all deps pure Rust, all mocks cfg-gated.
- **Stadial gate**: 1,638 tests, 0 clippy warnings, 0 fmt diffs. 173 `.rs` files, ~53,396 lines.

#### S59: BTSP Phase 3 — Encrypted Channel (`btsp.negotiate` Server Handler)

- **BTSP Phase 3 implementation**: Added `btsp.negotiate` JSON-RPC server handler per primalSpring v0.9.24+ spec. After a successful Phase 1/2 handshake, the client can negotiate a ChaCha20-Poly1305 encrypted channel. If the client doesn't negotiate or the server returns `{"cipher":"null"}`, the connection stays plaintext (backward-compatible).
- **New module `btsp/phase3.rs`**: `Phase3Keys` struct with HKDF-SHA256 key derivation (labels `btsp-session-v1-c2s` / `btsp-session-v1-s2c` matching primalSpring), ChaCha20-Poly1305 encrypt/decrypt (12-byte random nonce per frame), `Phase3Cipher` enum with hyphenated wire names (`chacha20-poly1305`, `null`), `NegotiateParams`/`NegotiateResult` types, and `handle_negotiate` async handler.
- **Post-handshake flow redesign**: UDS accept path now calls `serve_after_handshake` after Phase 1/2 completes (both JSON-line and length-prefixed paths). This reads the first JSON-RPC line: if `btsp.negotiate` → negotiate → enter `handle_encrypted_connection`; otherwise → chain the line back → enter standard `handle_newline_connection`. No disruption to existing plaintext clients.
- **Encrypted connection handler**: `handle_encrypted_connection` reads length-prefixed frames (`[4B BE u32 len][encrypted payload]`), decrypts via `Phase3Keys`, dispatches through the standard `process_single_request` handler, encrypts the response, and writes it back as a length-prefixed frame.
- **`BtspSession` extended**: Added `handshake_key: [u8; 32]` field (HKDF-derived from family seed) preserved from Phase 1/2 for Phase 3 key derivation.
- **New dependency**: `chacha20poly1305 = "0.10"` (pure Rust, RustCrypto, ecoBin-compliant — no C, no `ring`).
- **16 new tests**: Phase 3 cipher serde, key derivation determinism, client/server key mirroring, encrypt/decrypt round-trip, tamper detection, negotiate handler (chacha, unsupported cipher, session mismatch), full negotiate → encrypted round-trip.
- **Deep debt audit**: comprehensive 8-category scan — all clean. Single fix: stale "local stub" trace message in `signing.rs` `verify_did()` corrected (function delegates through capability adapter, not a stub). Zero files >800L (max 724), zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>`, zero TODO/FIXME/HACK, zero production mocks, all deps pure Rust.
- **Stadial gate**: 1,562 tests (all-features, all pass), 0 clippy warnings, 0 fmt diffs, cargo deny clean, cargo doc clean (`-D warnings`). 168 `.rs` files, ~50,610 lines.

#### S67: Composition Readiness — `payload_ref` Fix + Provenance Trio Pipeline Tests

- **`payload_ref` wiring fix**: `append_event` and `append_batch` in `service.rs` now apply the `payload_ref` field to the `Vertex` via `VertexBuilder::with_payload()`. Previously, the JSON-RPC handler parsed `payload_ref` into `AppendEventRequest` but the service layer never applied it — the data was silently dropped. This is a **composition-critical fix**: downstream callers (skunkBat JH-5, provenance trio) sending `payload_ref` now get it stored on the vertex.
- **`parse_payload_ref` helper**: 64-char hex strings are decoded as content hashes (size unknown = 0); all other strings are Blake3-hashed (deterministic content-addressed reference regardless of URI scheme).
- **8 new composition tests**: (1) skunkBat security event forwarding via `Custom` event type with domain/metadata, (2) batch security event forwarding (3 events), (3) full provenance trio pipeline (`SessionStart` → `DataCreate` with `payload_ref` → `SessionEnd` → `merkle.root` → `session.get` vertex count), (4) hex hash `payload_ref` applied to vertex, (5) dehydrate produces loamSpine-compatible 64-char hex root matching `merkle.root`, (6) URI `payload_ref` applied to vertex via tarpc service, (7) hex hash `payload_ref` via tarpc service, (8) batch `payload_ref` via tarpc service.
- **Composition interface validated**: `EventType::Custom { domain: "security", event_name }` is the correct extension point for skunkBat JH-5 Phase 3 forwarded events. `dag.dehydration.trigger` (not `dag.session.complete`) produces the Merkle root as 64-char hex — directly compatible with loamSpine's `session_hash` field (accepts hex since its dual-format update).
- **Deep debt audit**: 12-category scan clean. Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK, zero `&Vec<`/`&String`, all deps pure Rust, all mocks cfg-gated.
- **Stadial gate**: 1,631 tests, 0 clippy warnings, 0 fmt diffs. 173 `.rs` files, ~53,150 lines.

#### S66: GAP-06 UDS Transport — Confirmed Resolved + Provenance Trio Test

- **primalSpring audit (GAP-06, MEDIUM)**: "UDS is the canonical local transport. Blocks the provenance trio in 4 ludoSpring experiments." Investigation confirms this gap has been resolved since S23 (March 31) — UDS has been unconditional on Unix across all subsequent sessions. The gap was re-raised from stale tracker state (original ludoSpring V46 audit). Previous resolutions documented in S43.5 (transport diagnostics added to `doctor.rs`) and S58 (PG-45/GAP-06 re-confirmed resolved via PG-52).
- **New provenance trio integration test**: `test_uds_provenance_trio_dag_workflow` — validates the exact ludoSpring workflow: `dag.session.create` → `dag.event.append` (GameEvent with chess move data) over UDS. This is the specific `dag.event.append` local call pattern that GAP-06 reported as blocked.
- **README transport model section**: Added "Transport Model (GAP-06 resolved)" section with socat-style verification command for downstream springs. Documents the unconditional UDS posture, socket path, and family-scoped naming.
- **Deep debt audit**: 12-category scan clean. Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK, zero `&Vec<`/`&String`, all deps pure Rust, all mocks cfg-gated.
- **Stadial gate**: 1,623 tests, 0 clippy warnings, 0 fmt diffs. 173 `.rs` files, ~52,774 lines.

#### S65: JH-1 Token Verification Framework + Scope Enforcement

- **`TokenVerifier` trait**: Abstraction over token validation. `NoopVerifier` for tests (wildcard scope), `BearDogVerifier` for production (presence-only until JH-11 key distribution ships). Any future provider (e.g., local Ed25519 verification) plugs in via this trait.
- **`_bearer_token` per-request extraction**: `process_single_request` now extracts `_bearer_token` from JSON-RPC `params` per the ecoPrimals convention, verifies it via the gate's `TokenVerifier`, and builds a per-request `CallerContext` enriched with `VerifiedClaims`. The `_bearer_token` field is stripped from params before method dispatch.
- **`scope_permits_method()` function**: Glob-style scope matching (`*`, `domain.*`, exact match). When a verified token has scopes, the method gate enforces them — a token with `crypto.*` scope will be rejected for `dag.session.create`.
- **Three-tier gate check**: (1) Public methods bypass, (2) verified token with matching scope proceeds, (3) unverified token or scope mismatch is rejected. In permissive mode, no-token calls are warned but allowed.
- **Enriched `auth.check` response**: Now returns `{ authenticated, verified, enforcement, scopes?, subject?, expires_in? }` per primalSpring JH-1 spec. Fields `scopes`, `subject`, and `expires_in` are present only when a verified token provides them.
- **20 new tests**: scope matching (wildcard, domain, exact, boundary, empty), token verifiers (noop, beardog, empty rejection), bearer extraction (present, missing, null, non-string), caller context verification, gate scope enforcement (covers, doesn't cover, unverified token), enriched auth.check responses (unauthenticated, verified with claims, expires_in).
- **Deep debt audit**: 12-category scan clean. Zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero unwrap/expect in production, zero TODO/FIXME/HACK, zero `&Vec<`/`&String`, all deps pure Rust, all mocks cfg-gated.
- **Stadial gate**: 1,622 tests, 0 clippy warnings, 0 fmt diffs. 169 `.rs` files, ~52,186 lines.

#### S64: Capability Naming Clarification (U4) + Registry Update

- **primalSpring audit (U4, informational)**: rhizoCrypt was referenced as both `by_capability = "dag"` and `"provenance"` in external deploy graphs. Confirmed that rhizoCrypt's canonical capability domain is `"dag"` (`DOMAIN = "dag"` in `niche.rs`). The `"provenance"` domain belongs to sweetGrass; rhizoCrypt *consumes* provenance capabilities but does not *provide* them.
- **README updated**: Added explicit canonical capability documentation — deploy graphs should use `by_capability = "dag"` when targeting rhizoCrypt.
- **`capability_registry.toml` updated**: Added 3 `auth.*` methods from S62 JH-0 (auth.check, auth.mode, auth.peer_info). Registry now has 31 methods across 6 domains.

#### S63: DID Semantic Alignment + Deep Debt Audit

- **primalSpring audit (Low)**: DID vs raw `public_key` semantic gap — some wire type fields used `public_key` as a Rust field name while semantically carrying DID strings. Investigated entire codebase: rhizoCrypt's DAG model (`Vertex.agent`) is already fully DID-typed (`Did` newtype), signing uses DID strings throughout, no raw Ed25519 public keys are stored on DAG nodes.
- **Field rename with wire compatibility**: `CryptoVerifyRequest.public_key` renamed to `signer_did` with `#[serde(rename = "public_key")]` — JSON wire format unchanged, Rust semantics aligned. `CryptoSignContractResponse.public_key` renamed to `attester_did` with same serde rename. Doc comments updated to clarify the DID-first posture.
- **Deep debt audit**: comprehensive 12-category scan — all clean. Zero `unsafe` (compile-time `forbid(unsafe_code)`), zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero `.unwrap()`/`.expect()` in production (clippy deny), zero `todo!()`/`unimplemented!()`/`unreachable!()`, zero TODO/FIXME/HACK, zero `&Vec<`/`&String` params, zero `#[allow(dead_code)]` in `src/`, all deps pure Rust, all mocks cfg-gated. Max production file 675 lines (only test file exceeds 800 at 931 lines).
- **Stadial gate**: 1,602 tests, 0 clippy warnings, 0 fmt diffs.

#### S62: JH-0 — Method Gate Pre-Dispatch Authorization

- **primalSpring audit (JH-0)**: projectNUCLEUS multi-user hardening pentest revealed that all primals accept unauthenticated calls to any method from any localhost process. primalSpring v0.9.25 shipped the reference implementation; rhizoCrypt now adopts the ecosystem-standard `MethodGate` pattern.
- **New module `method_gate.rs`**: `MethodGate` struct with `check()` pre-dispatch method, `CallerContext` (bearer token + `ConnectionOrigin`), `EnforcementMode` (Permissive / Enforced), `classify_method()` returning `Public` / `Protected`.
- **Method classification**: Public (always allowed without token): `health.*`, `ping`, `status`, `check`, `identity.get`, `capabilities.list`, `capability.list`, `primal.capabilities`, `lifecycle.status`, `auth.check`, `auth.mode`, `auth.peer_info`, `tools.list`, `mcp.tools.list`. Protected (require token when enforced): all `dag.*`, `tools.call`, and any unknown method.
- **Two-gate architecture**: `handle_request` now runs Gate 1 (readiness, `-32002 NOT_READY`) then Gate 2 (authorization, `-32001 PERMISSION_DENIED`) before dispatch. Both gates bypass for public methods.
- **Three new `auth.*` methods**: `auth.check` (returns authenticated/enforcement), `auth.mode` (returns current mode), `auth.peer_info` (returns origin/has_token). Registered in `METHOD_CATALOG` and `CAPABILITIES`.
- **Error codes**: `PERMISSION_DENIED = -32001` (new), `UNAUTHORIZED = -32000` (renamed from `FORBIDDEN`, same numeric value). `NOT_READY = -32002` (unchanged from S61).
- **Environment**: `RHIZOCRYPT_AUTH_MODE=enforced` activates enforcement. Default: `permissive` (logs violations but allows, backward-compatible). Accepts `enforced`/`enforce`/`strict`.
- **Transport wiring**: gate and caller context threaded through all transport paths — Axum HTTP handler, UDS newline handler, BTSP encrypted handler, TCP auto-detect. UDS connections use `CallerContext::unix()`, TCP/HTTP use `CallerContext::loopback()`.
- **23 new tests**: 15 unit tests in `method_gate.rs` (classification, enforcement modes, gate check, auth responses) + 8 handler integration tests (auth method responses, enforced rejection, public bypass, token pass-through, auth during cold start).
- **Stadial gate**: 1,602 tests, 0 clippy warnings, 0 fmt diffs.

#### S61: PG-60 — Readiness Gate on JSON-RPC Accept Path

- **primalSpring audit (PG-60)**: Silent timeout on UDS connect — when rhizoCrypt's DAG subsystem isn't ready, the server accepts the socket connection but requests hang or return opaque internal errors. Downstream callers (hotSpring, primalSpring exp107) stall without feedback.
- **Readiness gate**: All JSON-RPC methods that require the DAG subsystem are now gated behind `primal.state().is_running()`. If the primal isn't in `Running` state, the handler returns `{"error": {"code": -32002, "message": "not ready"}}` immediately. No socket hang, no opaque error.
- **Always-allowed methods**: Health probes (`health.liveness`, `health.check`, `health.readiness`, `ping`, `health`, `health.metrics`), `identity.get`, `capabilities.list`, and `tools.list` bypass the gate — callers can always introspect liveness and capabilities even during startup.
- **New error code**: `NOT_READY = -32002` added to `types::codes` (JSON-RPC server error range). `HandlerError::NotReady` variant maps to this code.
- **Operator visibility**: Rejected requests emit a `warn!` log with the method name and current state.
- **5 new tests**: handler-level readiness gate (DAG rejection, health allowlist, pass-through when running) + JSON-RPC response-level (`-32002` code verification, liveness bypass).
- **Deep debt audit**: comprehensive scan across all categories — all clean. Zero files >800L (max 794, test file), zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero `.unwrap()`/`.expect()` in production, zero `todo!()`/`unimplemented!()`/`unreachable!()`, zero TODO/FIXME/HACK, zero `&Vec<`/`&String` params, zero production mocks (all cfg-gated), zero `#[allow(dead_code)]` in production, all deps pure Rust (blake3 `pure` feature, no ring/openssl). `BoxFuture` justified for dyn-safe `ProtocolAdapter`. Feature flags clean. Clippy pedantic+nursery with `unwrap_used`/`expect_used` deny.
- **Stadial gate**: 1,578 tests, 0 clippy warnings, 0 fmt diffs. 172 `.rs` files, ~51,620 lines.

#### S60: Gap 9 — Dual-Format Hash Acceptance (Hex String + Byte Array)

- **primalSpring audit (Gap 9)**: `dag.merkle.root` returns hex strings, but loamSpine/sweetGrass may send `[u8; 32]` byte arrays. All JSON-RPC hash input points now accept **both** hex strings (`"a1b2c3..."`) and JSON byte arrays (`[161, 178, 195, ...]`).
- **New `parse_hash32` helper** in `params.rs`: branches on `Value::String` (hex decode) or `Value::Array` (collect u8 elements). Validates 32-byte length, 0-255 range per element.
- **Updated handlers**: `dispatch_merkle_verify` (`root`), `dispatch_vertex_get`/`dispatch_vertex_children`/`dispatch_merkle_proof` (`vertex_id`), `dispatch_slice_checkout` (`checkout_vertex`), `parse_vertex_id_array` (`parents`). All accept either format.
- **Backward-compatible**: existing hex-string callers work unchanged. New byte-array callers (loamSpine, sweetGrass) now interoperate.
- **Port confirmation**: 9601/9600 on ironGate is operator config — rhizoCrypt defaults to 9400 (tarpc) / 9401 (JSON-RPC) and allows override via `RHIZOCRYPT_PORT`.
- **Discovery escalation**: rhizoCrypt supports UDS filesystem convention (tier 3), manifests (tier 4), and TCP probing (tier 5) natively. Songbird registration (tier 1) active when TCP is enabled.
- **10 new tests**: `parse_hash32` hex, byte array, equivalence, short hex rejection, wrong-length array, out-of-range byte, non-string/non-array rejection; `parse_vertex_id_value` hex and byte array; `parse_vertex_id_array` mixed formats.
- **Stadial gate**: 1,573 tests, 0 clippy warnings, 0 fmt diffs. 168 `.rs` files, ~50,920 lines.

#### S59e: Deep Debt Audit — Idiomatic Rust Pass

- **Comprehensive deep debt audit** (8 categories): all clean — zero files >800L (max 724), zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>`, zero `.unwrap()`/`.expect()` in production, zero TODO/FIXME/HACK, zero production mocks. `BoxFuture` pattern confirmed correct for dyn-safe `ProtocolAdapter` trait (RPITIT cannot replace it). Feature matrix clean. All error types use `thiserror`.
- **Idiom fix**: `start_uds_listener` parameter changed from `Option<&String>` to `Option<&str>` (caller updated from `.as_ref()` to `.as_deref()`). Only non-idiomatic Rust pattern found in production code.
- **Stadial gate**: 1,563 tests, 0 clippy warnings, 0 fmt diffs. 168 `.rs` files, ~50,790 lines.

#### S59d: DID Semantic Tightening — `ProvenanceChain.agents` (`HashSet<String>` → `HashSet<Did>`)

- **primalSpring Phase 58 audit** raised DID vs raw `public_key` semantic gap (LOW). Investigation confirmed the gap was **already resolved** in S48 (`CRYPTO_MODEL.md` "DID as Public Key Identifier — RESOLVED"). The `Did` newtype is used consistently at the API boundary; wire DTOs use `String` intentionally for cross-primal compatibility.
- **One type-looseness fix**: `ProvenanceChain.agents` was `HashSet<String>` despite all values being DIDs from `VertexRef.agent: Option<Did>`. Changed to `HashSet<Did>` with `agent.clone()` instead of `agent.as_str().to_string()`. Wire-level types (`dehydration_wire.rs`) intentionally remain `String` for cross-primal serde compatibility.
- **Phase 3 transport encryption (HIGH)** from the same audit was a **stale finding** — fully implemented in S59, integration-tested in S59b (guidestone 157/170), CI-hardened in S59c.
- **Stadial gate**: 1,563 tests, 0 clippy warnings, 0 fmt diffs.

#### S59c: Deep Debt Audit — CI Gate Alignment

- **Comprehensive 8-category deep debt audit**: all categories clean. Zero files >800L (max 724), zero `unsafe`, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero `.unwrap()`/`.expect()` in production, zero TODO/FIXME/HACK, zero mocks in production, zero dead code in production, all deps pure Rust.
- **CI gap fixed**: `ci.yml` now matches documented stadial gate — added `cargo deny check bans` step and `--all-features` to both clippy and test. Previously CI ran clippy/test without `--all-features` (feature-gated code went unchecked) and didn't enforce `cargo-deny` (despite README/CHANGELOG documenting it as enforced). Test scope broadened from `--lib` to full workspace.
- **Stadial gate**: 1,563 tests, 0 clippy warnings, 0 fmt diffs, cargo deny clean.

#### S59b: Guidestone 157/170 — Phase 3 Transport Switch Integration Test

- **primalSpring NUCLEUS validation** identified interop gap (guidestone 157/170): no integration test verified that after `btsp.negotiate` returns `cipher: "chacha20-poly1305"`, subsequent frames use encrypted framing (not cleartext JSON-RPC).
- **Code audit confirmed logic is correct**: `serve_after_handshake` moves the stream into `handle_encrypted_connection` on `Ok(Some(keys))` — no path back to cleartext exists. The negotiate response itself is sent cleartext (per protocol), then framing switches to length-prefixed encrypted.
- **New integration test `test_btsp_phase3_encrypted_transport_over_uds`**: exercises the complete path over a real `UnixStream` pair — Phase 2 handshake → `btsp.negotiate(chacha20-poly1305)` → two encrypted JSON-RPC round-trips (`health.check` + `dag.session.create`). Extracted `client_phase2_handshake`, `encrypted_roundtrip`, and `read_json_line_raw` helpers.
- **Stadial gate**: 1,563 tests, 0 clippy warnings, 0 fmt diffs.

#### S58: Phase 56 PG-45/GAP-06 Response — Already Resolved (S49), Doc Accuracy Fix

- **primalSpring Phase 56** re-raised PG-45/GAP-06: "UDS socket accepts connections but returns no JSON-RPC response." This is the **same issue as PG-52**, which was resolved in S49.
- **Investigation confirms S49 fix is fully in place**: the UDS accept loop in `uds.rs` routes all plain JSON-RPC (`{`/`[` first byte) to `handle_newline_connection` (full handler) — never to `handle_liveness_connection`. Test `test_plain_jsonrpc_data_methods_on_btsp_uds` locks this in.
- **Root cause is a stale plasmidBin binary**: primalSpring's own `PRIMAL_GAPS.md` PG-52 resolution (line 1998) explicitly states "This also resolves PG-06 and PG-45" and recommends "Pull all three, rebuild plasmidBin binaries, reharvest."
- **Doc accuracy fix**: `btsp/mod.rs` module doc and `newline.rs` `handle_liveness_connection` doc both described the **pre-S49** behavior (plain JSON-RPC → liveness-only). Updated to accurately reflect the post-S49 design: all UDS paths → full handler via filesystem-authenticated trust.
- **No code changes to UDS routing.** All 1,546 tests pass. Clippy clean. Doc clean.

#### S57: Deep Debt Audit + Documentation Reconciliation

- **Comprehensive 8-category deep debt audit** — all categories clean: no files >800L (max 724), zero `unsafe` blocks (`forbid(unsafe_code)` on all crates), zero TODO/FIXME/HACK, zero `async-trait` macro, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero dead code allows, zero mocks in production, all external dependencies pure Rust.
- **Hardcoded primal names in test fixtures** — `compute.rs` test fixtures still used `"toadstool-1"`, `"toadstool-2"`, `"toadstool-gpu"` (missed in S52b cleanup). Replaced with capability-agnostic `"compute-primary"`, `"compute-secondary"`, `"compute-gpu"`.
- **Stale BTSP module doc comment** — `btsp/mod.rs` claimed "every incoming UDS connection must complete the 4-step handshake" which has been inaccurate since S49's three-way auto-detect. Updated to reflect the actual behavior: first-byte auto-detection with health probes allowed without handshake.
- **Documentation reconciliation** — showcase demo counts updated across all docs: 65 → 72 (38 local + 34 inter-primal) in `README.md`, `CONTEXT.md`, `DEPLOYMENT_CHECKLIST.md`, `showcase/README.md`. Source line count ~49,900 → ~49,920. Deployment checklist date updated.
- **Debris audit** — zero temp/backup files, zero empty files, zero untracked files, zero non-Rust source, zero TODO/FIXME in docs, `specs/archive/` properly labeled. Clean.
- **Stadial gate**: 1,546 tests (all-features, 0 failures), 0 clippy warnings, 0 fmt diffs, cargo deny clean, cargo doc clean (`-D warnings`).

#### S56: Stadial Gate Validation + CI Node 24 Migration

- **Phase 56c stadial convergence**: primalSpring confirms rhizoCrypt is **clean** — not listed in remaining items. All 13 primals building standalone via plasmidBin. Zero HIGH blockers ecosystem-wide.
- **Stadial gate validation**: 1,546 tests (all-features, 0 failures), 0 clippy warnings, 0 fmt diffs, cargo deny clean (advisories/bans/licenses/sources ok), cargo doc clean (with `-D warnings`), 167 `.rs` files, ~49,900 lines.
- **Rustdoc fix**: `handle_liveness_connection` doc comment linked to private `UNAUTHENTICATED_METHODS` const — replaced with prose reference. Doc build now passes under `-D warnings`.
- **CI Actions Node 24 migration** (June 2, 2026 deadline): `actions/checkout` v4→v5, `actions/cache` v4→v5, `codecov/codecov-action` v4→v6, `rustsec/audit-check` v1→v2. All use Node 24 runtime.
- **Proactive debt scan**: zero `async-trait` macro, all `unwrap`/`expect` sanctioned by workspace `deny`, zero TODO/FIXME, zero production mocks outside `cfg(test)`.

#### S55: Phase 56 GAP-22 Investigation — Capability Socket Symlinks

- **primalSpring Phase 56** reported GAP-22: `dag.session.create` returns error on `dag-{family}.sock` (a symlink) but works on `rhizocrypt-{family}.sock` (direct).
- **Investigation confirms rhizoCrypt has zero path-dependent behavior** — the UDS accept loop discards the peer address (`_addr`), the BTSP handshake carries no socket path, the three-way auto-detect branches on first byte only (not filename), and `FAMILY_ID` is used solely for bind-path construction and BTSP enforcement. No `readlink`, `canonicalize`, or socket-name validation exists anywhere.
- **Root cause is external to rhizoCrypt** — most likely: (a) startup ordering (symlink created before rhizoCrypt binds, causing connection to stale/absent target), (b) `prepare_socket_path` removes the bind target before re-bind (symlink dangles briefly during restart), or (c) Neural API intercepting on the `dag-*` path and proxying with schema differences.
- **Action needed from composition layer**: primalSpring should verify the symlink target is alive at connect time and check whether the exact JSON-RPC error is `-32000` FORBIDDEN (old liveness-gate bug, fixed in S49) which would indicate a stale binary.
- No code changes to rhizoCrypt. Handoff updated in wateringHole.

#### S54: Phase 55b Audit Response — Signing Delegation Confirmed, Hash Delegation Declined

- **primalSpring Phase 55b audit** requested delegating BLAKE3 hashing to `crypto.blake3_hash` via Tower IPC, claiming rhizoCrypt is "the last Nest primal without Tower crypto delegation."
- **Response**: The signing delegation ask was **already shipped in S52** — `sign_vertex_if_available()` calls `crypto.sign_ed25519` on every `dag.event.append`. This is the same pattern loamSpine (v0.9.16) and sweetGrass (v0.7.28) use.
- **Hash delegation declined** — BLAKE3 is deterministic (no key material), delegation adds zero cryptographic value while imposing 1000x+ IPC cost on the hot path (~80ns local → ~100-500μs UDS). The Ed25519 vertex signature already provides the audit trail.
- Neither loamSpine nor sweetGrass delegates hashing — both delegate only signing. The audit conflated signing with hashing.
- wateringHole handoffs updated: `UPSTREAM_EVOLUTION_BLURBS_PHASE55B`, `PRIMALSPRING_V0921_PHASE55B_UPSTREAM_GUIDANCE`, `NUCLEUS_TWO_TIER_CRYPTO_MODEL` (all three Nest primal sections reconciled to reflect current state).
- **DAG payload encryption** noted as valid future roadmap item (low priority — ephemeral data, protected by UDS + BTSP).

#### S53: Documentation Reconciliation + Debris Audit

- **Root docs reconciled** — `CONTEXT.md` source line count updated (~49,700 → ~49,900), `showcase/README.md` test count corrected (1,540 → 1,546), `DEPLOYMENT_CHECKLIST.md` date and session references updated
- **wateringHole handoffs reconciled**:
  - `PRIMAL_REGISTRY.md` — rhizoCrypt test count 1,441 → 1,546, BTSP Phase 1 → Phase 2, delegated vertex signing (S52) noted
  - `NUCLEUS_TWO_TIER_CRYPTO_MODEL.md` — rhizoCrypt section updated from "no delegation" to reflect S52 implementation (Ed25519 vertex signing via crypto provider, graceful degradation)
  - `PRIMALSPRING_V0920_PHASE55_CRYPTO_COMPOSITION_HANDOFF_APR28_2026.md` — rhizoCrypt gap marked RESOLVED (S52)
- **Debris audit** — no orphan files, no stale scripts, no empty files, no tracked build artifacts, no TODO/FIXME markers in docs. Showcase 65 demos intact, `specs/archive/` properly labeled. Clean.

#### S52b: Deep Debt Audit — Agnostic Test Fixtures

- **Comprehensive audit**: All 167 `.rs` files scanned across 8 deep debt categories — zero unsafe blocks, zero TODO/FIXME, zero `Box<dyn Error>` in production, zero `async-trait` macro, zero mocks in production, all deps pure Rust (blake3 confirmed `CARGO_FEATURE_PURE` via build output).
- **Test fixture primal names cleaned** — replaced all vendor-specific service IDs in test code with capability-agnostic names:
  - `registry_tests.rs`: "bearDog"→"crypto-provider", "nestGate"→"storage-provider", "toadStool"→"compute-provider", "sweetGrass"→"provenance-provider", "bearDog1/2"→"signer-alpha/beta"
  - `mocks.rs`: test fn names `test_mock_beardog_*`→`test_mock_signing_*`, `test_mock_nestgate_*`→`test_mock_payload_storage_*`, `test_mock_loamspine_*`→`test_mock_permanent_storage_*`
  - `signing_tests.rs`: "beardog-hsm"→"signing-hsm", comment "BearDog-aligned"→"signing-provider-aligned"
  - `unix_socket.rs`: "beardog.sock"→"signing.sock"
  - `discovery_failures.rs`: chaos test fixtures "bearDog"→"crypto-provider"/"signer-N"
  - `songbird/tests_discovery.rs`: "beardog-*"→"crypto-*", "loamspine"→"ledger-provider", "nestgate"→"storage-provider"
  - `permanent.rs`: "loamspine-*"→"ledger-*"
  - `storage.rs`: "nestgate-*"→"storage-*"
- **Only remaining primal-name references**: `niche_tests.rs` deny-list guardrail (intentional), vendor-specific HTTP client types/files (legitimate API surface)
- Test count: 1,546 (all-features), 0 failures, 0 clippy warnings

#### S52: Delegated Vertex Signing on Append

- **`dag.event.append` now delegates signing to the discovered crypto provider** — when a signing provider (e.g. BearDog) is available and the vertex carries an `agent` DID, the vertex's canonical CBOR bytes are signed via `crypto.sign_ed25519` and the Ed25519 signature is attached before storage. This makes DAG integrity independently verifiable by any party holding the agent's public key.
- **Lazy signing client** — `RhizoCrypt::signing_client()` resolves the `Capability::Signing` provider once (via `tokio::sync::OnceCell`) and caches it. Standalone mode pays zero discovery cost.
- **Graceful degradation** — vertices without an agent, or without a signing provider, remain unsigned (matching pre-composition behavior).
- **`sign_vertex_if_available` helper** — service-layer function wires signing into `append_event` and `append_batch` without modifying the core `append_vertex` hot path.
- **`specs/CRYPTO_MODEL.md` updated** — vertex signing flow documented with architecture diagram; delegated operations table expanded.
- **5 new tests**: `test_signing_client_none_without_provider`, `test_signing_client_cached_after_first_call`, `test_vertex_unsigned_without_signing_provider` (core); `test_append_event_unsigned_without_provider`, `test_append_batch_unsigned_without_provider` (RPC service)
- Test count: 1,371 (default), 1,546 (all-features)

#### S51: FAMILY_SEED Documentation + EOF Wire Format Test

- **`FAMILY_SEED` / `RHIZOCRYPT_FAMILY_SEED` documented in `docs/ENV_VARS.md`** — primalSpring convergence validation identified that downstream teams hit "no family seed" errors when launching with family-scoped sockets without this env var. Accepts hex, base64, or plain UTF-8.
- **Wire format note** — `\n`-terminated request requirement documented in ENV_VARS.md UDS section with examples
- **New test**: `test_newline_eof_without_trailing_newline` — confirms EOF-without-`\n` delivers response when write half is shut down (validates primalSpring trio integration guide finding)
- Test count: 1,368 (default), 1,541 (all-features)

#### S50: Deep Debt — UDS Test Extraction + Agnostic Service IDs

- **`uds.rs` refactored** — test module (472 lines) extracted to `uds_tests.rs` via `#[path]`; production code now 330L (was 802L, below 800L threshold)
- **Hardcoded primal names cleaned** — test service IDs renamed: `bearDog1`/`bearDog2` → `signer-primary`/`signer-fallback` (resolution.rs), `beardog.sock` → `signing.sock` (adapters/mod.rs)
- **Production log agnostic** — signing.rs tracing message no longer references specific primals
- **Comment cleanup** — `niche.rs` "Squirrel AI" → "AI coordination layer", `loamspine_rpc.rs` comment made agnostic
- 0 clippy warnings, 1,367 tests passing, ~49,700 source lines

#### S49: PG-52 — UDS Data Methods Blocked by Liveness Gate (HIGH)

- **Root cause**: S45.1 introduced first-byte auto-detect that routed ALL non-BTSP JSON-RPC on UDS to `handle_liveness_connection`, which only allows `health.check`, `capability.list`, and probes — all `dag.*` methods were rejected with FORBIDDEN (-32000). 4 springs (hotSpring, wetSpring, neuralSpring, healthSpring) reported `dag.session.create` returns empty/reset.
- **Fix**: UDS now routes plain JSON-RPC to the full handler (`handle_newline_connection`). UDS is filesystem-authenticated and family-scoped (BTSP Phase 1), so BTSP Phase 2 handshake is not required for local IPC. BTSP handshake path remains intact for clients that perform it.
- **3 new integration tests** — `test_plain_jsonrpc_data_methods_on_btsp_uds` (exact PG-52 repro), `test_dag_method_suite_on_btsp_uds` (create + health + caps), `test_batch_jsonrpc_on_btsp_uds` (batch with data methods) (test count: 1,540)
- `handle_liveness_connection` retained for potential TCP-side use

#### S48b: Deep Debt Audit — Clippy Clean + Agnostic Comment Fix

- **9 clippy warnings resolved** — `map_or`→`is_some_and` (types.rs), borrowed expression deref (btsp/server.rs, uds.rs), `doc_markdown` backticks on BTSP handshake types (uds.rs)
- **Hardcoded primal name removal** — "Squirrel AI coordination" → "AI coordination layer" in `niche.rs`
- Full deep debt audit confirms: zero files >800L, zero unsafe, zero TODO/FIXME, zero `async-trait`, zero `Arc<Mutex>`, zero `Box<dyn Error>` in production, zero `unwrap`/`expect` in production, all mocks behind `cfg(any(test, feature="test-utils"))`, all deps pure Rust

#### S48: DID vs Raw Public Key Semantic Alignment

- **`Did::is_well_formed()`** — new validation method checks `did:<method>:<id>` format
- **`Did::new()` debug_assert** — catches non-DID strings in dev/test builds
- **Wire DTO test cleanup** — `CryptoSignContractResponse` tests now use `did:key:` format instead of raw hex strings, aligning with documented semantics
- **Trace diagnostics** — `request_attestation` now logs the `public_key` returned by the signing provider for operational visibility
- **CRYPTO_MODEL.md** updated with type-level enforcement status
- Lockfile audit confirms: no `ring`, `sled`, `aws-lc`, or `openssl` ghost stanzas (test count: 1,537)

#### S47: FAMILY_SEED Encoding Alignment — Cross-Primal BTSP Compatibility

- **Seed encoding normalization** — `read_family_seed` now matches primalSpring's `raw_family_seed_from_env` exactly: hex seed (len ≥ 32, even, all hex digits) → raw UTF-8 bytes; valid base64 → decoded bytes; otherwise → raw UTF-8 bytes. Previously always used raw UTF-8, causing key divergence when the harness generates base64-encoded seeds.
- **Root cause**: BTSP handshake step 3→4 ("no HandshakeComplete") — primalSpring base64-decoded the seed while rhizoCrypt used the raw string, producing different HKDF inputs and mismatched HMACs
- **6 new tests** — hex seed normalization, base64 seed decode, plain string passthrough, short-hex edge case, cross-primal HKDF compatibility (hex), cross-primal base64 seed compatibility (test count: 1,535)
- HKDF parameters confirmed matching: `salt=b"btsp-v1"`, `info=b"handshake"`, HMAC order `challenge||client_pub||server_pub`

#### S46b: Clippy Pedantic Clean + Hardcoded Primal Name Removal

- **Clippy pedantic+nursery clean** — resolved sole `similar_names` warning (`peek` → `probe` in `handle_tcp_connection`)
- **Hardcoded primal name removal** — removed "BearDog/Squirrel" from `UNAUTHENTICATED_METHODS` doc comment, replaced with ecosystem-generic language
- Full audit confirms: zero production files over 800 lines, zero hardcoded primal strings, zero unsafe blocks, zero TODO/FIXME markers
- All clones audited (DashMap guards, Arc, HashMap keys, method retry) — all justified
- Mock isolation verified: `#[cfg(any(test, feature = "test-utils"))]` on all `Mock*` types

#### S46: BTSP Handshake Robustness — Error Reporting + UDS Integration Tests

- **Descriptive error responses** — `send_handshake_error_jsonline` now accepts a `reason` parameter; the actual `HandshakeError` message flows to the client instead of the previous hardcoded "family_verification"
- **Explicit writer shutdown** — both JSON-line and length-prefixed error paths now call `writer.shutdown()` after sending the error, preventing OS-level RST before the client receives the error JSON line
- **2 new UDS integration tests** — `test_btsp_jsonline_handshake_over_uds` (full 4-step handshake over real `UnixStream::pair()` + post-handshake JSON-RPC round-trip) and `test_btsp_jsonline_invalid_key_returns_error` (socat-style invalid key returns structured error, not ECONNRESET) (test count: 1,529)
- Root cause: primalSpring audit "relay to BearDog" does not apply — rhizoCrypt is self-sovereign (no BearDog delegation)

#### S45.2: BTSP Wire-Format Alignment — JSON-Line Interop (primalSpring Phase 45b)

- **JSON-line BTSP handshake** — `accept_handshake_jsonline` performs the same 4-step X25519 + HMAC-SHA256 handshake using newline-delimited JSON instead of length-prefixed binary frames, matching primalSpring's wire format
- **Wire-compatible types** — `ClientHelloWire`, `ServerHelloWire`, `ChallengeResponseWire`, `HandshakeCompleteWire`, `HandshakeErrorWire` with base64-encoded byte fields and `protocol: "btsp"` discriminator
- **Three-way UDS auto-detect** — `handle_uds_connection` now reads the full first line when first byte is `{`, then:
  - `"protocol":"btsp"` → JSON-line BTSP handshake, then full JSON-RPC
  - `"jsonrpc"` → liveness-only JSON-RPC (S45.1 path)
  - Non-`{` first byte → length-prefixed BTSP handshake (internal path)
- **JSON-line framing** — `read_json_line` / `write_json_line` in `btsp/framing.rs`; byte-by-byte reading avoids BufReader buffering issues in multi-step handshakes
- **15 new tests** — JSON-line handshake round-trip, wrong-seed rejection, wire type serde, base64 decode edge cases, framing multi-step (test count: 1,527)
- **Pre-existing clippy fixes** — removed 3 `needless_return` warnings in `tarpc.rs` (cfg-gated feature blocks)
- **Resolves primalSpring Phase 45b BTSP escalation**: `{"protocol":"btsp",...}\n` is no longer misclassified as invalid JSON-RPC

#### S45.1: BTSP Liveness Passthrough — First-Byte Auto-Detect (Phase 45 Item #3)

- **First-byte auto-detect on UDS** — when BTSP is enforced, the UDS handler now peeks the first byte: `{`/`[` routes to liveness-only JSON-RPC, anything else proceeds with BTSP handshake. Matches the ecosystem pattern (BearDog/Squirrel PG-35, PG-30)
- **Liveness-only handler** (`handle_liveness_connection`) — allows `health.check`, `health.liveness`, `capability.list`, `identity.get`, and other probe methods without BTSP; rejects data methods (`dag.*`, etc.) with `-32000 FORBIDDEN` + hint
- **`UNAUTHENTICATED_METHODS` allowlist** — single source of truth for which methods bypass BTSP
- **`codes::FORBIDDEN` (-32000)** — new JSON-RPC error code for authentication-required methods
- **4 new tests** — liveness allows health.check, allows capability.list, rejects data methods, rejects batch requests (test count: 1,512)
- **Resolves primalSpring Phase 45 audit item #3**: plain `health.check` probes no longer fail with EPIPE/ECONNRESET on BTSP-enforced sockets

#### S43.8: TCP Resolution Dedup + Doctor Manifest + Integration Test

- **Deduplicate `resolve_bind_addr`** — TCP address resolved once in `run_server_with_ready()` and passed to both manifest publication and `serve_with_tcp()`; eliminates redundant resolution and `.ok()` vs `?` inconsistency
- **Doctor manifest check** — `check_transport()` now verifies `rhizocrypt.json` presence at the expected `$XDG_RUNTIME_DIR/biomeos/` path, reporting pass/warn for PG-32 discoverability
- **Manifest lifecycle integration test** — `test_manifest_publish_lifecycle` validates publish → discover_by_capability → unpublish round-trip with real `CAPABILITIES` from `METHOD_CATALOG` (test count: 1,512 after S45.1)

#### S43.7: Manifest-Based Discovery — PG-32 Resolution

- **Capability manifest publish on startup** — `run_server_with_ready()` now publishes `$XDG_RUNTIME_DIR/biomeos/rhizocrypt.json` containing UDS socket path, optional TCP address, and all 28 capabilities from `METHOD_CATALOG`; springs calling `discover_by_capability("dag")` now find rhizoCrypt's socket
- **Manifest unpublish on shutdown** — `unpublish_manifest("rhizocrypt")` called on every exit path (graceful shutdown, TCP + UDS combined)
- **`start_uds_listener` returns socket path** — enables manifest publication with the actual bound socket path
- **`publish_manifest` / `unpublish_manifest` re-exported** from `discovery` module for service-layer access

#### S43.6: Doc Reconciliation + Showcase Binary Alignment

- **Doctor TCP env var alignment** — transport message now lists all three opt-in env vars matching `has_explicit_tcp_config()`
- **Showcase binary names** — remaining `songbird-rendezvous` references → `songbird` (UniBin canonical) in `start-songbird.sh`, songbird README
- **Showcase paths** — `../../../bins/` → `${PRIMAL_BINS:-../../../primalBins}` in nestgate demo
- **Metrics** — line count ~48,600

#### S43.5: Transport Diagnostics (ludoSpring GAP-06 Response)

- **`doctor` transport checks** — new `check_transport()` reports UDS socket path + status, TCP opt-in state, and BTSP enforcement mode; resolves ludoSpring GAP-06 ("TCP-only, no UDS") which was stale documentation — UDS has been unconditional since S23/S37

#### S43.4: Final Debt Sweep

- **tarpc one-way fire-and-forget** — `let _ = client.call(…)` in `TarpcAdapter::call_oneway_json` evolved to `if let Err(e) … { debug!(…) }` with structured `tracing` for production observability
- **`deny.toml` wildcard policy** — `wildcards = "warn"` → `"allow"` for workspace path dependencies (false-positive noise in monorepo layout; version wildcards remain caught by advisory/ban checks)

#### S43.3: async-trait Removal + DID Semantic Closure

- **`async-trait` dependency removed** — 6 direct usages replaced with manual `Pin<Box<dyn Future>>` desugaring via `BoxFuture` type alias; `ProtocolAdapter` remains object-safe (`Arc<dyn ProtocolAdapter>`) without the proc macro
- **DID → `public_key` semantic gap closed** — documented that `did:key:` strings are the canonical wire format for the `public_key` field in `crypto.verify_ed25519`; `BearDog` resolves `did:key:` → raw Ed25519 transparently; formally closed in `CRYPTO_MODEL.md`
- **Wire DTO docs** — `CryptoVerifyRequest.public_key` and `CryptoSignRequest.key_id` doc comments updated to reflect DID string semantics

#### S43.2: Lint Policy, Dependency Hygiene, Format Sweep

- **`#[allow(unused_imports)]` → `#[expect]`** in `metrics.rs` — aligned with project lint policy (prefer `#[expect]` over `#[allow]`)
- **`cargo update`** — all workspace dependencies updated to latest compatible semver; resolved RUSTSEC-2026-0007 (`opentelemetry_sdk` advisory)
- **`deny.toml`** — removed stale RUSTSEC-2026-0007 advisory ignore (resolved by dep update); updated evolution comments
- **`cargo fmt`** — applied across 6 files with formatting drift from prior sessions (signing.rs, signing_tests.rs, niche.rs, dehydration_ops.rs, capabilities.rs)

#### S43: Comprehensive Audit + Deep Debt Evolution

- **`CRYPTO_MODEL.md`** — canonical spec: rhizoCrypt delegates all asymmetric crypto to BearDog via IPC; Blake3 for internal integrity only
- **Shared `DiscoveryRegistry`** — `RhizoCrypt` struct holds `Arc<DiscoveryRegistry>` initialized once and shared across dehydration attestation + permanent storage commit; eliminated orphan per-call registries
- **`collect_attestations`** — uses `request_attestation()` for proper round-trip attestation (not manual `sign` + `verified: true`)
- **`niche.rs` `METHOD_CATALOG`** — single source of truth (`MethodSpec` struct) replaces 4× redundant lists (`CAPABILITIES`, `SEMANTIC_MAPPINGS`, `COST_ESTIMATES`, `CAPABILITY_DOMAINS`); derived via `LazyLock`
- **Prometheus export** — `infallible_write` helper replaced with idiomatic `let _ = writeln!()` pattern for `String` (infallible `fmt::Write`)
- **Shutdown error logging** — `let _ =` during graceful shutdown evolved to `if .is_err() { debug!(...) }` for traceability
- **`capability_registry.toml`** — domain mismatch fixed (`capability` → `capabilities` matching `METHOD_CATALOG`)

#### S43: Smart Test File Refactoring (>800 line files)

- **`service_integration.rs`** (960 → 231 + 173 + 310 + 268 LOC): split into `mod.rs`, `doctor.rs`, `client_and_config.rs`, `uds.rs`
- **`store_redb_tests_advanced.rs`** (861 → 594 + 272 LOC): coverage tests extracted to `store_redb_tests_coverage.rs`
- **`loamspine_http_tests.rs`** (858 → 303 + 512 LOC): wiremock tests extracted to `loamspine_http_tests_wiremock.rs`
- **`rhizocrypt_tests.rs`** (805 → 463 + 355 LOC): extended tests extracted to `rhizocrypt_tests_extended.rs`
- **`niche.rs`** (654 → 404 compact; 625 after rustfmt): `MethodSpec` + `METHOD_CATALOG` eliminated structural redundancy

#### S43: Documentation Refresh

- **README.md** — tests 1,512, coverage 93.88%, 170 `.rs` files, `METHOD_CATALOG` mention, `CRYPTO_MODEL.md` link, demo count 65
- **CONTEXT.md** — registry note corrected (28 methods in `METHOD_CATALOG`), file/line counts updated
- **`specs/00_SPECIFICATIONS_INDEX.md`** — added Security & Cryptography section with `CRYPTO_MODEL.md`
- **showcase `Cargo.toml`** — `tokio = "full"` → explicit features (ecoBin compile efficiency)
- **Test harness** — module-level `#![allow(dead_code)]` narrowed to targeted per-struct `#[allow]`

### Added

- `specs/CRYPTO_MODEL.md` — canonical crypto delegation pattern
