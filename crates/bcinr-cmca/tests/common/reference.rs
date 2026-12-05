use bcinr_cmca::projections::consequence_mass::case_studies::{
    LensSpec, PackedSemanticState, K, N, Q,
};

pub fn compute_measures_f64(state: &PackedSemanticState) -> [f64; K] {
    let factors: Vec<f64> = state
        .factors
        .iter()
        .map(|f| f.to_bits() as f64 / 65536.0)
        .collect();

    let recomp = factors[0];
    let verify = factors[1];
    let standing = factors[2];
    let access = factors[4];
    let search = factors[5];
    let retrieval = factors[6];
    let sched = factors[7];
    let bval = factors[8];
    let conseq = factors[9];

    let m0 = (recomp * 5.0 + verify) * access * standing;
    let m1 = (bval + conseq) * search * standing;
    let m2 = bval * retrieval;
    let m3 = bval * sched;

    [m0, m1, m2, m3]
}

#[allow(clippy::too_many_arguments)] // deliberate wide parameter list mirroring the fixed-point reference API
pub fn allocate_f64(
    states: &[PackedSemanticState; N],
    lenses: &[LensSpec; Q],
    lambda: &[[f64; Q]; K],
    eta: f64,
    parent: &[i32; N],
    weights: &mut [[f64; 2 * Q]; N],
    payoffs: &[[f64; 2 * Q]; N],
    zeta: f64,
    epsilon_kappa: f64,
    mu: &[f64; N],
    costs: &[f64; N],
    t: u32,
    last_switch_t: &mut u32,
    prev_mode: &mut u32,
    tau_d: u32,
) -> [f64; N] {
    // 1. Identify leaves
    let mut is_leaf = [true; N];
    for (i, leaf) in is_leaf.iter_mut().enumerate() {
        for &p in parent.iter() {
            if p == i as i32 {
                *leaf = false;
            }
        }
    }

    // 2. Identify subtree leaf relationships
    let mut is_descendant = [[false; N]; N];
    for (i, row) in is_descendant.iter_mut().enumerate() {
        row[i] = true;
    }
    for _ in 0..N {
        for (j, &p) in parent.iter().enumerate() {
            if p != -1 {
                let child_desc = is_descendant[j];
                for (dst, &src) in is_descendant[p as usize].iter_mut().zip(child_desc.iter()) {
                    if src {
                        *dst = true;
                    }
                }
            }
        }
    }

    let mut is_subtree_leaf = [[false; N]; N];
    for (sub_row, desc_row) in is_subtree_leaf.iter_mut().zip(is_descendant.iter()) {
        for (sub, (&leaf, &desc)) in sub_row.iter_mut().zip(is_leaf.iter().zip(desc_row.iter())) {
            *sub = leaf && desc;
        }
    }

    // 3. Compute raw masses
    let mut raw_masses = [[0.0; N]; K];
    for (i, state) in states.iter().enumerate() {
        let m = compute_measures_f64(state);
        for (k, &val) in m.iter().enumerate() {
            raw_masses[k][i] = val;
        }
    }

    // 4. Overwrite parent masses with q-norm aggregation if mutant 6 active is simulated, but here reference is normal.
    let mut node_masses = raw_masses;

    // Clamp masses
    for row in &mut node_masses {
        for mass in row.iter_mut() {
            *mass = mass.clamp(0.0001, 1000.0);
        }
    }

    // 5. Update weights (MWU)
    // Dynamic rate limiter
    let beta = if zeta > 0.1 { 0.1 } else { zeta };

    // Dwell Time Lock
    let mut root_idx = 0usize;
    for (i, &p) in parent.iter().enumerate() {
        if p == -1 {
            root_idx = i;
        }
    }

    let mut max_w = -1.0;
    let mut dom_mode = 0u32;
    for (e, &w) in weights[root_idx].iter().enumerate() {
        if w > max_w {
            max_w = w;
            dom_mode = e as u32;
        }
    }

    let switch_wanted = dom_mode != *prev_mode;
    let can_switch = t.wrapping_sub(*last_switch_t) >= tau_d;
    let switch_rejected = switch_wanted && !can_switch;
    let update_allowed = !switch_rejected;

    for (v, &leaf) in is_leaf.iter().enumerate() {
        if !leaf {
            for (q_idx, lens) in lenses.iter().enumerate() {
                let q_val = lens.q.to_bits() as f64 / 65536.0;

                // Compute kappa
                let mut sum_meas_den = 0.0;
                let mut sum_leaf_den = 0.0;
                for ((&p, &is_sub), &m0) in parent
                    .iter()
                    .zip(is_subtree_leaf[v].iter())
                    .zip(node_masses[0].iter())
                {
                    if p == v as i32 {
                        sum_meas_den += m0.powf(q_val);
                    }
                    if is_sub {
                        sum_leaf_den += m0.powf(q_val);
                    }
                }

                let mut kappa = 0.0;
                for ((&p, &m0_c), sub_leaf_c) in parent
                    .iter()
                    .zip(node_masses[0].iter())
                    .zip(is_subtree_leaf.iter())
                {
                    if p == v as i32 {
                        let s_meas = m0_c.powf(q_val) / sum_meas_den;
                        let mut l_q_c = 0.0;
                        for (&is_sub, &m0_x) in sub_leaf_c.iter().zip(node_masses[0].iter()) {
                            if is_sub {
                                l_q_c += m0_x.powf(q_val);
                            }
                        }
                        let s_leaf = l_q_c / sum_leaf_den;
                        if s_leaf > 0.0 {
                            kappa += s_leaf * (s_leaf / s_meas).log2();
                        }
                    }
                }

                let update_active = kappa > epsilon_kappa;

                if update_active && update_allowed {
                    let w_flat = weights[v][2 * q_idx];
                    let p_flat = payoffs[v][2 * q_idx];
                    weights[v][2 * q_idx] = w_flat * (beta * p_flat).exp();

                    let w_desc = weights[v][2 * q_idx + 1];
                    let p_desc = payoffs[v][2 * q_idx + 1];
                    weights[v][2 * q_idx + 1] = w_desc * (beta * p_desc).exp();
                }
            }

            // Normalize weights
            for pair in weights[v].chunks_exact_mut(2) {
                let sum = pair[0] + pair[1];
                if sum > 0.0 {
                    pair[0] /= sum;
                    pair[1] /= sum;
                }
            }
        }
    }

    // Dwell Time Lock Post-Update
    let mut new_dom_mode = 0u32;
    let mut new_max_w = -1.0;
    for (e, &w) in weights[root_idx].iter().enumerate() {
        if w > new_max_w {
            new_max_w = w;
            new_dom_mode = e as u32;
        }
    }
    if new_dom_mode != *prev_mode && can_switch {
        *last_switch_t = t;
        *prev_mode = new_dom_mode;
    }

    // 6. Compute allocations Pi_{k, q}(x)
    let mut pi_kq = [[[0.0; N]; Q]; K];

    for (pi_k, masses_k) in pi_kq.iter_mut().zip(node_masses.iter()) {
        for (q_idx, (pi_k_q, lens)) in pi_k.iter_mut().zip(lenses.iter()).enumerate() {
            let q_val = lens.q.to_bits() as f64 / 65536.0;

            let mut root_sum = 0.0;
            for (&p, &mass) in parent.iter().zip(masses_k.iter()) {
                if p == -1 {
                    root_sum += mass.powf(q_val);
                }
            }

            let mut alloc_flow = [0.0; N];
            for ((flow, &p), &mass) in alloc_flow
                .iter_mut()
                .zip(parent.iter())
                .zip(masses_k.iter())
            {
                if p == -1 {
                    *flow = mass.powf(q_val) / root_sum;
                }
            }

            let mut flat_alloc = [0.0; N];

            for _ in 0..N {
                for (v, &leaf) in is_leaf.iter().enumerate() {
                    if !leaf {
                        let w_flat = weights[v][2 * q_idx];
                        let w_desc = weights[v][2 * q_idx + 1];
                        let sum = w_flat + w_desc;
                        let rho = if sum > 0.0 { w_desc / sum } else { 0.5 };

                        let flat_coeff = 1.0 - rho;
                        let desc_coeff = rho;

                        let flat_part = flat_coeff * alloc_flow[v];
                        let desc_part = desc_coeff * alloc_flow[v];

                        let mut child_sum = 0.0;
                        let mut leaf_sum = 0.0;
                        for (&p, &mass) in parent.iter().zip(masses_k.iter()) {
                            if p == v as i32 {
                                child_sum += mass.powf(q_val);
                            }
                        }
                        for (&is_sub, &mass) in is_subtree_leaf[v].iter().zip(masses_k.iter()) {
                            if is_sub {
                                leaf_sum += mass.powf(q_val);
                            }
                        }

                        for ((flat, &is_sub), &mass) in flat_alloc
                            .iter_mut()
                            .zip(is_subtree_leaf[v].iter())
                            .zip(masses_k.iter())
                        {
                            if is_sub {
                                *flat += flat_part * (mass.powf(q_val) / leaf_sum);
                            }
                        }

                        for ((flow, &p), &mass) in alloc_flow
                            .iter_mut()
                            .zip(parent.iter())
                            .zip(masses_k.iter())
                        {
                            if p == v as i32 {
                                *flow += desc_part * (mass.powf(q_val) / child_sum);
                            }
                        }

                        alloc_flow[v] = 0.0;
                    }
                }
            }

            for ((dst, &flat), &flow) in pi_k_q
                .iter_mut()
                .zip(flat_alloc.iter())
                .zip(alloc_flow.iter())
            {
                *dst = flat + flow;
            }
        }
    }

    // 7. Combine allocations
    let mut pi_combined = [0.0; N];
    for (lam_row, pi_k) in lambda.iter().zip(pi_kq.iter()) {
        for (&lam, pi_k_q) in lam_row.iter().zip(pi_k.iter()) {
            for (dst, &val) in pi_combined.iter_mut().zip(pi_k_q.iter()) {
                *dst += lam * val;
            }
        }
    }

    // 8. Apply resource prices post-escort
    let mut priced_val = [0.0; N];
    for ((priced, &pi_c), (&mu_x, &cost_x)) in priced_val
        .iter_mut()
        .zip(pi_combined.iter())
        .zip(mu.iter().zip(costs.iter()))
    {
        let mu_clamped = mu_x.clamp(0.0, 100.0);
        let dot_prod = mu_clamped * cost_x;
        *priced = pi_c * (-dot_prod).exp();
    }

    let mut priced_sum = 0.0;
    for (&leaf, &priced) in is_leaf.iter().zip(priced_val.iter()) {
        if leaf {
            priced_sum += priced;
        }
    }

    let mut pi_mu = [0.0; N];
    for (dst, &priced) in pi_mu.iter_mut().zip(priced_val.iter()) {
        if priced_sum > 0.0 {
            *dst = priced / priced_sum;
        }
    }

    // 9. Apply unpriced global floor
    let num_leaves = is_leaf.iter().filter(|&&leaf| leaf).count();
    let u_sharp = 1.0 / num_leaves as f64;

    let mut pi_res = [0.0; N];
    for ((dst, &leaf), &mu_val) in pi_res.iter_mut().zip(is_leaf.iter()).zip(pi_mu.iter()) {
        if leaf {
            *dst = eta * u_sharp + (1.0 - eta) * mu_val;
        }
    }

    pi_res
}
