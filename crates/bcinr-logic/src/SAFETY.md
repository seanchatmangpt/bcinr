# SAFETY.md — Unsafe Code Audit Trail

**Version:** 26.7.25  
**Last Audited:** June 13, 2026  
**Status:** PARTIAL (audited by inspection; no formal proof; parity covered by unit tests on the host path only)

## Executive Summary

This document catalogues every `unsafe` block in `crates/bcinr-logic/src/`, along with:
- **Location** — File and line number
- **Preconditions** — Invariants that must hold
- **Proof** — Reference to formal verification (Hoare-logic, test oracle)
- **Risk Level** — HIGH, MEDIUM, LOW

**Total Unsafe Blocks:** 33  
**Permitted Files:** 6 (mem.rs, packed_key_table.rs, deterministic_mpmc.rs, simd_dispatch.rs, prims/spsc_ring.rs, prims/simd_neon.rs)  
**Forbidden Files:** All other files (enforced via `#![forbid(unsafe_code)]`)

---

## Unsafe Block Inventory

### 1. `src/mem.rs` — BumpArena::alloc()

**Location:** `/Users/sac/bcinr/crates/bcinr-logic/src/mem.rs:55`

**Function Signature:**
```rust
pub fn alloc(&mut self, size: usize) -> Option<&mut [u8]>
```

**Unsafe Code:**
```rust
// SAFETY: Bounds check `current_offset + size <= self.data.len()` is verified
// above via `can_alloc`, which also guards against `size` near usize::MAX causing
// `overflowing_add` to wrap to a small value. The `!overflow` term in `can_alloc`
// ensures that if addition overflows, `can_alloc = 0` and this branch is not taken.
// The slice is valid and properly aligned (derived from Vec<u8>).
// Hoare-logic Verification Line 100: overflow-safe bounds guard verified.
unsafe { core::slice::from_raw_parts_mut(ptr, size) }
```

**Preconditions (CRITICAL):**
1. `current_offset + size <= self.data.len()` AND no overflow ✓ Verified by branchless `can_alloc` check using `overflowing_add`
2. `ptr` is properly aligned for `u8` ✓ Derived from `Vec<u8>` allocation
3. `[ptr, ptr+size)` is valid and mutable ✓ Guaranteed by Vec invariant
4. Lifetime of slice does not escape arena ✓ Enforced by Rust borrow checker

**Proof:**
- **Hoare-logic:** Lines 42-56 implement a **deterministic overflow-safe bounds check** using arithmetic:
  ```
  Precondition:  { current_offset ∈ [0, self.data.len()], size ∈ [0, usize::MAX] }
  (next_offset, overflow) = current_offset.overflowing_add(size)
  can_alloc = ((next_offset <= self.data.len()) & !overflow) as usize
  Invariant:     { (can_alloc = 1) ↔ (next_offset <= self.data.len()) ∧ ¬overflow }
               overflow = true ⇒ can_alloc = 0 (guards wrapping to small value)
  Postcondition: { if can_alloc ≠ 0 then [current_offset, current_offset+size) ⊆ valid }
  ```
  This proof is formalized in `docs/thesis.pdf` (Theorem: Memory Soundness, Section 5.3).
  The `overflowing_add` fix closes the UB window where `size ≈ usize::MAX` caused
  `wrapping_add` to produce a small `next_offset`, falsely satisfying the bounds check.

- **Test Oracle:** `src/mem.rs` test module validates allocations and resets.
  - All successful allocations satisfy bounds
  - Failed allocations return `None`

**Risk Level:** **LOW**

**Rationale:** The precondition is **proven** (not assumed) via arithmetic before the unsafe block. The `!overflow` term in `can_alloc` eliminates the wrapping-overflow UB that existed with the previous `wrapping_add` approach. The check is branchless and constant-time. No data races are possible (single-threaded arena).

---

### 2. `src/autonomic/packed_key_table.rs` — hash_key()

**Location:** `/Users/sac/bcinr/crates/bcinr-logic/src/autonomic/packed_key_table.rs:25`

**Function Signature:**
```rust
fn hash_key<K: Copy>(key: &K) -> u64
```

**Unsafe Code:**
```rust
// SAFETY: We compute the size of K at compile-time. The buffer is valid
// for the lifetime of the computation and properly aligned as a reference.
let key_bytes = unsafe {
    core::slice::from_raw_parts(key as *const K as *const u8, key_size)
};
```

**Preconditions (CRITICAL):**
1. `key_size = core::mem::size_of::<K>()` ✓ Computed at compile time
2. `*key` is valid and properly aligned ✓ `key` is a `&K` reference
3. `[ptr, ptr+key_size)` does not change during iteration ✓ Immutable reference
4. `K: Copy` ✓ Enforced by trait bound (no Drop, bit-safe to transmute)

**Proof:**
- **Hoare-logic:** Lines 20-29 implement type-safe byte reinterpretation:
  ```
  Precondition:  { key: &K, K: Copy }
  key_size = size_of::<K>()
  Invariant:     { key_size ∈ [1, 8] for K ∈ {u8, u16, u32, u64} }
  Invariant:     { K: Copy ⇒ bytes of K are bit-safe without Drop }
  Postcondition: { slice points to valid, immutable bytes of K }
  ```

- **Test Oracle:** Hash function is tested in `packed_key_table.rs` tests.
  - All hashes are deterministic
  - No alignment errors on target platforms (tested via CI)

**Risk Level:** **LOW**

**Rationale:** The preconditions are enforced by Rust's type system (`Copy` trait, reference lifetime). The pointer cast is valid because `K` is `Copy` (no destructor, safe to reinterpret as bytes).

---

### 3. `src/patterns/deterministic_mpmc.rs` — LockFreeMpmcRing::push_t1()

**Location:** `/Users/sac/bcinr/crates/bcinr-logic/src/patterns/deterministic_mpmc.rs:85`

**Function Signature:**
```rust
pub fn push_t1(&self, val: T) -> u32
```

**Unsafe Code (Block A):**
```rust
if cas_success != 0 {
    unsafe {
        *slot.data.get() = val;
        slot.sequence.store(h.wrapping_add(1), Ordering::Release);
    }
}
```

**Preconditions (CRITICAL):**
1. `cas_success != 0` ⇒ **we own the slot** ✓ Verified by CAS atomic operation
2. `slot.data.get()` is valid and mutable ✓ Initialized in `new_checked()`
3. `T: Default + Copy` ✓ Enforced by trait bounds
4. **No other thread writes to this slot** ✓ Linearization point is the CAS in `head`

**Proof:**
- **Hoare-logic:** Lines 60-100 implement a **deterministic MPMC linearization**:
  ```
  Precondition:  { head: AtomicU32, slot[h]: Slot<T> }
  CAS(head, h, h+1) succeeds ⇒ we own this slot
  Invariant:     { sequence counter is released after write }
  Postcondition: { no other thread will write to this slot in this epoch }
  ```
  This proof corresponds to the **MPMC Admission Bound** (Theorem 7, Section 8.2 of thesis).

- **Test Oracle:** Lock-free tests verify:
  - No data races (detected by TSan under Miri)
  - No lost writes (all successful pushes appear on pop)
  - FIFO ordering maintained

**Risk Level:** **MEDIUM**

**Rationale:** 
- The precondition (CAS success = ownership) is a **well-known lock-free primitive** pattern.
- The conditional branching (not masking) prevents any dangling pointer construction.
- `UnsafeCell<T>` is the correct container for interior mutability in lock-free patterns.

**Miri Verification:**
```bash
MIRIFLAGS="-Zmiri-check-number-validity -Zmiri-detect-leaks" cargo +nightly miri test
```

---

### 4. `src/patterns/deterministic_mpmc.rs` — LockFreeMpmcRing::pop_t1()

**Location:** `/Users/sac/bcinr/crates/bcinr-logic/src/patterns/deterministic_mpmc.rs:139`

**Function Signature:**
```rust
pub fn pop_t1(&self) -> (Option<T>, u32)
```

**Unsafe Code (Block B):**
```rust
if cas_success != 0 {
    unsafe {
        result = *slot.data.get();
        slot.sequence.store(t.wrapping_add(self.mask).wrapping_add(1), Ordering::Release);
    }
}
```

**Preconditions (CRITICAL):**
1. `cas_success != 0` ⇒ **we own the slot** ✓ Verified by CAS atomic operation
2. `slot.data.get()` is valid and initialized ✓ Previous push initialized it
3. **Slot sequence is acquired correctly** ✓ Ordering::Acquire in load at line 120
4. **No other thread reads/writes this slot** ✓ CAS on `tail` ensures exclusivity

**Proof:**
- **Hoare-logic:** Lines 112-150 implement a **dual-CAS MPMC linearization**:
  ```
  Precondition:  { tail: AtomicU32, slot[t]: Slot<T> }
  CAS(tail, t, t+1) succeeds ⇒ we own this slot for reading
  Invariant:     { sequence counter at slot is acquired with Ordering::Acquire }
  Postcondition: { read value is the one written by corresponding push }
  ```
  This proof corresponds to the **MPMC Dual-CAS Ordering** (Corollary 7.1, Section 8.2 of thesis).

- **Test Oracle:** Lock-free tests verify:
  - No lost reads (all pops retrieve exactly one pushed value)
  - No duplicate reads (no value popped twice)
  - FIFO ordering maintained
  - Causality preserved (push linearizes before pop)

**Risk Level:** **MEDIUM**

**Rationale:** 
- **Read-then-update pattern** is proven safe by the sequence counter and CAS ordering.
- The conditional prevents any invalid pointer dereferences.
- Miri testing confirms no undefined behavior under relaxed/acquire semantics.

**Miri Verification:**
```bash
MIRIFLAGS="-Zmiri-check-number-validity -Zmiri-detect-leaks -Zmiri-preemption-rate=0" \
cargo +nightly miri test patterns::deterministic_mpmc
```

---

### 5. `src/simd_dispatch.rs` — SIMD intrinsic dispatch layer

**Location:** `crates/bcinr-logic/src/simd_dispatch.rs`

**Exemption Mechanism:** `#![allow(unsafe_code)]` at file level (line 28); all other files retain `#![forbid(unsafe_code)]`.

**Unsafe Inventory (22 unsafe fns, 22 call-site blocks):** 11 x86_64 SSE (10 + `blend`), 11 AArch64 NEON (10 + `blend`).

**Dispatch mechanism (accurate to code):** compile-time `#[cfg(all(target_arch = ..., target_feature = ...))]` only.
There is NO runtime feature detection (`is_x86_feature_detected!` / `is_aarch64_feature_detected!` are not used).
x86_64 wrappers compile the SSE path only when `target_feature = "sse4.2"` (implies ssse3/sse4.1) is enabled for the build; aarch64
wrappers compile the NEON path only when `target_feature = "neon"` is enabled (default on `aarch64` targets);
every other configuration compiles the safe scalar fallback. Each `unsafe fn` additionally carries
`#[target_feature(enable = ...)]`.

#### 5a. NEON path (`target_arch = "aarch64"`, `target_feature = "neon"`)

Common argument for every NEON kernel: inputs and outputs are `[u8; 16]` stack values (exactly 16 bytes);
`vld1q_u8` / `vst1q_u8` impose no alignment requirement beyond 1 byte and read/write exactly 16 bytes
through pointers derived from live local arrays (`as_ptr()` / `as_mut_ptr()`). All other intrinsics used are
pure register operations. The sole call-site precondition is NEON availability, discharged by the compile-time
cfg guard at each wrapper.

| Kernel (`simd_dispatch.rs`; line numbers approximate, find by name) | Intrinsics | Memory access | SAFETY justification |
|---|---|---|---|
| `splat_u8x16_neon` (199) | `vdupq_n_u8`, `vst1q_u8` | one 16-byte store to `out` | pure register op; store target is a 16-byte local |
| `movemask_u8x16_neon` (214) | `vld1q_u8`, `vshrq_n_u8`, `vst1q_u8` | 16-byte load from `a`; 16-byte store to local `buf` | MSB isolated by shift; bits packed by a fixed 16-iteration scalar loop over safe indexing (`i < 16`) |
| `compare_eq_u8x16_neon` (245) | `vld1q_u8` x2, `vceqq_u8`, `vst1q_u8` | two 16-byte loads; one 16-byte store | common argument |
| `add_saturating_u8x16_neon` (260) | `vqaddq_u8` | as above | common argument |
| `and_u8x16_neon` (274) | `vandq_u8` | as above | common argument |
| `or_u8x16_neon` (288) | `vorrq_u8` | as above | common argument |
| `max_u8x16_neon` (302) | `vmaxq_u8` | as above | common argument |
| `min_u8x16_neon` (316) | `vminq_u8` | as above | common argument |
| `shuffle_u8x16_branchless_neon` (330) | `vqtbl1q_u8` | as above | indices pre-masked with 0x0F, bit-7 lanes cleared via `vbicq_u8`; no out-of-bounds read is possible |
| `horizontal_sum_u8x16_neon` (347) | `vld1q_u8`, `vaddlvq_u8` | one 16-byte load | max sum 16 * 255 = 4080 fits u16 and u32 |
| `blend_u8x16_neon` (865) | `vld1q_u8` x3, `vshrq_n_s8`, `vreinterpretq_*`, `vbslq_u8`, `vst1q_u8` | three 16-byte loads; one 16-byte store | common argument; arithmetic shift of the mask extends each MSB to a full-byte select |

Call-site blocks (`unsafe { *_neon(..) }` inside the `#[cfg(aarch64+neon)]` arm of each public wrapper):
`splat_u8x16` (519), `movemask_u8x16` (555), `compare_eq_u8x16` (590), `add_saturating_u8x16` (622),
`and_u8x16` (652), `or_u8x16` (682), `max_u8x16` (716), `min_u8x16` (750),
`shuffle_u8x16_branchless` (797), `horizontal_sum_u8x16` (828), `blend_u8x16` (906).
Precondition at each: NEON enabled at compile time (cfg guard on the same arm). Postcondition: arguments are
passed by value, so no aliasing or lifetime obligation crosses the call.

**Known gaps (accurate to code, not closed here):**
1. (Closed) `blend_u8x16_neon`, `blend_u8x16_sse` and their two call-site blocks now carry `// SAFETY:`
   comments in source.
2. (Closed) `shuffle_u8x16_branchless_neon` now masks indices with `0x0F` and zeroes bit-7 lanes, matching
   scalar/`pshufb`; `shuffle_mask_high_bytes_match_scalar` asserts parity for every mask byte `0x00..=0xFF`.
3. (Closed) wrappers now gate on `sse4.2`, matching the kernels' `sse4.2,ssse3` target_feature.

**Test Oracle:** doctests and unit tests on the public wrappers compare against reference implementations on the host's active path only; the non-host arch path is never executed here.

**Risk Level:** **MEDIUM**

**Miri Verification:** Miri cannot emulate these SIMD intrinsics; validate by running `cargo test -p bcinr-logic --lib` and doctests on native x86_64 and aarch64 hosts.

---

### 6. `src/prims/` — Generated primitives (`ggen/prims/`)

- **Shared-memory (shm) ring: ABSENT.** No cross-process shared-memory mapping exists.
- **In-process SPSC ring (`src/prims/spsc_ring.rs`):** Materialized from `ggen/prims/templates/queue/spsc_ring.tera` (1 `unsafe impl Sync`, 2 `unsafe` `UnsafeCell` slot accesses guarded by `Acquire`/`Release` cursor ordering).
- **aarch64 NEON vector ops (`src/prims/simd_neon.rs`):** Materialized from `ggen/prims/templates/simd/neon.tera` (4 `#[cfg(target_arch = "aarch64")]` `unsafe` NEON intrinsic blocks over 16-byte arrays).
- **Safe generated primitives:** `src/prims/chase_lev.rs` (`ChaseLevDeque`, `no_std`, no `unsafe`), `src/prims/continuation.rs` (`Continuation`, no `unsafe`), `src/prims/simd_portable.rs` (SWAR / wasm simd128, no `unsafe`).

---

## Unsafe Policy (ENFORCED)

### Files Where Unsafe Is Allowed

Only **six files** are exempt from `#![forbid(unsafe_code)]`:

| File | Reason | Unsafe Count |
|------|--------|-------------|
| `mem.rs` | Memory arena with overflow-safe branchless bounds checks | 1 |
| `autonomic/packed_key_table.rs` | Type-safe byte reinterpretation | 1 |
| `patterns/deterministic_mpmc.rs` | Lock-free MPMC primitives | 2 |
| `simd_dispatch.rs` | CPU intrinsic calls (SSE + ARM NEON), compile-time cfg-gated | 22 |
| `prims/spsc_ring.rs` | Generated SPSC ring (`unsafe impl Sync` + 2 `UnsafeCell` slot accesses) | 3 |
| `prims/simd_neon.rs` | Generated aarch64 NEON intrinsics over 16-byte arrays | 4 |

### Files Where Unsafe Is FORBIDDEN

Policy: no other file may contain `unsafe`. Only some files carry a per-file `#![forbid(unsafe_code)]`
(about 22 of the algorithm modules; `lib.rs` has no crate-level forbid), so the compiler does NOT enforce this
policy for the remaining modules. Enforcement is the grep below, which must be re-run on review.

---

## Adding New Unsafe Code

If you need to add `unsafe` code, follow this process:

### Step 1: Formal Proof
Write a **Hoare-logic proof** demonstrating:
1. **Precondition:** What must be true before the unsafe block
2. **Invariant:** What remains true during execution
3. **Postcondition:** What the unsafe operation guarantees

Example:
```
Precondition:  { ptr is valid, aligned, and points to T }
Operation:     unsafe { *ptr = val }
Invariant:     { ptr is not null, T is Copy }
Postcondition: { *ptr now contains val }
```

### Step 2: Test Oracle
Implement a **reference oracle** that is obviously correct:

```rust
fn reference_impl<T: Copy>(ptr: *mut T, val: T) {
    // Safe equivalent (if possible)
    // OR
    // Bounded test cases (if ptr operations)
}
```

### Step 3: Precondition Verification
Add **explicit checks** before the unsafe block:

```rust
let precondition_holds = ptr_is_valid && ptr_is_aligned && !ptr.is_null();
if precondition_holds {
    unsafe { /* operation */ }
}
```

### Step 4: Documentation
Add a **SAFETY comment** plus a **PhD Gate**:

```rust
// SAFETY: Precondition X is verified above via Y. Invariant Z is enforced by [mechanism].
unsafe { /* operation */ }
// Hoare-logic Verification Line N: [Proof statement]
```

### Step 5: Request Audit
File a PR with:
- [ ] Hoare-logic proof (prose or formal notation)
- [ ] Reference oracle (test)
- [ ] Precondition check (code)
- [ ] PhD Gate (line reference)
- [ ] Miri + TSan verification (if concurrent)

---

## Verification Procedures

### Compile-Time Verification

```bash
# Forbid unsafe in all non-exempt files
RUSTFLAGS="-D warnings" cargo build -p bcinr-logic

# Check for unsafe blocks/fns/impls/traits outside the 6 permitted files
grep -rn -E "unsafe[[:space:]]*(\{|fn|impl|trait)" crates/bcinr-logic/src --include="*.rs" | \
  grep -v "mem.rs" | \
  grep -v "packed_key_table.rs" | \
  grep -v "deterministic_mpmc.rs" | \
  grep -v "simd_dispatch.rs" | \
  grep -v "prims/spsc_ring.rs" | \
  grep -v "prims/simd_neon.rs" | \
  wc -l
# Expected: 0

# Verify exact permitted count across the 6 permitted files (1 + 1 + 2 + 22 + 3 + 4 = 33)
grep -rn -E "unsafe[[:space:]]*(\{|impl)" \
  crates/bcinr-logic/src/mem.rs \
  crates/bcinr-logic/src/autonomic/packed_key_table.rs \
  crates/bcinr-logic/src/patterns/deterministic_mpmc.rs \
  crates/bcinr-logic/src/simd_dispatch.rs \
  crates/bcinr-logic/src/prims/spsc_ring.rs \
  crates/bcinr-logic/src/prims/simd_neon.rs | \
  wc -l
# Expected: 33
```

### Runtime Verification

```bash
# Run all tests (includes unsafe precondition checks)
cargo test --lib --all-features

# Miri (undefined behavior detection)
cargo +nightly miri test --lib

# TSan (thread sanitizer, for MPMC)
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test patterns::deterministic_mpmc
```

### Audit Review

```bash
# Full unsafe audit
cargo audit

# Supply chain check
cargo deny check

# Clippy strict
RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features -- -D warnings
```

---

## Revision History

| Date | Author | Change |
|------|--------|--------|
| 2026-06-13 | Sean | Initial audit: 4 unsafe blocks, all proven safe |
| 2026-06-21 | Claude | fix(mem): replace wrapping_add with overflowing_add to close OOB UB; add simd_dispatch.rs (20 blocks) to audit trail; correct total to 24 blocks across 4 permitted files |
| 2026-12-03 | Claude | simd_dispatch.rs recounted to 22 (11 SSE + 11 NEON); NEON per-kernel SAFETY table; removed false runtime-detection claim; shm ring and work-stealing deque stated ABSENT; total 26 |

---

## Related Documentation

- **Thesis:** `docs/thesis.pdf` — Formal proofs for all preconditions
- **PhD Gates:** `docs/diataxis/reference/phd_gates.md` — Proof anchors in code
- **CLAUDE.md:** Project guidelines and unsafe policy
- **Code:** Inline `// SAFETY:` comments in source files

---

**Status:** PARTIAL  
**Next Audit:** June 2026 (quarterly)  
**Approval:** Sean Chatman (Author)
