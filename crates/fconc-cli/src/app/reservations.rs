//! Replay a supplied Sim schedule of binding reservations and firm orders.
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::reservation::{Allocation, Event, Holder, Operation, ReservationBook, Status};
use fconc_core::time::{ConcreteTime, Interval};
use std::collections::BTreeMap;

fn text<'a>(obj: &'a Json, key: &str) -> Result<&'a str, CliError> {
    s::text(s::required(obj, key)?, key)
}

fn instant(obj: &Json, key: &str) -> Result<ConcreteTime, CliError> {
    let n = s::integer(s::required(obj, key)?, key)?;
    i64::try_from(n).map(ConcreteTime).map_err(|_| CliError::usage(format!("{key} exceeds i64 microseconds")))
}

fn interval(obj: &Json) -> Result<Interval<ConcreteTime>, CliError> {
    Interval::new(instant(obj, "start_us")?, instant(obj, "end_us")?)
        .map_err(|_| CliError::usage("expected start_us < end_us"))
}

fn slots(items: &Json) -> Result<BTreeMap<String, u64>, CliError> {
    let mut slots = BTreeMap::new();
    for row in s::array(items, "resource rows")? {
        s::object(row, "resource row", &["resource", "slots"])?;
        let resource = text(row, "resource")?;
        let n = u64::try_from(s::integer(s::required(row, "slots")?, "slots")?)
            .map_err(|_| CliError::usage("slots must fit a nonnegative u64"))?;
        if slots.insert(resource.to_owned(), n).is_some() {
            return Err(CliError::usage(format!("duplicate resource {resource:?}")));
        }
    }
    Ok(slots)
}

fn event(obj: &Json) -> Result<Event, CliError> {
    let kind = text(obj, "kind")?;
    let operation = match kind {
        "reserve" | "book_order" => {
            let mut fields = vec!["kind", "id", "at_us", "allocation", "start_us", "end_us", "claims", "cancellable"];
            fields.push(if kind == "reserve" { "expires_us" } else { "order" });
            s::object(obj, "booking", &fields)?;
            let holder = if kind == "reserve" {
                Holder::Reservation { expires: instant(obj, "expires_us")? }
            } else {
                Holder::Order(text(obj, "order")?.to_owned())
            };
            let Json::Bool(cancellable) = s::required(obj, "cancellable")? else {
                return Err(CliError::usage("cancellable must be a boolean"));
            };
            Operation::Book(Allocation {
                id: text(obj, "allocation")?.to_owned(),
                service: interval(obj)?,
                slots: slots(s::required(obj, "claims")?)?,
                cancellable: *cancellable,
                holder,
            })
        }
        "convert" => {
            s::object(obj, "conversion", &["kind", "id", "at_us", "allocation", "order"])?;
            Operation::Convert {
                allocation: text(obj, "allocation")?.to_owned(),
                order: text(obj, "order")?.to_owned(),
            }
        }
        "cancel" => {
            s::object(obj, "cancellation", &["kind", "id", "at_us", "allocation"])?;
            Operation::Cancel(text(obj, "allocation")?.to_owned())
        }
        "tick" => {
            s::object(obj, "clock advance", &["kind", "id", "at_us"])?;
            Operation::Tick
        }
        _ => return Err(CliError::usage(format!("unknown reservation event {kind:?}"))),
    };
    Ok(Event { id: text(obj, "id")?.to_owned(), at: instant(obj, "at_us")?, operation })
}

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let doc = &input.value;
    s::object(doc, "dispatch reservations", &["schema", "initial_us", "resources", "events", "queries"])?;
    if text(doc, "schema")? != "fconc.dispatch.reservations.v1" {
        return Err(CliError::usage("expected fconc.dispatch.reservations.v1"));
    }
    let mut book = ReservationBook::new(instant(doc, "initial_us")?, slots(s::required(doc, "resources")?)?)?;
    let mut applied = 0;
    let events = s::array(s::required(doc, "events")?, "events")?;
    for row in events {
        applied += usize::from(book.apply(event(row)?)?);
    }
    let mut availability = Vec::new();
    for query in s::array(s::required(doc, "queries")?, "queries")? {
        s::object(query, "availability query", &["resource", "start_us", "end_us"])?;
        let window = interval(query)?;
        let resource = text(query, "resource")?;
        availability.push(Json::obj(vec![
            ("resource", Json::str(resource)),
            ("start_us", Json::Str(window.start().0.to_string())),
            ("end_us", Json::Str(window.end().0.to_string())),
            ("available_slots", Json::Str(book.available(resource, window)?.to_string())),
        ]));
    }
    let allocations = book
        .allocations()
        .map(|(a, status)| {
            let status = match status {
                Status::Reserved => "Reserved",
                Status::Ordered => "Ordered",
                Status::Expired => "Expired",
                Status::Cancelled => "Cancelled",
            };
            let (order, expires) = match &a.holder {
                Holder::Order(id) => (Json::str(id), Json::Null),
                Holder::Reservation { expires } => (Json::Null, Json::Str(expires.0.to_string())),
            };
            let claims = a
                .slots
                .iter()
                .map(|(pool, n)| Json::obj(vec![("resource", Json::str(pool)), ("slots", Json::Str(n.to_string()))]))
                .collect();
            Json::obj(vec![
                ("allocation", Json::str(&a.id)),
                ("status", Json::str(status)),
                ("order", order),
                ("expires_us", expires),
                ("start_us", Json::Str(a.service.start().0.to_string())),
                ("end_us", Json::Str(a.service.end().0.to_string())),
                ("claims", Json::Arr(claims)),
            ])
        })
        .collect();
    Ok(VerbOutput::DispatchReservations(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("as_of_us", Json::Str(book.clock().0.to_string())),
        ("applied_events", Json::Str(applied.to_string())),
        ("duplicate_events", Json::Str((events.len() - applied).to_string())),
        ("allocations", Json::Arr(allocations)),
        ("availability", Json::Arr(availability)),
        (
            "limitation",
            Json::str("Simulated hard commitments on reusable slots only. No dispatch authority or cash settlement."),
        ),
    ]))))
}
