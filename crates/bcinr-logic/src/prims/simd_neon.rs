//! aarch64 NEON path beside x86 `simd_dispatch.rs`. Generated; edit the ontology.
//! Scalar fallback on every other target keeps the surface identical.

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::*;


#[cfg(target_arch = "aarch64")]
#[inline]
#[must_use]
pub fn and_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    // SAFETY: NEON is baseline on aarch64; loads/stores are 16-byte arrays.
    unsafe {
        let r = vandq_u8(vld1q_u8(a.as_ptr()), vld1q_u8(b.as_ptr()));
        let mut out = [0u8; 16];
        vst1q_u8(out.as_mut_ptr(), r);
        out
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
#[must_use]
pub fn or_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    // SAFETY: NEON is baseline on aarch64; loads/stores are 16-byte arrays.
    unsafe {
        let r = vorrq_u8(vld1q_u8(a.as_ptr()), vld1q_u8(b.as_ptr()));
        let mut out = [0u8; 16];
        vst1q_u8(out.as_mut_ptr(), r);
        out
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
#[must_use]
pub fn xor_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    // SAFETY: NEON is baseline on aarch64; loads/stores are 16-byte arrays.
    unsafe {
        let r = veorq_u8(vld1q_u8(a.as_ptr()), vld1q_u8(b.as_ptr()));
        let mut out = [0u8; 16];
        vst1q_u8(out.as_mut_ptr(), r);
        out
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
#[must_use]
pub fn add_u8x16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    // SAFETY: NEON is baseline on aarch64; loads/stores are 16-byte arrays.
    unsafe {
        let r = vaddq_u8(vld1q_u8(a.as_ptr()), vld1q_u8(b.as_ptr()));
        let mut out = [0u8; 16];
        vst1q_u8(out.as_mut_ptr(), r);
        out
    }
}

