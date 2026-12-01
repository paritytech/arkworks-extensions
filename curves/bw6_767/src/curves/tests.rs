use crate::CurveHooks;

use ark_algebra_test_templates::*;
use ark_models_ext::pairing::{MillerLoopOutput, Pairing, PairingOutput};
use ark_std::{test_rng, UniformRand, Zero};

impl CurveHooks for () {}

type BW6_767 = crate::BW6_767<()>;
type G1Projective = crate::G1Projective<()>;
type G2Projective = crate::G2Projective<()>;

test_group!(g1; G1Projective; sw);
test_group!(g2; G2Projective; sw);
test_group!(pairing_output; PairingOutput<BW6_767>; msm);
test_pairing!(pairing; crate::BW6_767<()>);

/// Upstream panics for a zero input. The ext version returns `None`, so that a zero input never
/// reaches the host function, where the upstream code panics in native code.
#[test]
fn final_exponentiation_of_zero_is_none() {
    assert!(BW6_767::final_exponentiation(MillerLoopOutput(Zero::zero())).is_none());

    let random = <BW6_767 as Pairing>::TargetField::rand(&mut test_rng());
    let ext = BW6_767::final_exponentiation(MillerLoopOutput(random));
    let ark = ark_bw6_767::BW6_767::final_exponentiation(MillerLoopOutput(random));
    assert_eq!(ext.map(|output| output.0), ark.map(|output| output.0));
}
