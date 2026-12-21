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
        id: 5,
        name: "Sektor 5 · Core Citadel (Overlord Eigen-AI)",
    })
    .expect("serializable sector metadata")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sector_metadata_is_valid() {
        assert!(sector_name().contains("Sektor 5"));
    }
}
