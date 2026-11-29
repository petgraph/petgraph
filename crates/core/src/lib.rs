#![no_std]
#![allow(clippy::missing_errors_doc, reason = "bootstrap")]

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "petgraph_0_8_compatibility")]
pub mod compatibility_impls;
pub mod edge;
pub mod graph;
pub mod id;
pub mod node;
#[cfg(feature = "test-utils")]
pub mod utils;

#[must_use]
pub const fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
