// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2024–2026 ecoPrimals Project

//! redb persistent storage backend.
//!
//! This module provides a durable storage implementation using redb,
//! a Pure Rust embedded key-value database.
//!
//! ## Features
//!
//! - **Feature-gated** — Only compiled when `redb` feature is enabled
//! - **100% Pure Rust** — No C dependencies, ecoBin compliant
//! - **Persistent storage** — Data survives process restarts
//! - **ACID transactions** — Fully transactional writes
//! - **MVCC** — Concurrent readers without blocking writers
//!
//! ## Usage
//!
//! ```no_run
//! # #[cfg(feature = "redb")]
//! # {
//! # use rhizo_crypt_core::{RedbDagStore, DagStore, event::EventType, vertex::VertexBuilder, types::SessionId};
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! let store = RedbDagStore::open(std::env::temp_dir().join("rhizocrypt-doc-test.db"))?;
//! let session_id = SessionId::now();
//! let vertex = VertexBuilder::new(EventType::SessionStart).build();
//! store.put_vertex(session_id, vertex).await?;
//! # Ok::<(), rhizo_crypt_core::error::RhizoCryptError>(())
//! # });
//! # }
//! ```
//!
//! ## Table Structure
//!
//! | Table     | Key                    | Value                    |
//! |-----------|------------------------|--------------------------|
//! | `vertices`| `session_id:vertex_id` | CBOR-encoded Vertex      |
//! | `children`| `session_id:parent_id` | Packed vertex ID set     |
//! | `frontiers`| `session_id`          | Packed vertex ID set     |
//! | `genesis` | `session_id`           | Packed vertex ID set     |
//! | `metadata`| `session_id`           | Session metadata bytes   |

use crate::error::{Result, StorageResultExt};
use crate::store::{DagStore, StorageHealth, StorageStats};
use crate::types::{SessionId, VertexId};
use crate::vertex::Vertex;
use redb::{Database, ReadableTableMetadata, TableDefinition};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Table definitions.
const VERTICES: TableDefinition<&[u8], &[u8]> = TableDefinition::new("vertices");
const CHILDREN: TableDefinition<&[u8], &[u8]> = TableDefinition::new("children");
const FRONTIERS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("frontiers");
const GENESIS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("genesis");
const PAYLOADS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("payloads_v1");
const METADATA: TableDefinition<&[u8], &[u8]> = TableDefinition::new("metadata");

/// redb-backed DAG store (100% Pure Rust).
///
/// Provides persistent storage for vertices with table separation
/// for different data types.
#[derive(Clone)]
pub struct RedbDagStore {
    /// redb database instance.
    db: Arc<Database>,
    /// Database path.
    path: Arc<std::path::PathBuf>,
    /// Read operations counter.
    read_ops: Arc<AtomicU64>,
    /// Write operations counter.
    write_ops: Arc<AtomicU64>,
}

impl RedbDagStore {
    /// Open or create a redb store at the given path.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot be opened or created.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let path_buf = path.to_path_buf();

        // Create parent directory if it doesn't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).storage_ctx("Failed to create database directory")?;
        }

        let db = Database::create(path).storage_ctx("Failed to open redb database")?;

        // Ensure all tables exist (redb creates tables on first write, but we need them for reads)
        let write_txn = db.begin_write().storage_ctx("Failed to begin write")?;
        {
            let _ = write_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;
            let _ = write_txn.open_table(CHILDREN).storage_ctx("Failed to open children table")?;
            let _ =
                write_txn.open_table(FRONTIERS).storage_ctx("Failed to open frontiers table")?;
            let _ = write_txn.open_table(GENESIS).storage_ctx("Failed to open genesis table")?;
            let _ = write_txn.open_table(PAYLOADS).storage_ctx("payloads open")?;
            let _ = write_txn.open_table(METADATA).storage_ctx("Failed to open metadata table")?;
        }
        write_txn.commit().storage_ctx("Failed to commit")?;

        Ok(Self {
            db: Arc::new(db),
            path: Arc::new(path_buf),
            read_ops: Arc::new(AtomicU64::new(0)),
            write_ops: Arc::new(AtomicU64::new(0)),
        })
    }

    pub(crate) fn save_session(&self, session: &crate::session::Session) -> Result<()> {
        let value = serde_json::to_vec(session).storage_ctx("session serialization")?;
        let w = self.db.begin_write().storage_ctx("session write")?;
        w.open_table(METADATA)
            .storage_ctx("metadata")?
            .insert(session.id.as_bytes(), value.as_slice())
            .storage_ctx("session insert")?;
        w.commit().storage_ctx("session commit")
    }

    // Recover derived fields from committed vertices. Iteration order need not be topological.
    pub(crate) fn recover(&self) -> Result<Vec<(crate::session::Session, Vec<VertexId>)>> {
        use redb::ReadableTable;
        let r = self.db.begin_read().storage_ctx("recovery read")?;
        let mut sessions = std::collections::HashMap::new();
        for pair in
            r.open_table(METADATA).storage_ctx("metadata")?.iter().storage_ctx("sessions")?
        {
            let (k, v) = pair.storage_ctx("session read")?;
            let mut session: crate::session::Session =
                serde_json::from_slice(v.value()).storage_ctx("session decode")?;
            if session.id.as_bytes() != k.value() {
                return Err(crate::error::RhizoCryptError::internal("session key mismatch"));
            }
            session.vertex_count = 0;
            session.genesis.clear();
            session.frontier.clear();
            sessions.insert(
                session.id,
                (session, Vec::new(), std::collections::HashSet::<VertexId>::new()),
            );
        }
        for pair in r
            .open_table(VERTICES)
            .storage_ctx("vertices")?
            .iter()
            .storage_ctx("vertex iteration")?
        {
            let (k, v) = pair.storage_ctx("vertex read")?;
            let key = k.value();
            let id = SessionId(
                uuid::Uuid::from_slice(key.get(..16).unwrap_or_default())
                    .storage_ctx("session key")?,
            );
            let (session, ids, parents) = sessions.get_mut(&id).ok_or_else(|| {
                crate::error::RhizoCryptError::internal("vertex without session metadata")
            })?;
            let vertex = Vertex::from_cbor_bytes(v.value())?;
            let vid = vertex.compute_id()?;
            if Self::vertex_key(id, vid).as_slice() != key {
                return Err(crate::error::RhizoCryptError::internal("vertex key mismatch"));
            }
            if let Some(agent) = vertex.agent {
                session.add_agent(agent);
            }
            session.update_frontier(vid, &vertex.parents);
            parents.extend(vertex.parents);
            ids.push(vid);
        }
        Ok(sessions
            .into_values()
            .map(|(mut session, ids, parents)| {
                session.frontier.retain(|v| !parents.contains(v));
                (session, ids)
            })
            .collect())
    }
    pub(crate) fn payloads(&self) -> Result<std::collections::HashMap<[u8; 32], bytes::Bytes>> {
        use redb::ReadableTable;
        let r = self.db.begin_read().storage_ctx("payload read")?;
        let mut out = std::collections::HashMap::new();
        for pair in r
            .open_table(PAYLOADS)
            .storage_ctx("payload table")?
            .iter()
            .storage_ctx("payload iteration")?
        {
            let (k, v) = pair.storage_ctx("payload read")?;
            let data = bytes::Bytes::copy_from_slice(v.value());
            let key = crate::types::PayloadRef::from_bytes(&data).hash;
            if key.as_slice() != k.value() {
                return Err(crate::error::RhizoCryptError::internal("payload hash mismatch"));
            }
            out.insert(key, data);
        }
        Ok(out)
    }
    pub(crate) fn persist_payload(&self, key: &[u8], value: Option<&[u8]>) -> Result<()> {
        let w = self.db.begin_write().storage_ctx("payload write")?;
        {
            let mut t = w.open_table(PAYLOADS).storage_ctx("payload table")?;
            if let Some(data) = value {
                t.insert(key, data).storage_ctx("payload insert")?;
            } else {
                t.remove(key).storage_ctx("payload remove")?;
            }
        }
        w.commit().storage_ctx("payload commit")
    }

    /// Stack-allocated composite key: `[session_id : vertex_id]` (49 bytes).
    fn vertex_key(
        session_id: SessionId,
        vertex_id: VertexId,
    ) -> [u8; crate::constants::VERTEX_KEY_SIZE] {
        let mut key = [0u8; crate::constants::VERTEX_KEY_SIZE];
        key[..crate::constants::SESSION_ID_BYTES].copy_from_slice(session_id.as_bytes());
        key[crate::constants::SESSION_ID_BYTES] = crate::constants::VERTEX_KEY_SEPARATOR;
        key[crate::constants::SESSION_ID_BYTES + 1..].copy_from_slice(vertex_id.as_bytes());
        key
    }

    /// Stack-allocated session-only key (16 bytes, UUID v7).
    const fn session_key(session_id: SessionId) -> [u8; crate::constants::SESSION_ID_BYTES] {
        let mut key = [0u8; crate::constants::SESSION_ID_BYTES];
        key.copy_from_slice(session_id.as_bytes());
        key
    }

    /// Stack-allocated prefix range for session-scoped key scans.
    ///
    /// Returns `(start, end)` where `start = session_id + ':'` and
    /// `end = session_id + ';'` (separator + 1 for exclusive upper bound).
    fn session_prefix_range(
        session_id: SessionId,
    ) -> ([u8; crate::constants::SESSION_ID_BYTES + 1], [u8; crate::constants::SESSION_ID_BYTES + 1])
    {
        let mut start = [0u8; crate::constants::SESSION_ID_BYTES + 1];
        start[..crate::constants::SESSION_ID_BYTES].copy_from_slice(session_id.as_bytes());
        start[crate::constants::SESSION_ID_BYTES] = crate::constants::VERTEX_KEY_SEPARATOR;
        let mut end = start;
        end[crate::constants::SESSION_ID_BYTES] = crate::constants::VERTEX_KEY_SEPARATOR + 1;
        (start, end)
    }

    /// Parse a vertex ID set from stored bytes.
    fn parse_vertex_set(data: &[u8]) -> std::collections::HashSet<VertexId> {
        if data.is_empty() {
            return std::collections::HashSet::new();
        }

        data.chunks_exact(crate::constants::VERTEX_ID_BYTES)
            .map(|chunk| {
                let mut arr = [0u8; crate::constants::VERTEX_ID_BYTES];
                arr.copy_from_slice(chunk);
                VertexId::new(arr)
            })
            .collect()
    }

    /// Serialize a vertex ID set to bytes.
    fn serialize_vertex_set(set: &std::collections::HashSet<VertexId>) -> Vec<u8> {
        let mut data = Vec::with_capacity(set.len() * crate::constants::VERTEX_ID_BYTES);
        for id in set {
            data.extend_from_slice(id.as_bytes());
        }
        data
    }

    /// Get the database path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Read a vertex ID set from a table, returning an empty set if no entry exists.
    fn read_vertex_set(
        &self,
        table: TableDefinition<&[u8], &[u8]>,
        key: &[u8],
    ) -> Result<std::collections::HashSet<VertexId>> {
        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let t = read_txn.open_table(table).storage_ctx("Failed to open table")?;
        Ok(t.get(key)
            .storage_ctx("Failed to read vertex set")?
            .map_or_else(std::collections::HashSet::new, |guard| {
                Self::parse_vertex_set(guard.value())
            }))
    }

    /// Insert a serialized vertex set into an open table within a write transaction.
    fn write_vertex_set(
        write_txn: &redb::WriteTransaction,
        table: TableDefinition<&[u8], &[u8]>,
        key: &[u8],
        set: &std::collections::HashSet<VertexId>,
    ) -> Result<()> {
        let mut t = write_txn.open_table(table).storage_ctx("Failed to open table")?;
        t.insert(key, Self::serialize_vertex_set(set).as_slice())
            .storage_ctx("Failed to write vertex set")?;
        Ok(())
    }

    /// Get all vertices for a session via topological sort from genesis.
    ///
    /// Scans the genesis set, then walks children depth-first to produce
    /// a topologically-ordered list. Matches `InMemoryDagStore::get_all_vertices`.
    ///
    /// # Errors
    ///
    /// Returns an error if the database read transaction fails.
    pub async fn get_all_vertices(&self, session_id: SessionId) -> Result<Vec<Vertex>> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let genesis_ids = self.get_genesis(session_id).await?;
        if genesis_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut result = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut queue: std::collections::VecDeque<VertexId> = genesis_ids.into_iter().collect();

        while let Some(vertex_id) = queue.pop_front() {
            if visited.contains(&vertex_id) {
                continue;
            }
            visited.insert(vertex_id);

            if let Some(vertex) = self.get_vertex(session_id, vertex_id).await? {
                result.push(vertex);
            }

            let children = self.get_children(session_id, vertex_id).await?;
            for child_id in children {
                if !visited.contains(&child_id) {
                    queue.push_back(child_id);
                }
            }
        }

        Ok(result)
    }
}

impl DagStore for RedbDagStore {
    async fn put_vertex(&self, session_id: SessionId, mut vertex: Vertex) -> Result<()> {
        self.write_ops.fetch_add(1, Ordering::Relaxed);

        let vertex_id = vertex.id().storage_ctx("Failed to compute vertex ID")?;
        let value = vertex.to_canonical_bytes()?;

        let write_txn = self.db.begin_write().storage_ctx("Failed to begin write transaction")?;

        // Store vertex
        {
            let mut t =
                write_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;
            let key = Self::vertex_key(session_id, vertex_id);
            t.insert(key.as_slice(), &value[..]).storage_ctx("Failed to insert vertex")?;
        }

        // Update children index for each parent
        for parent_id in &vertex.parents {
            let parent_key = Self::vertex_key(session_id, *parent_id);
            let mut children_set = self.read_vertex_set(CHILDREN, &parent_key)?;
            children_set.insert(vertex_id);
            Self::write_vertex_set(&write_txn, CHILDREN, &parent_key, &children_set)?;
        }

        // Update genesis if this is a root vertex
        let session_key = Self::session_key(session_id);
        if vertex.is_genesis() {
            let mut genesis_set = self.read_vertex_set(GENESIS, &session_key)?;
            genesis_set.insert(vertex_id);
            Self::write_vertex_set(&write_txn, GENESIS, &session_key, &genesis_set)?;
        }

        // Update frontier: remove parents, add this vertex
        let mut frontier = self.read_vertex_set(FRONTIERS, &session_key)?;
        for parent_id in &vertex.parents {
            frontier.remove(parent_id);
        }
        frontier.insert(vertex_id);
        Self::write_vertex_set(&write_txn, FRONTIERS, &session_key, &frontier)?;

        write_txn.commit().storage_ctx("Failed to commit write transaction")?;

        Ok(())
    }

    async fn get_vertex(
        &self,
        session_id: SessionId,
        vertex_id: VertexId,
    ) -> Result<Option<Vertex>> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let vertices_table =
            read_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;

        let key = Self::vertex_key(session_id, vertex_id);
        let value = vertices_table.get(key.as_slice()).storage_ctx("Failed to get vertex")?;

        match value {
            Some(guard) => {
                let data = guard.value();
                let vertex = Vertex::from_cbor_bytes(data)?.with_known_id(vertex_id);
                Ok(Some(vertex))
            }
            None => Ok(None),
        }
    }

    async fn get_vertices(
        &self,
        session_id: SessionId,
        vertex_ids: &[VertexId],
    ) -> Result<Vec<Option<Vertex>>> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let vertices_table =
            read_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;

        let results: Vec<Option<Vertex>> = vertex_ids
            .iter()
            .map(|id| {
                let key = Self::vertex_key(session_id, *id);
                vertices_table.get(key.as_slice()).ok().flatten().and_then(|g| {
                    Vertex::from_cbor_bytes(g.value()).ok().map(|vertex| vertex.with_known_id(*id))
                })
            })
            .collect();

        Ok(results)
    }

    async fn exists(&self, session_id: SessionId, vertex_id: VertexId) -> Result<bool> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let vertices_table =
            read_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;

        let key = Self::vertex_key(session_id, vertex_id);
        let exists = vertices_table
            .get(key.as_slice())
            .storage_ctx("Failed to check vertex existence")?
            .is_some();

        Ok(exists)
    }

    async fn get_children(
        &self,
        session_id: SessionId,
        parent_id: VertexId,
    ) -> Result<Vec<VertexId>> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let children_table =
            read_txn.open_table(CHILDREN).storage_ctx("Failed to open children table")?;

        let key = Self::vertex_key(session_id, parent_id);
        let value = children_table.get(key.as_slice()).storage_ctx("Failed to get children")?;

        let children =
            value.as_ref().map(|g| Self::parse_vertex_set(g.value())).unwrap_or_default();
        Ok(children.into_iter().collect())
    }

    async fn get_genesis(&self, session_id: SessionId) -> Result<Vec<VertexId>> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let genesis_table =
            read_txn.open_table(GENESIS).storage_ctx("Failed to open genesis table")?;

        let key = Self::session_key(session_id);
        let value = genesis_table.get(key.as_slice()).storage_ctx("Failed to get genesis")?;

        let genesis = value.as_ref().map(|g| Self::parse_vertex_set(g.value())).unwrap_or_default();
        Ok(genesis.into_iter().collect())
    }

    async fn get_frontier(&self, session_id: SessionId) -> Result<Vec<VertexId>> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let frontiers_table =
            read_txn.open_table(FRONTIERS).storage_ctx("Failed to open frontiers table")?;

        let key = Self::session_key(session_id);
        let value = frontiers_table.get(key.as_slice()).storage_ctx("Failed to get frontier")?;

        let frontier =
            value.as_ref().map(|g| Self::parse_vertex_set(g.value())).unwrap_or_default();
        Ok(frontier.into_iter().collect())
    }

    async fn count_vertices(&self, session_id: SessionId) -> Result<u64> {
        self.read_ops.fetch_add(1, Ordering::Relaxed);

        let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
        let vertices_table =
            read_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;

        let (start, end) = Self::session_prefix_range(session_id);
        let range = vertices_table
            .range(start.as_slice()..end.as_slice())
            .storage_ctx("Failed to range scan vertices")?;

        let count = range.count();
        Ok(u64::try_from(count).unwrap_or(u64::MAX))
    }

    async fn delete_session(&self, session_id: SessionId) -> Result<()> {
        self.write_ops.fetch_add(1, Ordering::Relaxed);

        let (prefix_start, prefix_end) = Self::session_prefix_range(session_id);
        let session_key = Self::session_key(session_id);

        // Collect keys to delete (read phase) - avoid mutating while iterating
        let (vertices_keys, children_keys): (Vec<Vec<u8>>, Vec<Vec<u8>>) = {
            let read_txn = self.db.begin_read().storage_ctx("Failed to begin read")?;
            let vertices_table =
                read_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;
            let children_table =
                read_txn.open_table(CHILDREN).storage_ctx("Failed to open children table")?;
            let vertices_keys = vertices_table
                .range(prefix_start.as_slice()..prefix_end.as_slice())
                .storage_ctx("Failed to scan vertices")?
                .map(|r| {
                    r.storage_ctx("Failed to read vertex key").map(|(k, _)| k.value().to_vec())
                })
                .collect::<Result<Vec<_>>>()?;
            let children_keys = children_table
                .range(prefix_start.as_slice()..prefix_end.as_slice())
                .storage_ctx("Failed to scan children")?
                .map(|r| {
                    r.storage_ctx("Failed to read children key").map(|(k, _)| k.value().to_vec())
                })
                .collect::<Result<Vec<_>>>()?;
            (vertices_keys, children_keys)
        };

        let write_txn = self.db.begin_write().storage_ctx("Failed to begin write transaction")?;

        {
            let mut vertices_table =
                write_txn.open_table(VERTICES).storage_ctx("Failed to open vertices table")?;
            for key in vertices_keys {
                vertices_table.remove(key.as_slice()).storage_ctx("Failed to remove vertex")?;
            }
        }

        {
            let mut children_table =
                write_txn.open_table(CHILDREN).storage_ctx("Failed to open children table")?;
            for key in children_keys {
                children_table
                    .remove(key.as_slice())
                    .storage_ctx("Failed to remove children entry")?;
            }
        }

        {
            let mut frontiers_table =
                write_txn.open_table(FRONTIERS).storage_ctx("Failed to open frontiers table")?;
            frontiers_table
                .remove(session_key.as_slice())
                .storage_ctx("Failed to remove frontiers entry")?;
        }

        {
            let mut genesis_table =
                write_txn.open_table(GENESIS).storage_ctx("Failed to open genesis table")?;
            genesis_table
                .remove(session_key.as_slice())
                .storage_ctx("Failed to remove genesis entry")?;
        }

        {
            let mut metadata_table =
                write_txn.open_table(METADATA).storage_ctx("Failed to open metadata table")?;
            metadata_table
                .remove(session_key.as_slice())
                .storage_ctx("Failed to remove metadata entry")?;
        }

        write_txn.commit().storage_ctx("Failed to commit write transaction")?;

        Ok(())
    }

    async fn update_frontier(
        &self,
        session_id: SessionId,
        new_vertex: VertexId,
        consumed_parents: &[VertexId],
    ) -> Result<()> {
        self.write_ops.fetch_add(1, Ordering::Relaxed);

        let key = Self::session_key(session_id);

        let mut frontier = self.read_vertex_set(FRONTIERS, &key)?;
        for parent in consumed_parents {
            frontier.remove(parent);
        }
        frontier.insert(new_vertex);

        let write_txn = self.db.begin_write().storage_ctx("Failed to begin write transaction")?;
        {
            let mut frontiers_table =
                write_txn.open_table(FRONTIERS).storage_ctx("Failed to open frontiers table")?;
            frontiers_table
                .insert(key.as_slice(), Self::serialize_vertex_set(&frontier).as_slice())
                .storage_ctx("Failed to update frontier")?;
        }
        write_txn.commit().storage_ctx("Failed to commit write transaction")?;

        Ok(())
    }

    async fn health(&self) -> StorageHealth {
        StorageHealth::Healthy
    }

    async fn stats(&self) -> StorageStats {
        let read_txn = self.db.begin_read();
        let (session_count, vertex_count, bytes_used) = read_txn.map_or((0, 0, 0), |txn| {
            let genesis_table = txn.open_table(GENESIS);
            let vertices_table = txn.open_table(VERTICES);
            match (genesis_table, vertices_table) {
                (Ok(genesis), Ok(vertices)) => {
                    let session_count = genesis.len().unwrap_or(0);
                    let vertex_count = vertices.len().unwrap_or(0);
                    let bytes_used = self.path.metadata().map(|m| m.len()).unwrap_or(0);
                    (session_count, vertex_count, bytes_used)
                }
                _ => (0, 0, 0),
            }
        });

        StorageStats {
            sessions: session_count,
            vertices: vertex_count,
            bytes_used,
            read_ops: self.read_ops.load(Ordering::Relaxed),
            write_ops: self.write_ops.load(Ordering::Relaxed),
        }
    }
}

impl std::fmt::Debug for RedbDagStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RedbDagStore")
            .field("path", &*self.path)
            .field("read_ops", &self.read_ops.load(Ordering::Relaxed))
            .field("write_ops", &self.write_ops.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
fn create_test_store() -> (RedbDagStore, tempfile::TempDir) {
    let dir = tempfile::TempDir::new().expect("Failed to create temp dir");
    let db_path = dir.path().join("db.redb");
    let store = RedbDagStore::open(&db_path).expect("Failed to open store");
    (store, dir)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
#[path = "store_redb_tests.rs"]
mod tests;

#[cfg(test)]
#[expect(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
#[path = "store_redb_tests_advanced.rs"]
mod tests_advanced;

#[cfg(test)]
#[expect(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
#[path = "store_redb_tests_coverage.rs"]
mod tests_coverage;

#[cfg(test)]
#[expect(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
#[path = "store_redb_tests_query.rs"]
mod tests_query;

#[cfg(test)]
#[expect(clippy::expect_used, reason = "test code")]
#[path = "store_redb_tests_stats.rs"]
mod tests_stats;

#[cfg(test)]
#[expect(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
#[path = "store_redb_tests_error_paths.rs"]
mod tests_error_paths;
