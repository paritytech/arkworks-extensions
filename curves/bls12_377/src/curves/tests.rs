use crate::CurveHooks;
use ark_algebra_test_templates::*;
use ark_models_ext::pairing::{MillerLoopOutput, Pairing, PairingOutput};
use ark_std::{test_rng, UniformRand, Zero};

impl CurveHooks for () {}

type Bls12_377 = crate::Bls12_377<()>;
type G1Projective = crate::G1Projective<()>;
type G2Projective = crate::G2Projective<()>;

test_group!(g1; G1Projective; sw);
test_group!(g2; G2Projective; sw);
test_group!(pairing_output; PairingOutput<Bls12_377>; msm);
test_pairing!(pairing; crate::Bls12_377<()>);

/// Upstream returns `None` for a zero input, so the ext version must also return `None` and not
/// panic.
#[test]
fn final_exponentiation_matches_upstream() {
    let random = <Bls12_377 as Pairing>::TargetField::rand(&mut test_rng());
    for target in [random, Zero::zero()] {
        let ext = Bls12_377::final_exponentiation(MillerLoopOutput(target));
        let ark = ark_bls12_377::Bls12_377::final_exponentiation(MillerLoopOutput(target));
        assert_eq!(ext.map(|output| output.0), ark.map(|output| output.0));
    }
}
