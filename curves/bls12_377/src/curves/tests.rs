use crate::CurveHooks;
use ark_algebra_test_templates::*;
use ark_models_ext::{
    pairing::{MillerLoopOutput, Pairing, PairingOutput},
    short_weierstrass::{Affine, SWCurveConfig},
    AffineRepr,
};
use ark_std::{
    rand::{Rng, RngCore},
    test_rng, UniformRand, Zero,
};

impl CurveHooks for () {}

type Bls12_377 = crate::Bls12_377<()>;
type G1Projective = crate::G1Projective<()>;
type G2Projective = crate::G2Projective<()>;

test_group!(g1; G1Projective; sw);
test_group!(g2; G2Projective; sw);
test_group!(pairing_output; PairingOutput<Bls12_377>; msm);
test_pairing!(pairing; crate::Bls12_377<()>);

fn random_curve_point<P: SWCurveConfig>(rng: &mut impl RngCore) -> Affine<P> {
    loop {
        let x = P::BaseField::rand(rng);
        if let Some(point) = Affine::get_point_from_x_unchecked(x, rng.gen()) {
            return point;
        }
    }
}

fn assert_clear_cofactor_matches_upstream<Ext, Ark>()
where
    Ext: SWCurveConfig,
    Ark: SWCurveConfig<BaseField = Ext::BaseField>,
{
    let mut rng = test_rng();
    for _ in 0..10 {
        let ark = random_curve_point::<Ark>(&mut rng);
        let ext = Affine::<Ext>::new_unchecked(ark.x, ark.y);
        assert_eq!(ext.clear_cofactor().xy(), ark.clear_cofactor().xy());
    }
}

/// Hash-to-curve uses `clear_cofactor`, so the ext result must be the upstream result.
#[test]
fn clear_cofactor_matches_upstream() {
    assert_clear_cofactor_matches_upstream::<crate::g1::Config<()>, ark_bls12_377::g1::Config>();
    assert_clear_cofactor_matches_upstream::<crate::g2::Config<()>, ark_bls12_377::g2::Config>();
}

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
