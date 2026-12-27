//! Native drawing state and geometry, independent of the host renderer.
pub mod geometry;
pub mod state;
pub use state::*;

/// Unlike the standalone compatibility reader, never migrate legacy elements.
pub fn decode_v2(source: &str) -> Result<DrawData, String> {
    #[derive(serde::Deserialize)]
    struct Header {
        version: u8,
    }
    if !matches!(
        serde_json::from_str::<Header>(source),
        Ok(Header {
            version: DRAW_SCHEMA_VERSION
        })
    ) {
        return Err("Unsupported drawing: expected native version 2".into());
    }
    serde_json::from_str(source).map_err(|e| e.to_string())
}

#[test]
fn strict_reader_never_upgrades_or_drops_fields() {
    for s in [
        r#"{"elements":[]}"#,
        r#"{"version":1,"elements":[]}"#,
        r#"{"version":3,"elements":[]}"#,
        r#"{"version":2,"elements":[],"extra":1}"#,
    ] {
        assert!(decode_v2(s).is_err());
    }
    let empty = DrawData::default();
    assert_eq!(
        decode_v2(&serde_json::to_string(&empty).unwrap()).unwrap(),
        empty
    );
}
