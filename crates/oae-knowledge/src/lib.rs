#![forbid(unsafe_code)]

//! Versioned, offline-first SQLite knowledge store for evidence-backed automotive records.

use rusqlite::Connection;
use thiserror::Error;

const SCHEMA_V1: &str = include_str!("../migrations/0001_initial.sql");
const CURRENT_SCHEMA_VERSION: i64 = 1;

#[derive(Debug, Error)]
pub enum KnowledgeError {
    #[error("SQLite knowledge store error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("unsupported knowledge schema version {0}")]
    UnsupportedSchema(i64),
}

pub struct KnowledgeStore {
    connection: Connection,
}

impl KnowledgeStore {
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, KnowledgeError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    pub fn in_memory() -> Result<Self, KnowledgeError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(connection: Connection) -> Result<Self, KnowledgeError> {
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let store = Self { connection };
        store.migrate()?;
        Ok(store)
    }

    pub fn schema_version(&self) -> Result<i64, KnowledgeError> {
        Ok(self
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    pub fn migrate(&self) -> Result<(), KnowledgeError> {
        let version = self.schema_version()?;
        if version > CURRENT_SCHEMA_VERSION {
            return Err(KnowledgeError::UnsupportedSchema(version));
        }
        if version < 1 {
            let tx = self.connection.unchecked_transaction()?;
            tx.execute_batch(SCHEMA_V1)?;
            tx.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn table_count(&self) -> Result<u32, KnowledgeError> {
        let count: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn source_artifact_count(&self) -> Result<u64, KnowledgeError> {
        Ok(self
            .connection
            .query_row("SELECT COUNT(*) FROM source_artifacts", [], |row| {
                row.get(0)
            })?)
    }

    pub fn evidence_event_count(&self) -> Result<u64, KnowledgeError> {
        Ok(self
            .connection
            .query_row("SELECT COUNT(*) FROM evidence_events", [], |row| row.get(0))?)
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_versioned_offline_knowledge_schema() {
        let store = KnowledgeStore::in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), 1);
        assert!(store.table_count().unwrap() >= 16);
        assert_eq!(store.source_artifact_count().unwrap(), 0);
    }

    #[test]
    fn evidence_events_are_append_only() {
        let store = KnowledgeStore::in_memory().unwrap();
        store.connection().execute(
            "INSERT INTO evidence_events (evidence_id,event_type,description,recorded_at) VALUES ('e1','bench_test','fixture','2026-12-17')",
            [],
        ).unwrap();
        assert_eq!(store.evidence_event_count().unwrap(), 1);
        assert!(store
            .connection()
            .execute(
                "UPDATE evidence_events SET description='changed' WHERE evidence_id='e1'",
                []
            )
            .is_err());
        assert!(store
            .connection()
            .execute("DELETE FROM evidence_events WHERE evidence_id='e1'", [])
            .is_err());
    }
}
