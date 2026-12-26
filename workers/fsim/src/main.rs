//! `fconc-fsim-worker`: solve a placed section or a kiln, write the result as JSON or set it beside what was measured.
//!
//! Exit codes: 0 done, 2 bad command line, 3 unreadable case, 8 the solver refused.

mod kiln_cmd;

use std::process::ExitCode;

use fconc_core::gaterec::json::Json;
use fconc_fsim_worker::case::Case;
use fconc_fsim_worker::hydration::{ZERO_C, strength};
use fconc_fsim_worker::section::{Run, Settings};
use fconc_fsim_worker::{error, peak, sensor_f, solve_case, table};

const USAGE: &str = "usage: fconc-fsim-worker solve CASE.json --inputs NAME [OPTIONS]
       fconc-fsim-worker compare CASE.json [OPTIONS]
       fconc-fsim-worker kiln CASE.json [KILN OPTIONS]

solve    one line of JSON: temperature, equivalent age and strength at each sensor every hour, and through the whole
         section every --field-hours
compare  every input set of the case against its sensors and against ConcreteWorks
kiln     gas, bed, wall and shell temperature along a kiln, beside its published shell

--hours N          hours after placement (default: as long as the case's weather)
--cells N          cells across the half depth (default 16)
--step-min N       time step in minutes, a divisor of 60 (default 15)
--absorptivity X   share of sunlight the forms absorb, 0 to 1 (default 0.45)
--field-hours N    spacing of the whole-section fields (default 6)
--made-with TEXT   the FrankenSim revision this program was built from, copied into the result

--fit OTHER.json       kiln: take the lining from a fit to this other kiln, and fit nothing to CASE
--cells N              kiln: cells along it, 40 to 480 (default 120)
--wall solid|radial    kiln: brick and steel in three dimensions (default), or brick alone as in the reference
--json                 kiln: one line of JSON with every cell";

struct Args {
    solve: bool,
    path: String,
    inputs: Option<String>,
    hours: Option<usize>,
    settings: Settings,
    field_hours: usize,
    made_with: String,
}

fn args() -> Result<Args, String> {
    let mut words = std::env::args().skip(1);
    let solve = match words.next().as_deref() {
        Some("solve") => true,
        Some("compare") => false,
        _ => return Err("expected solve, compare or kiln".to_owned()),
    };
    let path = words.next().ok_or("expected a case file")?;
    let mut a = Args {
        solve,
        path,
        inputs: None,
        hours: None,
        settings: Settings::default(),
        field_hours: 6,
        made_with: "not stated".to_owned(),
    };
    while let Some(flag) = words.next() {
        let value = words.next().ok_or_else(|| format!("{flag} needs a value"))?;
        let bad = || format!("{flag} cannot be {value}");
        let whole = |low: usize, high: usize| value.parse().ok().filter(|n| (low..=high).contains(n)).ok_or_else(bad);
        match flag.as_str() {
            "--inputs" if solve => a.inputs = Some(value),
            "--hours" => a.hours = Some(whole(1, 2000)?),
            "--cells" => a.settings.cells = whole(2, 200)?,
            "--step-min" => {
                let minutes = whole(1, 60)?;
                if !60_usize.is_multiple_of(minutes) {
                    return Err(bad());
                }
                a.settings.step_h = minutes as f64 / 60.0;
            }
            "--absorptivity" => {
                a.settings.absorptivity = value.parse().ok().filter(|x| (0.0..=1.0).contains(x)).ok_or_else(bad)?;
            }
            "--field-hours" if solve => a.field_hours = whole(1, 2000)?,
            "--made-with" if solve => a.made_with = value,
            _ => return Err(format!("{flag} is not an option here")),
        }
    }
    if solve && a.inputs.is_none() {
        return Err("solve needs --inputs".to_owned());
    }
    Ok(a)
}

fn main() -> ExitCode {
    let fail = |code: u8, why: &str| {
        eprintln!("fconc-fsim-worker: {why}");
        ExitCode::from(code)
    };
    let mut words = std::env::args().skip(1);
    if words.next().as_deref() == Some("kiln") {
        return match kiln_cmd::run(words) {
            Ok(()) => ExitCode::SUCCESS,
            Err((2, why)) => fail(2, &format!("{why}\n{USAGE}")),
            Err((code, why)) => fail(code, &why),
        };
    }
    let a = match args() {
        Ok(a) => a,
        Err(why) => return fail(2, &format!("{why}\n{USAGE}")),
    };
    let case = match std::fs::read_to_string(&a.path).map_err(|e| e.to_string()).and_then(|t| Case::read(&t)) {
        Ok(case) => case,
        Err(why) => return fail(3, &format!("{}: {why}", a.path)),
    };
    let longest = case.weather.end_h().floor() as usize;
    let hours = a.hours.unwrap_or(longest);
    if hours > longest {
        return fail(2, &format!("the case has weather for {longest} hours only"));
    }
    let done = if a.solve { solve(&a, &case, hours) } else { compare(&a, &case, hours) };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => fail(8, &why),
    }
}

fn series(values: impl IntoIterator<Item = f64>, digits: usize) -> Json {
    Json::Str(values.into_iter().map(|v| format!("{v:.digits$}")).collect::<Vec<_>>().join(" "))
}

fn number(value: f64, digits: usize) -> Json {
    series([value], digits)
}

fn solve(a: &Args, case: &Case, hours: usize) -> Result<(), String> {
    let inputs = a.inputs.as_deref().unwrap_or_default();
    let run = solve_case(case, inputs, &a.settings, hours)?;
    let sensors = case.sensors.iter().map(|s| {
        let ages: Vec<f64> = run.hours.iter().map(|h| run.read(&h.age_h, s.at)).collect();
        // Strength outside the ages at which cylinders were broken is not known, and is written as a dash.
        let psi = |&age: &f64| strength(&case.cylinders, age).map_or("-".to_owned(), |f| format!("{f:.0}"));
        Json::obj(vec![
            ("name", Json::str(&s.name)),
            ("at_m", series(s.at, 4)),
            ("temperature_c", series(run.hours.iter().map(|h| run.read(&h.kelvin, s.at) - ZERO_C), 2)),
            ("equivalent_age_h", series(ages.iter().copied(), 2)),
            ("strength_psi", Json::Str(ages.iter().map(psi).collect::<Vec<_>>().join(" "))),
        ])
    });
    let fields = run.hours.iter().filter(|h| (h.t_h as usize).is_multiple_of(a.field_hours)).map(|h| {
        Json::obj(vec![
            ("hour", number(h.t_h, 0)),
            ("temperature_c", series(h.kelvin.iter().map(|t| t - ZERO_C), 2)),
            ("equivalent_age_h", series(h.age_h.iter().copied(), 2)),
        ])
    });
    let s = &a.settings;
    let doc = Json::obj(vec![
        ("schema", Json::str("fconc-placed-section/1")),
        ("computed_by", Json::str("fconc-fsim-worker 0.1.0 on fs-conduction")),
        ("frankensim", Json::str(&a.made_with)),
        ("case", Json::str(&case.name)),
        ("case_blake3", Json::str(&case.digest)),
        ("inputs", Json::str(inputs)),
        (
            "settings",
            Json::obj(vec![
                ("cells", number(s.cells as f64, 0)),
                ("step_min", number(s.step_h * 60.0, 0)),
                ("absorptivity", number(s.absorptivity, 2)),
                ("emissivity", number(s.emissivity, 2)),
            ]),
        ),
        ("mesh_tetrahedra", number(run.elements as f64, 0)),
        ("heat_kj", heat(&run)),
        ("hours", series(run.hours.iter().map(|h| h.t_h), 0)),
        ("air_c", series(run.hours.iter().map(|h| case.weather.at(h.t_h).kelvin - ZERO_C), 2)),
        ("sensors", Json::Arr(sensors.collect())),
        ("lines_m", Json::Arr(run.lines.iter().map(|l| series(l.iter().copied(), 4)).collect())),
        ("fields", Json::Arr(fields.collect())),
    ]);
    println!("{}", doc.encode());
    Ok(())
}

fn heat(run: &Run) -> Json {
    let kj = |v: f64| number(v / 1000.0, 3);
    Json::obj(vec![
        ("released", kj(run.heat.released)),
        ("stored", kj(run.heat.stored)),
        ("lost_to_air", kj(run.heat.lost)),
    ])
}

fn compare(a: &Args, case: &Case, hours: usize) -> Result<(), String> {
    // The input sets do not depend on each other.
    let runs = std::thread::scope(|scope| {
        let start = |name| scope.spawn(move || solve_case(case, name, &a.settings, hours));
        let all: Vec<_> = case.inputs.iter().map(|(name, _)| start(name.as_str())).collect();
        all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("a run panicked".to_owned()))).collect::<Vec<_>>()
    });
    for ((name, _), run) in case.inputs.iter().zip(runs) {
        let run = run?;
        println!("{} {name}: {} tetrahedra, at most {} passes a step", case.name, run.elements, run.most_passes);
        println!(
            "| sensor | rms error, F | mean error, F | computed peak, F | measured peak, F |\n|---|---|---|---|---|"
        );
        print!("{}", table(case, &run));
        if let Some((_, theirs)) = case.concreteworks_f.iter().find(|(n, _)| n == name) {
            let centre = sensor_f(&run, case.half);
            let (rms, mean) = error(&centre, theirs);
            println!("ConcreteWorks' centre: rms {rms:.1} F, mean {mean:+.1} F; its peak {}", peak(theirs));
        }
    }
    Ok(())
}
