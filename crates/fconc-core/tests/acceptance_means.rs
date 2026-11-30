//! Regression tests for bounded exact means, exercised through the canonical three-core calculator.

use fconc_core::acceptance::{CalculationMode, CoreAssessment, CoreObservation, InvestigationScope, Psi};
use fconc_core::ids::{Claim, Element, GraphEdition, IdMint, Protocol, Specimen, Test};
use fconc_core::units::exact::Rational;

fn assess(values: [Rational; 3]) -> Result<CoreAssessment, fconc_core::acceptance::AcceptanceError> {
    let mut mint = IdMint::new(719).unwrap();
    let scope = InvestigationScope {
        protocol: mint.mint::<Protocol>().unwrap(),
        protocol_version: 1,
        graph: mint.mint::<GraphEdition>().unwrap(),
        test: mint.mint::<Test>().unwrap(),
        element: mint.mint::<Element>().unwrap(),
    };
    let observations = values.map(|value| CoreObservation {
        specimen: mint.mint::<Specimen>().unwrap(),
        strength: Psi::new(value).unwrap(),
        evidence: mint.mint::<Claim>().unwrap(),
    });
    CoreAssessment::evaluate(scope, Psi::from_integer(1).unwrap(), observations, CalculationMode::Sim)
}

fn permutations(values: [Rational; 3]) -> [[Rational; 3]; 6] {
    let [a, b, c] = values;
    [[a, b, c], [a, c, b], [b, a, c], [b, c, a], [c, a, b], [c, b, a]]
}

#[test]
fn large_denominator_complements_have_exact_mean_in_every_order() {
    // The input sum is exactly two. Centering at the small observation before summing produces an
    // unrepresentable temporary fraction for many of these values, despite the final mean being 2/3.
    for denominator in [10i128.pow(38), i128::MAX, i128::MAX - 1] {
        for numerator in [1, 2, denominator / 2, denominator - 1] {
            let values = [
                Rational::new(numerator, denominator).unwrap(),
                Rational::new(denominator - numerator, denominator).unwrap(),
                Rational::from_integer(1),
            ];
            for ordered in permutations(values) {
                let result = assess(ordered).unwrap();
                assert_eq!(result.mean().value(), Rational::new(2, 3).unwrap());
                assert_eq!(result.cores().map(|core| core.strength.value()), ordered, "source order stays retained");
            }
        }
    }
}

#[test]
fn centered_fallback_keeps_representable_means_when_the_sum_is_too_large() {
    for values in [
        [Rational::from_integer(i128::MAX); 3],
        [
            Rational::from_integer(i128::MAX),
            Rational::from_integer(i128::MAX - 1),
            Rational::from_integer(i128::MAX - 2),
        ],
    ] {
        let expected = if values[0] == values[1] { i128::MAX } else { i128::MAX - 1 };
        for ordered in permutations(values) {
            assert_eq!(assess(ordered).unwrap().mean().value(), Rational::from_integer(expected));
        }
    }
}

#[test]
fn a_truly_unrepresentable_reduced_mean_still_refuses_in_every_order() {
    let too_wide_numerator =
        [Rational::from_integer(i128::MAX), Rational::from_integer(i128::MAX), Rational::from_integer(0)];
    let too_wide_denominator =
        [Rational::new(1, i128::MAX).unwrap(), Rational::from_integer(0), Rational::from_integer(0)];
    for values in [too_wide_numerator, too_wide_denominator] {
        for ordered in permutations(values) {
            let error = assess(ordered).unwrap_err();
            assert_eq!(error.refusal_code().number(), 172);
        }
    }
}
