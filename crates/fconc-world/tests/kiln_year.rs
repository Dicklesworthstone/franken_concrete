//! A cement plant's year, worked out by hand (plan §44.55, BD-142). `tools/twin/test_kiln_year_table.py` holds the second
//! implementation to the same numbers.

use fconc_core::kernel::{KernelCtl, Never, WorkBudget};
use fconc_world::kiln_year::{Plant, Play, Search, YEAR, minutes, month_of, plays, scaled};

/// One ton of cement is a ton of clinker here, and one ton is sold every day.
const PLANT: Plant = Plant { store: 10_000_000, silos: 10_000, mills: 10_000, factor: 1000, overhaul: 30 };

fn even(made: i64) -> Play {
    Play { made: vec![vec![made; 2 * YEAR]], wants: vec![1000; YEAR] }
}

/// The kiln makes 1.1 t a day and stands from day 100 on for 30 days. Before that both stores are full, 20 t, which
/// last for 20 days: 10 t are short. It could have made 335 × 1.1 = 368.5 t and 355 t were sold, so 13.5 t found no room.
/// At the end of April, day 119, the stock is just used up; at the end of May the kiln has run for 21 days again.
#[test]
fn an_overhaul_by_hand() {
    let year = PLANT.year(&even(1_100_000), Some(&[100]));
    assert_eq!((year.short, year.over), (10_000, 13_500_000));
    assert_eq!([0, 3, 4, 11].map(|month: usize| year.ends[month]), [20_000, 0, 2100, 20_000]);
    let never = PLANT.year(&even(1_100_000), None);
    assert_eq!((never.short, never.over), (0, 36_500_000));
    // A store with room for the whole overhaul leaves nothing short.
    let large = Plant { store: 25_000_000, ..PLANT };
    assert_eq!(large.year(&even(1_100_000), Some(&[100])).short, 0);
}

/// Two kilns of 0.55 t a day. Together they are the one kiln above. In turn, 60 days with half of the clinker: 0.45 t a
/// day are missing, 27 t in all, and the 20 t in stock leave 7 t short. Half a year apart each 30 days lack 13.5 t, which
/// the stock can give, and in the 152 or 153 days between them the plant saves 0.1 t a day, enough to fill it again.
#[test]
fn two_overhauls_by_hand() {
    let two = [Play { made: vec![vec![550_000; 2 * YEAR]; 2], wants: vec![1000; YEAR] }];
    let short = |starts: [usize; 2]| PLANT.year(&two[0], Some(&starts)).short;
    assert_eq!([short([100, 100]), short([100, 130]), short([130, 100]), short([20, 202])], [10_000, 7000, 7000, 0]);
    assert_eq!(PLANT.year(&two[0], None), PLANT.year(&even(1_100_000), None));
    // The search leaves the worst place for one where nothing is short, and stays where nothing better is near.
    let ctl = KernelCtl::free();
    let mut search = Search::new(&PLANT, &two, &ctl);
    let found = search.descend(vec![100, 100]).unwrap();
    assert_eq!(short([found[0], found[1]]), 0, "{found:?}");
    assert_eq!(search.descend(found.clone()).unwrap(), found);
    assert_eq!(search.best([vec![100, 100], vec![100, 130], vec![130, 100]]).unwrap(), [100, 130]);
    // A search that runs out of steps says so.
    let few = KernelCtl::new(WorkBudget::steps(60), &Never);
    assert!(Search::new(&PLANT, &two, &few).descend(vec![100, 100]).is_err());
}

/// It does not matter where in an even year the overhaul lies, also when it runs over the turn of the year.
#[test]
fn an_even_year_has_no_better_date() {
    for start in [0, 50, 200, 340, 364] {
        assert_eq!(PLANT.year(&even(1_100_000), Some(&[start])).short, 10_000, "day {start}");
    }
}

/// No store holds more than it can, and no more is short or lost than was wanted or made.
#[test]
fn random_years_stay_within_their_bounds() {
    let stops = scaled(&[(90, 10), (37, 41), (500, 3), (12, 200)], None);
    let months = [900, 800, 1100, 1000, 1300, 1250, 1200, 1400, 1000, 990, 800, 700].map(|tons| tons * 1000);
    let misses = [[1000; 12], [900, 1100, 1300, 700, 1000, 1000, 1000, 1200, 800, 1000, 900, 1500]];
    let plant = Plant { store: 300_000_000, silos: 200_000, mills: 60_000, factor: 900, overhaul: 21 };
    for play in plays(&[25_000_000, 16_000_000], &stops, &months, &misses, &[700, 1000, 1400], 20) {
        assert!(play.made.len() == 2 && play.made[0] != play.made[1], "each kiln has its own stops");
        let year = plant.year(&play, None);
        let wanted: i64 = play.wants.iter().sum();
        let made: i64 = play.made.iter().flatten().sum();
        assert!(year.short >= 0 && year.short <= wanted && year.over >= 0 && year.over <= made);
        assert!(year.ends.iter().all(|&end| (0..=200_000 + 300_000_000 / 900).contains(&end)));
        assert_eq!(year.ends.len(), 12);
    }
}

/// 2,800 t a month are 90,322 kg on a day of January and 100,000 on one of February.
#[test]
fn a_plant_misses_on_top_of_its_region() {
    let of = |region: i64, more: &[i64], count: u64| -> Vec<(i64, i64)> {
        let plays = plays(&[1440], &[(90, 10)], &[2_800_000; 12], &[[region; 12]], more, count);
        plays.iter().map(|play| (play.wants[0], play.wants[31])).collect()
    };
    assert_eq!(of(1000, &[1000], 1), [(90_322, 100_000)]);
    assert_eq!(of(1000, &[1500], 1), [(135_483, 150_000)]);
    assert_eq!(of(800, &[1500], 1), [(108_387, 120_000)]);
    // Each play has one of the years, and all of them come.
    let mut found: Vec<i64> = of(1000, &[500, 1000, 1500], 60).iter().map(|day| day.1).collect();
    found.sort_unstable();
    found.dedup();
    assert_eq!(found, [50_000, 100_000, 150_000]);
}

#[test]
fn the_kiln_runs_by_its_record() {
    let stops = [(1000, 500), (2000, 100)];
    assert_eq!(minutes(&stops, 0, 3), [1000, 1380, 1340]);
    assert_eq!(minutes(&stops, 1, 3), [1440, 1340, 940]);
    assert_eq!(scaled(&[(90, 10)], None), [(5400, 600)]);
    // Four fifths of the time: 5400 minutes of running take 1350 of standing.
    assert_eq!(scaled(&[(90, 10)], Some(800)), [(5400, 1350)]);
}

#[test]
fn the_calendar_has_twelve_months() {
    assert_eq!([0, 30, 31, 58, 59, 364].map(month_of), [(0, 0), (0, 30), (1, 0), (1, 27), (2, 0), (11, 30)]);
}
