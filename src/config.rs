// SPDX-FileCopyrightText: 2026 Igor Santos
// SPDX-License-Identifier: Apache-2.0

//! `config.db`: all configuration for all apps.
//!
//! Rows are `(tier, scope, key) -> value_json`. The tiers and their scopes:
//!
//! | tier     | scope                                   |
//! |----------|-----------------------------------------|
//! | `global` | empty                                   |
//! | `org`    | the owner of the repo slug              |
//! | `repo`   | the whole `owner/repo` slug             |
//! | `app`    | the product name, for example `playbook-telemetry` |
//!
//! [`get_in`] resolves a key most specific first: repo, org, app, global. The
//! caller applies its own default when it returns `None`.

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::path::Path;
use std::time::Duration;

/// The schema every writer applies. Identical to the tables the former
/// `playbook.db` held, so a table-level copy needs no conversion.
pub const SCHEMA_SQL: &str = "\
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS config (
    tier TEXT NOT NULL,
    scope TEXT NOT NULL,
    key TEXT NOT NULL,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (tier, scope, key)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS state (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL
) WITHOUT ROWID;";

/// The tier names stored in `config.tier`.
pub const TIER_GLOBAL: &str = "global";
pub const TIER_ORG: &str = "org";
pub const TIER_REPO: &str = "repo";
pub const TIER_APP: &str = "app";

const BUSY: Duration = Duration::from_millis(5000);

/// Applies [`SCHEMA_SQL`] to an open connection.
pub fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.busy_timeout(BUSY)?;
    conn.execute_batch(SCHEMA_SQL)
}

/// Opens `config.db` read only. `Ok(None)` when the file does not exist.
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

/// The raw JSON value of `key` in the most specific tier that sets it, for
/// the database at `db`. `repo_slug` is `owner/repo`; `app` is a product name.
/// A missing database or a missing table is `None`, never an error.
pub fn get_in(
    db: &Path,
    key: &str,
    repo_slug: Option<&str>,
    app: Option<&str>,
) -> rusqlite::Result<Option<String>> {
    let Some(conn) = open_read_only(db)? else {
        return Ok(None);
    };
    let org = repo_slug.and_then(|s| s.split_once('/')).map(|(o, _)| o);
    let candidates: [(&str, Option<&str>); 4] = [
        (TIER_REPO, repo_slug),
        (TIER_ORG, org),
        (TIER_APP, app),
        (TIER_GLOBAL, Some("")),
    ];
    for (tier, scope) in candidates {
        let Some(scope) = scope else { continue };
        let found = conn
            .query_row(
                "SELECT value_json FROM config WHERE tier = ?1 AND scope = ?2 AND key = ?3",
                (tier, scope, key),
                |r| r.get::<_, String>(0),
            )
            .optional();
        match found {
            Ok(Some(v)) => return Ok(Some(v)),
            Ok(None) => {}
            // The file exists but was never initialised.
            Err(rusqlite::Error::SqliteFailure(_, Some(m))) if m.contains("no such table") => {
                return Ok(None)
            }
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}

/// [`get_in`] on the current user's `config.db`.
pub fn get(
    key: &str,
    repo_slug: Option<&str>,
    app: Option<&str>,
) -> rusqlite::Result<Option<String>> {
    get_in(
        &crate::config_db_in(&crate::data_dir()),
        key,
        repo_slug,
        app,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("pbdata-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("config.db")
    }

    fn put(db: &Path, tier: &str, scope: &str, key: &str, v: &str) {
        let c = Connection::open(db).unwrap();
        init(&c).unwrap();
        c.execute(
            "INSERT OR REPLACE INTO config VALUES (?1, ?2, ?3, ?4, 1)",
            (tier, scope, key, v),
        )
        .unwrap();
    }

    #[test]
    fn missing_database_is_none() {
        let db = temp("missing");
        assert_eq!(get_in(&db, "k", None, None).unwrap(), None);
    }

    #[test]
    fn uninitialised_file_is_none() {
        let db = temp("empty");
        drop(Connection::open(&db).unwrap());
        assert_eq!(get_in(&db, "k", Some("o/r"), Some("a")).unwrap(), None);
    }

    #[test]
    fn precedence_is_repo_org_app_global() {
        let db = temp("prec");
        put(&db, TIER_GLOBAL, "", "k", "\"g\"");
        assert_eq!(
            get_in(&db, "k", Some("o/r"), Some("a")).unwrap().as_deref(),
            Some("\"g\"")
        );
        put(&db, TIER_APP, "a", "k", "\"app\"");
        assert_eq!(
            get_in(&db, "k", Some("o/r"), Some("a")).unwrap().as_deref(),
            Some("\"app\"")
        );
        put(&db, TIER_ORG, "o", "k", "\"org\"");
        assert_eq!(
            get_in(&db, "k", Some("o/r"), Some("a")).unwrap().as_deref(),
            Some("\"org\"")
        );
        put(&db, TIER_REPO, "o/r", "k", "\"repo\"");
        assert_eq!(
            get_in(&db, "k", Some("o/r"), Some("a")).unwrap().as_deref(),
            Some("\"repo\"")
        );
        // Another app and another repo do not see these.
        assert_eq!(
            get_in(&db, "k", None, Some("b")).unwrap().as_deref(),
            Some("\"g\"")
        );
        assert_eq!(
            get_in(&db, "k", Some("x/y"), None).unwrap().as_deref(),
            Some("\"g\"")
        );
    }

    /// The golden database below was written by hand with the exact schema
    /// the former `playbook.db` used, and must keep reading the same way.
    #[test]
    fn golden_database_from_the_legacy_schema_reads() {
        let db = temp("golden");
        let c = Connection::open(&db).unwrap();
        c.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE config (tier TEXT NOT NULL, scope TEXT NOT NULL, key TEXT NOT NULL,
               value_json TEXT NOT NULL, updated_at INTEGER NOT NULL,
               PRIMARY KEY (tier, scope, key)) WITHOUT ROWID;
             CREATE TABLE state (key TEXT PRIMARY KEY, value TEXT NOT NULL,
               updated_at INTEGER NOT NULL) WITHOUT ROWID;
             INSERT INTO config VALUES ('global','','telemetry.enabled','true',1);",
        )
        .unwrap();
        drop(c);
        assert_eq!(
            get_in(&db, "telemetry.enabled", None, Some(crate::APP_TELEMETRY))
                .unwrap()
                .as_deref(),
            Some("true")
        );
    }

    #[test]
    fn init_is_idempotent() {
        let db = temp("init");
        let c = Connection::open(&db).unwrap();
        init(&c).unwrap();
        init(&c).unwrap();
    }
}
