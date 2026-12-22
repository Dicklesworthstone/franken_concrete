//! The `kiln` command.

use fconc_core::gaterec::json::Json;
use fconc_fsim_worker::heat::between;
use fconc_fsim_worker::kiln::{Kiln, Profile, Wall};
use fconc_fsim_worker::kiln_case::{Given, KilnCase};

use crate::{number, series};

struct Args {
    path: String,
    fit: Option<String>,
    cells: usize,
    wall: Wall,
    json: bool,
    made_with: String,
}

fn args(mut words: impl Iterator<Item = String>) -> Result<Args, String> {
    let path = words.next().ok_or("expected a case file")?;
    let made_with = "not stated".to_owned();
    let mut a = Args { path, fit: None, cells: 120, wall: Wall::Solid, json: false, made_with };
    while let Some(flag) = words.next() {
        if flag == "--json" {
            a.json = true;
            continue;
        }
        let value = words.next().ok_or_else(|| format!("{flag} needs a value"))?;
        let bad = || format!("{flag} cannot be {value}");
        match flag.as_str() {
            "--fit" => a.fit = Some(value),
            "--cells" => a.cells = value.parse().ok().filter(|n| (40..=480).contains(n)).ok_or_else(bad)?,
            "--wall" if value == "solid" => a.wall = Wall::Solid,
            "--wall" if value == "radial" => a.wall = Wall::Radial,
            "--wall" => return Err(bad()),
            "--made-with" => a.made_with = value,
            _ => return Err(format!("{flag} is not an option here")),
        }
    }
    Ok(a)
}

/// Runs the command. An error carries its exit code.
pub fn run(words: impl Iterator<Item = String>) -> Result<(), (u8, String)> {
    let a = args(words).map_err(|why| (2_u8, why))?;
    let read = |path: &str| {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string());
        text.and_then(|t| KilnCase::read(&t)).map_err(|why| (3_u8, format!("{path}: {why}")))
    };
    let case = read(&a.path)?;
    let other = a.fit.as_deref().map(read).transpose()?;
    solve(&a, &case, other.as_ref()).map_err(|why| (8, why))
}

fn solve(a: &Args, case: &KilnCase, other: Option<&KilnCase>) -> Result<(), String> {
    let mut kiln = Kiln::new(case, a.cells, a.wall)?;
    if let Some(other) = other {
        let mut first = Kiln::new(other, a.cells, a.wall)?;
        first.fit(true)?;
        kiln.with_wall_of(first.profile.as_ref().ok_or("the fit gave no wall")?)?;
    } else {
        kiln.fit(true)?;
    }
    if a.json {
        println!("{}", record(&kiln, other.unwrap_or(case), &a.made_with).encode());
        return Ok(());
    }
    let mut columns = vec![("computed", computed(&kiln))];
    if let Some(other) = other {
        println!("the wall comes from {}", other.what);
        let mut whole = Kiln::new(case, a.cells, a.wall)?;
        whole.with_wall_of(&Profile { share: vec![0.0, 1.0], resistance: vec![0.0] })?;
        columns.push(("their shell", copied(other, case)));
        columns.push(("whole brick", computed(&whole)));
    }
    report(&kiln, &columns);
    Ok(())
}

fn computed(kiln: &Kiln) -> Vec<f64> {
    let s = &kiln.case.shell;
    kiln.shell_c(&s.from_m, &s.to_m)
}

/// The published shell of one kiln, laid over another by share of the length.
fn copied(from: &KilnCase, onto: &KilnCase) -> Vec<f64> {
    let (s, length) = (&from.shell, from.inputs.length_m);
    let mut edge = vec![s.from_m[0] / length];
    let mut whole = vec![0.0];
    for i in 0..s.celsius.len() {
        edge.push(s.to_m[i] / length);
        whole.push(whole[i] + s.celsius[i] * (s.to_m[i] - s.from_m[i]) / length);
    }
    let area = |x: f64| between(&edge, &whole, x / onto.inputs.length_m);
    let mean = |(&a, &b): (&f64, &f64)| (area(b) - area(a)) / (b - a) * onto.inputs.length_m;
    onto.shell.from_m.iter().zip(&onto.shell.to_m).map(mean).collect()
}

fn highest(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::MIN, f64::max)
}

fn report(k: &Kiln, columns: &[(&str, Vec<f64>)]) {
    let (v, s, a) = (&k.case.inputs, &k.case.shell, k.account());
    let kj = |w: f64| w / k.clinker_kg_s() / 1e3;
    println!("{}", k.case.what);
    if let Some(p) = &k.profile {
        let all: Vec<String> = p.resistance.iter().map(|r| format!("{r:.4}")).collect();
        println!("  coating, less lost brick, m2K/W by zone: {}", all.join(" "));
    }
    let (cells, tets, share) = (k.x.len(), k.elements(), 100.0 * k.balance());
    println!("  {cells} cells, {tets} tetrahedra in the wall; heat in minus out {share:.5} % of fuel and air");
    let streams = [
        ("fuel", a.fuel),
        ("air", a.air),
        ("meal", a.meal),
        ("dust", a.dust),
        ("gas", a.gas),
        ("clinker", a.clinker),
        ("shell", a.shell),
    ];
    let streams: Vec<String> = streams.iter().map(|(name, w)| format!("{name} {:.0}", kj(*w))).collect();
    println!("  heat, kJ/kg clinker: {}", streams.join(", "));
    let spare = kj(k.unexplained * v.fuel_kg_h / 3600.0 * v.fuel_net_kj_kg * 1e3);
    println!("  fuel's heat left unexplained {:.1} %, {spare:.0} kJ/kg clinker", 100.0 * k.unexplained);
    let gas = k.gas_c();
    println!("  clinker leaves at {:.0} C (stated: {:.0})", k.discharge_c(), v.discharge_c);
    println!("  hottest gas {:.0} C, bed {:.0} C", highest(&gas), highest(&k.bed_c()));
    let (o2, seen) = (k.o2_dry_pct(), k.case.o2_dry_pct);
    println!("  gas at the feed end {:.0} C, O2 {o2:.2} % dry (measured {seen})", gas[gas.len() - 1]);
    let (rpm, formula, saeman) = (k.rpm, k.minutes, k.saeman_minutes);
    println!("  {rpm:.2} rpm; residence {formula:.1} min by the formula, {saeman:.1} by Saeman");
    println!("  liquid's heat {:.0} kJ/kg", k.liquid_j_kg() / 1e3);
    let heads: String = columns.iter().map(|(name, _)| format!("{name:>16}  error")).collect();
    println!("  shell, C:    from     to  measured{heads}");
    for (i, seen) in s.celsius.iter().enumerate() {
        let cells: String = columns.iter().map(|(_, t)| format!("{:16.1}{:+7.1}", t[i], t[i] - seen)).collect();
        let note = if s.scored[i] { "" } else { "  unscored" };
        println!("           {:7.2}{:7.2}{seen:10.1}{cells}{note}", s.from_m[i], s.to_m[i]);
    }
    let points = s.scored.iter().filter(|q| **q).count();
    for (name, t) in columns {
        let (rms, mean) = s.error(t);
        println!("  {name}: rms error {rms:.1} C, mean {mean:+.1} C, {points} points");
    }
    println!("  the measured points' own spread about their mean: {:.1} C", s.spread());
}

fn record(k: &Kiln, wall_from: &KilnCase, made_with: &str) -> Json {
    let (case, s, a) = (&k.case, &k.case.shell, k.account());
    let all = |values: &[f64], digits: usize| series(values.iter().copied(), digits);
    let given = |g: &Given| {
        Json::obj(vec![("name", Json::str(&g.name)), ("value", Json::str(&g.value)), ("source", Json::str(&g.source))])
    };
    let kj = |w: f64| number(w / k.clinker_kg_s() / 1e3, 3);
    let [depth, fill, speed] = k.bed_shape();
    let scored: Vec<&str> = s.scored.iter().map(|q| if *q { "1" } else { "0" }).collect();
    let reacted = Json::obj(vec![
        ("calcite", all(&k.reacted(0), 6)),
        ("belite", all(&k.reacted(1), 6)),
        ("aluminates", all(&k.reacted(2), 6)),
        ("alite", all(&k.reacted(3), 6)),
    ]);
    let heat = Json::obj(vec![
        ("fuel", kj(a.fuel)),
        ("air", kj(a.air)),
        ("meal", kj(a.meal)),
        ("dust", kj(a.dust)),
        ("gas", kj(a.gas)),
        ("clinker", kj(a.clinker)),
        ("shell", kj(a.shell)),
    ]);
    let points = Json::obj(vec![
        ("from_m", all(&s.from_m, 2)),
        ("to_m", all(&s.to_m, 2)),
        ("measured_c", all(&s.celsius, 2)),
        ("scored", Json::Str(scored.join(" "))),
        ("computed_c", all(&computed(k), 2)),
    ]);
    Json::obj(vec![
        ("schema", Json::str("fconc-kiln-profile/1")),
        ("computed_by", Json::str("fconc-fsim-worker 0.1.0 on fs-conduction")),
        ("frankensim", Json::str(made_with)),
        ("case", Json::str(&case.name)),
        ("case_blake3", Json::str(&case.digest)),
        ("what", Json::str(&case.what)),
        ("caveats", Json::Arr(case.caveats.iter().map(|c| Json::str(c)).collect())),
        ("inputs", Json::Arr(case.given.iter().map(given).collect())),
        ("wall", Json::str(if k.wall == Wall::Solid { "solid" } else { "radial" })),
        ("wall_from", Json::str(&wall_from.name)),
        ("wall_tetrahedra", number(k.elements() as f64, 0)),
        ("x_m", all(&k.x, 4)),
        ("gas_c", all(&k.gas_c(), 3)),
        ("bed_c", all(&k.bed_c(), 3)),
        ("bed_surface_c", all(&k.bed_surface_c(), 3)),
        ("wall_c", all(&k.wall_c(), 3)),
        ("shell_c", all(&k.shell_by_cell_c(), 3)),
        ("bed_depth_m", all(depth, 6)),
        ("fill", all(fill, 6)),
        ("bed_m_s", all(speed, 6)),
        ("gas_m_s", all(&k.gas_m_s(), 4)),
        ("wall_resistance_m2k_w", all(&k.resistance, 6)),
        ("reacted", reacted),
        ("co2_mol_s", all(&k.co2_mol_s(), 4)),
        ("rpm", number(k.rpm, 4)),
        ("residence_min", number(k.minutes, 3)),
        ("residence_saeman_min", number(k.saeman_minutes, 3)),
        ("discharge_c", number(k.discharge_c(), 3)),
        ("o2_dry_pct", number(k.o2_dry_pct(), 4)),
        ("unexplained_share_of_fuel", number(k.unexplained, 6)),
        ("heat_kj_per_kg", heat),
        ("heat_in_minus_out", Json::Str(format!("{:.1e}", k.balance()))),
        ("shell_points", points),
    ])
}
