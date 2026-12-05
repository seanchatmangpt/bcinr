//! Chase-Lev work-stealing deque (Le et al. C11 orderings), fixed capacity, no_std, no unsafe.
//! Slots are AtomicU64, so racing steal/pop reads are defined. Generated.
use core::sync::atomic::{fence, AtomicIsize, AtomicU64, Ordering};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Steal {
    Empty,
    Retry,
    Success(u64),
}

pub struct ChaseLevDeque<const N: usize = { 1usize << 8 }> {
    top: AtomicIsize,
    bottom: AtomicIsize,
    buf: [AtomicU64; N],
}

impl<const N: usize> ChaseLevDeque<N> {
    const OK: () = assert!(N.is_power_of_two());
    const MASK: isize = N as isize - 1;

    #[must_use]
    pub fn new() -> Self {
        let () = Self::OK;
        Self {
            top: AtomicIsize::new(0),
            bottom: AtomicIsize::new(0),
            buf: core::array::from_fn(|_| AtomicU64::new(0)),
        }
    }

    /// Owner only. Returns false when full.
    pub fn push(&self, x: u64) -> bool {
        let b = self.bottom.load(Ordering::Relaxed);
        let t = self.top.load(Ordering::Acquire);
        if b - t >= N as isize {
            return false;
        }
        self.buf[(b & Self::MASK) as usize].store(x, Ordering::Relaxed);
        fence(Ordering::Release);
        self.bottom.store(b + 1, Ordering::Relaxed);
        true
    }

    /// Owner only (LIFO end).
    pub fn pop(&self) -> Option<u64> {
        let b = self.bottom.load(Ordering::Relaxed) - 1;
        self.bottom.store(b, Ordering::Relaxed);
        fence(Ordering::SeqCst);
        let t = self.top.load(Ordering::Relaxed);
        if t > b {
            self.bottom.store(b + 1, Ordering::Relaxed);
            return None;
        }
        let x = self.buf[(b & Self::MASK) as usize].load(Ordering::Relaxed);
        if t == b {
            let won = self
                .top
                .compare_exchange(t, t + 1, Ordering::SeqCst, Ordering::Relaxed)
                .is_ok();
            self.bottom.store(b + 1, Ordering::Relaxed);
            return if won { Some(x) } else { None };
        }
        Some(x)
    }

    /// Any thread (FIFO end).
    pub fn steal(&self) -> Steal {
        let t = self.top.load(Ordering::Acquire);
        fence(Ordering::SeqCst);
        let b = self.bottom.load(Ordering::Acquire);
        if t >= b {
            return Steal::Empty;
        }
        let x = self.buf[(t & Self::MASK) as usize].load(Ordering::Relaxed);
        match self
            .top
            .compare_exchange(t, t + 1, Ordering::SeqCst, Ordering::Relaxed)
        {
            Ok(_) => Steal::Success(x),
            Err(_) => Steal::Retry,
        }
    }
}

impl<const N: usize> Default for ChaseLevDeque<N> {
    fn default() -> Self {
        Self::new()
    }
}
