//! Layer 5: Local Data and Infrastructure
//! - SQLite persistence (SQLCipher-ready PRAGMA key hook via Android Keystore)
//! - Exact mode persistence config matching docs/SPEC.md Section 4
//! - SHA-256 model & language pack integrity verification
//! - Delete-all privacy erasure

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;
use thiserror::Error;
use vizhi_types::OperatingMode;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("Local database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Config JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Model integrity check failed for '{artifact}': expected {expected}, got {actual}")]
    IntegrityFailed {
        artifact: String,
        expected: String,
        actual: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LocalConfig {
    pub first_launch: bool,
    pub selected_mode: Option<OperatingMode>,
    pub preferred_language: String,
    pub offline_mode: bool,
    pub auto_start_mode: bool,
    pub safety_disclaimer_accepted: bool,
    pub face_recognition_opt_in: bool,
}

impl Default for LocalConfig {
    fn default() -> Self {
        Self {
            first_launch: true,
            selected_mode: None,
            preferred_language: "english".to_string(),
            offline_mode: true,
            auto_start_mode: true,
            safety_disclaimer_accepted: false,
            face_recognition_opt_in: false,
        }
    }
}

pub fn verify_artifact_sha256(artifact: &str, bytes: &[u8], expected_hex: &str) -> Result<(), DataError> {
    let mut h = Sha256::new();
    h.update(bytes);
    let actual = format!("{:x}", h.finalize());
    if actual != expected_hex.to_ascii_lowercase() {
        return Err(DataError::IntegrityFailed {
            artifact: artifact.to_string(),
            expected: expected_hex.to_string(),
            actual,
        });
    }
    Ok(())
}

pub struct LocalDatabase {
    conn: Connection,
}

impl LocalDatabase {
    pub fn open<P: AsRef<Path>>(path: P, encryption_key: Option<&str>) -> Result<Self, DataError> {
        let conn = Connection::open(path)?;
        if let Some(key) = encryption_key {
            // Applies SQLCipher PRAGMA key when compiled with sqlcipher feature on Android.
            let _ = conn.pragma_update(None, "key", key);
        }
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, DataError> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), DataError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS local_config (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS alert_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                priority TEXT NOT NULL,
                message TEXT NOT NULL,
                timestamp_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS conversation_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                speaker TEXT NOT NULL,
                text TEXT NOT NULL,
                language TEXT NOT NULL,
                timestamp_ms INTEGER NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    pub fn load_config(&self) -> Result<LocalConfig, DataError> {
        let mut stmt = self.conn.prepare("SELECT json FROM local_config WHERE id = 1")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let s: String = row.get(0)?;
            Ok(serde_json::from_str(&s)?)
        } else {
            Ok(LocalConfig::default())
        }
    }

    pub fn save_config(&self, cfg: &LocalConfig) -> Result<(), DataError> {
        let json = serde_json::to_string(cfg)?;
        self.conn.execute(
            "INSERT INTO local_config (id, json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET json = excluded.json",
            params![json],
        )?;
        Ok(())
    }

    pub fn delete_all_user_data(&self) -> Result<(), DataError> {
        self.conn.execute("DELETE FROM alert_history", [])?;
        self.conn.execute("DELETE FROM conversation_history", [])?;
        self.conn.execute("DELETE FROM local_config", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_persists_and_delete_all_resets_state() {
        let db = LocalDatabase::open_in_memory().unwrap();
        let mut cfg = db.load_config().unwrap();
        assert!(cfg.first_launch);
        cfg.first_launch = false;
        cfg.selected_mode = Some(OperatingMode::Deaf);
        cfg.preferred_language = "tamil".to_string();
        db.save_config(&cfg).unwrap();

        assert_eq!(db.load_config().unwrap().selected_mode, Some(OperatingMode::Deaf));
        db.delete_all_user_data().unwrap();
        assert!(db.load_config().unwrap().first_launch);
    }

    #[test]
    fn tamper_check_rejects_corrupted_model_bytes() {
        let err = verify_artifact_sha256("detector.onnx", b"corrupt", "0000").unwrap_err();
        assert!(matches!(err, DataError::IntegrityFailed { .. }));
    }
}
