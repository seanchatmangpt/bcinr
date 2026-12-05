// Exercises the CMCA-102/CMCA-114 authority chain on purpose (positive twin needs a real proof).
#![allow(deprecated)]
//! Lane I02 Chicago tests: Q-admission fails closed whether or not a proof is supplied, and the
//! allocation-receipt inputs digest is domain-separated BLAKE3-256.

use bcinr_cmca::allocation_receipt::{
    inputs_digest_in_domain, seal_allocation_receipt, verify_allocation_receipt, AllocationRefusal,
    INPUTS_DIGEST_DOMAIN,
};
use bcinr_cmca::allocator::{
    allocate_in, AdaptiveUpdate, AdmittedControlState, CertificateReceipt, CertifiedLearning,
    EnvelopeReceipt, FeasibleRegion, OutcomeReceipt, StabilityRefusal,
};
use bcinr_cmca::fixed::{NonNegativeFixed, SignedFixed};
use bcinr_cmca::generated_profile::{ALLOCATOR_MASS_MAX_BITS, ALLOCATOR_MASS_MIN_BITS};
use bcinr_cmca::projections::consequence_mass::case_studies::{
    LAMBDA, LENS_REGISTRY, MEASURE_CACHE, N, OBJECT_REGISTRY, Q,
};
use bcinr_cmca::projections::stability_profile::CERTIFICATE_DIGEST;

fn proof() -> Option<AdaptiveUpdate<CertifiedLearning>> {
    AdaptiveUpdate::admit_adaptive_update(
        AdmittedControlState::admit_control_state(0),
        CertificateReceipt::admit_certificate(0),
        EnvelopeReceipt::admit_envelope(0),
        OutcomeReceipt::admit_outcome(0),
        NonNegativeFixed::ZERO,
        NonNegativeFixed::ONE,
        CertifiedLearning::admit_learning(),
    )
}

fn run(q_bits: i32, with_proof: bool) -> Result<[NonNegativeFixed; N], StabilityRefusal> {
    let mut lenses = LENS_REGISTRY;
    lenses[0].q = SignedFixed::from_bits(q_bits);
    let mut weights = [[NonNegativeFixed::ONE; 2 * Q]; N];
    let payoffs = [[NonNegativeFixed::ZERO; 2 * Q]; N];
    let mut last_switch_t = 0;
    let mut prev_mode = 0;
    let parent = [-1; N];
    let mu = [NonNegativeFixed::ZERO; N];
    let costs = [NonNegativeFixed::ZERO; N];
    let p = if with_proof { proof() } else { None };
    if with_proof {
        assert!(p.is_some(), "positive twin requires an admitted proof");
    }
    allocate_in(
        &FeasibleRegion::CURRENT,
        &OBJECT_REGISTRY,
        &lenses,
        &LAMBDA,
        bcinr_cmca::projections::consequence_mass::case_studies::ETA,
        &parent,
        &mut weights,
        &payoffs,
        NonNegativeFixed::ZERO,
        NonNegativeFixed::ZERO,
        &mu,
        &costs,
        0,
        &mut last_switch_t,
        &mut prev_mode,
        500,
        CERTIFICATE_DIGEST,
        p.as_ref(),
    )
}

#[test]
fn q_in_range_with_proof_is_admitted() {
    let r = run(LENS_REGISTRY[0].q.val, true);
    assert!(r.is_ok(), "in-range q with proof must be admitted: {r:?}");
}

#[test]
fn q_out_of_range_with_proof_is_refused() {
    assert_eq!(
        run(3 * 65536, true),
        Err(StabilityRefusal::QRangeDestabilizing)
    );
}

#[test]
fn q_out_of_range_without_proof_is_refused() {
    assert_eq!(
        run(3 * 65536, false),
        Err(StabilityRefusal::QRangeDestabilizing)
    );
}

#[test]
fn q_in_range_without_proof_is_admitted() {
    let r = run(LENS_REGISTRY[0].q.val, false);
    assert!(
        r.is_ok(),
        "in-range q without proof degrades to certified selection: {r:?}"
    );
}

fn star_parent() -> [i32; N] {
    let mut parent = [0i32; N];
    parent[0] = -1;
    parent
}

#[test]
fn receipt_digest_is_blake3_derive_key_over_inputs_and_verifies() {
    let states = OBJECT_REGISTRY;
    let parent = star_parent();
    let weights = [[NonNegativeFixed::ONE; 2 * Q]; N];
    let lenses = LENS_REGISTRY;
    let m_min = NonNegativeFixed::from_bits(ALLOCATOR_MASS_MIN_BITS);
    let m_max = NonNegativeFixed::from_bits(ALLOCATOR_MASS_MAX_BITS);

    let receipt = seal_allocation_receipt(
        3,
        MEASURE_CACHE,
        1,
        &states,
        &parent,
        &weights,
        &lenses,
        m_min,
        m_max,
    )
    .expect("in-range bindings");
    assert_eq!(
        receipt.bindings().inputs_digest,
        inputs_digest_in_domain(INPUTS_DIGEST_DOMAIN, &states, &parent, &weights)
    );
    assert_eq!(
        verify_allocation_receipt(&receipt, &states, &parent, &weights, &lenses, m_min, m_max),
        Ok(())
    );

    let mut tampered = weights;
    tampered[0][0] = NonNegativeFixed::from_bits(tampered[0][0].val + 1);
    assert_eq!(
        verify_allocation_receipt(&receipt, &states, &parent, &tampered, &lenses, m_min, m_max),
        Err(AllocationRefusal::InputsDigestMismatch)
    );
}

#[test]
fn digest_differs_under_different_domain_tag() {
    let parent = star_parent();
    let weights = [[NonNegativeFixed::ONE; 2 * Q]; N];
    let a = inputs_digest_in_domain(INPUTS_DIGEST_DOMAIN, &OBJECT_REGISTRY, &parent, &weights);
    let b = inputs_digest_in_domain(
        "bcinr-cmca other-domain v1",
        &OBJECT_REGISTRY,
        &parent,
        &weights,
    );
    let a_again =
        inputs_digest_in_domain(INPUTS_DIGEST_DOMAIN, &OBJECT_REGISTRY, &parent, &weights);
    assert_ne!(a, b);
    assert_eq!(a, a_again);
}

#[test]
fn receipt_refuses_lens_q_outside_allocator_admission_band() {
    let states = OBJECT_REGISTRY;
    let parent = star_parent();
    let weights = [[NonNegativeFixed::ONE; 2 * Q]; N];
    let m_min = NonNegativeFixed::from_bits(ALLOCATOR_MASS_MIN_BITS);
    let m_max = NonNegativeFixed::from_bits(ALLOCATOR_MASS_MAX_BITS);

    // Positive twin: the registry lenses are admitted, so sealing and verifying succeed.
    let lenses = LENS_REGISTRY;
    let receipt = seal_allocation_receipt(
        3,
        MEASURE_CACHE,
        1,
        &states,
        &parent,
        &weights,
        &lenses,
        m_min,
        m_max,
    )
    .expect("registry lenses are inside the band");

    // Falsifier: one lens past 2.0 (raw 131072) must be refused by both seal and verify.
    let mut bad = LENS_REGISTRY;
    bad[0].q = SignedFixed::from_bits(131_073);
    assert_eq!(
        seal_allocation_receipt(
            3,
            MEASURE_CACHE,
            1,
            &states,
            &parent,
            &weights,
            &bad,
            m_min,
            m_max
        ),
        Err(AllocationRefusal::QOutsideAdmissionBand)
    );
    assert_eq!(
        verify_allocation_receipt(&receipt, &states, &parent, &weights, &bad, m_min, m_max),
        Err(AllocationRefusal::QOutsideAdmissionBand)
    );
}
