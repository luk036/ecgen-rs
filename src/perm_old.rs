//! Legacy permutation generation
//!
//! This module mirrors the C++ `perm_old.hpp` interface. It exposes the
//! list-based Steinhaus-Johnson-Trotter generator [`sjt2`], which yields the
//! actual permutation vectors instead of swap indices.
//!
//! The implementation lives in [`crate::perm`]; this module is kept as a
//! compatibility layer and re-exports it under the legacy path.
//!
//! ## Key Functions
//!
//! - [`sjt2`] - Generate all permutations as vectors

pub use crate::perm::sjt2;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perm::factorial;

    #[test]
    fn test_sjt2_odd() {
        let mut cnt = 0;
        for p in sjt2(5) {
            assert_eq!(p.len(), 5);
            cnt += 1;
        }
        assert_eq!(cnt, factorial(5));
    }

    #[test]
    fn test_sjt2_even() {
        let mut cnt = 0;
        for p in sjt2(6) {
            assert_eq!(p.len(), 6);
            cnt += 1;
        }
        assert_eq!(cnt, factorial(6));
    }

    #[test]
    fn test_sjt2_base_case() {
        let perms: Vec<_> = sjt2(2).into_iter().collect();
        assert_eq!(perms, vec![vec![0, 1], vec![1, 0]]);
    }
}
