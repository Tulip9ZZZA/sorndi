use crate::migration::{export_store_json, import_v2_or_v3_json};
use crate::model::{CoreError, Store};
use std::fs;
use std::path::Path;

/// Loads a SORNDI JSON store from disk, returning `Store::default()` if the file does not exist.
pub fn load_store_from_path(path: &Path) -> Result<Store, CoreError> {
    if !path.exists() {
        return Ok(Store::default());
    }
    let raw = fs::read_to_string(path).map_err(|e| CoreError::Io(e.to_string()))?;
    import_v2_or_v3_json(&raw)
}

/// Atomically writes the store JSON to disk via a sibling `.tmp` file then rename.
pub fn save_store_to_path(path: &Path, store: &Store) -> Result<(), CoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| CoreError::Io(e.to_string()))?;
    }
    let json = export_store_json(store)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json.as_bytes()).map_err(|e| CoreError::Io(e.to_string()))?;
    fs::rename(&tmp, path).map_err(|e| CoreError::Io(e.to_string()))?;
    Ok(())
}
