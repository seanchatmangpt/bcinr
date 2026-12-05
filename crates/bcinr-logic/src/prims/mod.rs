//! Branchless / lock-free primitives generated from `ggen/prims/ontologies/lane-g.ttl`.

pub mod chase_lev;
pub mod continuation;
pub mod simd_neon;
pub mod simd_portable;
pub mod spsc_ring;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chase_lev_push_pop_steal_roundtrip() {
        let q: chase_lev::ChaseLevDeque<8> = chase_lev::ChaseLevDeque::new();
        assert_eq!(q.pop(), None);
        assert_eq!(q.steal(), chase_lev::Steal::Empty);

        for i in 0..8u64 {
            assert!(q.push(100 + i));
        }
        assert!(!q.push(999));

        assert_eq!(q.steal(), chase_lev::Steal::Success(100));
        assert_eq!(q.pop(), Some(107));
        assert_eq!(q.pop(), Some(106));
    }

    #[test]
    fn spsc_ring_push_pop_roundtrip() {
        let r: spsc_ring::SpscRing<4> = spsc_ring::SpscRing::new();
        assert_eq!(r.pop(), None);
        assert!(r.push(1));
        assert!(r.push(2));
        assert!(r.push(3));
        assert!(r.push(4));
        assert!(!r.push(5));
        assert_eq!(r.pop(), Some(1));
        assert!(r.push(5));
        assert_eq!(r.pop(), Some(2));
        assert_eq!(r.pop(), Some(3));
        assert_eq!(r.pop(), Some(4));
        assert_eq!(r.pop(), Some(5));
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn continuation_descriptor_layout() {
        let mut c = continuation::Continuation::new(7);
        assert_eq!(c.fn_id, 7);
        assert_eq!(c.state, 0);
        assert_eq!(c.next, continuation::Continuation::NONE);
        c.resume_at(3);
        assert_eq!(c.state, 3);
    }

    #[test]
    fn simd_portable_and_neon_parity() {
        let a = [
            0, 1, 2, 0x7f, 0x80, 0xff, 0x55, 0xaa, 10, 20, 30, 40, 200, 250, 255, 1,
        ];
        let b = [
            0xff, 2, 3, 0x01, 0x80, 0x01, 0xaa, 0x55, 5, 15, 25, 35, 100, 10, 1, 255,
        ];

        assert_eq!(
            simd_portable::and_u8x16(a, b),
            core::array::from_fn(|i| a[i] & b[i])
        );
        assert_eq!(
            simd_portable::or_u8x16(a, b),
            core::array::from_fn(|i| a[i] | b[i])
        );
        assert_eq!(
            simd_portable::xor_u8x16(a, b),
            core::array::from_fn(|i| a[i] ^ b[i])
        );
        assert_eq!(
            simd_portable::add_u8x16(a, b),
            core::array::from_fn(|i| a[i].wrapping_add(b[i]))
        );

        #[cfg(target_arch = "aarch64")]
        {
            assert_eq!(simd_neon::and_u8x16(a, b), simd_portable::and_u8x16(a, b));
            assert_eq!(simd_neon::or_u8x16(a, b), simd_portable::or_u8x16(a, b));
            assert_eq!(simd_neon::xor_u8x16(a, b), simd_portable::xor_u8x16(a, b));
            assert_eq!(simd_neon::add_u8x16(a, b), simd_portable::add_u8x16(a, b));
        }
    }
}
