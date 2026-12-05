//! Permutation generation
//!
//! This module provides functionality for generating permutations using the
//! Steinhaus-Johnson-Trotter (SJT) algorithm and Ehrlich algorithm.
//!
//! ## Complexity
//!
//! - `factorial(n)`: O(n) time, O(n) stack space
//! - `sjt_gen(n)`: O(n!) output size, O(n) auxiliary space
//! - `ehr_gen(n)`: O(n!) output size, O(n) auxiliary space
//!
#![cfg_attr(feature = "doc-images", doc = svgbobdoc::transform!(
/// ```svgbob
///  .───────────.    .───────────.    .───────────.
///  │ n items   │───►│ Factorial │───►│ All n!   │
///  │           │    │ Number    │    │ perms    │
///  '───────────'    │ System    │    '───────────'
///                    '───────────'
/// ```
))]

use genawaiter::sync::{Gen, GenBoxed};

// /// For future rust version:
// const fn factorial2<const N: usize>() -> usize {
//     if N < 2 {
//         1
//     } else {
//         const M: usize = N - 1;
//         N * factorial2::<M>()
//     }
// }

/// The `factorial` function calculates the factorial of a given number.
///
/// $$ n! = \prod_{i=1}^{n} i = n \times (n-1) \times \cdots \times 1 $$
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the number for which we want to calculate the factorial.
///
/// Returns:
///
/// The `factorial` function returns the factorial of the input number `n`.
///
/// # Examples
///
/// ```
/// use ecgen::factorial;
///
/// assert_eq!(factorial(5), 120);
/// assert_eq!(factorial(1), 1);
/// ```
pub const fn factorial(n: usize) -> usize {
    if n < 2 {
        1
    } else {
        n * factorial(n - 1)
    }
}

/// Compute `N!` using const generics.
///
/// This is the Rust equivalent of the C++ `Factorial<N>()` template: the
/// argument is a compile-time constant, so the result is evaluated during
/// compilation.
///
/// # Examples
///
/// ```
/// use ecgen::perm::factorial_n;
///
/// const F: usize = factorial_n::<5>();
/// assert_eq!(F, 120);
/// ```
#[inline]
pub const fn factorial_n<const N: usize>() -> usize {
    factorial(N)
}

/// Generate all permutations by adjacent transposition
///
/// The Steinhaus-Johnson-Trotter algorithm generates all $n!$ permutations by adjacent transpositions,
/// producing a Hamilton cycle on the permutohedron.
///
/// $$ P_n = \{ \pi_1, \pi_2, \ldots, \pi_{n!} \}, \quad \pi_{i+1} = \pi_i \circ (k, k+1) $$
///
/// The `sjt_gen` function in Rust generates all permutations of a given length using the
/// Steinhaus-Johnson-Trotter algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the number of elements in the permutation.
///
/// Returns:
///
/// The function `sjt_gen` returns a boxed generator that yields permutations of indices.
///
/// # Examples
///
/// ```
/// use ecgen::sjt_gen;
///
/// let mut perm = ["🍉", "🍌", "🍇", "🍏"];
/// let mut cnt = 0;
/// for n in sjt_gen(perm.len()) {
///     println!("{}", perm.concat());
///     cnt += 1;
///     perm.swap(n, n + 1);
/// }
///
/// assert_eq!(cnt, 24);
/// assert_eq!(perm, ["🍉", "🍌", "🍇", "🍏"]); // Hamilton cycle
/// ```
pub fn sjt_gen(n: usize) -> GenBoxed<usize> {
    Gen::new_boxed(|co| {
        async move {
            /* Generate the swaps for the Steinhaus-Johnson-Trotter algorithm. */
            if n == 2 {
                co.yield_(0).await;
                co.yield_(0).await; // tricky part: return to the original list
                return;
            }
            let mut even = true;
            for j in sjt_gen(n - 1) {
                if even {
                    // downward
                    for i in (0..n - 1).rev() {
                        co.yield_(i).await;
                    }
                    co.yield_(1 + j).await;
                    even = false;
                } else {
                    // upward
                    for i in 0..n - 1 {
                        co.yield_(i).await;
                    }
                    co.yield_(j).await;
                    even = true;
                }
            }
        }
    })
}

/// Generate all permutations of a concrete collection using the
/// Steinhaus-Johnson-Trotter algorithm.
///
/// This is the Rust equivalent of the C++ `sjt(perm)` template. The initial
/// permutation is yielded first, then the collection is permuted in place by
/// adjacent transpositions and a snapshot is yielded after each step.
///
/// Arguments:
///
/// * `perm`: The initial permutation. For `n >= 2` exactly `n!` permutations
///   are produced.
///
/// # Examples
///
/// ```
/// use ecgen::perm::sjt;
///
/// let perms: Vec<_> = sjt(vec![1, 2, 3]).into_iter().collect();
/// assert_eq!(
///     perms,
///     vec![
///         vec![1, 2, 3],
///         vec![1, 3, 2],
///         vec![3, 1, 2],
///         vec![3, 2, 1],
///         vec![2, 3, 1],
///         vec![2, 1, 3],
///     ]
/// );
/// ```
pub fn sjt<T, C>(perm: C) -> GenBoxed<Vec<T>>
where
    T: Clone + Send + 'static,
    C: Into<Vec<T>>,
{
    let mut perm = perm.into();
    Gen::new_boxed(|co| async move {
        let n = perm.len();
        if n < 2 {
            co.yield_(perm).await;
            return;
        }
        for idx in sjt_gen(n) {
            co.yield_(perm.clone()).await;
            perm.swap(idx, idx + 1);
        }
    })
}

/// Generate all permutations as lists using SJT algorithm
///
/// Unlike `sjt_gen` which yields swap indices, `sjt2` yields the actual
/// permutation vectors directly. Each permutation is represented as a `Vec<usize>`.
///
/// Arguments:
///
/// * `n`: The number of elements to permute.
///
/// Returns:
///
/// The function `sjt2` returns a `GenBoxed<Vec<usize>>`, yielding full permutation vectors.
///
/// # Examples
///
/// ```
/// use ecgen::sjt2;
///
/// let mut cnt = 0;
/// for p in sjt2(3) {
///     cnt += 1;
/// }
/// assert_eq!(cnt, 6);
/// ```
pub fn sjt2(n: usize) -> GenBoxed<Vec<usize>> {
    Gen::new_boxed(|co| async move {
        if n == 2 {
            co.yield_(vec![0, 1]).await;
            co.yield_(vec![1, 0]).await;
            return;
        }
        let mut iter = sjt2(n - 1).into_iter();
        while let Some(pi) = iter.next() {
            // downward: insert n-1 at positions n-1, n-2, ..., 0
            for i in (0..=n - 1).rev() {
                let mut v = pi.clone();
                v.insert(i, n - 1);
                co.yield_(v).await;
            }
            // advance to next parent permutation
            if let Some(pi2) = iter.next() {
                // upward: insert n-1 at positions 0, 1, ..., n-1
                for i in 0..n {
                    let mut v = pi2.clone();
                    v.insert(i, n - 1);
                    co.yield_(v).await;
                }
            }
        }
    })
}

/// Generate all permutations by star transposition
///
/// Ehrlich's algorithm generates all $n!$ permutations by swapping the first element
/// with another, producing a Hamilton cycle on the star graph.
///
/// $$ \pi_{i+1} = (0, k) \circ \pi_i $$
///
/// The `ehr_gen` function generates all permutations of a given length using the star transposition
/// algorithm.
///
/// Arguments:
///
/// * `n`: The parameter `n` represents the number of elements in the permutation. In the given example,
///   `n` is set to 4, so it generates permutations of 4 elements.
///
/// Returns:
///
/// The function `ehr_gen` returns a `GenBoxed<usize>`, which is a boxed generator that yields `usize`
/// values.
///
/// # Examples
///
/// ```
/// use ecgen::ehr_gen;
///
/// let mut perm = ["🍉", "🍌", "🍇", "🍏"];
/// let mut cnt = 1;
/// println!("{}", perm.concat());
/// for n in ehr_gen(perm.len()) {
///     perm.swap(0, n);
///     println!("{}", perm.concat());
///     cnt += 1;
/// }
///
/// assert_eq!(cnt, 24);
/// assert_eq!(perm, ["🍏", "🍌", "🍇", "🍉"]);
/// ```
pub fn ehr_gen(n: usize) -> GenBoxed<usize> {
    Gen::new_boxed(|co| {
        async move {
            let mut c = vec![0; n + 1]; // c[0] is never used
            let mut b: Vec<usize> = (0..n).collect(); // 0, ... n-1
            loop {
                let mut k: usize = 1;
                loop {
                    if c[k] == k {
                        c[k] = 0;
                        k += 1;
                    }
                    if c[k] < k {
                        break;
                    }
                }
                if k == n {
                    break;
                }
                c[k] += 1;
                co.yield_(b[k]).await;
                b[1..k].reverse();
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sjt() {
        let mut cnt = 0;
        for _n in sjt_gen(4) {
            cnt += 1;
        }
        assert_eq!(cnt, factorial(4));
    }

    #[test]
    fn test_factorial_const_generic() {
        const F: usize = factorial_n::<5>();
        assert_eq!(F, 120);
        assert_eq!(factorial_n::<0>(), 1);
        assert_eq!(factorial_n::<1>(), 1);
    }

    #[test]
    fn test_sjt_sequence() {
        let perms: Vec<_> = sjt(vec![1, 2, 3]).into_iter().collect();
        assert_eq!(
            perms,
            vec![
                vec![1, 2, 3],
                vec![1, 3, 2],
                vec![3, 1, 2],
                vec![3, 2, 1],
                vec![2, 3, 1],
                vec![2, 1, 3],
            ]
        );
    }

    #[test]
    fn test_sjt_count() {
        for n in 2..=6 {
            let count = sjt((0..n).collect::<Vec<_>>()).into_iter().count();
            assert_eq!(count, factorial(n));
        }
    }

    #[test]
    fn test_sjt_short() {
        let perms: Vec<_> = sjt(vec![42]).into_iter().collect();
        assert_eq!(perms, vec![vec![42]]);

        let perms: Vec<Vec<i32>> = sjt(Vec::new()).into_iter().collect();
        assert_eq!(perms, vec![Vec::<i32>::new()]);
    }

    #[test]
    fn test_sjt2() {
        let mut cnt = 0;
        for p in sjt2(4) {
            assert_eq!(p.len(), 4);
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
}
