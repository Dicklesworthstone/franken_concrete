//! The two Austin columns against a numpy model that shares no code, against ConcreteWorks and the thermometers.

use fconc_core::gaterec::json::Json;
use fconc_fsim_worker::case::Case;
use fconc_fsim_worker::section::{Problem, Run, Settings, solve};
use fconc_fsim_worker::{error, sensor_f, solve_case, table};

const CASES: [(&str, &str); 2] = [
    (include_str!("../cases/austin-column-8.json"), include_str!("../reference/austin-column-8-lod1.json")),
    (include_str!("../cases/austin-column-9.json"), include_str!("../reference/austin-column-9-lod1.json")),
];

/// The largest rms difference from the numpy model over the sensors, F.
fn worst_against_numpy(case: &Case, run: &Run, reference: &str) -> f64 {
    let doc = Json::parse(reference).unwrap();
    let hourly = doc.get("f").unwrap();
    let far = case.sensors.iter().map(|s| {
        let Some(Json::Str(theirs)) = hourly.get(&s.name) else { panic!("the reference has no {}", s.name) };
        let theirs: Vec<f64> = theirs.split(' ').map(|t| t.parse().unwrap()).collect();
        let ours = sensor_f(run, s.at);
        assert_eq!(ours.len(), theirs.len(), "{}", s.name);
        error(&ours, &theirs).0
    });
    far.fold(0.0, f64::max)
}

/// Runs each job on a thread of its own.
fn all<T: Sync, R: Send>(jobs: &[T], run: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let run = &run;
    std::thread::scope(|scope| {
        let threads: Vec<_> = jobs.iter().map(|job| scope.spawn(move || run(job))).collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    })
}

#[test]
fn both_columns_agree_with_the_numpy_model_and_the_contract_prints_their_errors() {
    let contract = include_str!("../CONTRACT.md");
    all(&CASES, |(case, reference)| {
        let case = Case::read(case).unwrap();
        let run = solve_case(&case, "LOD1", &Settings::default(), case.weather.end_h() as usize).unwrap();
        let worst = worst_against_numpy(&case, &run, reference);
        assert!(worst < 0.5, "{}: {worst} F rms from the numpy model", case.name);
        let h = run.heat;
        assert!((h.released - h.stored - h.lost).abs() < 1e-6 * h.released, "{h:?}");
        let table = table(&case, &run);
        assert!(contract.contains(&table), "CONTRACT.md should hold this table for {}:\n{table}", case.name);
    });
}

/// ConcreteWorks read the same inputs. It is not the measurement: both programs are 17 to 25 F too cold at the centre.
#[test]
fn the_centre_is_near_concreteworks_with_the_same_inputs() {
    // LOD 2 is left out: there the two differ by 6 to 7 F and the report does not say enough to find out why.
    let jobs =
        [(0, "LOD1", 3.0), (0, "LOD3", 3.0), (0, "LOD4", 3.0), (1, "LOD1", 3.0), (1, "LOD3", 3.0), (1, "LOD4", 3.0)];
    let settings = Settings { cells: 12, ..Settings::default() };
    all(&jobs, |&(column, name, limit)| {
        let case = Case::read(CASES[column].0).unwrap();
        let theirs = &case.concreteworks_f.iter().find(|(n, _)| n == name).unwrap().1;
        let run = solve_case(&case, name, &settings, theirs.len()).unwrap();
        let (rms, _) = error(&sensor_f(&run, case.half), theirs);
        assert!(rms < limit, "{} {name}: {rms} F rms from ConcreteWorks", case.name);
    });
}

/// FX-TWIN-HEAT-01: three mistakes that a glance at the curves would miss each break the agreement above.
#[test]
fn a_wrong_unit_no_sunlight_or_a_turned_section_breaks_the_agreement() {
    let (text, reference) = CASES[1];
    all(&["none", "unit", "sun", "turned"], |&mistake| {
        let case = Case::read(text).unwrap();
        let mut settings = Settings { cells: 12, ..Settings::default() };
        let mut inputs = case.inputs[0].1;
        let mut half = case.half;
        match mistake {
            "unit" => inputs.conductivity /= 1.730_735, // 1.84 BTU/(h ft F) taken for W/(m K)
            "sun" => settings.absorptivity = 0.0,
            "turned" => half.reverse(),
            _ => {}
        }
        let air = |t| case.weather.at(t);
        let problem = Problem { half, mix: case.mix, inputs, placed_k: case.placed_k, air: Some(&air) };
        let run = solve(&problem, &settings, case.weather.end_h() as usize).unwrap();
        let worst = worst_against_numpy(&case, &run, reference);
        assert_eq!(worst < 0.5, mistake == "none", "{mistake}: {worst} F rms from the numpy model");
    });
}

#[test]
fn a_case_with_a_missing_or_malformed_field_is_refused_by_name() {
    let good = CASES[0].0;
    for (from, to, says) in [
        ("\"latitude_deg\"", "\"latitude\"", "case.site.latitude_deg is missing"),
        ("\"width_in\": \"122\"", "\"width_in\": \"-122\"", "case.section.width_in is not above zero"),
        ("\"temperature_f\": \"64\"", "\"temperature_f\": \"64 65\"", "case.placed.temperature_f is not one number"),
        ("\"local_time\": \"2010-11-18T03:30\"", "\"local_time\": \"2010-11-17T03:30\"", "start before placement"),
        ("\"local_time\": \"2010-11-18T03:30\"", "\"local_time\": \"noon\"", "case.placed.local_time is not"),
    ] {
        assert_eq!(good.matches(from).count(), 1, "{from}");
        let why = Case::read(&good.replace(from, to)).unwrap_err();
        assert!(why.contains(says), "{why}");
    }
}
