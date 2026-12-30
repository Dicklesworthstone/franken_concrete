//! The days ahead of a cement plant, worked out by hand (plan §44.57, BD-144). `tools/twin/test_kiln_stock.py` holds the
//! second implementation to the same numbers.

use fconc_world::kiln_stock::{Now, Play, Today};
use fconc_world::kiln_year::{Plant, minutes};

/// One ton of cement is a ton of clinker here, one ton is sold every day, and the kiln makes 1.1 t.
fn today(clinker: i64, cement: i64, bought: &[(usize, i64)]) -> Today {
    let plant = Plant { store: 10_000_000, silos: 10_000, mills: 10_000, factor: 1000, overhaul: 30 };
    Today { plant, clinker, cement, bought: bought.to_vec(), ends: vec![4, 24, 59] }
}

fn days(count: usize) -> Play {
    Play { made: vec![vec![1_100_000; count]], wants: vec![1000; count] }
}

/// 8 t are in stock, and the overhaul begins on day 5: by then 8.5 t are there, which last to the middle of day 13. The
/// other 21.5 t of the 30 days are short. In the 25 days after it the kiln makes 2.5 t more than are sold.
#[test]
fn an_overhaul_with_little_in_stock() {
    let course = today(2_000_000, 6000, &[]).course(&days(60), &[Some(5)]);
    assert_eq!((course.short, course.first, course.over), (21_500, Some(13), 0));
    assert_eq!(course.stock, [8500, 0, 2500]);
}

/// The same with 12 t of clinker bought. On day 8, with 5.5 t still there, they fit: 9.5 t are short, from day 25 on. But
/// with 14 t in stock today the day has 27.1 t, of which one is sold and 20 stay: 6.1 t find no room. From then on the
/// kiln makes 0.1 t a day too much.
#[test]
fn bought_clinker_helps_when_it_fits() {
    let late = today(2_000_000, 6000, &[(8, 12_000_000)]).course(&days(60), &[Some(5)]);
    assert_eq!((late.short, late.first, late.over), (9500, Some(25), 0));
    let twice = today(2_000_000, 6000, &[(8, 5_000_000), (8, 7_000_000)]).course(&days(60), &[Some(5)]);
    assert_eq!(twice, late);
    let too_much = today(8_000_000, 6000, &[(0, 12_000_000)]).course(&days(60), &[None]);
    assert_eq!((too_much.short, too_much.over), (0, 6_100_000 + 59 * 100_000));
}

/// An overhaul that began 20 days ago has 10 days left. 8 t last for eight of them.
#[test]
fn an_overhaul_that_is_under_way() {
    let course = today(2_000_000, 6000, &[]).course(&days(60), &[Some(-20)]);
    assert_eq!((course.short, course.first), (2000, Some(8)));
    assert_eq!(course.stock, [3000, 1500, 5000]);
    // It ended yesterday.
    assert_eq!(today(2_000_000, 6000, &[]).course(&days(60), &[Some(-30)]).short, 0);
}

/// Two kilns of 0.55 t a day. The first has 10 days of its overhaul left, in which 0.45 t a day are missing: 4.5 of the
/// 8 t. If the second stands from day 10 on, its 30 days lack 13.5 t and 3.5 are there. From day 30 on it finds 2 t more,
/// for in the 20 days between both run and make 0.1 t a day too much.
#[test]
fn one_of_two_kilns_stands() {
    let two = Play { made: vec![vec![550_000; 60]; 2], wants: vec![1000; 60] };
    let short = |starts: [Option<i64>; 2]| today(2_000_000, 6000, &[]).course(&two, &starts).short;
    assert_eq!(short([Some(-20), None]), 0);
    assert_eq!([short([Some(-20), Some(10)]), short([Some(-20), Some(30)])], [10_000, 8000]);
    assert_eq!(short([Some(-20), Some(-20)]), 2000);
    let one = today(2_000_000, 6000, &[]).course(&days(60), &[None]);
    assert_eq!(today(2_000_000, 6000, &[]).course(&two, &[None, None]), one);
}

#[test]
fn the_kiln_goes_on_as_it_is_now() {
    let stops = [(1000, 500), (2000, 100)];
    assert_eq!([Now::Runs, Now::Stands, Now::Unknown].map(|now| now.minutes(&stops)), [3000, 600, 3600]);
    // The minute 1,500 of running is the minute 500 of the second run.
    assert_eq!(Now::Runs.rest_of(&stops, 1500), [(1500, 100), (1000, 500), (2000, 100)]);
    assert_eq!(minutes(&Now::Runs.rest_of(&stops, 1500), 0, 2), [1440, 1060]);
    assert_eq!(Now::Stands.rest_of(&stops, 499), [(0, 1), (2000, 100), (1000, 500)]);
    assert_eq!(Now::Stands.rest_of(&stops, 599), [(0, 1), (1000, 500), (2000, 100)]);
    assert_eq!(Now::Unknown.rest_of(&stops, 1200), [(0, 300), (2000, 100), (1000, 500)]);
    assert_eq!(Now::Unknown.rest_of(&stops, 0), [(1000, 500), (2000, 100), (1000, 500)]);
}
