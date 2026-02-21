#![recursion_limit = "512"]

use axioma::prelude::*;

#[test]
fn test_twin_engines_parity() {
    macro_rules! inject_test_data {
        ($target_macro:ident) => {
            $target_macro!({
                "core": {
                    "active": true,
                    "void_space": {},
                    "nodes": [
                        "alpha",
                        "beta",
                        { "deep": "gamma" }
                    ]
                }
            })
        };
    }

    // Flash Engine (O(1) Matching)
    let flash = inject_test_data!(axioma);

    // Drive Engine (O(log N) Binary Search)
    let drive = inject_test_data!(imprint);

    // Scan 5x5 space
    for r in 0..5 {
        for c in 0..5 {
            let val_f = flash(r, c);
            let val_d = drive(r, c);
            assert_eq!(
                val_f, val_d,
                "Topology mismatch at ({}, {}): Flash={:?}, Drive={:?}",
                r, c, val_f, val_d
            );
        }
    }
}
