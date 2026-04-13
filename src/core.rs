// ============================================================================
// AXIOMA: Compile-Time JSON Topology Projection Engine
// ============================================================================
// The Three Engines:
// 1. `kotowari!` (The Lossy Flash Engine)
//    - Extreme compile-time speed and minimal AST footprint.
//    - Projects pure values to coordinates. Topology cannot be reconstructed.
//
// 2. `axioma!` (The Lossless Flash Engine)
//    - O(1) Match-based routing (Text Segment).
//    - Returns `(NodeKind, next_c, Value)` to allow full topology reconstruction.
//
// 3. `imprint!` (The Drive Engine)
//    - O(log N) Hierarchical Skip Search.
//    - Projects static data via skip-list topology (Data Segment), best for huge JSONs.
// ============================================================================

// ============================================================================
// SHARED UTILS (Zero-Cost Flat Array Length Calculation)
// ============================================================================
#[macro_export]
#[doc(hidden)]
macro_rules! __axi_calc {
    ( [ MAX ] ) => { usize::MAX };
    ( [ ] ) => { 0usize };
    ( [ $($tok:tt)+ ] ) => {
        [ $( $crate::__axi_unit!($tok) ),* ].len()
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_unit {
    ($_:tt) => {
        ()
    };
}

// ============================================================================
// MACRO 1: kotowari! (Original Engine - Lossy / No Variables)
// Returns: AxiValue
// ============================================================================
#[macro_export]
macro_rules! kotowari {
    ($($json:tt)+) => {{
        $crate::__kotowari_walk!( $($json)+, [], [], [], (FINALIZE) )
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __kotowari_finalize {
    ([$($r:tt)*], [$($c:tt)*], [ $($arm:tt)* ]) => {
        move |__axi_row: usize, __axi_col: usize| -> $crate::AxiValue {
            match (__axi_row, __axi_col) {
                $($arm)*
                _ => $crate::AxiValue::Null,
            }
        }
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __kotowari_call {
    ((FINALIZE), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__kotowari_finalize!([$($r)*], [$($c)*], $buf)
    };
    ((NEXT_OBJ, { $($rest:tt)+ }, [ $($p_row:tt)* ], $cb:tt), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__kotowari_obj!({ $($rest)+ }, [ $($p_row)* ], [ $($c)* ], $buf, $cb)
    };
    ((NEXT_ARR, [ $($rest:tt)+ ], [ $($p_row:tt)* ], $cb:tt), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__kotowari_arr!([ $($rest)+ ], [ $($p_row)* ], [ $($c)* ], $buf, $cb)
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __kotowari_walk {
    ({ $($content:tt)* }, $r:tt, $c:tt, $b:tt, $cb:tt) => {
        $crate::__kotowari_obj!({ $($content)* }, $r, $c, $b, $cb)
    };
    ([ $($content:tt)* ], $r:tt, $c:tt, $b:tt, $cb:tt) => {
        $crate::__kotowari_arr!([ $($content)* ], $r, $c, $b, $cb)
    };
    (null, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__kotowari_call!( $cb, [ $($r)* ], [ $($c)* () ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                => $crate::AxiValue::Null,
        ] )
    };
    ($val:tt, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__kotowari_call!( $cb, [ $($r)* ], [ $($c)* () ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                => $crate::into_axi_value($val, stringify!($val)),
        ] )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __kotowari_obj {
    ({ }, [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__kotowari_call!($cb, [ $($r)* ], [ $($c)* () ], $b)
    };
    ({ $k:tt : $v:tt , $($rest:tt)+ }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__kotowari_walk!( $v, [ $($r)* () ], [ $($c)* ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                => $crate::into_axi_value($k, stringify!($k)),
        ], (NEXT_OBJ, { $($rest)+ }, [ $($r)* ], $cb) )
    };
    ({ $k:tt : $v:tt }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__kotowari_walk!( $v, [ $($r)* () ], [ $($c)* ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                => $crate::into_axi_value($k, stringify!($k)),
        ], $cb )
    };
    ({ $k:tt : $v:tt , }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__kotowari_walk!( $v, [ $($r)* () ], [ $($c)* ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*])
                => $crate::into_axi_value($k, stringify!($k)),
        ], $cb )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __kotowari_arr {
    ([ ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__kotowari_call!($cb, [ $($r)* ], [ $($c)* () ], $b)
    };
    ([ $h:tt , $($rest:tt)+ ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__kotowari_walk!( $h, [ $($r)* ], [ $($c)* ], $b, (NEXT_ARR, [ $($rest)+ ], [ $($r)* ], $cb) )
    };
    ([ $h:tt ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__kotowari_walk!( $h, [ $($r)* ], [ $($c)* ], $b, $cb )
    };
    ([ $h:tt , ], [ $($r:tt)* ], [ $($c:tt)* ], $b:tt, $cb:tt) => {
        $crate::__kotowari_walk!( $h, [ $($r)* ], [ $($c)* ], $b, $cb )
    };
}

// ============================================================================
// MACRO 2: axioma! (Flash Engine - Lossless / Variables Tracked)
// Returns: (u8, usize, AxiValue) representing (NodeKind, next_c, Value)
//
// Topology Encoding (NodeKind u8):
//   1: Object Key
//   2: Object Value
//   3: Array Item
//   4: Empty Object {}
//   5: Empty Array []
//   0: Out of bounds / Null default
//
// `next_c` (usize) provides the exact sibling offset, allowing O(1) subtree skipping.
// ============================================================================
#[macro_export]
macro_rules! axioma {
    ($($json:tt)+) => {{
        $crate::__axi_walk!( $($json)+, [], [], 0u8, [], (FINALIZE) )
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_finalize {
    ([$($r:tt)*], [$($c:tt)*], [ $($arm:tt)* ]) => {
        move |__axi_row: usize, __axi_col: usize| -> (u8, usize, $crate::AxiValue) {
            match (__axi_row, __axi_col) {
                $($arm)*
                _ => (0, usize::MAX, $crate::AxiValue::Null),
            }
        }
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_call {
    ((FINALIZE), [ $($r:tt)* ], [ $($c:tt)* ], $buf:tt) => {
        $crate::__axi_finalize!([$($r)*], [$($c)*], $buf)
    };

    ((NEXT_OBJ, $k:tt, { $($rest:tt)+ }, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], $cb:tt), [ $($ret_r:tt)* ], [ $($ret_c:tt)* ], [ $($b:tt)* ]) => {
        $crate::__axi_obj!( { $($rest)+ }, [ $($orig_r)* ], [ $($ret_c)* ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($orig_r)*]) && __axi_c == $crate::__axi_calc!([$($orig_c)*]) => (
                1u8, $crate::__axi_calc!([$($ret_c)*]), $crate::into_axi_value($k, stringify!($k))
            ),
        ], $cb )
    };

    ((LAST_OBJ, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], $cb:tt), [ $($ret_r:tt)* ], [ $($ret_c:tt)* ], [ $($b:tt)* ]) => {
        $crate::__axi_call!( $cb, [ $($ret_r)* ], [ $($ret_c)* ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($orig_r)*]) && __axi_c == $crate::__axi_calc!([$($orig_c)*]) => (
                1u8, $crate::__axi_calc!([$($ret_c)*]), $crate::into_axi_value($k, stringify!($k))
            ),
        ] )
    };

    ((NEXT_ARR, [ $($rest:tt)+ ], [ $($orig_r:tt)* ], $cb:tt), [ $($ret_r:tt)* ], [ $($ret_c:tt)* ], $buf:tt) => {
        $crate::__axi_arr!([ $($rest)+ ], [ $($orig_r)* ], [ $($ret_c)* ], $buf, $cb)
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_walk {
    ({ $($content:tt)* }, [ $($r:tt)* ], [ $($c:tt)* ], $lk:expr, $b:tt, $cb:tt) => {
        $crate::__axi_obj!({ $($content)* }, [ $($r)* ], [ $($c)* ], $b, $cb)
    };
    ([ $($content:tt)* ], [ $($r:tt)* ], [ $($c:tt)* ], $lk:expr, $b:tt, $cb:tt) => {
        $crate::__axi_arr!([ $($content)* ], [ $($r)* ], [ $($c)* ], $b, $cb)
    };
    (null, [ $($r:tt)* ], [ $($c:tt)* ], $lk:expr, [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_call!( $cb, [ $($r)* ], [ $($c)* () ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*]) => (
                $lk, $crate::__axi_calc!([$($c)* ()]), $crate::AxiValue::Null
            ),
        ] )
    };
    ($val:tt, [ $($r:tt)* ], [ $($c:tt)* ], $lk:expr, [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_call!( $cb, [ $($r)* ], [ $($c)* () ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*]) => (
                $lk, $crate::__axi_calc!([$($c)* ()]), $crate::into_axi_value($val, stringify!($val))
            ),
        ] )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_obj {
    ({ }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_call!($cb, [ $($r)* ], [ $($c)* () ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*]) => (
                4u8, $crate::__axi_calc!([$($c)* ()]), $crate::AxiValue::Null
            ),
        ])
    };
    ({ $k:tt : $v:tt , $($rest:tt)+ }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!( $v, [ $($r)* () ], [ $($c)* ], 2u8, [ $($b)* ], (NEXT_OBJ, $k, { $($rest)+ }, [ $($r)* ], [ $($c)* ], $cb) )
    };
    ({ $k:tt : $v:tt }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!( $v, [ $($r)* () ], [ $($c)* ], 2u8, [ $($b)* ], (LAST_OBJ, $k, [ $($r)* ], [ $($c)* ], $cb) )
    };
    ({ $k:tt : $v:tt , }, [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!( $v, [ $($r)* () ], [ $($c)* ], 2u8, [ $($b)* ], (LAST_OBJ, $k, [ $($r)* ], [ $($c)* ], $cb) )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __axi_arr {
    ([ ], [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_call!($cb, [ $($r)* ], [ $($c)* () ], [
            $($b)*
            (__axi_r, __axi_c) if __axi_r == $crate::__axi_calc!([$($r)*]) && __axi_c == $crate::__axi_calc!([$($c)*]) => (
                5u8, $crate::__axi_calc!([$($c)* ()]), $crate::AxiValue::Null
            ),
        ])
    };
    ([ $h:tt , $($rest:tt)+ ], [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!( $h, [ $($r)* ], [ $($c)* ], 3u8, [ $($b)* ], (NEXT_ARR, [ $($rest)+ ], [ $($r)* ], $cb) )
    };
    ([ $h:tt ], [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!( $h, [ $($r)* ], [ $($c)* ], 3u8, [ $($b)* ], $cb )
    };
    ([ $h:tt , ], [ $($r:tt)* ], [ $($c:tt)* ], [ $($b:tt)* ], $cb:tt) => {
        $crate::__axi_walk!( $h, [ $($r)* ], [ $($c)* ], 3u8, [ $($b)* ], $cb )
    };
}

// ============================================================================
// MACRO 3: imprint! (Drive Engine)
// Static data projection via O(log N) Skip-List Topology (Data Segment)
// ============================================================================

#[macro_export]
macro_rules! imprint {
    ($($json:tt)+) => {{
        $crate::__impl_walk!( $($json)+, [], [], (FINALIZE) )
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_finalize {
    ([ $($nodes:tt)* ]) => {{
        static __AXI_TABLE: &[(usize, usize, usize, usize, fn() -> $crate::AxiValue)] = &[
            $($nodes)*
        ];

        move |__axi_row: usize, __axi_col: usize| -> $crate::AxiValue {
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
            $crate::AxiValue::Null
        }
    }};
}

// --- Dispatcher / Continuation (CPS) ---
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_call {
    ((FINALIZE), [ $($c:tt)* ], [ $($nodes:tt)* ]) => {
        $crate::__impl_finalize!([ $($nodes)* ])
    };

    ((OBJ_V_DONE, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], { $($rest:tt)+ }, $cb:tt), [ $($ret_c:tt)* ], [ $($v_nodes:tt)* ]) => {
        $crate::__impl_obj!(
            { $($rest)+ }, [ $($orig_r)* ], [ $($ret_c)* ],
            (OBJ_REST_DONE, $k, [ $($orig_r)* ], [ $($orig_c)* ], [ $($ret_c)* ], [ $($v_nodes)* ], $cb)
        )
    };

    ((OBJ_REST_DONE, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], [ $($ret_c:tt)* ], [ $($v_nodes:tt)* ], $cb:tt), [ $($final_c:tt)* ], [ $($rest_nodes:tt)* ]) => {
        $crate::__impl_call!(
            $cb, [ $($final_c)* ], [
                (
                    $crate::__axi_calc!([$($orig_r)*]),
                    $crate::__axi_calc!([$($orig_c)*]),
                    $crate::__impl_count!($($v_nodes)*), // Skip Count
                    $crate::__axi_calc!([$($ret_c)*]) - $crate::__axi_calc!([$($orig_c)*]), // Width
                    // 修正: json! を廃止し、AxiValue を生成するクロージャに変更
                    (|| $crate::into_axi_value($k, stringify!($k))) as fn() -> $crate::AxiValue
                ),
                $($v_nodes)*
                $($rest_nodes)*
            ]
        )
    };

    ((OBJ_LAST_V_DONE, $k:tt, [ $($orig_r:tt)* ], [ $($orig_c:tt)* ], $cb:tt), [ $($ret_c:tt)* ], [ $($v_nodes:tt)* ]) => {
        $crate::__impl_call!(
            $cb, [ $($ret_c)* ], [
                (
                    $crate::__axi_calc!([$($orig_r)*]),
                    $crate::__axi_calc!([$($orig_c)*]),
                    $crate::__impl_count!($($v_nodes)*),
                    $crate::__axi_calc!([$($ret_c)*]) - $crate::__axi_calc!([$($orig_c)*]),
                    (|| $crate::into_axi_value($k, stringify!($k))) as fn() -> $crate::AxiValue
                ),
                $($v_nodes)*
            ]
        )
    };

    ((ARR_H_DONE, [ $($rest:tt)+ ], [ $($orig_r:tt)* ], $cb:tt), [ $($ret_c:tt)* ], [ $($h_nodes:tt)* ]) => {
        $crate::__impl_arr!(
            [ $($rest)+ ], [ $($orig_r)* ], [ $($ret_c)* ],
            (ARR_REST_DONE, [ $($h_nodes)* ], $cb)
        )
    };

    ((ARR_REST_DONE, [ $($h_nodes:tt)* ], $cb:tt), [ $($final_c:tt)* ], [ $($rest_nodes:tt)* ]) => {
        $crate::__impl_call!(
            $cb, [ $($final_c)* ], [
                $($h_nodes)*
                $($rest_nodes)*
            ]
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_count {
    () => { 0usize };
    ( $( $node:tt , )+ ) => {
        [ $( $crate::__axi_unit!($node) ),* ].len()
    };
}

// --- Walkers ---
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_walk {
    ({ $($content:tt)* }, $r:tt, $c:tt, $cb:tt) => {
        $crate::__impl_obj!({ $($content)* }, $r, $c, $cb)
    };
    ([ $($content:tt)* ], $r:tt, $c:tt, $cb:tt) => {
        $crate::__impl_arr!([ $($content)* ], $r, $c, $cb)
    };
    (null, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!( $cb, [ $($c)* () ], [
            (
                $crate::__axi_calc!([$($r)*]),
                $crate::__axi_calc!([$($c)*]),
                0usize,
                1usize,
                (|| $crate::AxiValue::Null) as fn() -> $crate::AxiValue
            ),
        ] )
    };
    ($val:tt, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!( $cb, [ $($c)* () ], [
            (
                $crate::__axi_calc!([$($r)*]),
                $crate::__axi_calc!([$($c)*]),
                0usize, // Leaf has 0 skip
                1usize, // Leaf has width 1
                (|| $crate::into_axi_value($val, stringify!($val))) as fn() -> $crate::AxiValue
            ),
        ] )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_obj {
    ({ }, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!($cb, [ $($c)* () ], [ ])
    };
    ({ $k:tt : $v:tt , $($rest:tt)+ }, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!( $v, [ $($r)* () ], [ $($c)* ], (OBJ_V_DONE, $k, [ $($r)* ], [ $($c)* ], { $($rest)+ }, $cb) )
    };
    ({ $k:tt : $v:tt $(,)? }, [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!( $v, [ $($r)* () ], [ $($c)* ], (OBJ_LAST_V_DONE, $k, [ $($r)* ], [ $($c)* ], $cb) )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __impl_arr {
    ([ ], [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_call!($cb, [ $($c)* () ], [ ])
    };
    ([ $h:tt , $($rest:tt)+ ], [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!( $h, [ $($r)* ], [ $($c)* ], (ARR_H_DONE, [ $($rest)+ ], [ $($r)* ], $cb) )
    };
    ([ $h:tt $(,)? ], [ $($r:tt)* ], [ $($c:tt)* ], $cb:tt) => {
        $crate::__impl_walk!($h, [ $($r)* ], [ $($c)* ], $cb)
    };
}
