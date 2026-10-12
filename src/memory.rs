// SPDX-FileCopyrightText: 2026 Igor Santos
// SPDX-License-Identifier: Apache-2.0

//! `memory.db`: the memory graph, a derived index of the Markdown fact files.
//! The Markdown files stay the source of truth; any writer can rebuild this
//! database from them at any time.
//!
//! `nodes` mirrors the node objects of the former `memory.graph.json` and
//! `edges` mirrors its edges (`relation` is for example `anchors`, with a
//! `code:` or `file:` target).

use rusqlite::{Connection, OpenFlags};
use std::path::Path;
use std::time::Duration;

/// The schema every writer applies.
pub const SCHEMA_SQL: &str = "\
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS nodes (
    id TEXT PRIMARY KEY,
    file TEXT NOT NULL,
    scope TEXT NOT NULL,
    type TEXT NOT NULL,
    name TEXT NOT NULL,
    description TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS edges (
    src TEXT NOT NULL,
    dst TEXT NOT NULL,
    relation TEXT NOT NULL,
    PRIMARY KEY (src, dst, relation)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS edges_by_dst ON edges (dst);";

/// The schema version stored in `meta` under `schema_version`.
pub const SCHEMA_VERSION: &str = "1";

const BUSY: Duration = Duration::from_millis(5000);

/// Applies [`SCHEMA_SQL`] and records the schema version.
pub fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.busy_timeout(BUSY)?;
    conn.execute_batch(SCHEMA_SQL)?;
    conn.execute(
        "INSERT OR IGNORE INTO meta (key, value) VALUES ('schema_version', ?1)",
        [SCHEMA_VERSION],
    )?;
    Ok(())
}

/// Opens `memory.db` read only. `Ok(None)` when the file does not exist.
pub fn open_read_only(db: &Path) -> rusqlite::Result<Option<Connection>> {
    if !db.is_file() {
        return Ok(None);
    }
    let conn = Connection::open_with_flags(
        db,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(BUSY)?;
    Ok(Some(conn))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_creates_tables_and_is_idempotent() {
        let c = Connection::open_in_memory().unwrap();
        init(&c).unwrap();
        init(&c).unwrap();
        let n: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name IN ('nodes','edges','meta')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 3);
        let v: String = c
            .query_row(
                "SELECT value FROM meta WHERE key='schema_version'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(v, SCHEMA_VERSION);
    }

    #[test]
    fn read_only_open_of_missing_file_is_none() {
        let p = std::env::temp_dir().join("pbdata-nonexistent-memory.db");
        assert!(open_read_only(&p).unwrap().is_none());
    }

    #[test]
    fn duplicate_edges_are_rejected_by_the_primary_key() {
        let c = Connection::open_in_memory().unwrap();
        init(&c).unwrap();
        c.execute("INSERT INTO edges VALUES ('a','b','anchors')", [])
            .unwrap();
        assert!(c
            .execute("INSERT INTO edges VALUES ('a','b','anchors')", [])
            .is_err());
    }
}
