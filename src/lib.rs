// SPDX-FileCopyrightText: 2026 Igor Santos
// SPDX-License-Identifier: Apache-2.0

//! Shared storage for playbook, playbook-telemetry and playbook-code.
//!
//! Every database any of these tools creates lives in one folder,
//! `~/.config/playbook/data`. This crate owns that folder's location, the
//! schema of the two databases all three tools share, and a read-only API for
//! configuration:
//!
//! * `config.db` holds all configuration, in the tiers `global`, `org`,
//!   `repo` and `app`. See [`config`].
//! * `memory.db` holds the memory graph, a derived index of the Markdown
//!   fact files. See [`memory`].

pub mod config;
pub mod memory;

use std::path::{Path, PathBuf};

/// Product names used as the `app` scope. Never an alias such as `pbtop`, so
/// an alias cannot split one tool's configuration in two.
pub const APP_PLAYBOOK: &str = "playbook";
pub const APP_TELEMETRY: &str = "playbook-telemetry";
pub const APP_CODE: &str = "playbook-code";

/// `$HOME/.config/playbook`, the root of everything playbook owns.
pub fn root_from(home: &Path) -> PathBuf {
    home.join(".config").join("playbook")
}

/// `$HOME/.config/playbook/data`, where every database lives.
pub fn data_dir_from(home: &Path) -> PathBuf {
    root_from(home).join("data")
}

/// [`data_dir_from`] for the current user. Empty-home callers should check
/// the result is absolute before writing.
pub fn data_dir() -> PathBuf {
    data_dir_from(&std::env::home_dir().unwrap_or_default())
}

/// Creates the data folder owner only (mode 0700 on unix) and returns it.
pub fn ensure_data_dir_at(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// `data/config.db` under `dir`.
pub fn config_db_in(dir: &Path) -> PathBuf {
    dir.join("config.db")
}

/// `data/memory.db` under `dir`.
pub fn memory_db_in(dir: &Path) -> PathBuf {
    dir.join("memory.db")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_is_under_config_playbook() {
        assert_eq!(
            data_dir_from(Path::new("/h")),
            PathBuf::from("/h/.config/playbook/data")
        );
        assert_eq!(config_db_in(Path::new("/d")), PathBuf::from("/d/config.db"));
        assert_eq!(memory_db_in(Path::new("/d")), PathBuf::from("/d/memory.db"));
    }

    #[test]
    fn app_names_are_product_names() {
        assert_eq!(APP_TELEMETRY, "playbook-telemetry");
        assert_eq!(APP_CODE, "playbook-code");
    }
}
