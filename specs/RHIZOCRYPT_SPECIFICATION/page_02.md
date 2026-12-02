# RHIZOCRYPT SPECIFICATION — page 2 of 2

## 6. Merkle Tree Structure

### 6.1 Tree Construction

RhizoCrypt uses a **positional Merkle tree** for efficient proofs:

```
                    Root
                   /    \
                  H01    H23
                 /  \   /   \
                H0  H1 H2   H3
                |   |   |    |
               V0  V1  V2   V3  (vertices in topological order)
```

The tree is constructed over vertices in **topological order** (parents before children).

### 6.2 Merkle Proof Structure

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MerkleProof {
    /// The vertex being proven
    pub vertex_id: VertexId,
    
    /// Position in the topological ordering
    pub position: usize,
    
    /// Sibling hashes from leaf to root
    pub siblings: Vec<(Direction, [u8; 32])>,
    
    /// The Merkle root this proof validates against
    pub root: MerkleRoot,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Direction {
    Left,
    Right,
}

impl MerkleProof {
    /// Verify this proof
    pub fn verify(&self, vertex: &RhizoVertex) -> bool {
        let mut current = vertex.compute_hash();
        
        for (direction, sibling) in &self.siblings {
            current = match direction {
                Direction::Left => hash_pair(sibling, &current),
                Direction::Right => hash_pair(&current, sibling),
            };
        }
        
        current == self.root.0
    }
}
```

---

## 7. Integration Points

### 7.1 Signing Provider Integration

RhizoCrypt relies on BearDog for identity and signing:

```rust
/// BearDog client interface for RhizoCrypt
pub trait SigningProvider {
    /// Resolve a DID to a public key
    async fn resolve_did(&self, did: &Did) -> Result<PublicKey, BearDogError>;
    
    /// Request a signature for an event
    async fn sign_event(
        &self,
        event: &RhizoVertex,
        key_id: &KeyId,
    ) -> Result<Signature, BearDogError>;
    
    /// Verify a signature
    async fn verify_signature(
        &self,
        data: &[u8],
        signature: &Signature,
        did: &Did,
    ) -> Result<bool, BearDogError>;
}
```

### 7.2 Permanent Storage Integration

RhizoCrypt commits to LoamSpine via the Dehydration Engine:

```rust
/// LoamSpine client interface for RhizoCrypt
pub trait PermanentStorageProvider {
    /// Commit a dehydration summary
    async fn commit(
        &self,
        summary: &DehydrationSummary,
        attestations: Vec<Attestation>,
    ) -> Result<LoamCommitRef, LoamError>;
    
    /// Verify a commit exists
    async fn verify_commit(&self, commit_ref: &LoamCommitRef) -> Result<bool, LoamError>;
}
```

### 7.3 Compute Provider Integration

RhizoCrypt receives events from ToadStool compute tasks:

```rust
/// ToadStool event source for RhizoCrypt
pub trait ToadStoolEventSource {
    /// Subscribe to compute events
    fn subscribe(&self, task_id: TaskId) -> impl Stream<Item = ComputeEvent>;
}

#[derive(Clone, Debug)]
pub enum ComputeEvent {
    TaskStarted { task_id: TaskId, worker: Did },
    TaskProgress { task_id: TaskId, progress: f32 },
    TaskCompleted { task_id: TaskId, result: PayloadRef },
    TaskFailed { task_id: TaskId, error: String },
}
```

---

## 8. API Specification

### 8.1 Pure Rust RPC (tarpc)

RhizoCrypt uses **tarpc** for RPC — no protobuf, no external code generation. The Rust compiler provides all type safety:

```rust
/// RhizoCrypt RPC service.
/// 
/// The `#[tarpc::service]` macro generates client and server code
/// from this Rust trait. All types are checked at compile time.
#[tarpc::service]
pub trait RhizoCryptRpc {
    // Session management
    async fn create_session(request: CreateSessionRequest) -> Result<SessionId, RpcError>;
    async fn get_session(session_id: SessionId) -> Result<SessionInfo, RpcError>;
    async fn list_sessions() -> Result<Vec<SessionInfo>, RpcError>;
    async fn discard_session(session_id: SessionId) -> Result<(), RpcError>;
    
    // Event operations
    async fn append_event(request: AppendEventRequest) -> Result<VertexId, RpcError>;
    async fn append_batch(requests: Vec<AppendEventRequest>) -> Result<Vec<VertexId>, RpcError>;
    
    // Query operations
    async fn get_vertex(session_id: SessionId, vertex_id: VertexId) -> Result<Vertex, RpcError>;
    async fn get_frontier(session_id: SessionId) -> Result<Vec<VertexId>, RpcError>;
    async fn query_vertices(request: QueryRequest) -> Result<Vec<Vertex>, RpcError>;
    
    // Merkle operations
    async fn get_merkle_root(session_id: SessionId) -> Result<MerkleRoot, RpcError>;
    async fn get_merkle_proof(session_id: SessionId, vertex_id: VertexId) -> Result<MerkleProof, RpcError>;
    
    // Slice operations
    async fn checkout_slice(request: CheckoutSliceRequest) -> Result<SliceId, RpcError>;
    async fn resolve_slice(slice_id: SliceId, session_id: SessionId) -> Result<(), RpcError>;
    
    // Dehydration
    async fn dehydrate(session_id: SessionId) -> Result<MerkleRoot, RpcError>;
    
    // Health
    async fn health() -> Result<HealthStatus, RpcError>;
}
```

**Why tarpc?**
- **Compile-time safety** — All types checked by rustc
- **No codegen** — No `.proto` files, no `protoc`
- **Pure Rust** — Matches ecoPrimals standards
- **Zero overhead** — Direct struct serialization

See [API_SPECIFICATION.md](./API_SPECIFICATION.md) for full details.

### 8.2 REST API (Optional, via discovery UPA)

```yaml
openapi: 3.0.0
info:
  title: RhizoCrypt API
  version: 1.0.0

paths:
  /sessions:
    post:
      summary: Create a new session
      requestBody:
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/CreateSessionRequest'
    get:
      summary: List sessions
      parameters:
        - name: state
          in: query
          schema:
            type: string
            enum: [active, committed, discarded]

  /sessions/{session_id}:
    get:
      summary: Get session details
    delete:
      summary: Resolve/discard session

  /sessions/{session_id}/events:
    post:
      summary: Append event
    get:
      summary: List events (with pagination)

  /sessions/{session_id}/merkle:
    get:
      summary: Get Merkle root
    
  /sessions/{session_id}/proof/{vertex_id}:
    get:
      summary: Generate Merkle proof for vertex
```

---

## 9. Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| Event append latency | < 1ms | p99, single event |
| Batch append throughput | > 10,000 events/sec | Per session |
| DAG traversal | < 10ms | Full session, 100k vertices |
| Merkle root computation | < 100ms | 100k vertices |
| Proof generation | < 1ms | Single vertex |
| Memory per session | < 100 MB | 100k vertices |
| Session GC | < 1s | Per expired session |

---

## 10. Security Considerations

### 10.1 Tamper Evidence

- All vertices are content-addressed (hash includes parents)
- Modification of any vertex changes all descendant hashes
- Merkle proofs allow verification without full DAG

### 10.2 Optional Signing

- Critical events can require BearDog signatures
- Signature requirements are configurable per session type
- Missing required signatures prevent session resolution

### 10.3 Access Control

- Sessions can be private (single agent) or collaborative (multiple agents)
- BearDog policies govern who can append to which sessions
- Read access can be more permissive than write access

### 10.4 Denial of Service

- Per-session vertex limits prevent unbounded growth
- Per-agent rate limiting at the ingester
- Automatic session timeout prevents zombie sessions

---

## 11. Implementation Status

### Phase 1: Core Engine — Complete
- [x] Vertex and Session data structures (`vertex.rs`, `session.rs`)
- [x] In-memory DAG store (`store.rs`)
- [x] Event ingestion with BLAKE3 content addressing
- [x] Session lifecycle management (create → grow → resolve → commit/discard/expire)
- [x] Lock-free concurrency via DashMap
- [x] Niche self-knowledge pattern (`niche.rs`)

### Phase 2: Storage Backends — Complete
- [x] `InMemoryDagStore` (default for ephemeral workloads)
- [x] `RedbDagStore` — Pure Rust, ACID, MVCC, ecoBin compliant (production)
- [x] `DagBackend` enum dispatches at startup based on config
- [x] Content-addressed payload store (`InMemoryPayloadStore`)

### Phase 3: Merkle Trees — Complete
- [x] Merkle tree construction (`MerkleRoot::compute`)
- [x] Proof generation (`MerkleProof::generate`)
- [x] Proof verification (`MerkleProof::verify`)

### Phase 4: Dehydration — Complete
- [x] Dehydration summary generation with attestation support
- [x] Capability-based permanent storage commit (discovers any provider)
- [x] Provenance notification (non-fatal)
- [x] GC/TTL background sweeper (`gc_sweep`, `spawn_gc_sweeper`)

### Phase 5: Integration — Complete
- [x] Capability-based signing client (any provider, not vendor-specific)
- [x] Capability-based compute client (ToadStool or any GPU provider)
- [x] Capability-based storage client (NestGate or any content store)
- [x] Capability-based provenance client (sweetGrass or any attribution provider)
- [x] Songbird discovery registration + heartbeat
- [x] 4-tier fallback discovery (env → XDG → /run → /tmp)
- [x] MCP tools.list + tools.call for AI coordination (Squirrel)

### Phase 6: IPC & Protocol — Complete
- [x] JSON-RPC 2.0 handler with 28 methods across 8 domains
- [x] tarpc binary RPC service
- [x] `normalize_method()` for backward-compatible routing
- [x] 4-format capability response parsing
- [x] ~~`CircuitBreaker` and `RetryPolicy`~~ (removed Wave 149b — dead code, never wired into adapters)
- [x] `DispatchOutcome<T>` for structured error handling

### Phase 7: Quality & Hardening — Active
- [x] 1,832 tests, clippy-clean, fmt-clean, docs-clean
- [x] 3 fuzz targets (merkle, session builder, vertex CBOR)
- [x] 5 chaos test suites
- [x] proptest for IPC protocol invariants
- [x] `#[forbid(unsafe_code)]` (non-test), `#[deny(unwrap_used, expect_used)]`
- [x] `cargo-deny` supply chain audit
- [x] Achieve 90%+ line coverage (CI gated) — 93.83%
- [x] Streaming/NDJSON for long-running operations (`StreamItem`, `event.append_batch`)
- [ ] `Arc<str>` for hot-path identifiers (zero-copy evolution)

---

## 12. References

- [W3C PROV-DM](https://www.w3.org/TR/prov-dm/) — Provenance Data Model
- [IPLD DAG-CBOR](https://ipld.io/specs/codecs/dag-cbor/) — Content-addressed data structures
- [Merkle Trees](https://en.wikipedia.org/wiki/Merkle_tree) — Cryptographic verification
- [BearDog Specification](../../bearDog/specs/) — Identity and signing
- [LoamSpine Specification](../../loamSpine/specs/) — Permanent storage

---

## Appendix A: Example Session Flow (Gaming)

```
1. Player joins match
   → CreateSession(type: "tarkov_raid", config: {...})
   → SessionId: "raid-abc123"

2. Player loots item
   → AppendEvent(session: "raid-abc123", event: ItemLoot {
       item: "ak-47-uuid",
       location: (x: 100, y: 50, z: 0)
     })
   → VertexId: "v1"

3. Player trades item to teammate
   → AppendEvent(session: "raid-abc123", event: ItemTransfer {
       item: "ak-47-uuid",
       from: "did:key:player1",
       to: "did:key:player2"
     }, parents: ["v1"])
   → VertexId: "v2"

4. Match ends, player extracts
   → AppendEvent(session: "raid-abc123", event: Extraction {
       agent: "did:key:player1",
       inventory: ["pistol-uuid", "medkit-uuid"]
     })
   → VertexId: "v100"

5. Session resolves
   → ResolveSession(session: "raid-abc123", outcome: Success)
   → Dehydrate → LoamSpine commit
   → Items in extraction gain permanent provenance

6. Later: Item verification
   → Query LoamSpine for "ak-47-uuid"
   → Verify Merkle proof traces to valid raid
   → Item is legitimate
```

---

*RhizoCrypt: The memory that knows when to forget.*

