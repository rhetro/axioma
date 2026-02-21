// src/lib.rs

#![doc = include_str!("../README.md")]

pub use serde_json;

pub mod prelude;

#[macro_use]
pub mod core;
