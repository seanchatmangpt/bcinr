//! Stackless continuation descriptor: one cache line, no stack captured. Generated.

/// Header 16 bytes (fn_id, state, next, flags) + 6 u64 registers = 64 bytes.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Continuation {
    /// Index into a caller-owned resume-function table.
    pub fn_id: u32,
    /// Resume point within the function's state machine.
    pub state: u32,
    /// Next descriptor index in an intrusive ready list (u32::MAX = none).
    pub next: u32,
    pub flags: u32,
    pub regs: [u64; 6],
}

const _: () = assert!(core::mem::size_of::<Continuation>() == 64);
const _: () = assert!(core::mem::align_of::<Continuation>() == 64);

impl Continuation {
    pub const NONE: u32 = u32::MAX;

    #[must_use]
    pub const fn new(fn_id: u32) -> Self {
        Self {
            fn_id,
            state: 0,
            next: Self::NONE,
            flags: 0,
            regs: [0; 6],
        }
    }

    /// Advance to the next resume point.
    #[inline(always)]
    pub fn resume_at(&mut self, state: u32) {
        self.state = state;
    }
}
