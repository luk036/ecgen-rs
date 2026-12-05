//! ecgen-rs: Enumerative Combinatorics Generation
//!
//! A library for generating combinatorial structures like permutations,
//! combinations, set partitions, and binary Gray codes.
//!
//! ## Features
//!
//! - `std` (default): Enables standard library support and logging
//!
//! ## Logging
//!
//! When the `std` feature is enabled, you can use the logging module:
//!
//! ```rust,ignore
//! use ecgen::logging::init_logger;
//!
//! init_logger();
//! log::info!("Application started");
//! ```
//!
//! Set the RUST_LOG environment variable to control log level:
//! ```bash
//! RUST_LOG=debug cargo run --features std
//! ```

pub mod combin;
pub mod combin_old;
pub mod gray_code;
pub mod perm;
pub mod perm_old;
pub mod set_bipart;
pub mod set_partition;
pub mod set_partition_old;

pub use crate::combin::{comb, combination, emk, emk_comb_gen};
pub use crate::combin_old::{emk_gen, emk_neg};
pub use crate::gray_code::{brgc, brgc_bool, brgc_gen, brgc_with};
pub use crate::perm::{ehr_gen, factorial, factorial_n, sjt, sjt2, sjt_gen};
pub use crate::set_bipart::{set_bipart_gen, stirling2nd2, stirling2nd2_n};
pub use crate::set_partition::{set_partition_gen, stirling2nd, stirling2nd_n};
pub use crate::set_partition_old::set_partition_gen_old;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brgc() {
        let mut cnt = 1;
        for _n in brgc_gen(3) {
            cnt += 1;
        }
        assert_eq!(cnt, 8);
    }

    #[test]
    fn test_sjt() {
        let mut cnt = 0;
        for _n in sjt_gen(4) {
            cnt += 1;
        }
        assert_eq!(cnt, factorial(4));
    }

    #[test]
    fn test_ehr() {
        let mut cnt = 1;
        for _n in ehr_gen(4) {
            cnt += 1;
        }
        assert_eq!(cnt, factorial(4));
    }

    #[test]
    fn test_emk_even_odd() {
        let mut cnt = 1;
        for (_x, _y) in emk_comb_gen(16, 5) {
            cnt += 1;
        }
        assert_eq!(cnt, comb(16, 5));
    }

    #[test]
    fn test_emk_odd_odd() {
        let mut cnt = 1;
        for (_x, _y) in emk_comb_gen(15, 5) {
            cnt += 1;
        }
        assert_eq!(cnt, comb(15, 5));
    }

    #[test]
    fn test_emk_even_even() {
        let mut cnt = 1;
        for (_x, _y) in emk_comb_gen(16, 6) {
            cnt += 1;
        }
        assert_eq!(cnt, comb(16, 6));
    }

    #[test]
    fn test_emk_odd_even() {
        let mut cnt = 1;
        for (_x, _y) in emk_comb_gen(15, 6) {
            cnt += 1;
        }
        assert_eq!(cnt, comb(15, 6));
    }

    #[test]
    fn test_set_partition_special() {
        const N: usize = 2;
        const K: usize = 2;

        let mut cnt = 1;
        for (_x, _y) in set_partition_gen(N, K) {
            cnt += 1;
        }
        assert_eq!(cnt, stirling2nd(2, 2));
    }

    #[test]
    fn test_set_bipart_even() {
        const N: usize = 5;

        // 0 0 0 0 0 1
        let mut b = [0; N + 1];
        b[N] = 1; // b[0] is unused
        let mut cnt = 1;
        for x in set_bipart_gen(N) {
            let old = b[x];
            b[x] = 1 - b[x];
            println!("Move {} from Block {} to Block {}", x, old, b[x]);
            cnt += 1;
        }
        assert_eq!(cnt, stirling2nd2(5));
    }

    #[test]
    fn test_set_bipart_special() {
        const N: usize = 2;

        let mut cnt = 1;
        for _x in set_bipart_gen(N) {
            cnt += 1;
        }
        assert_eq!(cnt, stirling2nd2(N));
    }

    #[test]
    fn test_emk_k_is_1() {
        let mut cnt = 1;
        for (_x, _y) in emk_comb_gen(5, 1) {
            cnt += 1;
        }
        assert_eq!(cnt, comb(5, 1));
    }

    #[test]
    fn test_emk_k_is_n_minus_1() {
        let mut cnt = 1;
        for (_x, _y) in emk_comb_gen(5, 4) {
            cnt += 1;
        }
        assert_eq!(cnt, comb(5, 4));
    }

    #[test]
    fn test_sjt_cycle() {
        let mut p = [0, 1, 2];
        for i in sjt_gen(3) {
            p.swap(i, i + 1);
        }
        assert_eq!(p, [0, 1, 2]);
    }

    #[test]
    fn test_ehr_cycle() {
        let mut p = [0, 1, 2];
        for i in ehr_gen(3) {
            p.swap(0, i);
        }
        assert_ne!(p, [0, 1, 2]);
    }

    #[test]
    fn test_set_partition_gen_n4_k3() {
        let mut p = [0, 0, 1, 2];
        let mut cnt = 1;
        for (i, j) in set_partition_gen(4, 3) {
            p[i - 1] = j;
            cnt += 1;
        }
        assert_eq!(cnt, stirling2nd(4, 3));
    }

    #[test]
    fn test_set_bipart_gen_n3() {
        let mut cnt = 1;
        for _x in set_bipart_gen(3) {
            cnt += 1;
        }
        assert_eq!(cnt, stirling2nd2(3));
    }
}

#[cfg(feature = "std")]
pub mod logging;
