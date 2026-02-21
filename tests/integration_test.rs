#![recursion_limit = "512"]

use axioma::prelude::*;
use serde_json::json;

#[test]
fn test_flash_engine_projection() {
    // Flash Engine (Test of O(1) Matching)
    let matrix = axioma!({
        "system": "Cognitive OS",
        "version": 1,
        "active": true,
        "features": ["flash", "drive"]
    });

    // Scan 10x10 space
    let mut projected_values = Vec::new();
    for r in 0..10 {
        for c in 0..10 {
            let val = matrix(r, c);
            if !val.is_null() {
                projected_values.push(val);
            }
        }
    }

    assert!(projected_values.contains(&json!("system")));
    assert!(projected_values.contains(&json!("Cognitive OS")));
    assert!(projected_values.contains(&json!("version")));
    assert!(projected_values.contains(&json!(1)));
    assert!(projected_values.contains(&json!("active")));
    assert!(projected_values.contains(&json!(true)));
    assert!(projected_values.contains(&json!("features")));
    assert!(projected_values.contains(&json!("flash")));
    assert!(projected_values.contains(&json!("drive")));
}

#[test]
fn test_drive_engine_projection() {
    // Drive Engine (Test of O(log N) Search)
    let matrix = imprint!([
        { "id": 101, "role": "admin" },
        { "id": 102, "role": "user" }
    ]);

    let mut projected_values = Vec::new();
    for r in 0..10 {
        for c in 0..10 {
            let val = matrix(r, c);
            if !val.is_null() {
                projected_values.push(val);
            }
        }
    }

    assert!(projected_values.contains(&json!("id")));
    assert!(projected_values.contains(&json!(101)));
    assert!(projected_values.contains(&json!("admin")));
    assert!(projected_values.contains(&json!(102)));
    assert!(projected_values.contains(&json!("user")));
}
