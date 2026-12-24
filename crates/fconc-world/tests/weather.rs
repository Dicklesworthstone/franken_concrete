//! `weather` against `reference/weather.py`, a published chart, and files that are not what they should be.

use fconc_world::weather::{Hour, LIKELIER, UNLIKELY, Year, fahrenheit};
use std::process::Command;

fn path(station: &str) -> String {
    format!("{}/../../archive/twin/weather/{station}.txt", env!("CARGO_MANIFEST_DIR"))
}

fn text(station: &str) -> String {
    std::fs::read_to_string(path(station)).expect("the archived hours are there")
}

fn reference(args: &[&str]) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/weather.py");
    let out = Command::new("python3").args(["-I", script]).args(args).output().expect("python3 runs");
    assert!(out.status.success(), "weather.py {args:?} failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("weather.py prints text")
}

fn shown(value: Option<i64>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

/// The coldest and the hottest station, the one in Puerto Rico, and both ends of the year, where local time runs out
/// of readings.
#[test]
fn days_equal_the_reference() {
    let days = [
        ("USW00024132", "2023-01-30", -7),
        ("USW00023161", "2023-07-16", -8),
        ("RQW00011641", "2023-09-10", -4),
        ("USW00024144", "2023-01-01", -7),
        ("USW00024144", "2023-12-31", -7),
        ("USL000LPNM4", "2023-06-01", -5),
    ];
    for (station, date, offset) in days {
        let year = Year::parse(&text(station)).expect("an archived file is whole");
        let hours = year.day(date, offset).expect("the day is in 2023");
        let ours: String =
            hours.iter().map(|hour| format!("{} {}\n", shown(hour.air()), shown(hour.evaporation(85_000)))).collect();
        assert_eq!(ours, reference(&["day", &path(station), date, &offset.to_string(), "85"]), "{station} {date}");
    }
    let last = Year::parse(&text("USW00024144")).unwrap().day("2023-12-31", -7).unwrap();
    assert!(last[..17].iter().any(|hour| hour.temperature.is_some()));
    assert!(last[17..].iter().all(|hour| *hour == Hour::default()), "17:00 local time is midnight UTC");
}

#[test]
fn a_years_evaporation_equals_the_reference() {
    for (station, concrete) in [("USW00023161", 95), ("USW00024132", 50)] {
        let year = text(station);
        let ours: String = year
            .lines()
            .flat_map(|line| line.split(' ').skip(1))
            .map(|cell| {
                let values: Vec<Option<i64>> = cell.split(',').map(|v| v.parse().ok()).collect();
                let hour = Hour { temperature: values[0], dew_point: values[1], wind: values[2] };
                shown(hour.evaporation(1000 * concrete)) + "\n"
            })
            .collect();
        assert_eq!(ours.lines().count(), 8760);
        assert!(ours == reference(&["year", &path(station), &concrete.to_string()]), "{station}");
    }
}

/// The chart of the Portland Cement Association as TTI 141-1 (Texas Transportation Institute, 1972) prints it, fig.
/// 2-5, p. 7. On a 400 dpi scan of the page, the concrete line for 100 °F and a dew point of -8.7 °C lead down to the
/// chart's right-hand edge, and there the lines for 5, 10, 15 and 20 miles an hour stand at these rates. Pressures in
/// inches of mercury would give twice as much.
#[test]
fn evaporation_is_what_the_published_chart_shows() {
    for (mph, chart) in [(5, 288_000), (10, 469_000), (15, 658_000), (20, 847_000)] {
        let hour = Hour { temperature: None, dew_point: Some(-87), wind: Some((mph * 44_704 + 5_000) / 10_000) };
        let found = hour.evaporation(100_000).expect("all three are given");
        assert!((found - chart).abs() * 100 <= 4 * chart, "{mph} mph: {found}, and the chart shows {chart}");
    }
    // The limits printed on the same page.
    assert_eq!((UNLIKELY, LIKELIER), (100_000, 200_000));
}

#[test]
fn what_is_missing_stays_missing_and_dew_is_not_evaporation() {
    let hour = Hour { temperature: Some(250), dew_point: Some(200), wind: Some(30) };
    assert_eq!((hour.air(), fahrenheit(-400)), (Some(77_000), -40_000));
    assert!(hour.evaporation(77_000) > Some(0));
    assert_eq!(hour.evaporation(60_000), Some(0), "the dew point is 68 °F");
    assert_eq!(Hour { wind: None, ..hour }.evaporation(77_000), None);
    assert_eq!(Hour { dew_point: None, ..hour }.evaporation(77_000), None);
}

#[test]
fn a_file_in_another_shape_is_refused() {
    let good = text("USW00024144");
    let year = Year::parse(&good).unwrap();
    assert_eq!(year.day("2024-02-29", -7), None);
    let (first, rest) = good.split_once('\n').unwrap();
    let (short, _) = first.rsplit_once(' ').unwrap();
    let cases = [
        (rest.to_owned(), "364 days, not 365"),
        (format!("{short}\n{rest}"), "line 1 does not have 24 hours"),
        (format!("{short} 1,2\n{rest}"), "line 1 has the hour \"1,2\""),
        (format!("{short} 1,2,x\n{rest}"), "line 1 has the hour \"1,2,x\""),
    ];
    for (text, why) in cases {
        assert_eq!(Year::parse(&text), Err(why.to_owned()));
    }
}
