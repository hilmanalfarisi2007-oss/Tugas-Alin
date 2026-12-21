use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct SectorMeta {
    id: u8,
    name: &'static str,
}

#[wasm_bindgen]
pub fn sector_name() -> String {
    serde_json::to_string(&SectorMeta {
        id: 2,
        name: "Sektor 2 · Data Chasm (Jembatan Sinyal)",
    })
    .expect("serializable sector metadata")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sector_metadata_is_valid() {
        assert!(sector_name().contains("Sektor 2"));
    }
}
