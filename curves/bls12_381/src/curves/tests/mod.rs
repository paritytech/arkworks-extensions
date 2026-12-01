use crate::{fq::Fq, fq12::Fq12, fq2::Fq2, fr::Fr, CurveHooks};

use ark_algebra_test_templates::*;
use ark_ff::{fields::Field, One, Zero};
use ark_models_ext::{
    pairing::{MillerLoopOutput, Pairing, PairingOutput},
    short_weierstrass::{Affine, SWCurveConfig},
    AffineRepr, CurveGroup, PrimeGroup,
};
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize, Compress, Validate};
use ark_std::{rand::Rng, test_rng, vec, UniformRand};

impl CurveHooks for () {}

type Bls12_381 = crate::Bls12_381<()>;
type G1Projective = crate::G1Projective<()>;
type G2Projective = crate::G2Projective<()>;
type G1Affine = crate::G1Affine<()>;
type G2Affine = crate::G2Affine<()>;

test_group!(g1; G1Projective; sw);
test_group!(g2; G2Projective; sw);
test_group!(pairing_output; PairingOutput<Bls12_381>; msm);
test_pairing!(ark_pairing; crate::Bls12_381<()>);

#[test]
fn test_g1_endomorphism_beta() {
    assert!(crate::g1::BETA.pow([3u64]).is_one());
}

#[test]
fn test_g1_subgroup_membership_via_endomorphism() {
    let mut rng = test_rng();
    let generator = G1Projective::rand(&mut rng).into_affine();
    assert!(generator.is_in_correct_subgroup_assuming_on_curve());
}

#[test]
fn test_g1_subgroup_non_membership_via_endomorphism() {
    let mut rng = test_rng();
    loop {
        let x = Fq::rand(&mut rng);
        let greatest = rng.gen();
        if let Some(p) = G1Affine::get_point_from_x_unchecked(x, greatest) {
            // As internally the characteristic is loaded into an Fr instance scalar,
            // this is reduced modulo Fr order, thus we end up multiplying by zero.
            // to prevent this we split the characteristic scalar.
            let char = Fr::characteristic();
            let l1 = [0, 0, char[2], char[3]];
            let l2 = [char[0], char[1], 0, 0];
            let v = p.mul_bigint(l1) + p.mul_bigint(l2);
            if !v.is_zero() {
                assert!(!p.is_in_correct_subgroup_assuming_on_curve());
                return;
            }
        }
    }
}

#[test]
fn test_g2_subgroup_membership_via_endomorphism() {
    let mut rng = test_rng();
    let generator = G2Projective::rand(&mut rng).into_affine();
    assert!(generator.is_in_correct_subgroup_assuming_on_curve());
}

#[test]
fn test_g2_subgroup_non_membership_via_endomorphism() {
    let mut rng = test_rng();
    loop {
        let x = Fq2::rand(&mut rng);
        let greatest = rng.gen();
        if let Some(p) = G2Affine::get_point_from_x_unchecked(x, greatest) {
            // As internally the characteristic is loaded into an Fr instance scalar,
            // this is reduced modulo Fr order, thus we end up multiplying by zero.
            // to prevent this we split the characteristic scalar.
            let char = Fr::characteristic();
            let l1 = [0, 0, char[2], char[3]];
            let l2 = [char[0], char[1], 0, 0];
            let v = p.mul_bigint(l1) + p.mul_bigint(l2);
            if !v.is_zero() {
                assert!(!p.is_in_correct_subgroup_assuming_on_curve());
                return;
            }
        }
    }
}

#[test]
fn encoding_sizes() {
    let g1 = G1Affine::generator();
    let g2 = G2Affine::generator();
    let scalar = Fr::one();
    let base = Fq::one();

    assert_eq!(base.serialized_size(Compress::No), 48);
    assert_eq!(scalar.serialized_size(Compress::No), 32);
    assert_eq!(g1.serialized_size(Compress::No), 96);
    assert_eq!(g2.serialized_size(Compress::No), 192);

    let target = Fq12::one();
    assert_eq!(target.serialized_size(Compress::No), 576);
}

// Test vectors and macro adapted from https://github.com/zkcrypto/bls12_381/blob/e224ad4ea1babfc582ccd751c2bf128611d10936/src/tests/mod.rs
macro_rules! test_vectors {
    ($projective:ident, $affine:ident, $compress:expr, $expected:ident) => {
        let mut e = $projective::zero();

        let mut v = vec![];
        {
            let mut expected = $expected;
            for _ in 0..1000 {
                let e_affine = $affine::from(e);
                let mut serialized = vec![0u8; e.serialized_size($compress)];
                e_affine
                    .serialize_with_mode(serialized.as_mut_slice(), $compress)
                    .unwrap();
                v.extend_from_slice(&serialized[..]);

                let mut decoded = serialized;
                let len_of_encoding = decoded.len();
                (&mut decoded[..]).copy_from_slice(&expected[0..len_of_encoding]);
                expected = &expected[len_of_encoding..];
                let decoded =
                    $affine::deserialize_with_mode(&decoded[..], $compress, Validate::Yes).unwrap();
                assert_eq!(e_affine, decoded);

                e += &$projective::generator();
            }
        }

        assert_eq!(&v[..], $expected);
    };
}

#[test]
fn g1_compressed_valid_test_vectors() {
    let bytes: &'static [u8] = include_bytes!("g1_compressed_valid_test_vectors.bin");
    test_vectors!(G1Projective, G1Affine, Compress::Yes, bytes);
}

#[test]
fn g1_uncompressed_valid_test_vectors() {
    let bytes: &'static [u8] = include_bytes!("g1_uncompressed_valid_test_vectors.bin");
    test_vectors!(G1Projective, G1Affine, Compress::No, bytes);
}

#[test]
fn g2_compressed_valid_test_vectors() {
    let bytes: &'static [u8] = include_bytes!("g2_compressed_valid_test_vectors.bin");
    test_vectors!(G2Projective, G2Affine, Compress::Yes, bytes);
}

#[test]
fn g2_uncompressed_valid_test_vectors() {
    let bytes: &'static [u8] = include_bytes!("g2_uncompressed_valid_test_vectors.bin");
    test_vectors!(G2Projective, G2Affine, Compress::No, bytes);
}

fn assert_decode_matches_upstream<Ext, Ark>(compress: Compress)
where
    Ext: AffineRepr,
    Ark: AffineRepr<BaseField = Ext::BaseField>,
{
    for point in [Ext::generator(), Ext::zero()] {
        let mut encoding = vec![];
        point.serialize_with_mode(&mut encoding, compress).unwrap();
        for flags in 0..8u8 {
            for last_byte_change in [0u8, 1] {
                let mut bytes = encoding.clone();
                bytes[0] = (bytes[0] & 0b0001_1111) | (flags << 5);
                *bytes.last_mut().unwrap() ^= last_byte_change;
                for validate in [Validate::Yes, Validate::No] {
                    let ext = Ext::deserialize_with_mode(&bytes[..], compress, validate).ok();
                    let ark = Ark::deserialize_with_mode(&bytes[..], compress, validate).ok();
                    assert_eq!(
                        ext.map(|p| p.xy()),
                        ark.map(|p| p.xy()),
                        "bytes: {bytes:02x?}, validate: {}",
                        validate == Validate::Yes
                    );
                }
            }
        }
    }
}

/// The ext codec must accept and reject the same bytes as upstream ark-bls12-381, also for
/// non-canonical flags and coordinate bytes. The exception is in
/// `uncompressed_decode_rejects_off_curve_subgroup_point`.
#[test]
fn decode_matches_upstream() {
    for compress in [Compress::Yes, Compress::No] {
        assert_decode_matches_upstream::<G1Affine, ark_bls12_381::G1Affine>(compress);
        assert_decode_matches_upstream::<G2Affine, ark_bls12_381::G2Affine>(compress);
    }
}

fn assert_decode_rejects_off_curve_subgroup_point<P: SWCurveConfig>() {
    let generator = Affine::<P>::generator();
    let scale = P::BaseField::from(2u64);
    let point = Affine::<P>::new_unchecked(
        generator.x * scale.square(),
        generator.y * scale.square() * scale,
    );
    assert!(!point.is_on_curve());
    assert!(point.is_in_correct_subgroup_assuming_on_curve());

    let mut bytes = vec![];
    point.serialize_uncompressed(&mut bytes).unwrap();
    assert!(Affine::<P>::deserialize_uncompressed(&bytes[..]).is_err());
}

/// The point (u^2 x, u^3 y) of a subgroup point is on the curve y^2 = x^3 + u^6 b. The group law
/// does not use b, so the point passes the subgroup check. Only an on-curve check rejects it.
/// Upstream ark-bls12-381 accepts it.
#[test]
fn uncompressed_decode_rejects_off_curve_subgroup_point() {
    assert_decode_rejects_off_curve_subgroup_point::<crate::g1::Config<()>>();
    assert_decode_rejects_off_curve_subgroup_point::<crate::g2::Config<()>>();
}

#[test]
fn test_cofactor_clearing_g1() {
    let sample_unchecked = || {
        let mut rng = test_rng();
        loop {
            let x = Fq::rand(&mut rng);
            let greatest = rng.gen();

            if let Some(p) =
                ark_ec::short_weierstrass::Affine::get_point_from_x_unchecked(x, greatest)
            {
                return p;
            }
        }
    };
    const SAMPLES: usize = 100;
    for _ in 0..SAMPLES {
        let p: G1Affine = sample_unchecked();
        let p = p.clear_cofactor();
        assert!(p.is_on_curve());
        assert!(p.is_in_correct_subgroup_assuming_on_curve());
    }
}

#[test]
fn test_cofactor_clearing_g2() {
    // Multiplying by h_eff and clearing the cofactor by the efficient
    // endomorphism-based method should yield the same result.
    let h_eff: &'static [u64] = &[
        0xe8020005aaa95551,
        0x59894c0adebbf6b4,
        0xe954cbc06689f6a3,
        0x2ec0ec69d7477c1a,
        0x6d82bf015d1212b0,
        0x329c2f178731db95,
        0x9986ff031508ffe1,
        0x88e2a8e9145ad768,
        0x584c6a0ea91b3528,
        0xbc69f08f2ee75b3,
    ];
    let mut rng = ark_std::test_rng();
    const SAMPLES: usize = 10;
    for _ in 0..SAMPLES {
        let p = G2Affine::rand(&mut rng);
        let optimised = p.clear_cofactor().into_group();
        let naive = crate::g2::Config::<()>::mul_affine(&p, h_eff);
        assert_eq!(optimised, naive);
    }
}

/// Upstream returns `None` for a zero input, so the ext version must also return `None` and not
/// panic.
#[test]
fn final_exponentiation_matches_upstream() {
    let random = Fq12::rand(&mut test_rng());
    for target in [random, Fq12::zero()] {
        let ext = Bls12_381::final_exponentiation(MillerLoopOutput(target));
        let ark = ark_bls12_381::Bls12_381::final_exponentiation(MillerLoopOutput(target));
        assert_eq!(ext.map(|output| output.0), ark.map(|output| output.0));
    }
}

fn random_curve_point<P: SWCurveConfig>(rng: &mut impl Rng) -> Affine<P> {
    loop {
        let x = P::BaseField::rand(rng);
        if let Some(point) = Affine::get_point_from_x_unchecked(x, rng.gen()) {
            return point;
        }
    }
}

fn assert_curve_functions_match_upstream<Ext, Ark>()
where
    Ext: SWCurveConfig,
    Ark: SWCurveConfig<BaseField = Ext::BaseField>,
{
    let mut rng = test_rng();
    for _ in 0..10 {
        let curve_point = random_curve_point::<Ark>(&mut rng);
        let subgroup_point = curve_point.clear_cofactor();
        let off_curve_point =
            Affine::<Ark>::new_unchecked(curve_point.x, curve_point.y + Ark::BaseField::one());
        let scale = Ark::BaseField::from(rng.gen::<u64>());
        let scaled_subgroup_point = Affine::<Ark>::new_unchecked(
            subgroup_point.x * scale.square(),
            subgroup_point.y * scale.square() * scale,
        );

        let ext_curve_point = Affine::<Ext>::new_unchecked(curve_point.x, curve_point.y);
        assert_eq!(ext_curve_point.clear_cofactor().xy(), subgroup_point.xy());

        for point in [
            curve_point,
            subgroup_point,
            off_curve_point,
            scaled_subgroup_point,
        ] {
            let ext_point = Affine::<Ext>::new_unchecked(point.x, point.y);
            assert_eq!(
                ext_point.is_in_correct_subgroup_assuming_on_curve(),
                point.is_in_correct_subgroup_assuming_on_curve(),
            );
        }
    }
}

/// `clear_cofactor` and the subgroup check are copies of upstream, so that their scalar
/// multiplications go through the hooks. This test fails when an arkworks update changes the
/// upstream versions.
#[test]
fn curve_functions_match_upstream() {
    assert_curve_functions_match_upstream::<crate::g1::Config<()>, ark_bls12_381::g1::Config>();
    assert_curve_functions_match_upstream::<crate::g2::Config<()>, ark_bls12_381::g2::Config>();
}
