//! Portable fallback: wasm simd128 when enabled, SWAR on u64 pairs elsewhere. Generated.

#[inline(always)]
fn lo(x: &[u8; 16]) -> u64 {
    u64::from_le_bytes([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]])
}
#[inline(always)]
fn hi(x: &[u8; 16]) -> u64 {
    u64::from_le_bytes([x[8], x[9], x[10], x[11], x[12], x[13], x[14], x[15]])
}
#[inline(always)]
fn join(l: u64, h: u64) -> [u8; 16] {
    let (l, h) = (l.to_le_bytes(), h.to_le_bytes());
    [
        l[0], l[1], l[2], l[3], l[4], l[5], l[6], l[7], h[0], h[1], h[2], h[3], h[4], h[5], h[6],
        h[7],
    ]
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline]
#[must_use]
pub fn and_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    use core::arch::wasm32::*;
    let r = v128_and(
        u8x16(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13],
            a[14], a[15],
        ),
        u8x16(
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13],
            b[14], b[15],
        ),
    );
    let mut out = [0u8; 16];
    out[0] = u8x16_extract_lane::<0>(r);
    out[1] = u8x16_extract_lane::<1>(r);
    out[2] = u8x16_extract_lane::<2>(r);
    out[3] = u8x16_extract_lane::<3>(r);
    out[4] = u8x16_extract_lane::<4>(r);
    out[5] = u8x16_extract_lane::<5>(r);
    out[6] = u8x16_extract_lane::<6>(r);
    out[7] = u8x16_extract_lane::<7>(r);
    out[8] = u8x16_extract_lane::<8>(r);
    out[9] = u8x16_extract_lane::<9>(r);
    out[10] = u8x16_extract_lane::<10>(r);
    out[11] = u8x16_extract_lane::<11>(r);
    out[12] = u8x16_extract_lane::<12>(r);
    out[13] = u8x16_extract_lane::<13>(r);
    out[14] = u8x16_extract_lane::<14>(r);
    out[15] = u8x16_extract_lane::<15>(r);
    out
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline]
#[must_use]
pub fn and_u8x16(x: [u8; 16], y: [u8; 16]) -> [u8; 16] {
    let f = |a: u64, b: u64| -> u64 { a & b };
    join(f(lo(&x), lo(&y)), f(hi(&x), hi(&y)))
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline]
#[must_use]
pub fn or_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    use core::arch::wasm32::*;
    let r = v128_or(
        u8x16(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13],
            a[14], a[15],
        ),
        u8x16(
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13],
            b[14], b[15],
        ),
    );
    let mut out = [0u8; 16];
    out[0] = u8x16_extract_lane::<0>(r);
    out[1] = u8x16_extract_lane::<1>(r);
    out[2] = u8x16_extract_lane::<2>(r);
    out[3] = u8x16_extract_lane::<3>(r);
    out[4] = u8x16_extract_lane::<4>(r);
    out[5] = u8x16_extract_lane::<5>(r);
    out[6] = u8x16_extract_lane::<6>(r);
    out[7] = u8x16_extract_lane::<7>(r);
    out[8] = u8x16_extract_lane::<8>(r);
    out[9] = u8x16_extract_lane::<9>(r);
    out[10] = u8x16_extract_lane::<10>(r);
    out[11] = u8x16_extract_lane::<11>(r);
    out[12] = u8x16_extract_lane::<12>(r);
    out[13] = u8x16_extract_lane::<13>(r);
    out[14] = u8x16_extract_lane::<14>(r);
    out[15] = u8x16_extract_lane::<15>(r);
    out
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline]
#[must_use]
pub fn or_u8x16(x: [u8; 16], y: [u8; 16]) -> [u8; 16] {
    let f = |a: u64, b: u64| -> u64 { a | b };
    join(f(lo(&x), lo(&y)), f(hi(&x), hi(&y)))
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline]
#[must_use]
pub fn xor_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    use core::arch::wasm32::*;
    let r = v128_xor(
        u8x16(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13],
            a[14], a[15],
        ),
        u8x16(
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13],
            b[14], b[15],
        ),
    );
    let mut out = [0u8; 16];
    out[0] = u8x16_extract_lane::<0>(r);
    out[1] = u8x16_extract_lane::<1>(r);
    out[2] = u8x16_extract_lane::<2>(r);
    out[3] = u8x16_extract_lane::<3>(r);
    out[4] = u8x16_extract_lane::<4>(r);
    out[5] = u8x16_extract_lane::<5>(r);
    out[6] = u8x16_extract_lane::<6>(r);
    out[7] = u8x16_extract_lane::<7>(r);
    out[8] = u8x16_extract_lane::<8>(r);
    out[9] = u8x16_extract_lane::<9>(r);
    out[10] = u8x16_extract_lane::<10>(r);
    out[11] = u8x16_extract_lane::<11>(r);
    out[12] = u8x16_extract_lane::<12>(r);
    out[13] = u8x16_extract_lane::<13>(r);
    out[14] = u8x16_extract_lane::<14>(r);
    out[15] = u8x16_extract_lane::<15>(r);
    out
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline]
#[must_use]
pub fn xor_u8x16(x: [u8; 16], y: [u8; 16]) -> [u8; 16] {
    let f = |a: u64, b: u64| -> u64 { a ^ b };
    join(f(lo(&x), lo(&y)), f(hi(&x), hi(&y)))
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline]
#[must_use]
pub fn add_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    use core::arch::wasm32::*;
    let r = u8x16_add(
        u8x16(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13],
            a[14], a[15],
        ),
        u8x16(
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13],
            b[14], b[15],
        ),
    );
    let mut out = [0u8; 16];
    out[0] = u8x16_extract_lane::<0>(r);
    out[1] = u8x16_extract_lane::<1>(r);
    out[2] = u8x16_extract_lane::<2>(r);
    out[3] = u8x16_extract_lane::<3>(r);
    out[4] = u8x16_extract_lane::<4>(r);
    out[5] = u8x16_extract_lane::<5>(r);
    out[6] = u8x16_extract_lane::<6>(r);
    out[7] = u8x16_extract_lane::<7>(r);
    out[8] = u8x16_extract_lane::<8>(r);
    out[9] = u8x16_extract_lane::<9>(r);
    out[10] = u8x16_extract_lane::<10>(r);
    out[11] = u8x16_extract_lane::<11>(r);
    out[12] = u8x16_extract_lane::<12>(r);
    out[13] = u8x16_extract_lane::<13>(r);
    out[14] = u8x16_extract_lane::<14>(r);
    out[15] = u8x16_extract_lane::<15>(r);
    out
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline]
#[must_use]
pub fn add_u8x16(x: [u8; 16], y: [u8; 16]) -> [u8; 16] {
    let f = |a: u64, b: u64| -> u64 {
        ((a & 0x7f7f_7f7f_7f7f_7f7f) + (b & 0x7f7f_7f7f_7f7f_7f7f))
            ^ ((a ^ b) & 0x8080_8080_8080_8080)
    };
    join(f(lo(&x), lo(&y)), f(hi(&x), hi(&y)))
}
