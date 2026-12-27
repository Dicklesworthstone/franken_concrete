//! Bills against tickets (plan §19.11, BD-041): the plan's worked example to the cent (KAT-CON-13), each clause at its
//! edges, and every form that a document of bills may not have. The whole answers are compared with another program's in
//! `crates/fconc-cli/tests/recon_run.rs`.

use fconc_core::conduct::LoadReading;
use fconc_core::ids::TicketId;
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::ReturnReason;
use fconc_core::time::ConcreteTime;
use fconc_wire::Json;
use fconc_wire::billing::Billing;
use fconc_wire::recon::{Item, Kind, Report, dollars, reconcile};
use fconc_wire::records::{
    LoadBook, LoadEvent, LoadRecord, RejectReason, ReturnDisposition, Stamped, VolumeUnit, World,
};

const MORNING: &str = include_str!("../../../fixtures/tickets/morning.json");
const BILLS: &str = include_str!("../../../fixtures/recon/morning.json");
/// The day of the invented morning begins here, and its clock is five hours behind UTC.
const MIDNIGHT: i64 = 1_781_326_800_000_000;
const SECOND: i64 = 1_000_000;
const ORDER: &str = "order:00000000000000010000000000000016";
const TICKET: &str = "ticket:0000000000000001000000000000001e";

/// One load of `yards` thousandths on Saturday, 13 June 2026, that arrives at 08:35:00 and is unloaded `stood` seconds
/// later. Only its times and volumes are changed from the morning's second load.
fn one(yards: u32, stood: i64) -> LoadBook {
    let mut book = LoadBook::decode_json(MORNING).unwrap();
    book.loads.retain(|record| record.load.to_string().ends_with("1f"));
    let arrived = MIDNIGHT + 515 * 60 * SECOND;
    for stamped in &mut book.loads[0].events {
        match &mut stamped.event {
            LoadEvent::Ticketed { volume, .. } => volume.thousandths = yards,
            LoadEvent::Discharged { volume } => {
                volume.thousandths = yards;
                stamped.reading.at = ConcreteTime(arrived + stood * SECOND);
            }
            LoadEvent::PourStarted => stamped.reading.at = ConcreteTime(arrived + 5 * 60 * SECOND),
            LoadEvent::Washed => stamped.reading.at = ConcreteTime(arrived + stood * SECOND + 1),
            _ => {}
        }
    }
    book
}

/// The place of the first event of this name.
fn place(events: &[Stamped], name: &str) -> usize {
    events.iter().position(|stamped| stamped.event.name() == name).unwrap()
}

/// What the scale weighed.
fn batched(events: &[Stamped]) -> i128 {
    match &events[place(events, "Batched")].event {
        LoadEvent::Batched { components, .. } => components.iter().map(|each| each.mass_ug).sum(),
        _ => 0,
    }
}

/// The book's one load once more: its id, its ticket's and its batch's end in this letter and 1, 2 and 3.
fn another(book: &LoadBook, letter: char) -> (LoadRecord, TicketId) {
    let mut text = book.to_json().encode();
    for (kind, old, new) in [("load", "1f", '1'), ("ticket", "1e", '2'), ("batch", "1d", '3')] {
        let id = |end: &str| format!("{kind}:000000000000000100000000000000{end}");
        assert!(text.contains(&id(old)), "{kind}");
        text = text.replace(&id(old), &id(&format!("{letter}{new}")));
    }
    let load = LoadBook::decode_json(&text).unwrap().loads.remove(0);
    let ticket = load.events.iter().find_map(|stamped| match &stamped.event {
        LoadEvent::Ticketed { ticket, .. } => Some(*ticket),
        _ => None,
    });
    (load, ticket.unwrap())
}

/// Bills another ticket like the first one.
fn line_for(billing: &mut Billing, ticket: TicketId) {
    let mut line = billing.lines[0].clone();
    line.ticket = ticket;
    billing.lines.push(line);
}

/// A contract with these clauses instead of null, then these invoice lines (charge and dollars) and credits (charge,
/// dollars and cause).
fn bills(clauses: &[(&str, &str)], lines: &[(&str, &str)], credits: &[(&str, &str, &str)]) -> Billing {
    let clause = |name: &str| {
        let found = clauses.iter().find(|(key, _)| *key == name);
        found.map_or(if name == "each_load" { "[]" } else { "null" }, |(_, value)| *value).to_owned()
    };
    let names = ["short_load", "waiting", "winter", "after_hours", "returned", "each_load"];
    let clauses: Vec<_> = names.iter().map(|name| format!("\"{name}\":{}", clause(name))).collect();
    let line = |(charge, usd): &(&str, &str)| {
        format!(
            "{{\"ticket_id\":\"{TICKET}\",\"charge\":\"{charge}\",\"quantity\":\"1\",\"usd_each\":\"{usd}\",\"usd\":\"{usd}\"}}"
        )
    };
    let credit = |(number, (charge, usd, cause)): (usize, &(&str, &str, &str))| {
        format!(
            "{{\"credit_id\":\"K-{number}\",\"ticket_id\":\"{TICKET}\",\"charge\":\"{charge}\",\"usd\":\"{usd}\",\
             \"cause\":{cause}}}"
        )
    };
    let text = format!(
        "{{\"schema\":\"fconc.recon.billing.v1\",\"world\":\"Sim\",\
         \"clock\":[{{\"at_us\":\"{MIDNIGHT}\",\"local\":\"2026-06-13T00:00\"}}],\
         \"contracts\":[{{\"contract_id\":\"C\",\"orders\":[\"{ORDER}\"],\"from\":\"2026-06-13\",\"until\":\"2026-06-14\",\
         \"prices\":[{{\"mix_code\":\"4000-AE\",\"from\":\"2026-06-13\",\"usd_per_yd3\":\"185\"}}],{}}}],\
         \"invoices\":[{{\"invoice_id\":\"I\",\"lines\":[{}]}}],\"credits\":[{}]}}",
        clauses.join(","),
        lines.iter().map(line).collect::<Vec<_>>().join(","),
        credits.iter().enumerate().map(credit).collect::<Vec<_>>().join(","),
    );
    Billing::decode_json(&text).unwrap()
}

/// The one item about `charge`, if there is one.
fn about<'a>(report: &'a Report, charge: &str) -> Option<&'a Item> {
    let mut found = report.items.iter().filter(|item| item.charge.as_deref() == Some(charge));
    let first = found.next();
    assert!(found.next().is_none(), "{charge}: {:?}", report.items);
    first
}

/// What `charge` was due under one clause for a load that was billed nothing but its concrete: least and most.
fn due(book: &LoadBook, clause: (&str, &str), charge: &str) -> (i128, i128) {
    let report = reconcile(book, &bills(&[clause], &[("concrete", "0")], &[])).unwrap();
    about(&report, charge).map_or((0, 0), |item| {
        assert_eq!((item.kind, item.cents), (Kind::ChargeMissing, item.due.map(|due| due.0)));
        item.due.unwrap()
    })
}

#[test]
fn the_plans_short_load_ticket_comes_to_913_dollars_with_30_conceded() {
    // KAT-CON-13: 4 yd3 at $185, 2 yd3 under 6 at $40, 45 minutes over 30 at $100 an hour, fuel and an environmental fee.
    let clauses = [
        ("short_load", r#"{"per":"load","below_yd3":"6","steps":[],"usd_per_missing_yd3":"40"}"#),
        ("waiting", r#"{"free_min":"30","free_min_per_yd3":"0","usd":"100","per":"hour"}"#),
        ("each_load", r#"[{"charge":"fuel","usd":"12"},{"charge":"environmental","usd":"6"}]"#),
    ];
    let lines =
        [("concrete", "740"), ("short_load", "80"), ("waiting", "75"), ("fuel", "12"), ("environmental", "6.00")];
    let book = one(4000, 75 * 60);
    let report = reconcile(&book, &bills(&clauses, &lines, &[("waiting", "30", "\"goodwill\"")])).unwrap();
    assert!(report.items.is_empty() && report.unsettled.is_empty(), "{report:?}");
    assert_eq!((dollars(report.billed), dollars(report.credited)), ("913.00".to_owned(), "30.00".to_owned()));
    assert_eq!((report.all.conceded, report.conceded[0].cause), (3000, "goodwill"));
    // Without an invoice, all of it is missing at once.
    let nothing = reconcile(&book, &bills(&clauses, &[], &[])).unwrap();
    assert_eq!(nothing.items.len(), 1);
    assert_eq!((nothing.items[0].kind, nothing.items[0].cents), (Kind::TicketNotBilled, Some(91_300)));
    // And each line that is left out or wrong is found for itself.
    for (place, (charge, usd)) in lines.iter().enumerate() {
        let mut without = lines.to_vec();
        without.remove(place);
        let report = reconcile(&book, &bills(&clauses, &without, &[])).unwrap();
        let cents = usd.trim_end_matches(".00").parse::<i128>().unwrap() * 100;
        assert_eq!(report.items.len(), 1);
        assert_eq!(
            about(&report, charge).map(|item| (item.kind, item.cents)),
            Some((Kind::ChargeMissing, Some(cents)))
        );
        let mut twice = lines.to_vec();
        twice.push((*charge, *usd));
        let report = reconcile(&book, &bills(&clauses, &twice, &[])).unwrap();
        assert_eq!(report.items.len(), 1);
        assert_eq!(about(&report, charge).map(|item| (item.kind, item.cents)), Some((Kind::BilledOver, Some(cents))));
    }
}

#[test]
fn a_started_minute_may_be_charged_or_not() {
    let by_minute = ("waiting", r#"{"free_min":"30","free_min_per_yd3":"5","usd":"2","per":"minute"}"#);
    // 4 yd3 have 30 minutes, 8 have 40.
    assert_eq!(due(&one(4000, 30 * 60), by_minute, "waiting"), (0, 0));
    assert_eq!(due(&one(8000, 40 * 60), by_minute, "waiting"), (0, 0));
    assert_eq!(due(&one(8000, 43 * 60), by_minute, "waiting"), (600, 600));
    let by_hour = ("waiting", r#"{"free_min":"30","free_min_per_yd3":"0","usd":"100","per":"hour"}"#);
    // 7 minutes and a half cost from $11.66 to $13.34.
    let report = |usd: &str| {
        let lines = [("concrete", "740"), ("waiting", usd)];
        reconcile(&one(4000, 37 * 60 + 30), &bills(&[by_hour], &lines, &[])).unwrap()
    };
    assert_eq!(due(&one(4000, 37 * 60 + 30), by_hour, "waiting"), (1166, 1334));
    for right in ["11.66", "12.50", "13.34"] {
        assert!(report(right).items.is_empty(), "{right}");
    }
    assert_eq!(
        about(&report("11.65"), "waiting").map(|item| (item.kind, item.cents)),
        Some((Kind::BilledShort, Some(1)))
    );
    assert_eq!(
        about(&report("13.35"), "waiting").map(|item| (item.kind, item.cents)),
        Some((Kind::BilledOver, Some(1)))
    );
    // One second over nothing free may count as a minute or as none, so its absence is no item.
    let none_free = ("waiting", r#"{"free_min":"74","free_min_per_yd3":"0","usd":"2","per":"minute"}"#);
    let silent = reconcile(&one(4000, 74 * 60 + 1), &bills(&[none_free], &[("concrete", "740")], &[])).unwrap();
    assert!(silent.items.is_empty(), "{silent:?}");
}

#[test]
fn small_loads_winter_and_odd_hours_begin_where_the_contract_says() {
    let steps = r#"{"per":"load","below_yd3":"6","steps":[{"up_to_yd3":"2.75","usd":"100"},{"up_to_yd3":"5.75","usd":"25"}],"usd_per_missing_yd3":null}"#;
    for (yards, cents) in [(2750, 10_000), (2751, 2500), (5750, 2500), (6000, 0)] {
        assert_eq!(due(&one(yards, 1200), ("short_load", steps), "short_load").0, cents, "{yards}");
    }
    // The steps end at 5.75, and the clause covers all below 6.
    let report = reconcile(&one(5800, 1200), &bills(&[("short_load", steps)], &[("concrete", "1073")], &[])).unwrap();
    assert!(report.items.is_empty());
    assert_eq!(report.unsettled.iter().map(|each| each.charge.as_deref()).collect::<Vec<_>>(), [Some("short_load")]);

    let winter = |from: &str, until: &str| {
        let clause = format!("{{\"from\":\"{from}\",\"until\":\"{until}\",\"usd_per_yd3\":\"5\"}}");
        due(&one(8000, 1200), ("winter", clause.as_str()), "winter").0
    };
    // The load was sent on 13 June.
    for (from, until, cents) in [
        ("06-13", "06-14", 4000),
        ("06-01", "06-13", 0),
        ("06-14", "06-30", 0),
        ("12-01", "06-14", 4000),
        ("12-01", "06-13", 0),
        ("06-13", "02-29", 4000),
    ] {
        assert_eq!(winter(from, until), cents, "{from} {until}");
    }

    let odd = |after: &str, before: &str, saturday: bool, sunday: bool, per: &str| {
        let clause = format!(
            "{{\"after\":{after},\"before\":{before},\"saturday\":{saturday},\"sunday\":{sunday},\"usd\":\"7.255\",\
             \"per\":\"{per}\"}}"
        );
        due(&one(8000, 1200), ("after_hours", clause.as_str()), "after_hours")
    };
    // It arrived at 08:35 on a Saturday.
    assert_eq!(odd("null", "null", true, false, "yd3"), (5804, 5804));
    assert_eq!(odd("null", "null", true, false, "load"), (725, 726));
    assert_eq!(odd("null", "null", false, true, "yd3"), (0, 0));
    assert_eq!(odd("\"08:35\"", "null", false, false, "yd3"), (5804, 5804));
    assert_eq!(odd("\"08:36\"", "\"08:35\"", false, false, "yd3"), (0, 0));
    assert_eq!(odd("null", "\"08:36\"", false, false, "yd3"), (5804, 5804));
}

#[test]
fn a_credit_is_weighed_against_what_was_due() {
    let judged = |billed: &str, credit: (&str, &str, &str)| {
        let report = reconcile(&one(8000, 1200), &bills(&[], &[("concrete", billed)], &[credit])).unwrap();
        let kinds: Vec<_> = report.items.iter().map(|item| (item.kind, item.cents.unwrap())).collect();
        (kinds, report.all.conceded)
    };
    // 8 yd3 at $185 are $1,480.
    let over = "\"over_billed\"";
    assert_eq!(judged("1500", ("concrete", "20", over)), (vec![], 0));
    assert_eq!(judged("1500", ("concrete", "15", over)), (vec![(Kind::BilledOver, 500)], 0));
    assert_eq!(judged("1500", ("concrete", "50", over)), (vec![(Kind::CreditTooLarge, 3000)], 0));
    assert_eq!(judged("1480", ("concrete", "20", over)), (vec![(Kind::CreditNotBorneOut, 2000)], 0));
    assert_eq!(judged("1480", ("concrete", "20", "\"goodwill\"")), (vec![], 2000));
    assert_eq!(judged("1480", ("concrete", "20", "null")), (vec![(Kind::CreditWithoutCause, 2000)], 0));
    assert_eq!(judged("1480", ("concrete", "20", "\"rejected\"")), (vec![(Kind::CreditNotBorneOut, 2000)], 0));
    // Its limit is 60 minutes from leaving at 08:10, and it was empty at 08:55.
    assert_eq!(judged("1480", ("concrete", "20", "\"late\"")), (vec![(Kind::CreditNotBorneOut, 2000)], 0));
    let late = bills(&[], &[("concrete", "1480")], &[("concrete", "20", "\"late\"")]);
    let report = reconcile(&one(8000, 36 * 60), &late).unwrap();
    assert_eq!((report.items.len(), report.all.conceded, report.conceded[0].cause), (0, 2000, "late"));
}

#[test]
fn a_second_truck_that_waits_behind_the_first_is_said_to_have_come_early() {
    let mut book = one(8000, 60 * 60);
    // The same story for another load, half an hour later from its arrival on.
    let (mut second, ticket) = another(&book, 'f');
    let from = place(&second.events, "Arrived");
    for stamped in &mut second.events[from..] {
        stamped.reading.at.0 += 30 * 60 * SECOND;
    }
    book.loads.push(second);
    let clause = ("waiting", r#"{"free_min":"40","free_min_per_yd3":"0","usd":"2","per":"minute"}"#);
    let mut billing = bills(&[clause], &[("concrete", "1480")], &[]);
    line_for(&mut billing, ticket);
    let report = reconcile(&book, &billing).unwrap();
    let why: Vec<_> = report.items.iter().map(|item| (item.cents, item.why.contains("too early"))).collect();
    assert_eq!(why, [(Some(4000), false), (Some(4000), true)], "{:?}", report.items);
}

#[test]
fn a_ticket_printed_after_the_arrival_still_shows_it() {
    let mut book = one(8000, 60 * 60);
    let events = &mut book.loads[0].events;
    let arrived = place(events, "Arrived");
    let mut copy = events[place(events, "Ticketed")].clone();
    copy.reading = events[arrived].reading;
    if let LoadEvent::Ticketed { rev, .. } = &mut copy.event {
        *rev = 2;
    }
    events.insert(arrived + 1, copy);
    let clauses = [
        ("waiting", r#"{"free_min":"40","free_min_per_yd3":"0","usd":"2","per":"minute"}"#),
        ("after_hours", r#"{"after":null,"before":null,"saturday":true,"sunday":false,"usd":"5","per":"yd3"}"#),
    ];
    let report = reconcile(&book, &bills(&clauses, &[("concrete", "1480")], &[])).unwrap();
    let seen = |charge: &str| {
        let item = about(&report, charge).unwrap();
        (item.cents, item.events.iter().map(|each| each.event).collect::<Vec<_>>())
    };
    assert_eq!(seen("waiting"), (Some(4000), vec!["Arrived", "Discharged"]));
    assert_eq!(seen("after_hours"), (Some(4000), vec!["Arrived"]));
    assert_eq!(report.tickets, 1);
}

#[test]
fn leftover_concrete_of_a_ticket_in_cubic_metres_stays_open() {
    let back = |unit: VolumeUnit| {
        let mut book = one(8000, 1200);
        let events = &mut book.loads[0].events;
        let ticketed = place(events, "Ticketed");
        if let LoadEvent::Ticketed { volume, .. } = &mut events[ticketed].event {
            volume.unit = unit;
        }
        let returned = LoadEvent::Returned {
            mass_ug: batched(events) / 4,
            reason: ReturnReason::Leftover,
            disposition: ReturnDisposition::AggregateReclaim,
        };
        let washed = place(events, "Washed");
        events[washed].event = returned;
        let clause = ("returned", r#"{"from_yd3":"0","usd":"50","per":"yd3"}"#);
        reconcile(&book, &bills(&[clause], &[("concrete", "1480")], &[])).unwrap()
    };
    // A quarter of 8 yd3.
    assert_eq!(about(&back(VolumeUnit::Yd3), "returned").map(|item| item.cents), Some(Some(10_000)));
    let open = back(VolumeUnit::M3);
    assert!(open.items.is_empty(), "{:?}", open.items);
    assert_eq!(open.unsettled.iter().map(|each| each.charge.as_deref()).collect::<Vec<_>>(), [Some("returned")]);
}

#[test]
fn a_load_that_went_to_two_places_under_one_number_is_not_judged() {
    let morning = LoadBook::decode_json(MORNING).unwrap();
    let other = morning.loads.iter().flat_map(|record| &record.events).find_map(|stamped| match &stamped.event {
        LoadEvent::Ordered { order, .. } if order.to_string() != ORDER => Some(*order),
        _ => None,
    });
    let order = other.unwrap();
    let mut book = one(8000, 1200);
    let events = &mut book.loads[0].events;
    let mut copy = events[place(events, "Ticketed")].event.clone();
    if let LoadEvent::Ticketed { rev, .. } = &mut copy {
        *rev = 2;
    }
    let (mass_ug, discharged) = (batched(events), events[place(events, "Discharged")].event.clone());
    let poured = place(events, "PourStarted");
    events.truncate(poured);
    // The site refuses the load, and another order takes it. It keeps its ticket's number.
    let (reason, disposition) = (ReturnReason::SiteRejected, ReturnDisposition::Reassign { order });
    for (minute, event) in [
        (0, LoadEvent::Rejected { reason: RejectReason::PastTerm }),
        (1, LoadEvent::Returned { mass_ug, reason, disposition }),
        (2, LoadEvent::Ordered { order, rev: 1, customer: None, project: None }),
        (3, copy),
        (4, LoadEvent::Departed),
        (14, LoadEvent::Arrived),
        (15, LoadEvent::PourStarted),
        (25, discharged),
    ] {
        let at = ConcreteTime(MIDNIGHT + (525 + minute) * 60 * SECOND);
        events.push(Stamped { reading: LoadReading { at, revolutions: None }, event });
    }
    // The first order was charged and got everything back, which is right.
    let billing = bills(&[], &[("concrete", "1480")], &[("concrete", "1480", "\"rejected\"")]);
    let report = reconcile(&book, &billing).unwrap();
    assert!(report.items.is_empty(), "{:?}", report.items);
    assert_eq!((report.tickets, report.all.delivered), (1, 0));
    let open: Vec<_> = report.unsettled.iter().map(|each| (each.charge.as_deref(), each.billed)).collect();
    assert_eq!(open, [(None, 0), (None, 148_000), (Some("concrete"), 148_000)]);
}

#[test]
fn a_divided_load_is_billed_by_its_parts() {
    // 8 yd3 leave the plant on one ticket, and then half of them goes into another truck.
    let mut book = one(8000, 1200);
    let events = &mut book.loads[0].events;
    let (mass_ug, left) = (batched(events), place(events, "Departed"));
    let reading = events[left].reading;
    events.truncate(left + 1);
    let part = |letter: char| {
        let (mut part, ticket) = another(&one(4000, 1200), letter);
        let batch = place(&part.events, "Batched");
        part.events.remove(batch);
        let from = place(&part.events, "Departed");
        for stamped in &mut part.events[..=from] {
            stamped.reading = reading;
        }
        (part, ticket)
    };
    let ((first, first_ticket), (second, second_ticket)) = (part('e'), part('f'));
    let half = mass_ug / 2;
    let children = vec![(first.load, half), (second.load, mass_ug - half)];
    book.loads[0].events.push(Stamped { reading, event: LoadEvent::Split { children } });
    book.loads.push(first);
    book.loads.push(second);
    let mut billing = bills(&[], &[("concrete", "740")], &[]);
    line_for(&mut billing, first_ticket);
    line_for(&mut billing, second_ticket);
    let kinds = |billing: &Billing| {
        let report = reconcile(&book, billing).unwrap();
        assert!(report.unsettled.is_empty(), "{:?}", report.unsettled);
        assert_eq!((report.tickets, report.all.delivered, report.all.yards), (3, 2, 8000));
        report.items.iter().map(|item| (item.kind, item.cents)).collect::<Vec<_>>()
    };
    // Nothing is due on the first ticket, under which nothing was unloaded.
    assert_eq!(kinds(&billing), [(Kind::NotDue, Some(74_000))]);
    billing.lines.remove(0);
    assert!(kinds(&billing).is_empty());
}

#[test]
fn the_size_of_an_order_counts_all_its_loads() {
    let clause = ("short_load", r#"{"per":"order","below_yd3":"6","steps":[],"usd_per_missing_yd3":"40"}"#);
    // The contract covers the first of two days. 8 yd3 are no small order; 5 are, but under which contract?
    for (yards, usd, open) in [(4000, "740", vec![None]), (2500, "462.50", vec![Some("short_load"), None])] {
        // The mix codes of the morning hold for a day longer.
        let text = one(yards, 1200).to_json().encode().replace("1781413200000000", "1781499600000000");
        let mut book = LoadBook::decode_json(&text).unwrap();
        let (mut second, _) = another(&book, 'f');
        for stamped in &mut second.events {
            stamped.reading.at.0 += 86_400 * SECOND;
        }
        book.loads.push(second);
        let report = reconcile(&book, &bills(&[clause], &[("concrete", usd)], &[])).unwrap();
        assert!(report.items.is_empty(), "{:?}", report.items);
        assert_eq!(report.unsettled.iter().map(|each| each.charge.as_deref()).collect::<Vec<_>>(), open);
    }
}

#[test]
fn an_order_under_two_contracts_or_from_another_world_is_not_compared() {
    let mut billing = bills(&[], &[], &[]);
    billing.contracts.push(billing.contracts[0].clone());
    assert_eq!(reconcile(&one(8000, 1200), &billing).unwrap_err().exit, 8);
    billing.contracts.truncate(1);
    billing.world = World::Real;
    assert_eq!(reconcile(&one(8000, 1200), &billing).unwrap_err().exit, 8);
    // A day later the contract is over, and nothing says what the load costs.
    let mut billing = bills(&[], &[("concrete", "1480")], &[]);
    billing.contracts[0].until -= 1;
    billing.contracts[0].from -= 1;
    let report = reconcile(&one(8000, 1200), &billing).unwrap();
    assert!(report.items.is_empty());
    assert_eq!(report.unsettled.iter().map(|each| each.billed).collect::<Vec<_>>(), [148_000]);
}

#[test]
fn a_document_of_another_form_is_refused() {
    assert!(Billing::decode_json(BILLS).is_ok());
    let exact = Some(RefusalCode::NonCanonicalExactInteger);
    for (old, new, exit, code) in [
        ("\"schema\": \"fconc.recon.billing.v1\"", "\"schema\": \"fconc.recon.billing.v2\"", 8, None),
        ("\"world\": \"Sim\"", "\"world\": \"Toy\"", 8, None),
        ("\"world\": \"Sim\"", "\"world\": \"Sim\", \"more\": null", 8, None),
        ("\"world\": \"Sim\"", "\"world\": \"Sim\", \"world\": \"Sim\"", 3, exact),
        ("\"credit_id\": \"K-2\"", "\"credit_id\": \"K-1\"", 8, None),
        ("\"invoice_id\": \"I-2\"", "\"invoice_id\": \"I-1\"", 8, None),
        ("\"contract_id\": \"C-14\"", "\"contract_id\": \"C-13\"", 8, None),
        ("\"until\": \"2026-12-01\"", "\"until\": \"2026-04-01\"", 8, None),
        ("\"until\": \"2026-12-01\"", "\"until\": \"2026-11-31\"", 8, None),
        ("\"until\": \"2026-12-01\"", "\"until\": \"1 December\"", 8, None),
        ("\"local\": \"2026-06-13T00:00\"", "\"local\": \"2026-06-13T24:00\"", 8, None),
        ("\"usd\": \"1062.00\"", "\"usd\": 1062", 3, exact),
        ("\"usd\": \"1062.00\"", "\"usd\": \"1062.005\"", 8, None),
        ("\"usd\": \"1062.00\"", "\"usd\": \"-1062.00\"", 8, None),
        ("\"usd\": \"1062.00\"", "\"usd\": \"1000000000\"", 8, None),
        ("\"usd\": \"1062.00\"", "\"usd\": \"1,062.00\"", 3, exact),
        ("\"cause\": \"late\"", "\"cause\": \"tardy\"", 8, None),
        ("\"returned\": null", "\"returned\": {}", 8, None),
        ("\"from\": \"2026-06-01\"", "\"from\": \"2026-01-01\"", 8, None),
    ] {
        assert!(BILLS.contains(old), "{old}");
        let error = Billing::decode_json(&BILLS.replacen(old, new, 1)).unwrap_err();
        assert_eq!((error.exit, error.refusal), (exit, code), "{new}: {}", error.detail);
    }
    let compact = |old: &str, new: &str| {
        let text = Json::parse(BILLS).unwrap().encode();
        assert!(text.contains(old), "{old}");
        Billing::decode_json(&text.replacen(old, new, 1)).unwrap_err()
    };
    let missing = "\"usd_per_missing_yd3\":null";
    for (old, new) in [
        ("\"each_load\":[{\"charge\":\"haul\"", "\"each_load\":[{\"charge\":\"waiting\""),
        (missing, "\"usd_per_missing_yd3\":\"40\""),
        ("\"up_to_yd3\":\"3.75\"", "\"up_to_yd3\":\"2.75\""),
        ("\"after\":\"15:30\"", "\"after\":\"25:30\""),
        ("\"from\":\"12-01\"", "\"from\":\"12-32\""),
        ("\"saturday\":true", "\"saturday\":\"true\""),
    ] {
        assert_eq!(compact(old, new).exit, 8, "{new}");
    }
    let clock = "\"clock\":[{\"at_us\":\"1781326800000000\",\"local\":\"2026-06-13T00:00\"}]";
    assert_eq!(compact(clock, "\"clock\":[]").exit, 8);
    // The first load was printed before this clock began.
    let text = BILLS.replacen("1781326800000000", "1781370000000000", 1);
    let late = Billing::decode_json(&text).unwrap();
    assert_eq!(reconcile(&LoadBook::decode_json(MORNING).unwrap(), &late).unwrap_err().exit, 8);
}
