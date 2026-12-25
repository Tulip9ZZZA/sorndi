use crate::model::{CoreError, Store};

/// Parses a SORNDI v2 or v3 JSON backup with zero loss across all collections and unknown keys.
pub fn import_v2_or_v3_json(raw: &str) -> Result<Store, CoreError> {
    let mut store: Store =
        serde_json::from_str(raw).map_err(|e| CoreError::InvalidJson(e.to_string()))?;
    if store.version < 2 || store.version > 3 {
        return Err(CoreError::UnsupportedVersion(store.version));
    }
    store.version = 3;
    Ok(store)
}

pub fn export_store_json(store: &Store) -> Result<String, CoreError> {
    serde_json::to_string_pretty(store).map_err(|e| CoreError::InvalidJson(e.to_string()))
}
