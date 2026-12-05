//! Power-of-2 SPSC ring, cursors on separate 128-byte lines. Generated.
//! Cursors are free-running u32; slot = cursor & mask (extends SpscRingState semantics).
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

#[repr(align(128))]
struct Padded(AtomicU32);


pub struct SpscRing<const N: usize = { 1usize << 8 }> {
    head: Padded,
    tail: Padded,
    slots: [UnsafeCell<u64>; N],
}

// SAFETY: one producer writes slots then publishes head (Release); one consumer
// reads slots after observing head (Acquire). Slots are never aliased mutably.
unsafe impl<const N: usize> Sync for SpscRing<N> {}

impl<const N: usize> SpscRing<N> {
    const OK: () = assert!(N.is_power_of_two() && N <= (1 << 31));
    const MASK: u32 = (N as u32).wrapping_sub(1);

    #[must_use]
    pub fn new() -> Self {
        let () = Self::OK;
        Self {
            head: Padded(AtomicU32::new(0)),
            tail: Padded(AtomicU32::new(0)),
            slots: core::array::from_fn(|_| UnsafeCell::new(0)),
        }
    }

    /// Producer side only. Returns false when full.
    pub fn push(&self, v: u64) -> bool {
        let h = self.head.0.load(Ordering::Relaxed);
        let t = self.tail.0.load(Ordering::Acquire);
        if h.wrapping_sub(t) as usize >= N {
            return false;
        }
        // SAFETY: slot h&MASK is owned by the producer until head advances.
        unsafe { *self.slots[(h & Self::MASK) as usize].get() = v };
        self.head.0.store(h.wrapping_add(1), Ordering::Release);
        true
    }

    /// Consumer side only.
    pub fn pop(&self) -> Option<u64> {
        let t = self.tail.0.load(Ordering::Relaxed);
        if t == self.head.0.load(Ordering::Acquire) {
            return None;
        }
        // SAFETY: slot t&MASK was published by the Release store on head.
        let v = unsafe { *self.slots[(t & Self::MASK) as usize].get() };
        self.tail.0.store(t.wrapping_add(1), Ordering::Release);
        Some(v)
    }
}

impl<const N: usize> Default for SpscRing<N> {
    fn default() -> Self {
        Self::new()
    }
}

