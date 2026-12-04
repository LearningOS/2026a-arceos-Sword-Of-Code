//! Collection types.
//!
//! Re-exports everything in [`alloc::collections`] (BTreeMap, VecDeque, ...),
//! and adds [`HashMap`], which `alloc` doesn't provide.

pub use alloc::collections::*;

mod hash_map;

pub use hash_map::HashMap;
