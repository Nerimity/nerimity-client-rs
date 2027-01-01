use nsh_core::storage::Storage;
use serde::{Serialize, de::DeserializeOwned};

pub trait LocalStorageEntry {
    type Value: Serialize + DeserializeOwned;
    const KEY: &'static str;
}

pub struct UserToken;

impl LocalStorageEntry for UserToken {
    type Value = String;
    const KEY: &'static str = "userToken";
}

pub fn set_local_storage_item<K: LocalStorageEntry>(value: &K::Value) -> Result<(), String> {
    let json = serde_json::to_string(value).map_err(|error| error.to_string())?;
    Storage::set_item(K::KEY, json).map_err(|error| error.to_string())
}

pub fn get_local_storage_item<K: LocalStorageEntry>() -> Option<K::Value> {
    let json = Storage::get_item(K::KEY)?;
    match serde_json::from_str(&json) {
        Ok(value) => Some(value),
        Err(error) => {
            eprintln!(
                "Could not deserialize local storage key {:?}: {error}",
                K::KEY
            );
            None
        }
    }
}
