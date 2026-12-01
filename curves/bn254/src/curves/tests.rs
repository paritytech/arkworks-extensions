use crate::CurveHooks;

use ark_algebra_test_templates::*;
use ark_models_ext::pairing::{MillerLoopOutput, Pairing, PairingOutput};
use ark_std::{test_rng, UniformRand, Zero};

impl CurveHooks for () {}

type Bn254 = crate::Bn254<()>;
type G1Projective = crate::G1Projective<()>;
type G2Projective = crate::G2Projective<()>;

test_group!(g1; G1Projective; sw);
test_group!(g2; G2Projective; sw);
test_group!(pairing_output; PairingOutput<Bn254>; msm);
test_pairing!(ark_pairing; crate::Bn254<()>);

/// Upstream returns `None` for a zero input, so the ext version must also return `None` and not
/// panic.
#[test]
fn final_exponentiation_matches_upstream() {
    let random = <Bn254 as Pairing>::TargetField::rand(&mut test_rng());
    for target in [random, Zero::zero()] {
        let ext = Bn254::final_exponentiation(MillerLoopOutput(target));
        let ark = ark_bn254::Bn254::final_exponentiation(MillerLoopOutput(target));
        assert_eq!(ext.map(|output| output.0), ark.map(|output| output.0));
    }
}
