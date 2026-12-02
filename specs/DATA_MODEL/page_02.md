# DATA MODEL — page 2 of 2

## 7. Payload Storage

### 7.1 Payload Reference

```rust
/// Reference to an externally stored payload
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PayloadRef {
    /// Blake3 hash of payload content
    pub hash: ContentHash,
    
    /// Payload size in bytes
    pub size: u64,
    
    /// MIME type
    pub mime_type: Option<String>,
}

impl PayloadRef {
    /// Create a new payload reference from bytes
    pub fn from_bytes(data: &[u8]) -> Self {
        Self {
            hash: hash_bytes(data),
            size: data.len() as u64,
            mime_type: None,
        }
    }
    
    /// Create with MIME type
    pub fn from_bytes_with_mime(data: &[u8], mime_type: impl Into<String>) -> Self {
        Self {
            hash: hash_bytes(data),
            size: data.len() as u64,
            mime_type: Some(mime_type.into()),
        }
    }
}
```

### 7.2 Payload Store Trait

```rust
/// Trait for payload storage backends (native async — no async-trait crate)
pub trait PayloadStore: Send + Sync {
    /// Store a payload
    async fn put(&self, data: bytes::Bytes) -> Result<PayloadRef, StorageError>;
    
    /// Get a payload by reference
    async fn get(&self, payload_ref: &PayloadRef) -> Result<Option<bytes::Bytes>, StorageError>;
    
    /// Check if payload exists
    async fn exists(&self, payload_ref: &PayloadRef) -> Result<bool, StorageError>;
    
    /// Delete a payload
    async fn delete(&self, payload_ref: &PayloadRef) -> Result<bool, StorageError>;
    
    /// Get total stored bytes
    async fn total_bytes(&self) -> Result<u64, StorageError>;
}
```

---

## 8. Type Aliases and Utilities

```rust
/// BearDog DID (Decentralized Identifier)
pub type Did = String; // Full: did:key:z6Mk...

/// BearDog signature
pub type Signature = Vec<u8>;

/// LoamSpine commit reference
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoamCommitRef {
    pub spine_id: String,
    pub entry_hash: ContentHash,
    pub index: u64,
}

/// Slice identifier
pub type SliceId = uuid::Uuid;

/// Generic value type for metadata
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Bytes(Vec<u8>),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

/// Get current timestamp in nanoseconds
pub fn current_timestamp_nanos() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_nanos() as u64
}
```

---

## 9. Serialization

All data structures use deterministic CBOR serialization for content addressing:

```rust
use ciborium;

impl Vertex {
    /// Serialize to CBOR bytes
    pub fn to_cbor(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        ciborium::into_writer(self, &mut buf).expect("Serialization cannot fail");
        buf
    }
    
    /// Deserialize from CBOR bytes
    pub fn from_cbor(data: &[u8]) -> Result<Self, RhizoCryptError> {
        ciborium::from_reader(data)
            .map_err(|e| RhizoCryptError::Internal(format!("Deserialization failed: {}", e)))
    }
}

impl Session {
    /// Serialize session metadata (not vertices)
    pub fn to_cbor(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        ciborium::into_writer(self, &mut buf).expect("Serialization cannot fail");
        buf
    }
}
```

---

## 10. References

- [ARCHITECTURE.md](./ARCHITECTURE.md) — System architecture
- [SLICE_SEMANTICS.md](./SLICE_SEMANTICS.md) — Slice data structures
- [STORAGE_BACKENDS.md](./STORAGE_BACKENDS.md) — Store implementations
- [RHIZOCRYPT_SPECIFICATION.md](./RHIZOCRYPT_SPECIFICATION.md) — Full specification

---

*RhizoCrypt: The memory that knows when to forget.*

