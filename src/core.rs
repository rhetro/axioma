// ============================================================================
// AXIOMA: Compile-Time JSON Topology Projection Engine
// ============================================================================
/// Maps dynamic JSON structures into static 2D coordinate spaces at compile time.
///
/// The Twin Engines:
/// 1. `axioma!`  (Flash Engine): O(1) Match-based execution routing (Text Segment).
/// 2. `imprint!` (Drive Engine): O(log N) Static skip-list topology (Data Segment).
pub use serde_json::{self, json, Value};

// ============================================================================
// SHARED UTILS
// ============================================================================
#[macro_export]
#[doc(hidden)]
macro_rules! __axi_calc {
    ( [ ] ) => { 0usize };
    ( [ $($tok:tt)+ ] ) => { 0usize $(+ $crate::__axi_one!($tok))* };
}
#[macro_export]
#[doc(hidden)]
macro_rules! __axi_one {
    ($_:tt) => {
        1usize
    };
}

// ============================================================================
// MACRO 1: axioma! (Flash Engine)
// Execution routing via O(1) Match-based Jump Tables (Text Segment)
// ============================================================================
#[macro_export]
macro_rules! axioma {
    ($($json:tt)+) => {{
        $crate::__axi_walk!(
            $($json)+,
            [], [], [],
            (FINALIZE)
        )
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_finalize {
    ([$($r:tt)*], [$($c:tt)*], [ $($arm:tt)* ]) => {
        move |__axi_row: usize, __axi_col: usize| -> $crate::serde_json::Value {
            match (__axi_row, __axi_col) {
                $($arm)*
                _ => $crate::serde_json::Value::Null,
            }
        }
    };
}

// --- Dispatcher / Continuation ---
#[macro_export]
#[doc(hidden)]
macro_rules! __axi_call {
    // Finalize
    ((FINALIZE), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__axi_finalize!([$($r)*], [$($c)*], $buf)
    };
    // Continue Object Sibling
    ((NEXT_OBJ, { $($rest:tt)* }, [ $($p_row:tt)* ]), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__axi_obj!({ $($rest)* }, [ $($p_row)* ], [ $($c)* ], $buf, (FINALIZE))
    };
    // Continue Array Sibling
    ((NEXT_ARR, [ $($rest:tt)* ], [ $($p_row:tt)* ]), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__axi_arr!([ $($rest)* ], [ $($p_row)* ], [ $($c)* ], $buf, (FINALIZE))
    };
}

// --- Walkers ---
#[macro_export]
#[doc(hidden)]
macro_rules! __axi_walk {
    // Object
    ({ $($content:tt)* }, $r:tt, $c:tt, $b:tt, $cb:tt) => {
        $crate::__axi_obj!({ $($content)* }, $r, $c, $b, $cb)
    };
    // Array
    ([ $($content:tt)* ], $r:tt, $c:tt, $b:tt, $cb:tt) => {
        $crate::__axi_arr!([ $($content)* ], $r, $c, $b, $cb)
    };
    // Leaf
    ($val:tt, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_call!(
            $cb,
            [ $($r)* ], [ $($c)* () ],
            [
                $($b)*
                (r, c) if r == $crate::__axi_calc!([$($r)*]) && c == $crate::__axi_calc!([$($c)*])
                    => $crate::serde_json::json!($val),
            ]
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_obj {
    // Empty -> Consume Void
    ({ }, [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__axi_call!($cb, [ $($r)* ], [ $($c)* () ], $b)
    };
    // Siblings
    ({ $k:tt : $v:tt , $($rest:tt)+ }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!(
            $v, [ $($r)* () ], [ $($c)* ],
            [
                $($b)*
                (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                    => $crate::serde_json::json!($k),
            ],
            (NEXT_OBJ, { $($rest)+ }, [ $($r)* ])
        )
    };
    // Last Item (No trailing comma)
    ({ $k:tt : $v:tt }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!(
            $v, [ $($r)* () ], [ $($c)* ],
            [
                $($b)*
                (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                    => $crate::serde_json::json!($k),
            ],
            $cb
        )
    };
    // Last Item (Trailing comma)
    ({ $k:tt : $v:tt , }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!(
            $v, [ $($r)* () ], [ $($c)* ],
            [
                $($b)*
                (r, c) if r == $crate::__axi_calc!([$($r)*]) && c == $crate::__axi_calc!([$($c)*])
                    => $crate::serde_json::json!($k),
            ],
            $cb
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_arr {
    // Empty -> Consume Void
    ([ ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__axi_call!($cb, [ $($r)* ], [ $($c)* () ], $b)
    };
    // Siblings
    ([ $h:tt , $($rest:tt)+ ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__axi_walk!(
            $h, [ $($r)* ], [ $($c)* ], $b,
            (NEXT_ARR, [ $($rest)+ ], [ $($r)* ])
        )
    };
    // Last Item
    ([ $h:tt ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__axi_walk!($h, [ $($r)* ], [ $($c)* ], $b, $cb)
    };
    // Last Item (Trailing comma)
    ([ $h:tt , ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__axi_walk!($h, [ $($r)* ], [ $($c)* ], $b, $cb)
    };
}

// ============================================================================
// MACRO 2: imprint! (Drive Engine)
// Static data projection via O(log N) Skip-List Topology (Data Segment)
// ============================================================================

#[macro_export]
macro_rules! imprint {
    ($($json:tt)+) => {{
        $crate::__impl_walk!(
            $($json)+,
            [], [],
            (FINALIZE)
        )
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_finalize {
    ([ $($nodes:tt)* ]) => {{
        // The Static Logic Circuit (Axiadic Pointer Topology)
        // Format: (r, c, skip_count, width, thunk)
        static __AXI_TABLE: &[(usize, usize, usize, usize, fn() -> $crate::serde_json::Value)] = &[
            $($nodes)*
        ];

        move |__axi_row: usize, __axi_col: usize| -> $crate::serde_json::Value {
            // O(log N) Hierarchical Skip Search
            let mut __axi_idx = 0;
            while __axi_idx < __AXI_TABLE.len() {
                let (__axi_r, __axi_c, __axi_skip, __axi_width, __axi_thunk) = __AXI_TABLE[__axi_idx];

                if __axi_r == __axi_row && __axi_c == __axi_col {
                    return __axi_thunk();
                }

                // If target is inside this node's subtree (Descendant Check)
                if __axi_row > __axi_r && __axi_col >= __axi_c && __axi_col < __axi_c + __axi_width {
                    __axi_idx += 1; // Dive into the subtree
                } else {
                    __axi_idx += __axi_skip + 1; // Skip the entire subtree instantly
                }
            }
            $crate::serde_json::Value::Null
        }
    }};
}

// --- Dispatcher / Continuation (CPS) ---
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_call {
    // FINALIZE
    ((FINALIZE), [ $($c:tt)* ], [ $($nodes:tt)* ]) => {
        $crate::__impl_finalize!([ $($nodes)* ])
    };

    // OBJ_V_DONE: Finished evaluating V in { K: V, rest }
    ((OBJ_V_DONE, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], { $($rest:tt)+ }, $cb:tt), [ $($ret_c:tt)* ], [ $($v_nodes:tt)* ]) => {
        $crate::__impl_obj!(
            { $($rest)+ }, [ $($orig_r)* ], [ $($ret_c)* ],
            (OBJ_REST_DONE, $k, [ $($orig_r)* ], [ $($orig_c)* ], [ $($ret_c)* ], [ $($v_nodes)* ], $cb)
        )
    };

    // OBJ_REST_DONE: Finished evaluating rest in { K: V, rest }
    ((OBJ_REST_DONE, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], [ $($ret_c:tt)* ], [ $($v_nodes:tt)* ], $cb:tt), [ $($final_c:tt)* ], [ $($rest_nodes:tt)* ]) => {
        $crate::__impl_call!(
            $cb,
            [ $($final_c)* ],
            [
                (
                    $crate::__axi_calc!([$($orig_r)*]),
                    $crate::__axi_calc!([$($orig_c)*]),
                    $crate::__impl_count!($($v_nodes)*), // Skip Count
                    $crate::__axi_calc!([$($ret_c)*]) - $crate::__axi_calc!([$($orig_c)*]), // Width
                    (|| $crate::serde_json::json!($k)) as fn() -> $crate::serde_json::Value
                ),
                $($v_nodes)*
                $($rest_nodes)*
            ]
        )
    };

    // OBJ_LAST_V_DONE: Finished evaluating V in { K: V }
    ((OBJ_LAST_V_DONE, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], $cb:tt), [ $($ret_c:tt)* ], [ $($v_nodes:tt)* ]) => {
        $crate::__impl_call!(
            $cb,
            [ $($ret_c)* ],
            [
                (
                    $crate::__axi_calc!([$($orig_r)*]),
                    $crate::__axi_calc!([$($orig_c)*]),
                    $crate::__impl_count!($($v_nodes)*),
                    $crate::__axi_calc!([$($ret_c)*]) - $crate::__axi_calc!([$($orig_c)*]),
                    (|| $crate::serde_json::json!($k)) as fn() -> $crate::serde_json::Value
                ),
                $($v_nodes)*
            ]
        )
    };

    // ARR_H_DONE: Finished evaluating H in [ H, rest ]
    ((ARR_H_DONE, [ $($rest:tt)+ ], [ $($orig_r:tt)* ], $cb:tt), [ $($ret_c:tt)* ], [ $($h_nodes:tt)* ]) => {
        $crate::__impl_arr!(
            [ $($rest)+ ], [ $($orig_r)* ], [ $($ret_c)* ],
            (ARR_REST_DONE, [ $($h_nodes)* ], $cb)
        )
    };

    // ARR_REST_DONE: Finished evaluating rest in [ H, rest ]
    ((ARR_REST_DONE, [ $($h_nodes:tt)* ], $cb:tt), [ $($final_c:tt)* ], [ $($rest_nodes:tt)* ]) => {
        $crate::__impl_call!(
            $cb,
            [ $($final_c)* ],
            [
                $($h_nodes)*
                $($rest_nodes)*
            ]
        )
    };
}

// Counts the number of nodes (tuples) in a token stream
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_count {
    () => { 0usize };
    ( $_x:tt , $($rest:tt)* ) => { 1usize + $crate::__impl_count!($($rest)*) };
}

// --- Walkers ---
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_walk {
    // Object
    ({ $($content:tt)* }, $r:tt, $c:tt, $cb:tt) => {
        $crate::__impl_obj!({ $($content)* }, $r, $c, $cb)
    };
    // Array
    ([ $($content:tt)* ], $r:tt, $c:tt, $cb:tt) => {
        $crate::__impl_arr!([ $($content)* ], $r, $c, $cb)
    };
    // Leaf
    ($val:tt, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!(
            $cb,
            [ $($c)* () ],
            [
                (
                    $crate::__axi_calc!([$($r)*]),
                    $crate::__axi_calc!([$($c)*]),
                    0usize, // Leaf has 0 skip
                    1usize, // Leaf has width 1
                    (|| $crate::serde_json::json!($val)) as fn() -> $crate::serde_json::Value
                ),
            ]
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_obj {
    // Empty -> Consume Void (Advance C, emit no node)
    ({ }, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!($cb, [ $($c)* () ], [ ])
    };
    // Siblings
    ({ $k:tt : $v:tt , $($rest:tt)+ }, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!(
            $v, [ $($r)* () ], [ $($c)* ],
            (OBJ_V_DONE, $k, [ $($r)* ], [ $($c)* ], { $($rest)+ }, $cb)
        )
    };
    // Last Item
    ({ $k:tt : $v:tt $(,)? }, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!(
            $v, [ $($r)* () ], [ $($c)* ],
            (OBJ_LAST_V_DONE, $k, [ $($r)* ], [ $($c)* ], $cb)
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_arr {
    // Empty -> Consume Void
    ([ ], [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!($cb, [ $($c)* () ], [ ])
    };
    // Siblings
    ([ $h:tt , $($rest:tt)+ ], [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!(
            $h, [ $($r)* ], [ $($c)* ],
            (ARR_H_DONE, [ $($rest)+ ], [ $($r)* ], $cb)
        )
    };
    // Last Item
    ([ $h:tt $(,)? ], [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!($h, [ $($r)* ], [ $($c)* ], $cb)
    };
}
