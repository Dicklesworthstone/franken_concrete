//! Run with: cargo run -p fconc-core --example strength_investigation
//! Two explicit Sim fixtures. Recorded findings are inputs, not decisions issued by the calculator.

use fconc_core::acceptance::{
    AcceptanceProtocol, Branch, CalculationMode, CoreAssessment, CoreDisposition, CoreObservation, Cure,
    ElementEvidence, InvestigationScope, ProtocolSpec, Psi, ScopedDetermination, SeriesKey, SpecimenAssignment,
    SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize, StrengthInvestigation,
    StructuralFinding, TestPlan, TestPlanSpec, ValidityFinding,
};
use fconc_core::ids::{
    Claim, ClaimId, Element, ExternalDetermination, GraphEdition, IdMint, Lab, Mix, Project, Protocol, RuleEdition,
    Sample, Specimen, Test,
};
use fconc_core::time::{ConcreteTime, Span};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let mut mint = IdMint::new(720)?;
    println!("Sim / ToyFixture: outside findings below are synthetic inputs.");
    println!("Procedure closure is not acceptance, compliance or structural certification.");

    let mut calculation_route = deficient_test(&mut mint)?;
    confirm(&mut mint, &mut calculation_route)?;
    calculation(
        &mut mint,
        &mut calculation_route,
        StructuralFinding::AdequacyNotSignificantlyReduced,
        "Synthetic engineer's calculation supports no significant reduction; no cores required.",
    )?;
    close(&mut mint, &mut calculation_route)?;
    println!(
        "Calculation route: {:?}; core set present = {}",
        calculation_route.status(),
        calculation_route.core_assessment().is_some()
    );

    let mut core_route = deficient_test(&mut mint)?;
    confirm(&mut mint, &mut core_route)?;
    calculation(
        &mut mint,
        &mut core_route,
        StructuralFinding::SignificantlyReduced,
        "Synthetic calculation establishes the conditional cores branch.",
    )?;
    let cores = [3000, 3600, 3600]
        .map(|strength| -> Result<_> {
            Ok(CoreObservation {
                specimen: mint.mint::<Specimen>()?,
                strength: Psi::from_integer(strength)?,
                evidence: mint.mint::<Claim>()?,
            })
        })
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let cores: [CoreObservation; 3] = cores.try_into().expect("three fixture core observations");
    let assessment =
        CoreAssessment::evaluate(core_route.scope(), core_route.specified_strength(), cores, CalculationMode::Sim)?;
    println!(
        "Core arithmetic: mean {} >= {}; minimum {} >= {}",
        assessment.mean(),
        assessment.mean_threshold(),
        assessment.minimum(),
        assessment.minimum_threshold()
    );
    let finding = record(
        &mut mint,
        core_route.scope(),
        Branch::Cores,
        assessment.cores().iter().map(|core| core.evidence).collect(),
        "Synthetic outside determination selects no further action after reviewing this complete core set.",
    )?;
    core_route.record_cores(assessment, CoreDisposition::NoFurtherAction, Some(finding))?;
    close(&mut mint, &mut core_route)?;
    println!("Core route: {:?}; explicit core and closure determinations retained.", core_route.status());
    Ok(())
}

fn deficient_test(mint: &mut IdMint) -> Result<StrengthInvestigation> {
    let protocol = AcceptanceProtocol::pin(
        ProtocolSpec {
            id: mint.mint::<Protocol>()?,
            version: 1,
            criterion: mint.mint::<RuleEdition>()?,
            graph: mint.mint::<GraphEdition>()?,
            approval: mint.mint::<ExternalDetermination>()?,
            series: SeriesKey {
                project: mint.mint::<Project>()?,
                family: mint.mint::<Mix>()?,
                specified_strength: Psi::from_integer(4000)?,
            },
            test_age: Span::from_micros(28 * 86_400_000_000),
            age_tolerance: Span::from_micros(0),
            reporting_lag: Span::from_micros(0),
            population: SpecimenPopulation {
                size: SpecimenSize::Cyl6x12,
                cure: Cure::StandardCured,
                lab: mint.mint::<Lab>()?,
                method: mint.mint::<RuleEdition>()?,
            },
            invalidation_reasons: Vec::new(),
            pinned_at: ConcreteTime::from_micros(0),
        },
        CalculationMode::Sim,
    )?;
    let sampled_at = ConcreteTime::from_micros(1);
    let mut assignments = Vec::new();
    for _ in 0..2 {
        assignments.push(SpecimenAssignment {
            specimen: mint.mint::<Specimen>()?,
            age: protocol.spec().test_age,
            role: SpecimenRole::Acceptance,
            population: protocol.spec().population,
        });
    }
    let plan = TestPlan::register(
        &protocol,
        TestPlanSpec {
            test: mint.mint::<Test>()?,
            sample: mint.mint::<Sample>()?,
            first_contact_at: sampled_at,
            sampled_at,
            registered_at: sampled_at,
            assignments,
        },
    )?;
    let broken_at = sampled_at.checked_add(protocol.spec().test_age)?;
    let low = Psi::from_integer(3499)?;
    let observations = plan
        .spec()
        .assignments
        .iter()
        .map(|assignment| SpecimenResult {
            specimen: assignment.specimen,
            broken_at,
            reported_at: broken_at,
            disposition: SpecimenDisposition::Measured(low),
        })
        .collect();
    let test = plan.assemble(observations)?;
    Ok(StrengthInvestigation::open(&protocol, &test, mint.mint::<Element>()?, CalculationMode::Sim)?)
}

fn record(
    mint: &mut IdMint,
    scope: InvestigationScope,
    branch: Branch,
    claims: Vec<ClaimId>,
    rationale: &str,
) -> Result<ScopedDetermination> {
    Ok(ScopedDetermination::record(mint.mint::<ExternalDetermination>()?, scope, branch, claims, rationale.to_owned())?)
}

fn confirm(mint: &mut IdMint, case: &mut StrengthInvestigation) -> Result<()> {
    let claim = mint.mint::<Claim>()?;
    let finding = record(
        mint,
        case.scope(),
        Branch::ValidityReview,
        vec![claim],
        "Synthetic validity review confirms the low test; its original observations remain retained.",
    )?;
    Ok(case.record_validity(ValidityFinding::LowStrengthConfirmed, Some(finding))?)
}

fn calculation(
    mint: &mut IdMint,
    case: &mut StrengthInvestigation,
    finding: StructuralFinding,
    rationale: &str,
) -> Result<()> {
    let claim = mint.mint::<Claim>()?;
    let evidence = ElementEvidence { element: case.scope().element, claim };
    let determination = record(mint, case.scope(), Branch::StructuralCalc, vec![claim], rationale)?;
    Ok(case.record_structural(finding, evidence, Some(determination))?)
}

fn close(mint: &mut IdMint, case: &mut StrengthInvestigation) -> Result<()> {
    let claim = mint.mint::<Claim>()?;
    let finding = record(
        mint,
        case.scope(),
        Branch::Closure,
        vec![claim],
        "Synthetic outside record closes the procedure after all applicable mandatory branches resolve.",
    )?;
    Ok(case.close(Some(finding))?)
}
