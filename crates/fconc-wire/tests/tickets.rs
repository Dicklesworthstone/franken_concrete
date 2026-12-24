//! FMT-LOADEV-1 and FMT-TICKET-1 (plan §9.5, BD-007): an invented morning whose tickets were worked out by hand, every
//! refusal, and random stories against a model of their own.

use fconc_core::blake3::ContentHash;
use fconc_core::conduct::DischargeTerm;
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{Batch, Id, IdKind, IdMint, Load, LoadId, Lot, Order, Ticket};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::ReturnReason;
use fconc_core::time::ConcreteTime;
use fconc_core::units::MoistureState;
use fconc_wire::decode::WireDecodeError;
use fconc_wire::records::{
    FreshProperty, LoadBook, LoadEvent, LoadRecord, RejectReason, ReturnDisposition, Stamped, StatedTerm, Weighed,
};
use fconc_wire::tickets::{Checked, DeliveryTicket, Projection, past_limit, project};

const MORNING: &str = include_str!("../../../fixtures/tickets/morning.json");
/// The versions of the morning's two designs, by the Python BLAKE3 of `crates/fconc-ledger/reference/certificate.py`.
const FIRST: &str = "4c33ef6a70ab72b45b272c0216044229f3fb401a83366a2fd310814dd3228db9";
const SECOND: &str = "adce0b07afb8fab89964b825b122be613671c4f537a13a99ffc3383c5669ce2c";
const MINUTE: i64 = 60_000_000;

/// The document without the spaces of its file.
fn text() -> String {
    Json::parse(MORNING).unwrap().encode()
}

fn morning() -> LoadBook {
    LoadBook::decode_json(MORNING).unwrap()
}

/// The last two digits of an id tell the morning's things apart.
fn short<K: IdKind>(id: Id<K>) -> String {
    let id = id.to_string();
    id[id.len() - 2..].to_owned()
}

/// Minutes left, or the refusal.
fn left(checked: &Option<Checked>) -> Option<Result<i64, RefusalCode>> {
    checked.as_ref().map(|checked| match checked {
        Ok(check) => Ok(check.remaining_time.unwrap().0 / MINUTE),
        Err(error) => Err(error.code),
    })
}

fn said(error: &WireDecodeError) -> (i32, Option<RefusalCode>) {
    (i32::from(error.exit), error.refusal)
}

#[test]
fn the_morning_gives_the_tickets_worked_out_by_hand() {
    let all = project(&morning()).unwrap();
    let rows: Vec<_> = all
        .tickets
        .iter()
        .map(|each| {
            let t = &each.ticket;
            let line: Vec<_> = t.genealogy.iter().map(|load| short(*load)).collect();
            (line.join(">"), t.rev, t.volume.thousandths, t.mass_ug, left(&each.at_start), left(&each.at_end))
        })
        .collect();
    let late = Some(Err(RefusalCode::DischargeTermUnmet));
    let row = |line: &str, rev, volume, mass, start, end| (line.to_owned(), rev, volume, mass, start, end);
    assert_eq!(
        rows,
        [
            // Batched at 7:10, discharged from 7:52 to 8:09, with 90 minutes.
            row("1c", 1, 8000, 13_925_887_222_479, Some(Ok(48)), Some(Ok(31))),
            // 60 minutes from leaving at 8:10, discharged from 8:45 to 9:05.
            row("1f", 1, 9000, 15_613_898_795_579, Some(Ok(25)), Some(Ok(5))),
            // Batched at 8:24, refused at one site, and discharged at another from 9:40 to 9:58, 94 minutes later.
            row("23", 1, 8000, 13_854_524_442_090, None, None),
            row("23", 2, 8000, 13_854_524_442_090, Some(Ok(14)), late),
            // Two parts of a batch of 9:32, one of them discharged from 10:10 to 10:25.
            row("27>25", 1, 6000, 10_397_017_508_952, Some(Ok(52)), Some(Ok(37))),
            row("27>26", 1, 4000, 6_931_345_005_968, None, None),
        ]
    );
    assert_eq!(all.without.iter().map(|load| short(*load)).collect::<Vec<_>>(), ["27", "2b"]);

    let ticket = |at: usize| &all.tickets[at].ticket;
    let versions: Vec<_> = all.tickets.iter().map(|each| each.ticket.mix.digest().to_hex()).collect();
    assert_eq!(versions, [FIRST, SECOND, SECOND, SECOND, SECOND, SECOND]);
    assert!(all.tickets.iter().all(|each| each.ticket.code.as_deref() == Some("4000-AE")));

    let water = &ticket(0).water;
    assert_eq!((water.len(), water[0].mass_ug, water[0].initials.as_deref()), (1, 30_299_970_316, Some("R.K.")));
    let tests: Vec<_> = ticket(0).tests.iter().map(|test| (test.property, test.value)).collect();
    assert_eq!(tests, [(FreshProperty::Slump, 70_000), (FreshProperty::Slump, 100_000)]);
    assert_eq!((ticket(0).revolutions, ticket(0).e_ticket_ref.as_deref()), (Some(260), Some("E-1001")));

    // 250 turns from leaving: 85 then, 220 and 280 at the start and the end of the discharge.
    let turns = |checked: &Option<Checked>| checked.as_ref().unwrap().as_ref().unwrap().remaining_revolutions;
    assert_eq!((turns(&all.tickets[1].at_start), turns(&all.tickets[1].at_end)), (Some(115), Some(55)));
    assert_eq!(ticket(1).admixtures[0].mass_ug, 680_388_555);

    // The refused load: its new ticket names the old one, and its age and tests stay.
    let (before, after) = (ticket(2), ticket(3));
    assert_eq!((before.supersedes, after.supersedes), (None, Some(before.digest())));
    assert_eq!((before.first_contact, before.batch), (after.first_contact, after.batch));
    assert_ne!((before.order, before.ticket), (after.order, after.ticket));
    assert_eq!(before.tests, after.tests);
    let reason = RejectReason::FreshPropertyOutOfSpec { property: FreshProperty::Slump, sample: None };
    assert_eq!((before.rejected.as_ref(), after.rejected.as_ref()), (Some(&reason), None));
    let back = before.returned.as_ref().unwrap();
    assert_eq!((back.mass_ug, back.reason), (before.mass_ug, ReturnReason::SiteRejected));
    assert_eq!(back.disposition, ReturnDisposition::Reassign { order: after.order });
    let rest = after.returned.as_ref().unwrap();
    assert_eq!((rest.mass_ug, rest.reason), (865_907_777_630, ReturnReason::Leftover));
    assert_eq!((after.volume.thousandths, after.received.unwrap().thousandths), (8000, 7500));

    // What the design gives for the stated volume, worked out in Python from the fixture. The parts were weighed as designed.
    let designed: Vec<_> = all.tickets.iter().map(|each| each.design_ug).collect();
    let eight = 13_862_690_011_936;
    let parts = [ticket(4).mass_ug, ticket(5).mass_ug];
    assert_eq!(designed, [13_917_121_096_336, 15_595_526_263_428, eight, eight, parts[0], parts[1]]);

    // Two parts of one batch.
    assert_eq!((ticket(4).batch, ticket(4).first_contact), (ticket(5).batch, ticket(5).first_contact));
    assert_eq!(ticket(4).mass_ug + ticket(5).mass_ug, 17_328_362_514_920);
}

#[test]
fn both_formats_come_back_as_they_were() {
    let book = morning();
    assert_eq!(book.to_json().encode(), text(), "the fixture is written in the canonical form");
    for each in project(&book).unwrap().tickets {
        let text = each.ticket.to_json().encode();
        assert_eq!(DeliveryTicket::decode_json(&text).unwrap(), each.ticket);
    }
}

/// Decodes `text` with the first `old` replaced.
fn refused<T: std::fmt::Debug>(
    text: &str,
    old: &str,
    new: &str,
    decode: impl Fn(&str) -> Result<T, WireDecodeError>,
) -> WireDecodeError {
    assert!(text.contains(old), "{old:?} is not there");
    decode(&text.replacen(old, new, 1)).expect_err(new)
}

#[test]
fn a_ticket_without_its_mix_version_or_its_term_is_refused() {
    let text = text();
    let refused = |old: &str, new: &str| refused(&text, old, new, LoadBook::decode_json);
    let version = format!("\"mix_version_id\":\"{FIRST}\",\"mix_code\":\"4000-AE\"");
    let null = |code: &str| format!("\"mix_version_id\":null,\"mix_code\":{code}");

    let error = refused(&version, &null("\"4000-AE\""));
    assert_eq!(said(&error), (3, Some(RefusalCode::MixVersionMissing)));
    assert!(error.detail.contains(FIRST), "it says what the code meant that day: {}", error.detail);
    let second = version.replace(FIRST, SECOND);
    assert!(refused(&second, &null("\"4000-AE\"")).detail.contains(SECOND), "and an hour later something else");
    let error = refused(&version, &null("\"5000\""));
    assert!(error.detail.contains("meant no design"), "{}", error.detail);
    assert_eq!(said(&refused(&version, &null("null"))), (3, Some(RefusalCode::MixVersionMissing)));

    let unmet = (3, Some(RefusalCode::DischargeTermUnmet));
    let start = text.find("\"discharge_limit\":").unwrap();
    let term = &text[start..=start + text[start..].find('}').unwrap()];
    assert_eq!(said(&refused(term, "\"discharge_limit\":null")), unmet);
    assert_eq!(said(&refused("\"edition\":\"C94-21\"", "\"edition\":\"C94\"")), unmet);
    assert_eq!(said(&refused("\"limit_min\":\"90\"", "\"limit_min\":null")), unmet);
}

#[test]
fn a_code_never_means_two_designs_at_once() {
    let mut book = morning();
    assert_eq!(book.mixes[0].valid.end(), book.mixes[1].valid.start());
    let (until, later) = (book.mixes[0].valid.end().0, book.mixes[0].valid.end().0 + 1);
    let overlap = |text: &str| {
        refused(text, &format!("\"until_us\":\"{until}\""), &format!("\"until_us\":\"{later}\""), LoadBook::decode_json)
    };
    assert_eq!(said(&overlap(&text())), (3, Some(RefusalCode::AliasOverwrite)));
    // In any order of the list. Two codes may have meanings at the same time.
    book.mixes.reverse();
    assert_eq!(said(&overlap(&book.to_json().encode())), (3, Some(RefusalCode::AliasOverwrite)));
    book.mixes[0].code = "5000".to_owned();
    let overlapping =
        book.to_json().encode().replacen(&format!("\"until_us\":\"{until}\""), &format!("\"until_us\":\"{later}\""), 1);
    assert!(LoadBook::decode_json(&overlapping).is_ok());
    let backwards = text().replacen(&format!("\"until_us\":\"{until}\""), "\"until_us\":\"9\"", 1);
    assert_eq!(said(&LoadBook::decode_json(&backwards).unwrap_err()).0, 8, "a code's time runs forwards");
}

#[test]
fn the_design_decides_the_version_and_the_order_of_its_lists_does_not() {
    let design = morning().mixes[0].design.clone();
    assert_eq!(design.version().digest().to_hex(), FIRST);
    let mut turned = design.clone();
    turned.constituents.reverse();
    turned.specifications.reverse();
    assert_eq!(turned.version(), design.version());
    let mut others = vec![design.clone(); 7];
    others[0].constituents[0].mass_ug += 1;
    others[1].constituents[0].class.push('T');
    others[2].constituents[1].source = Some("another pit".to_owned());
    others[3].admixtures.clear();
    others[4].specified_psi = None;
    others[5].at_days = Some(56);
    others[6].specifications.pop();
    let versions: std::collections::BTreeSet<_> = others.iter().map(|other| other.version()).collect();
    assert_eq!(versions.len(), 7);
    assert!(!versions.contains(&design.version()));
}

#[test]
fn another_form_is_refused() {
    let text = text();
    let form = (8, None);
    let number = (3, Some(RefusalCode::NonCanonicalExactInteger));
    let long = format!("\"revolutions\":\"{}\"", "9".repeat(60));
    for (old, new, expected) in [
        ("\"schema\":\"FMT-LOADEV-1\"", "\"schema\":\"FMT-LOADEV-2\"", form),
        ("\"world\":\"Sim\"", "\"world\":\"Dream\"", form),
        ("\"world\":\"Sim\"", "\"world\":\"Sim\",\"more\":null", form),
        ("\"world\":\"Sim\",", "", form),
        ("\"world\":\"Sim\"", "\"world\":\"Sim\",\"world\":\"Sim\"", number),
        ("\"rev\":\"1\"", "\"rev\":1", number),
        ("\"rev\":\"1\"", "\"rev\":\"01\"", number),
        ("\"revolutions\":\"0\"", long.as_str(), (3, Some(RefusalCode::QuantityOverflow))),
        ("\"event\":\"Departed\"", "\"event\":\"Flew\"", form),
        ("\"event\":\"Departed\"", "\"event\":\"Departed\",\"mass_ug\":\"1\"", form),
        ("\"unit\":\"um\"", "\"unit\":\"in\"", form),
        ("\"thousandths\":\"8000\"", "\"thousandths\":\"0\"", form),
        ("\"unit\":\"yd3\"", "\"unit\":\"ft3\"", form),
        ("\"mass_ug\":\"30299970316\"", "\"mass_ug\":\"0\"", form),
        ("\"mass_ug\":\"30299970316\"", "\"mass_ug\":\"-1\"", form),
        ("\"initials\":\"R.K.\"", "\"initials\":\" \"", form),
        (",\"initials\":\"R.K.\"", "", form),
        ("\"source\":\"Purchaser\"", "\"source\":\"Specification\"", form),
        ("\"clock\":\"FirstContact\"", "\"clock\":\"Noon\"", form),
        (
            "\"disposition\":{\"code\":\"AggregateReclaim\"}",
            "\"disposition\":{\"code\":\"AggregateReclaim\",\"permit\":null}",
            form,
        ),
        ("\"reason\":{\"code\":\"FreshPropertyOutOfSpec\"", "\"reason\":{\"code\":\"PastTerm\"", form),
        (
            "\"load_id\":\"load:0000000000000001000000000000001c\"",
            "\"load_id\":\"load:0000000000000001000000000000001C\"",
            form,
        ),
        ("\"load_id\":\"load:", "\"load_id\":\"lot:", form),
        ("\"load_id\":\"load:0000000000000001000000000000001c\"", "\"load_id\":\"load:1000000000000001c\"", form),
        ("\"load_id\":\"load:00000000000000010000", "\"load_id\":\"load:00000000000000000000", form),
        ("\"name\":\"stone\"", "\"name\":\"sand\"", form),
    ] {
        // The strict parser gives a duplicate key its own refusal, and every reader after it a form or a number.
        let error = refused(&text, old, new, LoadBook::decode_json);
        assert_eq!(said(&error), expected, "{new}: {}", error.detail);
    }

    let ticket = project(&morning()).unwrap().tickets.remove(0).ticket.to_json().encode();
    for (old, new, expected) in [
        ("\"schema\":\"FMT-TICKET-1\"", "\"schema\":\"FMT-LOADEV-1\"", form),
        ("\"rev\":\"1\"", "\"rev\":\"1\",\"extra\":null", form),
        ("\"rev\":\"1\"", "\"rev\":\"2\"", form),
        ("\"mass_ug\":\"13925887222479\"", "\"mass_ug\":\"0\"", form),
        ("\"load_genealogy\":[\"load:0000000000000001000000000000001c\"]", "\"load_genealogy\":[]", form),
        ("\"arrive_site_us\":\"17", "\"arrive_site_us\":\"16", form),
        ("\"issued_us\":\"17", "\"issued_us\":\"16", form),
        ("\"e_ticket_ref\":\"E-1001\",", "", form),
        ("\"rev\":\"1\"", "\"rev\":1", number),
    ] {
        let error = refused(&ticket, old, new, DeliveryTicket::decode_json);
        assert_eq!(said(&error), expected, "{new}: {}", error.detail);
    }
    let version = format!("\"mix_version_id\":\"{FIRST}\"");
    let error = refused(&ticket, &version, "\"mix_version_id\":null", DeliveryTicket::decode_json);
    assert_eq!(said(&error), (3, Some(RefusalCode::MixVersionMissing)));
    let start = ticket.find("\"discharge_limit\":").unwrap();
    let term = &ticket[start..=start + ticket[start..].find('}').unwrap()];
    let error = refused(&ticket, term, "\"discharge_limit\":null", DeliveryTicket::decode_json);
    assert_eq!(said(&error), (3, Some(RefusalCode::DischargeTermUnmet)));
}

/// What `project` says to the morning after a change.
fn changed(change: impl FnOnce(&mut LoadBook)) -> WireDecodeError {
    let mut book = morning();
    change(&mut book);
    assert_ne!(book, morning(), "the change changes something");
    project(&book).unwrap_err()
}

fn event<'a>(book: &'a mut LoadBook, load: usize, name: &str) -> &'a mut LoadEvent {
    let found = book.loads[load].events.iter_mut().find(|stamped| stamped.event.name() == name);
    &mut found.unwrap_or_else(|| panic!("load {load} has no {name}")).event
}

fn weighed(book: &mut LoadBook, load: usize) -> &mut Vec<Weighed> {
    match event(book, load, "Batched") {
        LoadEvent::Batched { components, .. } => components,
        _ => unreachable!(),
    }
}

#[test]
fn a_ticket_whose_mix_is_not_what_was_batched_is_refused() {
    let missing = (3, Some(RefusalCode::MixVersionMissing));
    // The design isn't in the book.
    assert_eq!(said(&changed(|book| drop(book.mixes.remove(1)))), missing);
    // The code meant the other design at that time.
    let error = changed(|book| {
        let old = book.mixes[0].design.version();
        let LoadEvent::Ticketed { mix, .. } = event(book, 1, "Ticketed") else { unreachable!() };
        *mix = old;
    });
    assert_eq!(said(&error), missing);
    assert!(error.detail.contains(FIRST) && error.detail.contains(SECOND), "{}", error.detail);
    // The code meant nothing.
    let error = changed(|book| {
        let LoadEvent::Ticketed { code, .. } = event(book, 1, "Ticketed") else { unreachable!() };
        *code = Some("4000".to_owned());
    });
    assert_eq!(said(&error), missing);
    // The batch lacks a material of the design, or has one more.
    assert_eq!(said(&changed(|book| weighed(book, 0).retain(|each| each.name != "stone"))), missing);
    assert_eq!(said(&changed(|book| weighed(book, 0)[0].name = "slag cement".to_owned())), missing);
}

#[test]
fn an_id_that_stands_for_two_things_is_refused() {
    let reused = (3, Some(RefusalCode::IdReuse));
    assert_eq!(said(&changed(|book| book.loads[1].load = book.loads[0].load)), reused);
    let ticket = |book: &mut LoadBook, load| match event(book, load, "Ticketed") {
        LoadEvent::Ticketed { ticket, .. } => *ticket,
        _ => unreachable!(),
    };
    let batch = |book: &mut LoadBook, load| match event(book, load, "Batched") {
        LoadEvent::Batched { batch, .. } => *batch,
        _ => unreachable!(),
    };
    let error = changed(|book| {
        let first = ticket(book, 0);
        let LoadEvent::Ticketed { ticket, .. } = event(book, 1, "Ticketed") else { unreachable!() };
        *ticket = first;
    });
    assert_eq!(said(&error), reused);
    let error = changed(|book| {
        let first = batch(book, 0);
        let LoadEvent::Batched { batch, .. } = event(book, 1, "Batched") else { unreachable!() };
        *batch = first;
    });
    assert_eq!(said(&error), reused);
    // One part of two loads.
    let error = changed(|book| {
        let split = book.loads[3].events.pop().unwrap();
        book.loads[3].events.push(split.clone());
        let at = book.loads[6].events.len() - 2;
        book.loads[6].events[at] = split;
    });
    assert_eq!(said(&error), reused);
}

#[test]
fn a_story_that_cannot_be_true_is_refused() {
    let form = (8, None);
    // Any two events in the other order, where their times differ.
    let book = morning();
    let mut swaps = 0;
    for (load, record) in book.loads.iter().enumerate() {
        for at in 1..record.events.len() {
            if record.events[at - 1].reading.at < record.events[at].reading.at {
                assert_eq!(said(&changed(|book| book.loads[load].events.swap(at - 1, at))), form, "load {load}, {at}");
                swaps += 1;
            }
        }
    }
    assert!(swaps > 40, "{swaps}");

    let returned = |book: &mut LoadBook, load, more: i128| {
        let LoadEvent::Returned { mass_ug, .. } = event(book, load, "Returned") else { unreachable!() };
        *mass_ug += more;
    };
    assert!(changed(|book| returned(book, 2, 1)).detail.contains("came back"));
    for more in [-1, 1] {
        let error = changed(|book| {
            let LoadEvent::Split { children } = event(book, 3, "Split") else { unreachable!() };
            children[0].1 += more;
        });
        assert_eq!(said(&error), form);
        assert!(error.detail.contains("make up a load"), "{}", error.detail);
    }
    // Every part has a record, more than one is needed, and nothing is a part of itself.
    assert_eq!(said(&changed(|book| drop(book.loads.remove(5)))), form);
    let error = changed(|book| {
        let LoadEvent::Split { children } = event(book, 3, "Split") else { unreachable!() };
        children[0].1 += children[1].1;
        children.pop();
    });
    assert_eq!(said(&error), form);
    let error = changed(|book| {
        let own = book.loads[3].load;
        let LoadEvent::Split { children } = event(book, 3, "Split") else { unreachable!() };
        children[0].0 = own;
    });
    assert!(error.detail.contains("split from itself"), "{}", error.detail);

    // Concrete goes to another order only when its return says so.
    let error = changed(|book| {
        let LoadEvent::Returned { disposition, .. } = event(book, 2, "Returned") else { unreachable!() };
        *disposition = ReturnDisposition::Quarantined;
    });
    assert_eq!(said(&error), form);
    let error = changed(|book| {
        let LoadEvent::Ordered { rev, .. } = event(book, 0, "Ordered") else { unreachable!() };
        *rev = 2;
        let again = event(book, 0, "Ordered").clone();
        let reading = book.loads[0].events[1].reading;
        book.loads[0].events.insert(2, Stamped { reading, event: again });
    });
    assert!(error.detail.contains("higher revision"), "{}", error.detail);

    let drum = changed(|book| book.loads[0].events[5].reading.revolutions = Some(1));
    assert!(drum.detail.contains("drum turns"), "{}", drum.detail);
    let contact = changed(|book| {
        let LoadEvent::Batched { first_contact, .. } = event(book, 0, "Batched") else { unreachable!() };
        first_contact.0 += 10 * MINUTE;
    });
    assert_eq!(said(&contact), form);
    let revision = changed(|book| {
        let LoadEvent::Ticketed { rev, .. } = event(book, 0, "Ticketed") else { unreachable!() };
        *rev = 2;
    });
    assert_eq!(said(&revision), form);
    let much = changed(|book| {
        weighed(book, 0)[0].mass_ug = i128::MAX;
    });
    assert_eq!(said(&much), (3, Some(RefusalCode::QuantityOverflow)));
}

#[test]
fn a_volume_in_cubic_metres_has_the_same_design() {
    let mut book = morning();
    let LoadEvent::Ticketed { volume, .. } = event(&mut book, 0, "Ticketed") else { unreachable!() };
    volume.unit = fconc_wire::records::VolumeUnit::M3;
    // 1,739,640,137,042 ug in a cubic yard, 8 cubic metres, and 0.764554857984 cubic metres in a cubic yard.
    assert_eq!(project(&book).unwrap().tickets[0].design_ug, 18_202_907_157_026);
}

/// A load that a site refused, or that was already ticketed, can't get a clean ticket for somebody else by a split.
#[test]
fn a_split_does_not_hide_whom_the_load_was_for() {
    // The refused load, divided instead of returned.
    let error = changed(|book| {
        let at = book.loads[2].events.iter().position(|stamped| stamped.event.name() == "Returned").unwrap();
        book.loads[2].events.truncate(at + 1);
        let mass = weighed(book, 2).iter().map(|each| each.mass_ug).sum::<i128>();
        let children = vec![(book.loads[4].load, mass - 1), (book.loads[5].load, 1)];
        book.loads[2].events[at].event = LoadEvent::Split { children };
        book.loads.remove(3);
    });
    assert!(error.detail.contains("Split can't follow at the stage Rejected"), "{}", error.detail);

    // The batch of 9:32 with a ticket before its split: its parts stay with that order.
    let ticketed = |other: bool| {
        let mut book = morning();
        let mut ticket = book.loads[4].events[2].clone();
        let LoadEvent::Ticketed { ticket: id, .. } = &mut ticket.event else { unreachable!() };
        *id = IdMint::new(9).unwrap().mint::<Ticket>().unwrap();
        let split = book.loads[3].events.pop().unwrap();
        ticket.reading = split.reading;
        book.loads[3].events.extend([ticket, split]);
        if other {
            let new = IdMint::new(8).unwrap().mint::<Order>().unwrap();
            let LoadEvent::Ordered { order, .. } = event(&mut book, 4, "Ordered") else { unreachable!() };
            *order = new;
        }
        project(&book)
    };
    assert_eq!(ticketed(false).unwrap().tickets.len(), 7);
    let error = ticketed(true).unwrap_err();
    assert_eq!(said(&error).0, 8);
    assert!(error.detail.contains("goes to another order"), "{}", error.detail);
}

/// The batch of 9:32 with a ticket for its order, divided, and one part divided again before it has a ticket.
#[test]
fn a_part_of_a_part_stays_with_the_order_too() {
    let twice = |other: bool| {
        let mut mint = IdMint::new(9).unwrap();
        let mut book = morning();
        let split = book.loads[3].events.pop().unwrap();
        let mut ticket = book.loads[4].events[2].clone();
        ticket.reading = split.reading;
        let LoadEvent::Ticketed { ticket: id, .. } = &mut ticket.event else { unreachable!() };
        *id = mint.mint::<Ticket>().unwrap();
        book.loads[3].events.extend([ticket, split]);

        let part = book.loads[4].clone();
        let whole = 10_397_017_508_952;
        let mut children = Vec::new();
        for mass in [whole - 1, 1] {
            let load = mint.mint::<Load>().unwrap();
            let mut events = part.events.clone();
            let LoadEvent::Ticketed { ticket, .. } = &mut events[2].event else { unreachable!() };
            *ticket = mint.mint::<Ticket>().unwrap();
            if other {
                let LoadEvent::Ordered { order, .. } = &mut events[0].event else { unreachable!() };
                *order = mint.mint::<Order>().unwrap();
            }
            children.push((load, mass));
            book.loads.push(LoadRecord { load, events });
        }
        book.loads[4].events = vec![Stamped { reading: part.events[0].reading, event: LoadEvent::Split { children } }];
        project(&book)
    };
    // The whole load, two parts of a part and the other part of 9:36.
    let all = twice(false).unwrap();
    assert_eq!(all.tickets.iter().filter(|each| each.ticket.genealogy.len() == 3).count(), 2);
    let error = twice(true).unwrap_err();
    assert_eq!(said(&error).0, 8);
    assert!(error.detail.contains("goes to another order"), "{}", error.detail);
}

#[test]
fn a_refused_load_does_not_go_back_to_the_same_order() {
    let error = changed(|book| {
        let LoadEvent::Ordered { order, .. } = event(book, 2, "Ordered") else { unreachable!() };
        let same = *order;
        let LoadEvent::Returned { disposition, .. } = event(book, 2, "Returned") else { unreachable!() };
        *disposition = ReturnDisposition::Reassign { order: same };
    });
    assert_eq!(said(&error).0, 8);
    assert!(error.detail.contains("goes to another one"), "{}", error.detail);

    // Nor does a part of it that has no order of its own yet.
    let error = changed(|book| {
        let split = book.loads[3].events.pop().unwrap();
        let mut ticket = book.loads[4].events[2].clone();
        ticket.reading = split.reading;
        let LoadEvent::Ticketed { ticket: id, .. } = &mut ticket.event else { unreachable!() };
        *id = IdMint::new(9).unwrap().mint::<Ticket>().unwrap();
        let mut returned = book.loads[6].events[3].clone();
        returned.reading = split.reading;
        book.loads[3].events.extend([ticket, split]);
        let LoadEvent::Ordered { order, .. } = event(book, 3, "Ordered") else { unreachable!() };
        let same = *order;
        let LoadEvent::Returned { mass_ug, disposition, .. } = &mut returned.event else { unreachable!() };
        (*mass_ug, *disposition) = (1, ReturnDisposition::Reassign { order: same });
        book.loads[4].events.insert(0, returned);
    });
    assert_eq!(said(&error).0, 8);
    assert!(error.detail.contains("goes to another one"), "{}", error.detail);
}

#[test]
fn a_batch_that_takes_old_concrete_has_no_ticket_yet() {
    let reuse = |own: bool| {
        let mut book = morning();
        let other = IdMint::new(9).unwrap().mint::<Batch>().unwrap();
        let LoadEvent::Batched { batch, .. } = event(&mut book, 3, "Batched") else { unreachable!() };
        let batch = if own { *batch } else { other };
        let LoadEvent::Returned { disposition, .. } = event(&mut book, 6, "Returned") else { unreachable!() };
        *disposition = ReturnDisposition::FreshReuse { batch };
        project(&book)
    };
    assert!(reuse(false).is_ok(), "a batch of another file");
    let error = reuse(true).unwrap_err();
    assert_eq!(said(&error), (8, None));
    assert!(error.detail.contains("no ticket can say so"), "{}", error.detail);
}

#[test]
fn a_check_that_lacks_a_reading_is_not_called_late() {
    let mut book = morning();
    for stamped in &mut book.loads[1].events {
        stamped.reading.revolutions = None;
    }
    let all = project(&book).unwrap();
    // The specification also limits the drum's turns, and nobody read them.
    let unread = all.tickets[1].at_end.as_ref().unwrap().as_ref().unwrap_err();
    let late = all.tickets[3].at_end.as_ref().unwrap().as_ref().unwrap_err();
    assert_eq!((unread.code, late.code), (RefusalCode::DischargeTermUnmet, RefusalCode::DischargeTermUnmet));
    assert_eq!((past_limit(unread), past_limit(late)), (false, true));
    // A load that is past its time is late, also when a limit on its turns could not be compared.
    let mut book = morning();
    for stamped in &mut book.loads[2].events {
        stamped.reading.revolutions = None;
        if let LoadEvent::Ticketed { discharge, .. } = &mut stamped.event {
            let term = discharge.term;
            let limit = (term.limit_min(), Some(300));
            discharge.term =
                DischargeTerm::new(term.source(), term.edition(), term.valid(), term.clock(), limit.0, limit.1)
                    .unwrap();
        }
    }
    let all = project(&book).unwrap();
    let past = |checked: &Option<Checked>| past_limit(checked.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!((past(&all.tickets[3].at_start), past(&all.tickets[3].at_end)), (false, true));
    // Turns past their limit are late too.
    let mut book = morning();
    book.loads[1].events.iter_mut().rev().nth(1).unwrap().reading.revolutions = Some(336);
    let all = project(&book).unwrap();
    assert!(past_limit(all.tickets[1].at_end.as_ref().unwrap().as_ref().unwrap_err()));
}

#[test]
fn what_was_added_before_a_split_is_shared_among_its_parts() {
    let mut book = morning();
    let (water, sampled) = (30_000_000_001_i128, 90_000);
    let split = book.loads[3].events.pop().unwrap();
    let before = book.loads[3].events.last().unwrap().reading;
    for event in [
        LoadEvent::WaterAdded { mass_ug: water, by: None, initials: None },
        LoadEvent::Tested { property: FreshProperty::Slump, value: sampled, sample: None },
    ] {
        book.loads[3].events.push(Stamped { reading: before, event });
    }
    book.loads[3].events.push(split);
    let LoadEvent::Split { children } = event(&mut book, 3, "Split") else { unreachable!() };
    children[0].1 += water;
    let tickets = project(&book).unwrap().tickets;
    let parts = [&tickets[4].ticket, &tickets[5].ticket];
    let whole = parts[0].mass_ug + parts[1].mass_ug;
    assert_eq!(whole, 17_328_362_514_920 + water);
    assert_eq!(parts[0].water[0].mass_ug, water * parts[0].mass_ug / whole);
    assert_eq!(parts[0].water[0].mass_ug + parts[1].water[0].mass_ug, water);
    assert!(parts.iter().all(|part| part.tests.len() == 1 && part.tests[0].value == sampled));
}

#[test]
fn a_ticket_changes_with_every_event_after_it_and_not_with_the_next_ticket() {
    let digests = |all: &Projection| all.tickets.iter().map(|each| each.ticket.digest()).collect::<Vec<ContentHash>>();
    let before = digests(&project(&morning()).unwrap());
    // The second trip of the refused load ends a minute later: only its second ticket changes.
    let mut book = morning();
    let last = book.loads[2].events.iter_mut().rev().find(|stamped| stamped.event.name() == "Discharged").unwrap();
    last.reading.at.0 += MINUTE;
    let after = digests(&project(&book).unwrap());
    let same: Vec<_> = before.iter().zip(&after).map(|(a, b)| a == b).collect();
    assert_eq!(same, [true, true, true, false, true, true]);
    // An event that no field of a ticket shows still changes it, by the digest of the events.
    let mut book = morning();
    let place = book.loads[0].events.iter().position(|stamped| stamped.event.name() == "Sampled").unwrap();
    book.loads[0].events.remove(place);
    assert_ne!(digests(&project(&book).unwrap())[0], before[0]);
}

/// SplitMix64.
struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (x ^ (x >> 31)) % sides
    }
}

/// What a random load must show on each of its tickets: its mass then, how often it got water, and its last discharge.
type Expected = (LoadId, i128, usize, Option<bool>);

/// A story of its own making. The model is a mass and a time of first contact, and nothing of `Walk`.
struct Story {
    dice: Dice,
    mint: IdMint,
    book: LoadBook,
    term: StatedTerm,
    now: i64,
    contact: i64,
    expected: Vec<Expected>,
}

impl Story {
    fn tell(&mut self, events: &mut Vec<Stamped>, event: LoadEvent) {
        self.now += self.dice.below(9) as i64 * MINUTE;
        let reading = fconc_core::conduct::LoadReading { at: ConcreteTime(self.now), revolutions: None };
        events.push(Stamped { reading, event });
    }

    /// Goes on with a load that has concrete, a truck and an order, until it is gone.
    fn go_on(&mut self, load: LoadId, mut events: Vec<Stamped>, mut mass: i128, mut water: usize, depth: usize) {
        let mix = self.book.mixes[1].design.version();
        let (mut rev, mut again) = (0, true);
        while again {
            if depth < 3 && rev == 0 && self.dice.below(3) == 0 {
                if self.dice.below(2) == 0 {
                    let more = 1_000_000 + i128::from(self.dice.below(1000));
                    self.tell(&mut events, LoadEvent::WaterAdded { mass_ug: more, by: None, initials: None });
                    (mass, water) = (mass + more, water + 1);
                }
                let parts = 2 + self.dice.below(2) as usize;
                let mut children = Vec::new();
                for part in 1..=parts {
                    let share =
                        if part == parts { mass } else { mass / 8 + i128::from(self.dice.below(mass as u64 / 4)) };
                    mass -= share;
                    children.push((self.mint.mint::<Load>().unwrap(), share));
                }
                self.tell(&mut events, LoadEvent::Split { children: children.clone() });
                self.book.loads.push(LoadRecord { load, events });
                let split = self.now;
                for (child, share) in children {
                    self.now = split;
                    let mut events = Vec::new();
                    let order = self.mint.mint::<Order>().unwrap();
                    self.tell(&mut events, LoadEvent::Ordered { order, rev: 1, customer: None, project: None });
                    let seat = event(&mut morning(), 0, "Allocated").clone();
                    self.tell(&mut events, seat);
                    self.go_on(child, events, share, water, depth + 1);
                }
                return;
            }
            rev += 1;
            let ticket = LoadEvent::Ticketed {
                ticket: self.mint.mint::<Ticket>().unwrap(),
                rev,
                mix,
                code: None,
                volume: fconc_wire::records::TicketVolume {
                    thousandths: 1000,
                    unit: fconc_wire::records::VolumeUnit::M3,
                },
                discharge: self.term.clone(),
                e_ticket_ref: None,
            };
            self.tell(&mut events, ticket);
            let printed = mass;
            self.tell(&mut events, LoadEvent::Departed);
            self.tell(&mut events, LoadEvent::Arrived);
            for _ in 0..self.dice.below(3) {
                let more = 1 + i128::from(self.dice.below(1000));
                self.tell(&mut events, LoadEvent::WaterAdded { mass_ug: more, by: None, initials: None });
                (mass, water) = (mass + more, water + 1);
            }
            let mut kept = None;
            if self.dice.below(3) == 0 {
                let evidence = fconc_core::blake3::hash_bytes(b"no reason");
                self.tell(&mut events, LoadEvent::Rejected { reason: RejectReason::Uncoded { evidence } });
                again = self.dice.below(2) == 0;
            } else {
                self.tell(&mut events, LoadEvent::PourStarted);
                self.tell(
                    &mut events,
                    LoadEvent::Discharged {
                        volume: fconc_wire::records::TicketVolume {
                            thousandths: 900,
                            unit: fconc_wire::records::VolumeUnit::M3,
                        },
                    },
                );
                kept = Some(self.now - self.contact <= 90 * MINUTE);
                mass = i128::from(self.dice.below(mass as u64 + 1));
                again = mass > 0 && self.dice.below(2) == 0;
            }
            self.expected.push((load, printed, water, kept));
            if mass > 0 {
                let order = self.mint.mint::<Order>().unwrap();
                let disposition =
                    if again { ReturnDisposition::Reassign { order } } else { ReturnDisposition::Stabilize };
                let back = LoadEvent::Returned { mass_ug: mass, reason: ReturnReason::Uncoded, disposition };
                self.tell(&mut events, back);
                if again {
                    self.tell(&mut events, LoadEvent::Ordered { order, rev: 1, customer: None, project: None });
                }
            }
        }
        self.tell(&mut events, LoadEvent::Washed);
        self.book.loads.push(LoadRecord { load, events });
    }
}

fn story(seed: u64) -> Story {
    let book = morning();
    let term = match event(&mut book.clone(), 0, "Ticketed") {
        LoadEvent::Ticketed { discharge, .. } => discharge.clone(),
        _ => unreachable!(),
    };
    let start = book.loads[1].events[2].reading.at.0;
    let mut story = Story {
        dice: Dice(seed),
        mint: IdMint::new(7).unwrap(),
        book: LoadBook { loads: Vec::new(), ..book },
        term,
        now: start,
        contact: start,
        expected: Vec::new(),
    };
    let seat = event(&mut morning(), 0, "Allocated").clone();
    let mut events = Vec::new();
    let order = story.mint.mint::<Order>().unwrap();
    story.tell(&mut events, LoadEvent::Ordered { order, rev: 1, customer: None, project: None });
    story.tell(&mut events, seat);
    let design = story.book.mixes[1].design.clone();
    let mut components = Vec::new();
    for material in design.constituents.iter().chain(&design.admixtures) {
        components.push(Weighed {
            name: material.name.clone(),
            lot: story.mint.mint::<Lot>().unwrap(),
            mass_ug: 1_000_000 + i128::from(story.dice.below(1_000_000_000)),
            moisture: MoistureState::AsBatched,
        });
    }
    let mass = components.iter().map(|each| each.mass_ug).sum();
    let batch = story.mint.mint::<Batch>().unwrap();
    story.contact = story.now;
    let first_contact = ConcreteTime(story.contact);
    story.tell(&mut events, LoadEvent::Batched { batch, scale: "s".to_owned(), first_contact, components });
    let load = story.mint.mint::<Load>().unwrap();
    story.go_on(load, events, mass, 0, 0);
    story
}

#[test]
fn random_stories_keep_their_mass_and_their_age() {
    let (mut late, mut split, mut again) = (0, 0, 0);
    for seed in 0..400 {
        let story = story(seed);
        let book = LoadBook::decode_json(&story.book.to_json().encode()).unwrap();
        assert_eq!(book, story.book);
        let all = project(&book).unwrap_or_else(|error| panic!("seed {seed}: {}", error.detail));
        let mut got: Vec<Expected> = Vec::new();
        for each in &all.tickets {
            let ticket = &each.ticket;
            assert_eq!(ticket.first_contact, ConcreteTime(story.contact), "seed {seed}: the age never starts again");
            assert_eq!(ticket.genealogy[0], all.tickets[0].ticket.genealogy[0], "all of one batch");
            let end = each.at_end.as_ref().map(|checked| checked.is_ok());
            got.push((*ticket.genealogy.last().unwrap(), ticket.mass_ug, ticket.water.len(), end));
            late += usize::from(end == Some(false));
            split += usize::from(ticket.genealogy.len() > 1);
            again += usize::from(ticket.rev > 1);
            assert_eq!(DeliveryTicket::decode_json(&ticket.to_json().encode()).unwrap(), *ticket);
        }
        let mut expected = story.expected.clone();
        // The sort is stable, so each load's tickets stay in their order.
        expected.sort_by_key(|row| row.0);
        got.sort_by_key(|row| row.0);
        assert_eq!(got, expected, "seed {seed}");
        // The order of the loads in the document doesn't matter.
        let mut turned = book.clone();
        turned.loads.reverse();
        let mut other = project(&turned).unwrap().tickets;
        let mut all = all.tickets;
        other.sort_by_key(|each| each.ticket.ticket);
        all.sort_by_key(|each| each.ticket.ticket);
        assert_eq!(all, other, "seed {seed}");
    }
    assert!(late > 100 && split > 100 && again > 100, "{late} {split} {again}");
}
