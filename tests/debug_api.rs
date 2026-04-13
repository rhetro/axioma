#![recursion_limit = "1024"]

use axioma::prelude::*;

macro_rules! huge_json_payload {
    ($macro_name:ident) => {
        $macro_name!({
            "ordestra_core": {
                "version": "2.0.0-beta",
                "hot_reload_active": true,
                "render_cycle": 144,
                "viewport": {
                    "width": 1920,
                    "height": 1080,
                    "dpi": 2.0,
                    "safe_area": [0, 0, 0, 0]
                }
            },
            "ui_tree": [
                {
                    "id": "navbar",
                    "type": "Flex",
                    "props": { "direction": "row", "padding": [10, 20], "bg": "#111" },
                    "children": [
                        { "id": "logo", "type": "Image", "src": "logo.png" },
                        { "id": "menu", "type": "Grid", "columns": 3, "items": ["Home", "Docs", "GitHub"] }
                    ]
                },
                {
                    "id": "main_content",
                    "type": "ScrollArea",
                    "props": { "scroll_y": true, "max_height": 900 },
                    "children": [
                        {
                            "id": "hero_section",
                            "type": "Container",
                            "nodes": [
                                { "type": "Text", "content": "Lossless Projection" },
                                { "type": "Button", "label": "Get Started", "action": "trigger_auth" }
                            ]
                        },
                        {
                            "id": "data_table",
                            "type": "Table",
                            "rows": [
                                [1, "Alice", "Active", "Admin"],
                                [2, "Bob", "Offline", "User"],
                                [3, "Charlie", "Active", "Editor"],
                                [4, "Dave", "Active", "User"]
                            ]
                        }
                    ]
                }
            ],
            "state_store": {
                "auth": { "logged_in": true, "token": "xyz_789", "permissions": ["read", "write", "execute"] },
                "theme": { "mode": "dark", "primary": "#ff0055", "radius": 8 },
                "cache": { "users": {}, "posts": [], "last_sync": 1712650000 }
            }
        })
    };
}

#[test]
fn test_debug_api_no_panic() {
    let engine = huge_json_payload!(axioma);
    let grid = AxiomaGrid::new(engine);

    assert!(grid.rows > 0);
    assert!(grid.cols > 0);

    assert_eq!(
        grid.count_nodes(),
        119,
        "Topology node count mismatch. Macro expansion logic is broken."
    );

    grid.show_outline();
    println!("\n\n");
    grid.show_grid(10);
}
