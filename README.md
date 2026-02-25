# Axioma

**Compile-time declarative macros for static JSON-to-Matrix topology projection.**

> *Don't parse the tree. Be the grid.*

Axioma is a pure declarative macro library that projects dynamic, hierarchical JSON structures directly into static 2D coordinate spaces (Sparse Grids) at **compile time**. 

It achieves this without generating Rust `struct`s, without `Vec`s or `HashMap`s, and without runtime parsing loops. Instead, it constructs pure logical circuits and static offset tables that map `(Row, Col)` coordinates directly to their underlying values.

---

## ⚡ Features

* **Compile-Time Routing:** Navigation happens entirely via compile-time code generation. Axioma relies on structurally constant-time routing (typically compiled into `O(1)` jump tables) or `O(log N)` hierarchical skip-searches. No runtime tree traversal, no iterators, no recursion.
* **Struct-less & Stateless:** No need to define `Deserialize` structs. No schema generation, no derive macros, no runtime reflection.
* **Minimal Runtime Footprint:** Implemented entirely using `macro_rules!`. No procedural macro overhead (bypassing `syn` and `quote` compile-time bloat). Its only dependency is `serde_json` for the final lazy value representation.
* **Lazy Materialization (Thunks):** Values are only materialized into `serde_json::Value` at the exact moment a coordinate is successfully accessed, enabling ultra-lightweight projections.

---

## 📐 Coordinate Model & Topology Physics

Axioma assigns each JSON node a completely deterministic `(Row, Col)` coordinate during macro expansion. You access values by calling the generated matrix closure:

```rust,ignore
let value = matrix(row, col);
```

How does Axioma translate a tree into a 2D grid? It follows a strict set of spatial rules (Topology Physics):

| Structure | Projection Logic | Coordinate Transmutation |
| :--- | :--- | :--- |
| **Object** `{ K: V }` | **Vertical Drop.** Key stays, Value drops. | `Key: (r, c)` <br> `Val: (r+1, c)` |
| **Array** `[ A, B ]` | **Horizontal Spread.** Transparent container. | `A: (r, c)` <br> `B: (r, c + width(A))` |
| **Empty** `{}`, `[]` | **Void Consumption.** Consumes 1 column. | `(r, c) -> Null` |
| **Leaf** `Value` | **Materialization.** | `(r, c) -> Value` |

*Arrays spread horizontally to ensure **Total Addressability**. Every atomic value has a unique, immutable coordinate without collapsing into a single cell.*

---

## 🚀 Projection Engines

Axioma provides two distinct projection engines. Choose the engine that best fits your performance and binary size requirements.

### 1. `axioma!` (Match Engine)
**Execution routing via Code Generation (Text Segment).**
Compiles JSON into a massive, highly-optimized `match` statement. The LLVM compiler aggressively inlines and prunes unreachable branches, producing `O(1)` jump tables in most hardware architectures.
* **Best for:** Core configurations, Hot-path routing, Small to Medium structures.
* **Trade-off:** Extremely fast access, but larger binary code density.

```rust
use axioma::axioma;
use serde_json::json;

fn main() {
    let matrix = axioma!({
        "server": {
            "host": "localhost",
            "port": 8080
        }
    });

    // Object vertical drop: "server" is at (0,0), its value "host" is at (1,0)
    assert_eq!(matrix(0, 0), json!("server"));
    assert_eq!(matrix(1, 0), json!("host"));
}
```

### 2. `imprint!` (Table Engine)
**Static data projection via Skip-offset Traversal (Data Segment).**
Compiles JSON into a statically embedded tuple table `&[(row, col, skip, width, thunk)]` in the `.rodata` segment. It traverses the flat array using pre-calculated skip offsets, bypassing entire subtrees instantly.
* **Best for:** Large datasets, UI bindings, Cold storage.
* **Trade-off:** Compact binary footprint and minimal instruction cache pressure.

```rust
use axioma::imprint;
use serde_json::json;

fn main() {
    let matrix = imprint!([
        "item1", "item2", "item3"
    ]);

    // Array horizontal spread: values are laid out across columns
    assert_eq!(matrix(0, 0), json!("item1"));
    assert_eq!(matrix(0, 1), json!("item2"));
    assert_eq!(matrix(0, 2), json!("item3"));
}
```

### Engine Comparison

| Engine     | Time Complexity | Binary Size | Best Use Case |
|------------|----------------|-------------|----------------|
| `axioma!`  | Expected `O(1)`  | Larger      | Hot paths, configs, core routing |
| `imprint!` | `O(K)` skips (Worst `O(N)`) | Smaller     | Large datasets, sparse data, UI bindings |

---

## ⚠️ The Philosophy of Scale: Optimize the World First

Axioma is designed to project well-structured topologies, not to brute-force parse bloated, monolithic JSON dumps. If your `imprint!` traversal is hitting performance bottlenecks, the solution is not to change the macro—it is to optimize your JSON geometry before projection.

In the Cognitive OS architecture, Axioma is only the final "Materialization" furnace. To shape, mutate, and optimize your JSON topologies for maximum projection efficiency, rely on Axioma's sibling engines:

* **[Opejson (The Scalpel)](https://github.com/rhetro/opejson)** - For structural mutation and auto-vivification.
* **[Xopsy (The Eye)](https://github.com/rhetro/xopsy)** - For CPS-based intent extraction and pre-routing.

---

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
axioma = "0.1.1"
serde_json = "1.0"
```

### ⚠️ Note on Recursion Limit
Since Axioma performs deep recursive token munching at compile time, you **must** increase the recursion limit in your crate root (`main.rs` or `lib.rs`):

```rust,ignore
#![recursion_limit = "512"] // Adjust based on your JSON size
```

---

## 🧠 Architecture: The Cognitive OS

**Axioma is not a parser; it is a compile-time compiler that freezes JSON topology into the binary's instruction stream.**

It eliminates the traditional distinction between "data" and "structure," treating JSON as a spatial topology rather than a tree. Axioma is the physical materialization layer of a broader architectural paradigm that minimizes traditional stateful structure management in favor of topology-driven programming. 

To understand the core theory and the architecture behind this project, please refer to the upcoming Cognitive OS manifesto.

---

## 🛡️ License

This project is licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))
* MIT license ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))

at your option.
