//! Cold-open test for session metadata, DAG, payloads and deletion.
#![cfg(feature = "redb")]
use rhizo_crypt_core::{
    EventType, RhizoCrypt, RhizoCryptConfig, SessionBuilder, SessionType, VertexBuilder,
    config::StorageBackend, primal::PrimalLifecycle, store::PayloadStore,
};
#[tokio::test]
async fn disk_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let open = || {
        let mut cfg = RhizoCryptConfig::default();
        cfg.storage.backend = StorageBackend::Redb;
        cfg.storage.path = Some(dir.path().join("test.redb").to_str().unwrap().into());
        RhizoCrypt::new(cfg)
    };
    let mut first = open();
    first.start().await.unwrap();
    let id = first
        .create_session(SessionBuilder::new(SessionType::General).with_name("recovery").build())
        .unwrap();
    let root =
        first.append_vertex(id, VertexBuilder::new(EventType::SessionStart).build()).await.unwrap();
    let child = first
        .append_vertex(id, VertexBuilder::new(EventType::SessionStart).with_parent(root).build())
        .await
        .unwrap();
    let body = first
        .payload_store()
        .await
        .unwrap()
        .put(bytes::Bytes::from_static(b"fixture"))
        .await
        .unwrap();
    drop(first);
    let mut second = open();
    second.start().await.unwrap();
    let s = second.get_session(id).unwrap();
    assert_eq!(s.name.as_deref(), Some("recovery"));
    assert_eq!(s.vertex_count, 2);
    assert_eq!(s.frontier, [child].into_iter().collect());
    assert_eq!(s.genesis, [root].into_iter().collect());
    assert_eq!(second.session_for_vertex(child), Some(id));
    assert_eq!(second.get_vertex(id, child).await.unwrap().parents, vec![root]);
    assert_eq!(second.get_all_vertices(id).await.unwrap().len(), 2);
    assert_eq!(
        &second.payload_store().await.unwrap().get(&body).await.unwrap().unwrap()[..],
        b"fixture"
    );
    second.payload_store().await.unwrap().delete(&body).await.unwrap();
    second.discard_session(id).await.unwrap();
    drop(second);
    let mut third = open();
    third.start().await.unwrap();
    assert!(third.list_sessions().is_empty());
    assert!(!third.payload_store().await.unwrap().exists(&body).await.unwrap());
}
