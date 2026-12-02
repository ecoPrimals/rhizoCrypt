# RHIZOCRYPT SPECIFICATION — page 1 of 2

# RhizoCrypt — Ephemeral Data Graph Specification

**Version:** 0.3.0  
**Status:** Architectural Specification  
**Author:** ecoPrimals Project  
**Date:** April 2026  
**License:** AGPL-3.0-or-later  

---

## Core Standards

### Pure Rust
RhizoCrypt follows the ecoPrimals commitment to pure Rust:
- **No protobuf** — tarpc for RPC with compile-time type safety
- **No unsafe** — `unsafe_code = "deny"` workspace-wide, `forbid` in non-test builds
- **Lean into rustc** — The compiler is our ally

### Primal Sovereignty
- **Data ownership** — Session creator owns all vertices
- **Consent-based** — Agent DIDs recorded on every event
- **Cryptographic audit** — Full DAG preserved until resolution
- **Selective forgetting** — Only dehydrated summaries persist

### Human Dignity
- **Ephemeral by default** — Working memory, not surveillance
- **User control** — Sessions owned by creators
- **No vendor lock-in** — Pure Rust, open protocols

---

## Abstract

RhizoCrypt is the ephemeral working memory layer of the ecoPrimals ecosystem. Named after the **rhizome**—the branching, underground fungal network that connects forest ecosystems—RhizoCrypt is a Directed Acyclic Graph (DAG) designed to capture high-frequency, complex, non-linear events during active sessions.

Unlike traditional storage systems that attempt to preserve everything, RhizoCrypt embraces a **Philosophy of Forgetting**: most data should be temporary. Only what matters is committed to the permanent record (LoamSpine). The DAG branches, explores, and eventually resolves—either collapsing into a new permanent state or returning to its origin unchanged.

RhizoCrypt provides the cryptographic integrity and provenance tracking necessary for trust, while being cheap enough to capture everything and ephemeral enough to scale indefinitely.

---

## 0. Biological Model: The Rhizome

RhizoCrypt's architecture is modeled on fungal rhizomes—the branching, exploratory networks that:

- **Branch freely** — Exploring multiple paths simultaneously
- **Connect distant nodes** — Linking disparate events across time and space
- **Transfer nutrients** — Moving value and state between connected entities
- **Eventually fruit or decompose** — Resolving into permanence (LoamSpine) or gracefully expiring

```
         ┌──○──┐                    The Rhizome Model
         │     │
    ○────┼──○──┼────○              ○ = Event vertex
         │     │                    │ = DAG edge
    ○────┼──○──┼────○              The network explores,
         │     │                    branches, and eventually
         └──○──┘                    resolves to the Loam layer
             │
             ▼
    ═══════════════════            LoamSpine (the slow, anaerobic layer)
```

This biological metaphor is not decorative—it informs every architectural decision:

| Rhizome Property | RhizoCrypt Implementation |
|------------------|---------------------------|
| Branching growth | DAG structure with multiple parents/children |
| Nutrient transfer | Slice lending between entities |
| Decomposition | Session expiration and garbage collection |
| Fruiting bodies | Dehydration summaries committed to LoamSpine |
| Mycorrhizal networks | Cross-session and cross-spine slice routing |

---

## 1. Core Principles

### 1.1 Designed to Be Forgotten

RhizoCrypt is **not** permanent storage. It is working memory. A RhizoCrypt session has a defined lifecycle:

1. **Creation** — A new DAG is spawned for a session
2. **Growth** — Events are appended as vertices, linked by edges
3. **Resolution** — The session concludes (success, failure, or timeout)
4. **Dehydration** — Important results are committed to LoamSpine
5. **Expiration** — The DAG is garbage collected

This lifecycle is fundamental. Systems that remember everything eventually collapse under their own weight. RhizoCrypt solves for infinite scalability by embracing selective forgetting.

### 1.2 Integrity Without Permanence

Every vertex in a RhizoCrypt DAG is:
- **Content-addressed** — Identified by the hash of its contents
- **Cryptographically linked** — References parent vertices by hash
- **Optionally signed** — BearDog identities can attest to events

This provides tamper-evidence and provenance *during* the session, even though the data will eventually be discarded.

### 1.3 The Raid Analogy

The Escape from Tarkov analogy illustrates the model:

- **RhizoCrypt** tracks every chaotic event *within* a raid:
  - Player movements and positions
  - Items looted, dropped, traded
  - Shots fired, damage dealt
  - Deaths, extractions, disconnections
  
- **LoamSpine** receives the *validated extraction*:
  - Final inventory delta
  - XP gained
  - Reputation changes
  - Proof of legitimate acquisition

Items without valid DAG history are rejected. This is anti-cheat built into the architecture—provenance is not optional, it's structural.

---

## 2. Slice Semantics & Resolution Routing

The power of the RhizoCrypt/LoamSpine layering comes from **slice semantics**—the ability to "check out" a portion of linear state into the DAG for asynchronous operations, with granular control over how that slice resolves.

### 2.1 What is a Slice?

A **slice** is a reference to a LoamSpine entry (or range of entries) that is temporarily "lifted" into a RhizoCrypt DAG for manipulation. The slice carries:

- **Origin anchor** — The LoamSpine entry/entries it references
- **Slice mode** — How the slice can be used and resolved
- **Resolution route** — Where the slice returns upon DAG resolution

```rust
/// A slice of LoamSpine state lifted into RhizoCrypt
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoamSlice {
    /// Unique slice identifier
    pub slice_id: SliceId,
    
    /// The LoamSpine entry this slice references
    pub origin: SliceOrigin,
    
    /// Slice mode (determines resolution behavior)
    pub mode: SliceMode,
    
    /// Resolution routing configuration
    pub resolution_route: ResolutionRoute,
    
    /// Current holder of the slice
    pub holder: Did,
    
    /// Original owner (for consignment/loan modes)
    pub owner: Did,
    
    /// Expiration (for time-limited slices)
    pub expires: Option<Timestamp>,
    
    /// Slice-specific constraints
    pub constraints: SliceConstraints,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SliceOrigin {
    /// Source spine
    pub spine_id: SpineId,
    /// Entry hash (or range)
    pub entry: EntryHash,
    /// Certificate ID (if slice is of a certificate)
    pub certificate: Option<CertificateId>,
}
```

### 2.2 Slice Modes

Different use cases require different slice behaviors:

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SliceMode {
    /// COPY: Local use only, cannot lineage back up
    /// Use case: Give a friend a game to play locally, no network effects
    Copy {
        /// Whether the copy can be further copied
        allow_recopy: bool,
    },
    
    /// CONSIGNMENT: Temporary possession, ownership never transfers
    /// Use case: Auction house holds item until sale, then routes to buyer
    Consignment {
        /// The consignee (temporary holder)
        consignee: Did,
        /// Conditions that trigger resolution
        resolution_triggers: Vec<ResolutionTrigger>,
    },
    
    /// LOAN: Borrower has use rights, auto-returns on expiry/condition
    /// Use case: Lend game to friend for weekend
    Loan {
        /// Loan terms
        terms: LoanTerms,
        /// Whether borrower can sub-loan
        allow_subloan: bool,
    },
    
    /// ESCROW: Held pending multi-party agreement
    /// Use case: Trade between players, both items held until both confirm
    Escrow {
        /// Parties involved
        parties: Vec<Did>,
        /// Required confirmations for release
        required_confirmations: usize,
    },
    
    /// WAYPOINT: Anchors to holder's local spine, then returns
    /// Use case: Friend's local spine tracks their use, then resolves back
    Waypoint {
        /// The waypoint spine
        waypoint_spine: SpineId,
        /// Return conditions
        return_conditions: ReturnConditions,
    },
    
    /// TRANSFER: Full ownership transfer on resolution
    /// Use case: Sale, gift, permanent transfer
    Transfer {
        /// New owner on resolution
        new_owner: Did,
    },
}
```

### 2.3 Resolution Routing

When a DAG containing slices resolves, each slice follows its **resolution route**:

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ResolutionRoute {
    /// Return to origin spine unchanged
    ReturnToOrigin,
    
    /// Commit new state to origin spine
    CommitToOrigin { 
        new_state: EntryType,
    },
    
    /// Route to a different spine (for transfers)
    RouteToSpine { 
        target_spine: SpineId,
        entry_type: EntryType,
    },
    
    /// Route through waypoint, then back to origin
    WaypointReturn {
        waypoint_spine: SpineId,
        waypoint_entry: EntryType,
        origin_update: Option<EntryType>,
    },
    
    /// Conditional routing based on resolution outcome
    Conditional {
        conditions: Vec<ConditionalRoute>,
        default: Box<ResolutionRoute>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConditionalRoute {
    /// Condition that triggers this route
    pub condition: ResolutionCondition,
    /// Route to take if condition is met
    pub route: ResolutionRoute,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ResolutionCondition {
    /// DAG resolved with success outcome
    Success,
    /// DAG resolved with failure/rollback
    Rollback,
    /// Specific event occurred in DAG
    EventOccurred { event_type: String },
    /// Timeout expired
    Timeout,
    /// External trigger (e.g., auction ended)
    ExternalTrigger { trigger_id: String },
}
```

### 2.4 Example: Auction Consignment

```
SELLER's LoamSpine                          AUCTION HOUSE
═══════════════►                                  │
      │                                           │
      │ CertificateId: "rare-sword-001"           │
      │                                           │
      └──── Slice (mode: Consignment) ───────────►│
                                                  │
                                            ┌─────┴─────┐
                                            │ RhizoCrypt │
                                            │   (DAG)    │
                                            │            │
                                            │  Bidding   │
                                            │  events... │
                                            └─────┬─────┘
                                                  │
                              ┌───────────────────┴────────────────────┐
                              │                                        │
                         [SOLD]                                   [NO SALE]
                              │                                        │
                              ▼                                        ▼
                    BUYER's LoamSpine                         SELLER's LoamSpine
                    ═══════════════►                          (slice returns)
                    (new certificate entry)

Resolution Routing:
  - If sold: Route slice to buyer's spine with Transfer entry
  - If no sale: Return slice to origin unchanged
  - Throughout: Seller can USE the item (play with sword) via DAG until resolution
```

### 2.5 Example: Waypoint Lending

```
ALICE's LoamSpine                    BOB's Waypoint Spine
═══════════════►                     ═══════════════►
      │                                    │
      │ GameKey: "hl3-001"                 │
      │                                    │
      └──── Slice (mode: Waypoint) ────────┤
                                           │
                                     ┌─────┴─────┐
                                     │ Bob's DAG │
                                     │           │
                                     │ PlayTime  │
                                     │ Achieves  │
                                     │ SaveGames │
                                     └─────┬─────┘
                                           │
                                           ▼
                                     Bob's Waypoint Spine
                                     ═══════════════►
                                     (anchors Bob's usage)
                                           │
                                           │ Return DAG
                                           ▼
ALICE's LoamSpine                          │
═══════════════►◄──────────────────────────┘
(updated with usage record,
 or unchanged if no permanent changes)

Key insight: Bob's local spine is a "waypoint" that:
  1. Provides local lineage for Bob's usage
  2. Cannot propagate upward to Alice's "parent" spines
  3. Returns to Alice's spine on resolution
  4. Alice retains ownership throughout
```

### 2.6 Copy Slices (Disconnected Local Use)

The **Copy** slice mode enables local use without any lineage connection back to the origin:

```
OWNER's LoamSpine                     FRIEND's Local System
═══════════════►                      ══════════════════════
      │                                      │
      │ Asset: "game-key-001"                │
      │                                      │
      └──── Copy Slice ──────────────────────┤
             (disconnected)                  │
                                       ┌─────┴─────┐
                                       │  LOCAL    │
                                       │  STORAGE  │
                                       │           │
                                       │ (no spine,│
                                       │  no DAG)  │
                                       └───────────┘
                                             │
                                             ▼
                                       Works locally,
                                       cannot verify
                                       against network,
                                       cannot transfer
```

**Use cases for Copy slices:**
- Giving a friend a game to play offline
- Sharing a document for personal reference
- Providing data for local analysis without provenance requirements

**Limitations of Copy slices:**
- Cannot be verified against the network (no Merkle proof)
- Cannot be transferred to third parties with provenance
- Cannot be returned with usage history
- Does not update owner's spine in any way

```rust
impl SliceMode {
    /// Create a disconnected copy for local use
    pub fn copy(allow_recopy: bool) -> Self {
        SliceMode::Copy { allow_recopy }
    }
    
    /// Check if this slice can lineage back to origin
    pub fn can_lineage_back(&self) -> bool {
        match self {
            SliceMode::Copy { .. } => false,  // Disconnected
            _ => true,  // All other modes can resolve back
        }
    }
}
```

### 2.7 The Rhizo-Loam Layer Cake

The complete layering model:

```
════════════════════════════════════════════════════════════════════
                    THE RHIZO-LOAM LAYER CAKE
════════════════════════════════════════════════════════════════════

        ┌─────────────────────────────────────────────────────┐
        │                  gAIa COMMONS                       │
        │           (Global permanent anchor)                 │
        └─────────────────────────┬───────────────────────────┘
                                  │
        ┌─────────────────────────┼───────────────────────────┐
        │                         │                           │
        ▼                         ▼                           ▼
    ┌────────┐              ┌────────┐                  ┌────────┐
    │ Spine A│              │ Spine B│                  │ Spine C│
    │(Linear)│              │(Linear)│                  │(Linear)│
    └───┬────┘              └───┬────┘                  └───┬────┘
        │                       │                           │
        │ LOAM LAYER ═══════════╪═══════════════════════════╪═════
        │ (Permanent)           │                           │
        │                       │                           │
        ▼                       ▼                           ▼
    ┌────────┐              ┌────────┐                  ┌────────┐
    │  DAG   │◄────────────►│  DAG   │◄────────────────►│  DAG   │
    │(Branch)│   slice      │(Branch)│    slice         │(Branch)│
    └────────┘   transit    └────────┘    transit       └────────┘
        │                       │                           │
        │ RHIZO LAYER ══════════╪═══════════════════════════╪═════
        │ (Ephemeral)           │                           │
        │                       │                           │
        ▼                       ▼                           ▼
    ┌────────┐              ┌────────┐                  ┌────────┐
    │Waypoint│              │Waypoint│                  │Waypoint│
    │ Spine  │              │ Spine  │                  │ Spine  │
    └────────┘              └────────┘                  └────────┘
        │                       │                           │
        │ WAYPOINT LAYER ═══════╪═══════════════════════════╪═════
        │ (Local permanence,    │                           │
        │  no upward propagation)                           │
        
════════════════════════════════════════════════════════════════════
```

**Layer semantics:**

| Layer | Persistence | Propagation | Purpose |
|-------|-------------|-------------|---------|
| gAIa Commons | Eternal | Global | SOVEREIGN SCIENCE anchor |
| Canonical Spines | Permanent | Federated | Personal/org truth |
| RhizoCrypt DAGs | Ephemeral | N/A (working memory) | Async operations |
| Waypoint Spines | Local permanent | **No upward** | Borrowed state tracking |

### 2.8 Slice Constraints

Slices can carry constraints that limit their use:

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SliceConstraints {
    /// Maximum duration the slice can exist
    pub max_duration: Option<Duration>,
    
    /// Geographic restrictions
    pub geo_fence: Option<GeoFence>,
    
    /// Allowed operations on the slice
    pub allowed_operations: HashSet<OperationType>,
    
    /// Forbidden operations
    pub forbidden_operations: HashSet<OperationType>,
    
    /// Whether slice can be re-sliced (sub-lending)
    pub allow_reslice: bool,
    
    /// Maximum depth of re-slicing
    pub max_reslice_depth: Option<u32>,
    
    /// Required attestations for certain operations
    pub attestation_requirements: HashMap<OperationType, AttestationRequirement>,
}
```

---

## 3. Data Model

### 3.1 Vertex Structure

```rust
/// A single event in the RhizoCrypt DAG
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RhizoVertex {
    /// Content-addressed identifier (Blake3 hash of canonical form)
    pub id: VertexId,
    
    /// References to parent vertices (empty for genesis)
    pub parents: Vec<VertexId>,
    
    /// Timestamp of vertex creation (monotonic within session)
    pub timestamp: Timestamp,
    
    /// The agent that created this vertex (BearDog DID)
    pub agent: Option<Did>,
    
    /// Event type (domain-specific)
    pub event_type: EventType,
    
    /// Event payload (domain-specific, content-addressed)
    pub payload: PayloadRef,
    
    /// Optional cryptographic signature from agent
    pub signature: Option<Signature>,
    
    /// Merkle proof of inclusion (populated after commit)
    pub merkle_proof: Option<MerkleProof>,
}

/// Content-addressed vertex identifier
pub type VertexId = [u8; 32]; // Blake3 hash

/// Reference to payload (stored separately for efficiency)
pub type PayloadRef = [u8; 32]; // Blake3 hash of payload
```

### 3.2 Session Structure

```rust
/// A RhizoCrypt session (the complete DAG)
#[derive(Clone, Debug)]
pub struct RhizoSession {
    /// Unique session identifier
    pub session_id: SessionId,
    
    /// Session type (game_match, experiment, collaboration, etc.)
    pub session_type: SessionType,
    
    /// Genesis timestamp
    pub created_at: Timestamp,
    
    /// Session configuration
    pub config: SessionConfig,
    
    /// All vertices in the DAG (indexed by VertexId)
    pub vertices: HashMap<VertexId, RhizoVertex>,
    
    /// Frontier vertices (tips of the DAG with no children)
    pub frontier: HashSet<VertexId>,
    
    /// Genesis vertices (roots with no parents)
    pub genesis: HashSet<VertexId>,
    
    /// Session state
    pub state: SessionState,
    
    /// Merkle root (computed lazily, cached)
    merkle_root: Option<MerkleRoot>,
}

#[derive(Clone, Debug)]
pub struct SessionConfig {
    /// Maximum session duration before forced resolution
    pub max_duration: Duration,
    
    /// Maximum vertices before forced commit
    pub max_vertices: usize,
    
    /// Payload storage backend
    pub payload_store: PayloadStoreConfig,
    
    /// Automatic dehydration settings
    pub dehydration: DehydrationConfig,
    
    /// Required signatures for certain event types
    pub signature_requirements: SignatureRequirements,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SessionState {
    /// Actively accepting events
    Active,
    
    /// Preparing for resolution
    Resolving,
    
    /// Committed to LoamSpine, awaiting garbage collection
    Committed { loam_ref: LoamCommitRef },
    
    /// Discarded without commit (failed, timed out, etc.)
    Discarded { reason: DiscardReason },
    
    /// Garbage collected
    Expired,
}
```

### 3.3 Event Types

Event types are domain-specific and extensible:

```rust
/// Core event types (extensible per domain)
#[derive(Clone, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EventType {
    // === Session Lifecycle ===
    SessionStart { metadata: SessionMetadata },
    SessionEnd { outcome: SessionOutcome },
    
    // === Agent Actions ===
    AgentJoin { agent: Did, role: AgentRole },
    AgentLeave { agent: Did, reason: LeaveReason },
    AgentAction { agent: Did, action: Action },
    
    // === Data Operations ===
    DataCreate { data_ref: PayloadRef, schema: SchemaRef },
    DataModify { data_ref: PayloadRef, delta: DeltaRef },
    DataDelete { data_ref: PayloadRef },
    DataTransfer { data_ref: PayloadRef, from: Did, to: Did },
    
    // === Gaming Domain ===
    GameEvent { event: GameEventPayload },
    ItemLoot { item: ItemRef, location: Location },
    ItemDrop { item: ItemRef, location: Location },
    ItemTransfer { item: ItemRef, from: Did, to: Did },
    Combat { attacker: Did, target: Did, outcome: CombatOutcome },
    Extraction { agent: Did, inventory: Vec<ItemRef> },
    
    // === Scientific Domain ===
    ExperimentStart { protocol: ProtocolRef },
    Observation { data: PayloadRef, instrument: InstrumentRef },
    Analysis { input: Vec<PayloadRef>, output: PayloadRef },
    Result { data: PayloadRef, confidence: f64 },
    
    // === Collaboration Domain ===
    DocumentEdit { doc: DocRef, delta: DeltaRef, cursor: Position },
    CommentAdd { doc: DocRef, comment: CommentRef },
    ApprovalGrant { doc: DocRef, approver: Did },
    
    // === Custom Domain ===
    Custom { domain: String, type_name: String, payload: PayloadRef },
}
```

---

## 4. Architecture

### 4.1 Component Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                      RhizoCrypt Service                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐ │
│  │   Session   │  │   Event     │  │      Dehydration        │ │
│  │   Manager   │  │   Ingester  │  │        Engine           │ │
│  └──────┬──────┘  └──────┬──────┘  └───────────┬─────────────┘ │
│         │                │                      │               │
│         ▼                ▼                      ▼               │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                    DAG Store                               │ │
│  │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐      │ │
│  │  │Session 1│  │Session 2│  │Session 3│  │   ...   │      │ │
│  │  └─────────┘  └─────────┘  └─────────┘  └─────────┘      │ │
│  └───────────────────────────────────────────────────────────┘ │
│                            │                                    │
│                            ▼                                    │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                   Payload Store                            │ │
│  │           (Content-Addressed Blob Storage)                 │ │
│  └───────────────────────────────────────────────────────────┘ │
│                            │                                    │
└────────────────────────────┼────────────────────────────────────┘
                             │
        ┌────────────────────┼────────────────────┐
        │                    │                    │
        ▼                    ▼                    ▼
   ┌─────────┐         ┌──────────┐        ┌───────────┐
   │ BearDog │         │LoamSpine │        │ ToadStool │
   │   🐻    │         │   🦴     │        │    🍄     │
   │ Signing │         │ Commits  │        │  Events   │
   └─────────┘         └──────────┘        └───────────┘
```

### 4.2 Session Manager

The Session Manager handles the lifecycle of RhizoCrypt sessions:

```rust
/// Session Manager API
pub trait SessionManager {
    /// Create a new session
    async fn create_session(
        &self,
        session_type: SessionType,
        config: SessionConfig,
        initiator: Did,
    ) -> Result<SessionHandle, RhizoError>;
    
    /// Get an active session by ID
    async fn get_session(&self, id: SessionId) -> Result<SessionHandle, RhizoError>;
    
    /// List active sessions (with optional filters)
    async fn list_sessions(&self, filter: SessionFilter) -> Result<Vec<SessionSummary>, RhizoError>;
    
    /// Force resolution of a session
    async fn resolve_session(
        &self,
        id: SessionId,
        outcome: SessionOutcome,
    ) -> Result<ResolutionReceipt, RhizoError>;
    
    /// Garbage collect expired sessions
    async fn gc(&self) -> Result<GcStats, RhizoError>;
}
```

### 4.3 Event Ingester

The Event Ingester provides the high-performance append path:

```rust
/// Event Ingester API
pub trait EventIngester {
    /// Append an event to a session
    async fn append(
        &self,
        session: SessionId,
        event: EventType,
        payload: Option<Bytes>,
        parents: Option<Vec<VertexId>>, // Auto-detected if None
        signature: Option<Signature>,
    ) -> Result<VertexId, RhizoError>;
    
    /// Batch append (for high-throughput scenarios)
    async fn append_batch(
        &self,
        session: SessionId,
        events: Vec<EventBatch>,
    ) -> Result<Vec<VertexId>, RhizoError>;
    
    /// Subscribe to session events (for real-time sync)
    fn subscribe(&self, session: SessionId) -> impl Stream<Item = RhizoVertex>;
}
```

### 4.4 Dehydration Engine

The Dehydration Engine handles the transition from RhizoCrypt to LoamSpine:

```rust
/// Dehydration Engine API
pub trait DehydrationEngine {
    /// Compute the Merkle root of a session
    async fn compute_merkle_root(&self, session: SessionId) -> Result<MerkleRoot, RhizoError>;
    
    /// Generate a dehydration summary for LoamSpine commit
    async fn dehydrate(
        &self,
        session: SessionId,
        config: DehydrationConfig,
    ) -> Result<DehydrationSummary, RhizoError>;
    
    /// Commit dehydrated summary to LoamSpine
    async fn commit_to_loam(
        &self,
        summary: DehydrationSummary,
        loam: &impl PermanentStorageProvider,
    ) -> Result<LoamCommitRef, RhizoError>;
    
    /// Generate Merkle proof for a specific vertex
    async fn generate_proof(
        &self,
        session: SessionId,
        vertex: VertexId,
    ) -> Result<MerkleProof, RhizoError>;
}

#[derive(Clone, Debug)]
pub struct DehydrationSummary {
    /// Session metadata
    pub session_id: SessionId,
    pub session_type: SessionType,
    pub created_at: Timestamp,
    pub resolved_at: Timestamp,
    pub outcome: SessionOutcome,
    
    /// Cryptographic summary
    pub merkle_root: MerkleRoot,
    pub vertex_count: usize,
    pub payload_bytes: usize,
    
    /// Extracted results (domain-specific)
    pub results: Vec<ResultEntry>,
    
    /// Agent participation summary
    pub agents: Vec<AgentSummary>,
    
    /// Signatures attesting to the summary
    pub attestations: Vec<Attestation>,
}
```

---

## 5. Storage Model

### 5.1 DAG Storage

RhizoCrypt sessions are stored in a fast, ephemeral store optimized for:
- High write throughput (thousands of events/second)
- Efficient parent lookups (DAG traversal)
- TTL-based expiration

**Recommended backends:**
- **In-memory** — For short sessions with high throughput
- **redb** — Default persistent backend (100% Pure Rust, ACID, MVCC, ecoBin compliant)

```rust
/// DAG Store trait
pub trait DagStore: Send + Sync {
    /// Store a vertex
    async fn put_vertex(&self, session: SessionId, vertex: RhizoVertex) -> Result<(), StoreError>;
    
    /// Get a vertex by ID
    async fn get_vertex(&self, session: SessionId, id: VertexId) -> Result<Option<RhizoVertex>, StoreError>;
    
    /// Get vertices by parent (for DAG traversal)
    async fn get_children(&self, session: SessionId, parent: VertexId) -> Result<Vec<VertexId>, StoreError>;
    
    /// Get frontier vertices
    async fn get_frontier(&self, session: SessionId) -> Result<Vec<VertexId>, StoreError>;
    
    /// Iterate all vertices in a session
    fn iter_session(&self, session: SessionId) -> impl Stream<Item = RhizoVertex>;
    
    /// Delete a session (for GC)
    async fn delete_session(&self, session: SessionId) -> Result<(), StoreError>;
}
```

### 5.2 Payload Storage

Large payloads are stored separately and referenced by hash:

```rust
/// Payload Store trait (content-addressed)
pub trait PayloadStore: Send + Sync {
    /// Store a payload, returns content hash
    async fn put(&self, data: Bytes) -> Result<PayloadRef, StoreError>;
    
    /// Get a payload by hash
    async fn get(&self, hash: PayloadRef) -> Result<Option<Bytes>, StoreError>;
    
    /// Check existence without fetching
    async fn exists(&self, hash: PayloadRef) -> Result<bool, StoreError>;
    
    /// Delete payloads not referenced by any active session
    async fn gc(&self, active_refs: &HashSet<PayloadRef>) -> Result<GcStats, StoreError>;
}
```

---

