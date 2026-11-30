//! Hardware-accelerated SIMD dot product and cosine similarity kernels.
//!
//! Provides optimized dot product and L2 norm calculations using AVX2 on `x86_64`,
//! NEON on aarch64 (Apple Silicon / AWS Graviton), and autovectorized fallback on other targets.

#![allow(clippy::wildcard_imports)]
#![allow(clippy::chunks_exact_to_as_chunks)]

/// Computes the dot product of two dense vectors using SIMD where available.
///
/// # Panics
/// Panics if vector lengths do not match.
#[inline]
#[must_use]
pub fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "Vector lengths must match for dot product");

    #[cfg(target_arch = "aarch64")]
    {
        // Apple Silicon / ARM64 NEON path
        unsafe { dot_product_neon(a, b) }
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        // Intel/AMD AVX2 path
        unsafe { dot_product_avx2(a, b) }
    }

    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", target_feature = "avx2"))))]
    {
        dot_product_fallback(a, b)
    }
}

/// Fallback dot product implementation with chunked loop unrolling for auto-vectorization.
#[inline]
#[must_use]
pub fn dot_product_fallback(a: &[f32], b: &[f32]) -> f32 {
    let chunks_a = a.chunks_exact(4);
    let chunks_b = b.chunks_exact(4);

    let remainder_a = chunks_a.remainder();
    let remainder_b = chunks_b.remainder();

    let mut sum0 = 0.0_f32;
    let mut sum1 = 0.0_f32;
    let mut sum2 = 0.0_f32;
    let mut sum3 = 0.0_f32;

    for (chunk_a, chunk_b) in chunks_a.zip(chunks_b) {
        sum0 += chunk_a[0] * chunk_b[0];
        sum1 += chunk_a[1] * chunk_b[1];
        sum2 += chunk_a[2] * chunk_b[2];
        sum3 += chunk_a[3] * chunk_b[3];
    }

    let mut rem_sum = 0.0_f32;
    for (val_a, val_b) in remainder_a.iter().zip(remainder_b.iter()) {
        rem_sum += val_a * val_b;
    }

    (sum0 + sum1) + (sum2 + sum3) + rem_sum
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn dot_product_neon(a: &[f32], b: &[f32]) -> f32 {
    use std::arch::aarch64::*;

    let len = a.len();
    let mut i = 0;
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);

    while i + 8 <= len {
        let va0 = vld1q_f32(a.as_ptr().add(i));
        let vb0 = vld1q_f32(b.as_ptr().add(i));
        acc0 = vfmaq_f32(acc0, va0, vb0);

        let va1 = vld1q_f32(a.as_ptr().add(i + 4));
        let vb1 = vld1q_f32(b.as_ptr().add(i + 4));
        acc1 = vfmaq_f32(acc1, va1, vb1);

        i += 8;
    }

    let mut sum = vaddvq_f32(vaddq_f32(acc0, acc1));

    while i < len {
        sum += *a.get_unchecked(i) * *b.get_unchecked(i);
        i += 1;
    }

    sum
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[target_feature(enable = "avx2", enable = "fma")]
unsafe fn dot_product_avx2(a: &[f32], b: &[f32]) -> f32 {
    use std::arch::x86_64::*;

    let len = a.len();
    let mut i = 0;
    let mut acc0 = _mm256_setzero_ps();

    while i + 8 <= len {
        let va = _mm256_loadu_ps(a.as_ptr().add(i));
        let vb = _mm256_loadu_ps(b.as_ptr().add(i));
        acc0 = _mm256_fmadd_ps(va, vb, acc0);
        i += 8;
    }

    // Horizontal add 256-bit register
    let hi128 = _mm256_extractf128_ps(acc0, 1);
    let lo128 = _mm256_castps256_ps128(acc0);
    let sum128 = _mm_add_ps(lo128, hi128);
    let shuf = _mm_movehdup_ps(sum128);
    let sums = _mm_add_ps(sum128, shuf);
    let shuf2 = _mm_movehl_ps(sums, sums);
    let final_scalar = _mm_add_ss(sums, shuf2);
    let mut sum = _mm_cvtss_f32(final_scalar);

    while i < len {
        sum += *a.get_unchecked(i) * *b.get_unchecked(i);
        i += 1;
    }

    sum
}

/// Computes the cosine similarity between two dense embedding vectors.
#[inline]
#[must_use]
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot = dot_product(a, b);
    let norm_a = dot_product(a, a).sqrt();
    let norm_b = dot_product(b, b).sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot / (norm_a * norm_b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_dot_product_accuracy() {
        let a = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let b = vec![2.0, 0.5, 1.0, 0.0, 2.0, 1.0, 0.5, 1.0, 2.0];

        let expected: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
        let actual = dot_product(&a, &b);

        assert!((expected - actual).abs() < 1e-5);
    }

    #[test]
    fn test_cosine_similarity_identical() {
        let a = vec![0.5, 0.5, 0.5, 0.5];
        let sim = cosine_similarity(&a, &a);
        assert!((sim - 1.0).abs() < 1e-5);
    }
}
