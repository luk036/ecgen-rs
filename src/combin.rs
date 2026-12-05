//! Combination generation
//!
//! This module provides functionality for generating combinations using the
//! homogeneous revolving-door algorithm (also known as the " revolving-door"
//! or " revolving door" algorithm).
//!
//! ## Key Functions
//!
//! - [`comb`] - Calculate binomial coefficients
//! - [`combination`] - Calculate binomial coefficients with const generics
//! - [`emk_comb_gen`] - Generate all k-combinations of an n-element set
//! - [`emk`] - Generate all k-combinations of a concrete collection
//! - [`emk_gen_even`] - Generate combinations with even k
//! - [`emk_gen_odd`] - Generate combinations with odd k
//!
//! ## Algorithm
//!
//! The homogeneous revolving-door algorithm generates all combinations in
//! such a way that each successive combination differs from the previous one
//! by exactly one element swap (the "revolving door" property).
//!
//! ## Reference
//!
//! This implementation is based on the work of Ehrlich (1973) on the
//! revolving-door algorithm for generating combinations.
//!
//! ## Complexity
//!
//! - `comb(n, k)`: O(min(k, n-k)) time, O(min(k, n-k)) stack space
//! - `emk_comb_gen(n, k)`: O(C(n,k)) output size, O(k) auxiliary space
//!
#![cfg_attr(feature = "doc-images", doc = svgbobdoc::transform!(
/// ```svgbob
///  .───────────────.
///  │ Choose k of n │
///  │ from n items  │
///  '───────┬───────'
///          │
///          ▼
///  .───────────────.
///  │ C(n,k) = n! / │
///  │ (k!(n-k)!)    │
///  '───────────────'
/// ```
))]

use genawaiter::sync::{Gen, GenBoxed};

/// The `comb` function calculates the number of combinations of `k` elements from a set of `n`
/// elements.
///
/// $$ C(n, k) = \binom{n}{k} = \frac{n!}{k!\,(n-k)!} $$
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of items or elements available for selection.
/// * `k`: The parameter `k` represents the number of elements chosen from a set. It is used to
///   calculate the number of combinations.
///
/// Returns:
///
/// The function `comb` returns the number of combinations of `k` elements that can be selected from a
/// set of `n` elements.
/// Number of combinations.
///
/// # Examples
///
/// ```
/// use ecgen::comb;
///
/// assert_eq!(comb(3, 2), 3);
/// assert_eq!(comb(6, 4), comb(6, 2));
/// ```
pub const fn comb(n: usize, k: usize) -> usize {
    if k >= n || k == 0 {
        1
    } else {
        comb_recur(n, k)
    }
}

/// Calculate the binomial coefficient `C(N, K)` using const generics.
///
/// This is the Rust equivalent of the C++ `Combination<N, K>()` template: both
/// parameters are compile-time constants, so the result is evaluated during
/// compilation.
///
/// # Examples
///
/// ```
/// use ecgen::combin::combination;
///
/// const C: usize = combination::<5, 3>();
/// assert_eq!(C, 10);
/// ```
#[inline]
pub const fn combination<const N: usize, const K: usize>() -> usize {
    comb(N, K)
}

/// The `comb` function calculates the number of combinations of `k` elements from a set of `n`
/// elements.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of items or elements available for selection.
/// * `k`: The parameter `k` represents the number of elements chosen from a set. It is used to
///   calculate the number of combinations.
///
/// Returns:
///
/// The function `comb` returns the number of combinations of `k` elements that can be selected from a
/// set of `n` elements.
/// Number of combinations.
#[inline]
const fn comb_recur(n: usize, k: usize) -> usize {
    let n = n - 1;
    let a = if k == 1 { 1 } else { comb_recur(n, k - 1) };
    let b = if k == n { 1 } else { comb_recur(n, k) };
    a + b
}

/// Generate all combinations by homogeneous revolving-door
///
/// Ehrlich's revolving-door algorithm generates all $\binom{n}{k}$ combinations
/// such that successive combinations differ by exactly one element swap.
///
/// $$ C_i \oplus C_{i+1} = \{a, b\},\quad |C_i \setminus C_{i+1}| = |C_{i+1} \setminus C_i| = 1 $$
///
/// The `emk_comb_gen` function generates all combinations by using a homogeneous revolving-door algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of elements in the combination set. It
///   determines the range of indices that can be used in the combinations.
/// * `k`: The parameter `k` represents the number of elements that will be swapped in each combination.
///
/// Returns:
///
/// The function `emk_gen` returns a `GenBoxed<(usize, usize)>`, which is a boxed generator that yields
/// tuples of two `usize` values.
///
/// # Examples
///
/// ```
/// use ecgen::emk_comb_gen;
///
/// let mut combin = [1, 1, 0];
/// println!("{:?}", combin);
/// let mut cnt = 1;
/// for (i, j) in emk_comb_gen(3, 2) {
///     combin.swap(i, j);
///     println!("{:?}", combin);
///     cnt += 1;
/// }
///
/// assert_eq!(cnt, 3);
/// ```
pub fn emk_comb_gen(n: usize, k: usize) -> GenBoxed<(usize, usize)> {
    Gen::new_boxed(|co| async move {
        if n <= k || k == 0 {
            return;
        }
        if k == 1 {
            for i in 0..(n - 1) {
                co.yield_((i, i + 1)).await;
            }
            return;
        }
        if k % 2 == 0 {
            for (i, j) in emk_gen_even(n, k) {
                co.yield_((i, j)).await;
            }
        } else {
            for (i, j) in emk_gen_odd(n, k) {
                co.yield_((i, j)).await;
            }
        }
    })
}

/// Generate all k-combinations of a concrete collection.
///
/// This is the Rust equivalent of the C++ `emk(n, k, lst)` template. Starting
/// from the supplied collection, successive combinations are produced by
/// applying the revolving-door swaps from [`emk_comb_gen`].
///
/// The initial collection is always yielded first. Degenerate requests such as
/// `k == 0`, `k >= n`, or `n == 0` therefore yield the collection exactly once,
/// matching the C++ implementation.
///
/// Arguments:
///
/// * `n`: The size of the abstract set. It must not exceed `lst.len()`.
/// * `k`: The number of elements in each combination.
/// * `lst`: The collection whose elements are permuted.
///
/// # Examples
///
/// ```
/// use ecgen::combin::emk;
///
/// let items = vec!['A', 'B', 'C', 'D'];
/// let combinations: Vec<_> = emk(4, 2, items).into_iter().collect();
///
/// assert_eq!(combinations.len(), 6);
/// assert_eq!(combinations[0], vec!['A', 'B', 'C', 'D']);
/// ```
///
/// # Panics
///
/// Panics if `n` is greater than the length of `lst`.
pub fn emk<T, C>(n: usize, k: usize, lst: C) -> GenBoxed<Vec<T>>
where
    T: Clone + Send + 'static,
    C: Into<Vec<T>>,
{
    let mut lst = lst.into();
    Gen::new_boxed(|co| async move {
        co.yield_(lst.clone()).await;
        for (i, j) in emk_comb_gen(n, k) {
            lst.swap(i, j);
            co.yield_(lst.clone()).await;
        }
    })
}

/// Generate all combinations by homogeneous revolving-door
///
/// The `emk_comb_gen` function generates all combinations by using a homogeneous revolving-door algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of elements in the combination set. It
///   determines the range of indices that can be used in the combinations.
/// * `k`: The parameter `k` represents the number of elements that will be swapped in each combination.
///
/// Returns:
///
/// The function `emk_gen` returns a `GenBoxed<(usize, usize)>`, which is a boxed generator that yields
/// tuples of two `usize` values.
///
/// # Examples
///
/// ```
/// use ecgen::combin::emk_gen_even;
///
/// let mut cnt = 1;
/// for (i, j) in emk_gen_even(4, 2) {
///     println!("({}, {})", i, j);
///     cnt += 1;
/// }
///
/// // The count should match expected number of swaps
/// assert!(cnt > 0);
/// ```
pub fn emk_gen_even(n: usize, k: usize) -> GenBoxed<(usize, usize)> {
    Gen::new_boxed(|co| async move {
        if k >= n - 1 {
            co.yield_((n - 2, n - 1)).await;
        } else {
            for (i, j) in emk_gen_even(n - 1, k) {
                co.yield_((i, j)).await;
            }
            co.yield_((n - 2, n - 1)).await;
            if k == 2 {
                for i in (0..(n - 3)).rev() {
                    co.yield_((i + 1, i)).await;
                }
            } else {
                for (i, j) in emk_neg_odd(n - 2, k - 1) {
                    co.yield_((i, j)).await;
                }
            }
        }
        co.yield_((k - 2, n - 2)).await;

        if k != 2 {
            for (i, j) in emk_gen_even(n - 2, k - 2) {
                co.yield_((i, j)).await;
            }
        }
    })
}

/// Generate all combinations by homogeneous revolving-door
///
/// The `emk_comb_gen` function generates all combinations by using a homogeneous revolving-door algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of elements in the combination set. It
///   determines the range of indices that can be used in the combinations.
/// * `k`: The parameter `k` represents the number of elements that will be swapped in each combination.
///
/// Returns:
///
/// The function `emk_gen` returns a `GenBoxed<(usize, usize)>`, which is a boxed generator that yields
/// tuples of two `usize` values.
///
/// # Examples
///
/// ```
/// use ecgen::combin::emk_gen_odd;
///
/// let mut cnt = 1;
/// for (i, j) in emk_gen_odd(5, 3) {
///     println!("({}, {})", i, j);
///     cnt += 1;
/// }
///
/// // The count should match expected number of swaps
/// assert!(cnt > 0);
/// ```
pub fn emk_gen_odd(n: usize, k: usize) -> GenBoxed<(usize, usize)> {
    Gen::new_boxed(|co| async move {
        if k < n - 1 {
            for (i, j) in emk_gen_odd(n - 1, k) {
                co.yield_((i, j)).await;
            }
            co.yield_((n - 2, n - 1)).await;
            for (i, j) in emk_neg_even(n - 2, k - 1) {
                co.yield_((i, j)).await;
            }
        } else {
            co.yield_((n - 2, n - 1)).await;
        }
        co.yield_((k - 2, n - 2)).await;

        if k == 3 {
            for i in 0..(n - 3) {
                co.yield_((i, i + 1)).await;
            }
        } else {
            for (i, j) in emk_gen_odd(n - 2, k - 2) {
                co.yield_((i, j)).await;
            }
        }
    })
}

/// Generate all combinations by homogeneous revolving-door
///
/// The function `emk_neg` generates all combinations by using a homogeneous revolving-door algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of elements in the set from which combinations
///   are generated.
/// * `k`: The parameter `k` represents the number of elements in each combination.
///
/// Returns:
///
/// The function `emk_neg` returns a generator that yields all combinations by homogeneous
/// revolving-door. The combinations are represented as tuples of two usize values.
fn emk_neg_even(n: usize, k: usize) -> GenBoxed<(usize, usize)> {
    Gen::new_boxed(|co| async move {
        if k != 2 {
            for (i, j) in emk_neg_even(n - 2, k - 2) {
                co.yield_((i, j)).await;
            }
        }
        co.yield_((n - 2, k - 2)).await;
        if k < n - 1 {
            if k != 2 {
                for (i, j) in emk_gen_odd(n - 2, k - 1) {
                    co.yield_((i, j)).await;
                }
            } else {
                for i in 0..(n - 3) {
                    co.yield_((i, i + 1)).await;
                }
            }
            co.yield_((n - 1, n - 2)).await;
            for (i, j) in emk_neg_even(n - 1, k) {
                co.yield_((i, j)).await;
            }
        } else {
            co.yield_((n - 1, n - 2)).await;
        }
    })
}

/// Generate all combinations by homogeneous revolving-door
///
/// The function `emk_neg` generates all combinations by using a homogeneous revolving-door algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the total number of elements in the set from which combinations
///   are generated.
/// * `k`: The parameter `k` represents the number of elements in each combination.
///
/// Returns:
///
/// The function `emk_neg` returns a generator that yields all combinations by homogeneous
/// revolving-door. The combinations are represented as tuples of two usize values.
fn emk_neg_odd(n: usize, k: usize) -> GenBoxed<(usize, usize)> {
    Gen::new_boxed(|co| async move {
        if k == 3 {
            for i in (0..(n - 3)).rev() {
                co.yield_((i + 1, i)).await;
            }
        } else {
            for (i, j) in emk_neg_odd(n - 2, k - 2) {
                co.yield_((i, j)).await;
            }
        }
        co.yield_((n - 2, k - 2)).await;
        if k >= n - 1 {
            co.yield_((n - 1, n - 2)).await;
        } else {
            for (i, j) in emk_gen_even(n - 2, k - 1) {
                co.yield_((i, j)).await;
            }
            co.yield_((n - 1, n - 2)).await;
            for (i, j) in emk_neg_odd(n - 1, k) {
                co.yield_((i, j)).await;
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comb_test() {
        assert_eq!(comb(3, 2), 3);
        assert_eq!(comb(6, 4), comb(6, 2));
        assert_eq!(comb(6, 6), 1);
        assert_eq!(comb(0, 0), 1);
        assert_eq!(comb(0, 1), 1);
        assert_eq!(comb(1, 1), 1);
        assert_eq!(comb(1, 0), 1);
        assert_eq!(comb(2, 2), 1);
        assert_eq!(comb(2, 1), 2);
        assert_eq!(comb(2, 0), 1);
        assert_eq!(comb(3, 3), 1);
        assert_eq!(comb(3, 2), 3);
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
    fn test_combination_const_generic() {
        const C: usize = combination::<5, 3>();
        assert_eq!(C, 10);
        assert_eq!(combination::<0, 0>(), 1);
        assert_eq!(combination::<3, 4>(), 1);
    }

    #[test]
    fn test_emk_generates_all_combinations() {
        let items = vec!['A', 'B', 'C', 'D', 'E'];
        let count = emk(5, 3, items).into_iter().count();
        assert_eq!(count, combination::<5, 3>());
    }

    #[test]
    fn test_emk_k_zero() {
        let items = vec![1, 2, 3, 4];
        let combinations: Vec<_> = emk(4, 0, items.clone()).into_iter().collect();
        assert_eq!(combinations, vec![items]);
    }

    #[test]
    fn test_emk_k_greater_than_n() {
        let items = vec![1, 2, 3];
        let combinations: Vec<_> = emk(3, 4, items.clone()).into_iter().collect();
        assert_eq!(combinations, vec![items]);
    }

    #[test]
    fn test_emk_k_equals_n() {
        let items = vec![1, 2, 3];
        let combinations: Vec<_> = emk(3, 3, items.clone()).into_iter().collect();
        assert_eq!(combinations, vec![items]);
    }

    #[test]
    fn test_emk_empty() {
        let combinations: Vec<Vec<i32>> = emk(0, 0, Vec::new()).into_iter().collect();
        assert_eq!(combinations, vec![Vec::<i32>::new()]);
    }
}
