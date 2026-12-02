# SLICE SEMANTICS — page 2 of 2

## 6. Slice Constraints

```rust
/// Constraints on slice usage
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct SliceConstraints {
    /// Maximum duration the slice can exist
    pub max_duration: Option<Duration>,
    
    /// Geographic restrictions
    pub geo_fence: Option<GeoFence>,
    
    /// Allowed operations
    pub allowed_operations: Option<HashSet<String>>,
    
    /// Forbidden operations
    pub forbidden_operations: HashSet<String>,
    
    /// Whether slice can be re-sliced (sub-lending)
    pub allow_reslice: bool,
    
    /// Maximum depth of re-slicing
    pub max_reslice_depth: Option<u32>,
    
    /// Current reslice depth
    pub current_reslice_depth: u32,
    
    /// Required attestations for certain operations
    pub attestation_requirements: HashMap<String, Vec<Did>>,
}

impl SliceConstraints {
    /// Check if an operation is allowed
    pub fn is_operation_allowed(&self, operation: &str) -> bool {
        // Check forbidden list first
        if self.forbidden_operations.contains(operation) {
            return false;
        }
        
        // If allowed list exists, operation must be in it
        if let Some(allowed) = &self.allowed_operations {
            return allowed.contains(operation);
        }
        
        // Default: allowed
        true
    }
    
    /// Check if reslicing is allowed
    pub fn can_reslice(&self) -> bool {
        if !self.allow_reslice {
            return false;
        }
        
        if let Some(max_depth) = self.max_reslice_depth {
            return self.current_reslice_depth < max_depth;
        }
        
        true
    }
    
    /// Create constraints for a re-slice
    pub fn for_reslice(&self) -> Self {
        Self {
            current_reslice_depth: self.current_reslice_depth + 1,
            ..self.clone()
        }
    }
}
```

---

## 7. Waypoint Spine Semantics

Waypoint spines are a special type of LoamSpine that:
- Can anchor slices from other spines
- Provide local permanence for borrowed state
- **Cannot propagate upward** to parent spines or global commons

### 7.1 Propagation Policy

```rust
/// Policy for propagating waypoint operations
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub enum PropagationPolicy {
    /// Never propagate to origin/upstream
    #[default]
    Never,
    
    /// Propagate summary only (e.g., "used for 10 hours")
    SummaryOnly,
    
    /// Propagate specific event types only
    Selective {
        allowed_types: Vec<String>,
    },
    
    /// Full propagation (rare, requires explicit consent)
    Full {
        require_owner_signature: bool,
    },
}

impl PropagationPolicy {
    /// Check if a specific event can propagate
    pub fn can_propagate(&self, event_type: &str) -> bool {
        match self {
            Self::Never => false,
            Self::SummaryOnly => false, // Only summary, not individual events
            Self::Selective { allowed_types } => allowed_types.contains(&event_type.to_string()),
            Self::Full { .. } => true,
        }
    }
}
```

### 7.2 Waypoint Entry Types

When a slice anchors at a waypoint, special entries are created:

```rust
/// Entry types for waypoint spines (in LoamSpine)
pub enum WaypointEntryType {
    /// Slice arrives at this waypoint
    SliceAnchor {
        slice_id: SliceId,
        origin_spine: SpineId,
        origin_entry: EntryHash,
        terms: LoanTerms,
    },
    
    /// Operation performed on anchored slice
    SliceOperation {
        slice_id: SliceId,
        operation: String,
        payload: Option<PayloadRef>,
    },
    
    /// Slice departs this waypoint
    SliceDeparture {
        slice_id: SliceId,
        reason: DepartureReason,
        destination: ResolutionRoute,
        summary: WaypointSummary,
    },
}

/// Summary of waypoint operations
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WaypointSummary {
    /// Total duration at waypoint
    pub duration: Duration,
    
    /// Number of operations performed
    pub operation_count: u64,
    
    /// Operation types performed
    pub operation_types: Vec<String>,
    
    /// Hash of full operation log
    pub operations_hash: ContentHash,
}
```

---

## 8. Security Considerations

### 8.1 Permission Checks

All slice operations require signing provider permission checks:

| Operation | Required Permission |
|-----------|---------------------|
| Checkout slice | `loamspine:{spine}:slice:checkout` |
| Operate on slice | `rhizocrypt:session:{id}:slice:{slice_id}:operate` |
| Resolve slice | `rhizocrypt:session:{id}:admin` OR owner |
| Recall slice | `loamspine:{spine}:slice:{slice_id}:recall` |

### 8.2 Constraint Enforcement

Constraints are enforced at multiple levels:
- **RhizoCrypt**: Checks before appending vertices
- **Permanent storage provider**: Validates on commit
- **Signing provider**: Policy enforcement

### 8.3 Expiry Enforcement

- Expired slices are automatically resolved
- Background task checks expiry every minute
- Grace period allows for network delays

---

## 9. References

- [RHIZOCRYPT_SPECIFICATION.md](./RHIZOCRYPT_SPECIFICATION.md) — Full specification
- [DATA_MODEL.md](./DATA_MODEL.md) — Core data structures
- [DEHYDRATION_PROTOCOL.md](./DEHYDRATION_PROTOCOL.md) — Commit protocol
- [LoamSpine Specification](../../loamSpine/specs/) — Permanent layer

---

*RhizoCrypt: The memory that knows when to forget.*

