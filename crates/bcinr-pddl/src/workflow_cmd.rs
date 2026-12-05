//! Design-for-Combinatorial-Maximalism application contracts.
//!
//! This module turns the embedded planning facade into a compiler-shaped
//! application boundary. It contains value objects and contracts only: no
//! command handler is invoked and no external side effect is performed here.

#![cfg(feature = "mfw-planner")]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{
    ActionInvocation, CognitiveExecutionStanding, EmbeddedWorkflow, EmbeddedWorkflowError,
    LogicalTime, TypedWorkflowPlan, VerifiedWorkflowPlan, WorkflowProblem,
};

include!("workflow_cmd/identity_domain.rs");
include!("workflow_cmd/observation_goal.rs");
include!("workflow_cmd/planning_transport.rs");
include!("workflow_cmd/binding_policy.rs");
include!("workflow_cmd/dispatch.rs");
include!("workflow_cmd/cursor.rs");
include!("workflow_cmd/receipts.rs");
include!("workflow_cmd/residual.rs");
include!("workflow_cmd/passes.rs");
include!("workflow_cmd/application.rs");
include!("workflow_cmd/adapters.rs");
include!("workflow_cmd/testkit.rs");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_are_domain_separated_and_roundtrip() {
        let bytes = b"same material";
        let plan = PlanRoot::hash(bytes);
        let effect = EffectRoot::hash(bytes);
        assert_ne!(plan.as_bytes(), effect.as_bytes());
        assert_eq!(plan.to_string().parse::<PlanRoot>().unwrap(), plan);
    }

    #[test]
    fn pass_chain_refuses_root_discontinuity() {
        struct First;
        struct Second;

        impl PlanPass<&'static str> for First {
            type Output = String;
            type Witness = &'static str;
            type Refusal = ();

            fn apply(
                &self,
                input: &'static str,
            ) -> Result<PassOutput<Self::Output, Self::Witness>, Self::Refusal> {
                Ok(PassOutput {
                    value: input.to_uppercase(),
                    witness: "upper",
                    input_root: PassRoot::hash(input.as_bytes()),
                    output_root: PassRoot::hash(input.to_uppercase().as_bytes()),
                })
            }
        }

        impl PlanPass<String> for Second {
            type Output = usize;
            type Witness = &'static str;
            type Refusal = ();

            fn apply(
                &self,
                input: String,
            ) -> Result<PassOutput<Self::Output, Self::Witness>, Self::Refusal> {
                Ok(PassOutput {
                    value: input.len(),
                    witness: "length",
                    input_root: PassRoot::hash(b"wrong"),
                    output_root: PassRoot::hash(&input.len().to_le_bytes()),
                })
            }
        }

        let result = First.then(Second).apply("hello");
        assert!(matches!(
            result,
            Err(PassChainRefusal::RootDiscontinuity { .. })
        ));
    }
}
