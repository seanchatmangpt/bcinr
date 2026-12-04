// Reference body for ~/bcinr/crates/bcinr-cmca/src/allocator/escort_aimd.rs (Lane E).
// UNVERIFIED: not compiled. StabilityRefusal variants InvalidQRangeOrMissingAuthority,
// DimensionMismatch, DegenerateEscortSimplex and NonNegativeFixed::from_raw_q32 must exist.
// HOST-CRATE DEPENDENCE: this file is not standalone. It must live inside bcinr-cmca and
// resolves `crate::allocator::{NonNegativeFixed, StabilityRefusal}` from that crate; it
// cannot compile or run outside it. See ../ggen.toml [reference].
#![no_std]
#![forbid(unsafe_code)]

use crate::allocator::{NonNegativeFixed, StabilityRefusal};

pub const N_NODES: usize = 8;
pub const K_LEVELS: usize = 4;
pub const Q_ORDER: usize = 4;
const FP_ONE: u64 = 1 << 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AimdEscortState {
    pub cwnd_fp: u64,
    pub cwnd_min_fp: u64,
    pub cwnd_max_fp: u64,
    pub alpha_inc_fp: u64,
    pub beta_dec_q32: u64,
    pub active_mask: u8,
}

#[inline(always)]
pub const fn enforce_q_gate_unconditional(
    q_supplied: usize,
    has_cmca114_proof: bool,
) -> Result<(), StabilityRefusal> {
    if !has_cmca114_proof || q_supplied == 0 || q_supplied > Q_ORDER {
        return Err(StabilityRefusal::InvalidQRangeOrMissingAuthority);
    }
    Ok(())
}

#[inline(always)]
pub fn step_aimd_kingman(
    state: &mut AimdEscortState,
    p50_ns: u64,
    p99_ns: u64,
    refusal_observed: bool,
) -> u64 {
    // beta >= 1.0 or min > max would break the window bounds; clamp unconditionally (release-safe).
    let beta = state.beta_dec_q32.min(FP_ONE - 1);
    let tail_breach = p50_ns == 0 || (p99_ns.saturating_mul(100) > p50_ns.saturating_mul(130));
    let congested = tail_breach || refusal_observed;
    let increased = state.cwnd_fp.saturating_add(state.alpha_inc_fp).min(state.cwnd_max_fp);
    let decreased = (((state.cwnd_fp as u128) * (beta as u128)) >> 32) as u64;
    let clamped_dec = decreased.max(state.cwnd_min_fp).min(state.cwnd_max_fp);
    let mask = (congested as u64).wrapping_neg();
    state.cwnd_fp = (clamped_dec & mask) | (increased & !mask);
    state.cwnd_fp
}

pub fn project_escort_q4_shares(
    q_supplied: usize,
    has_cmca114_proof: bool,
    state: &AimdEscortState,
    base_weights_q16: &[u64],
    out_shares: &mut [NonNegativeFixed; N_NODES],
) -> Result<u64, StabilityRefusal> {
    enforce_q_gate_unconditional(q_supplied, has_cmca114_proof)?;
    if base_weights_q16.len() < N_NODES {
        return Err(StabilityRefusal::DimensionMismatch);
    }
    let mut fourth_powers = [0u128; N_NODES];
    let mut denom: u128 = 0;
    let mut i = 0;
    while i < N_NODES {
        let lane_live = ((state.active_mask >> i) & 1) as u128;
        if base_weights_q16[i] > 0xFFFF {
            return Err(StabilityRefusal::DimensionMismatch); // refuse, never silently truncate
        }
        let w = base_weights_q16[i] as u128;
        let w2 = w * w;
        let w4 = w2 * w2 * lane_live;
        fourth_powers[i] = w4;
        denom = denom.saturating_add(w4);
        i += 1;
    }
    if denom == 0 {
        return Err(StabilityRefusal::DegenerateEscortSimplex);
    }
    let total_budget = state.cwnd_fp as u128;
    let mut allocated_sum: u64 = 0;
    let mut j = 0;
    while j < N_NODES {
        let share_fp = ((fourth_powers[j].saturating_mul(total_budget)) / denom) as u64;
        out_shares[j] = NonNegativeFixed::from_raw_q32(share_fp);
        allocated_sum = allocated_sum.saturating_add(share_fp);
        j += 1;
    }
    Ok(allocated_sum)
}
