//! Booking, conversion and expiry of finite reusable dispatch capacity.
use fconc_core::refusal::RefusalCode;
use fconc_core::reservation::{Allocation, Event, Holder, Operation, ReservationBook, Status};
use fconc_core::time::{ConcreteTime as T, Interval};
use std::collections::BTreeMap;

fn event(id: &str, at: i64, operation: Operation) -> Event {
    Event { id: id.into(), at: T(at), operation }
}

fn booking(id: &str, start: i64, end: i64, claims: &[(&str, u64)], holder: Holder) -> Operation {
    Operation::Book(Allocation {
        id: id.into(),
        service: Interval::new(T(start), T(end)).unwrap(),
        holder,
        cancellable: true,
        slots: claims.iter().map(|(r, n)| (r.to_string(), *n)).collect(),
    })
}

fn book() -> ReservationBook {
    ReservationBook::new(T(0), BTreeMap::from([("truck".into(), 4), ("pump".into(), 1)])).unwrap()
}

#[test]
fn conversion_preserves_the_bundle_past_expiry_and_conflicts_are_atomic() {
    let mut b = book();
    let window = Interval::new(T(10), T(20)).unwrap();
    let reserve =
        event("e0", 0, booking("a", 10, 20, &[("pump", 1), ("truck", 3)], Holder::Reservation { expires: T(5) }));
    let convert = event("e1", 4, Operation::Convert { allocation: "a".into(), order: "o".into() });
    assert!(b.apply(reserve.clone()).unwrap());
    assert!(b.apply(convert.clone()).unwrap());
    b.apply(event("clock", 5, Operation::Tick)).unwrap();
    assert!(!b.apply(reserve).unwrap());
    assert!(!b.apply(convert).unwrap());
    let fail = event("e2", 6, booking("b", 10, 20, &[("truck", 1), ("pump", 1)], Holder::Order("p".into())));
    assert_eq!(b.apply(fail).unwrap_err().code, RefusalCode::CapacityDoubleAllocated);
    assert_eq!(b.clock(), T(5));
    assert_eq!(b.available("truck", window).unwrap(), 1);
    assert_eq!(b.allocations().count(), 1);
    assert_eq!(b.allocations().next().unwrap().1, Status::Ordered);
    assert!(b.apply(event("cancel", 6, Operation::Cancel("a".into()))).unwrap());
    assert_eq!(b.available("truck", window).unwrap(), 4);
    assert_eq!(b.available("pump", window).unwrap(), 1);
}

#[test]
fn one_pour_can_book_and_convert_distinct_loads_without_exceeding_capacity() {
    let mut book = book();
    let order = Holder::Order("pour".into());
    let pump = &[("pump", 1)];
    for (id, start, end) in [("load-1", 10, 20), ("load-2", 20, 30)] {
        book.apply(event(id, 0, booking(id, start, end, pump, order.clone()))).unwrap();
    }
    for (id, start, end) in [("load-3", 30, 40), ("load-4", 40, 50)] {
        book.apply(event(id, 0, booking(id, start, end, pump, Holder::Reservation { expires: T(5) }))).unwrap();
    }
    for (at, allocation) in [(1, "load-3"), (2, "load-4")] {
        let convert = Operation::Convert { allocation: allocation.into(), order: "pour".into() };
        book.apply(event(&format!("convert-{allocation}"), at, convert)).unwrap();
    }

    let occupied = Interval::new(T(10), T(50)).unwrap();
    assert_eq!(book.available("pump", occupied).unwrap(), 0);
    assert_eq!(book.allocations().count(), 4);
    assert!(book.allocations().all(|(allocation, status)| allocation.holder == order && status == Status::Ordered));
    let overlap = booking("load-5", 15, 25, pump, order);
    assert_eq!(book.apply(event("overlap", 3, overlap)).unwrap_err().code, RefusalCode::CapacityDoubleAllocated);
    let reused = Operation::Convert { allocation: "load-3".into(), order: "other-pour".into() };
    assert_eq!(book.apply(event("reuse", 3, reused)).unwrap_err().code, RefusalCode::CapacityDoubleAllocated);
    assert_eq!(book.clock(), T(2));
}

#[test]
fn peak_uses_overlapping_service_only_and_a_deadline_is_exclusive() {
    let mut b = book();
    for (id, start, end) in [("a", 10, 20), ("b", 20, 30)] {
        b.apply(event(id, 0, booking(id, start, end, &[("truck", 3)], Holder::Order(id.into())))).unwrap();
    }
    let window = Interval::new(T(15), T(25)).unwrap();
    assert_eq!(b.available("truck", window).unwrap(), 1);
    b.apply(event("c", 1, booking("c", 15, 25, &[("truck", 1)], Holder::Reservation { expires: T(3) }))).unwrap();
    assert_eq!(b.available("truck", window).unwrap(), 0);
    assert!(b.apply(event("convert", 3, Operation::Convert { allocation: "c".into(), order: "x".into() })).is_err());
    b.apply(event("d", 3, booking("d", 15, 25, &[("truck", 1)], Holder::Order("x".into())))).unwrap();
    assert_eq!(
        b.allocations().map(|(_, s)| s).collect::<Vec<_>>(),
        [Status::Ordered, Status::Ordered, Status::Expired, Status::Ordered]
    );
}

// Exhaustively compare the peak sweep with a discrete per-tick reference on a small horizon.
#[test]
fn every_pair_of_windows_matches_the_discrete_capacity_oracle() {
    let windows: Vec<_> = (1..8).flat_map(|a| (a + 1..=8).map(move |b| (a, b))).collect();
    for &(a, b) in &windows {
        for &(c, d) in &windows {
            let mut book = book();
            for (id, start, end, qty) in [("a", a, b, 1), ("b", c, d, 2)] {
                book.apply(event(id, 0, booking(id, start, end, &[("truck", qty)], Holder::Order(id.into())))).unwrap();
            }
            for &(s, t) in &windows {
                let free = (s..t)
                    .map(|tick| 4 - u64::from((a..b).contains(&tick)) - 2 * u64::from((c..d).contains(&tick)))
                    .min()
                    .unwrap();
                assert_eq!(book.available("truck", Interval::new(T(s), T(t)).unwrap()).unwrap(), free);
            }
        }
    }
}

#[test]
fn one_hundred_thousand_lifecycles_keep_one_pump_exclusively_allocated() {
    #[derive(Clone, Copy)]
    enum Slot {
        Unused,
        Option(i64),
        Firm,
        Cancelled,
    }
    impl Slot {
        fn active(self, at: i64) -> bool {
            matches!(self, Self::Firm) || matches!(self, Self::Option(deadline) if at < deadline)
        }
    }

    let service = Interval::new(T(20), T(22)).unwrap();
    let mut seed = 0x624d_932b_c841_16adu64;
    for _ in 0..100_000 {
        let mut book = book();
        let mut slot = [Slot::Unused; 2];
        let mut clock = 0;
        for at in 0..8 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let actor = ((seed >> 32) & 1) as usize;
            let id = ["a", "b"][actor];
            let order = ["pour-a", "pour-b"][actor];
            let mut next = slot[actor];
            let (operation, refusal) = match (seed >> 48) % 5 {
                kind @ (0 | 1) => {
                    let holder = if kind == 0 {
                        Holder::Reservation { expires: T(at + 2) }
                    } else {
                        Holder::Order(order.into())
                    };
                    next = if kind == 0 { Slot::Option(at + 2) } else { Slot::Firm };
                    let conflict = !matches!(slot[actor], Slot::Unused) || slot[1 - actor].active(at);
                    (
                        booking(id, 20, 22, &[("pump", 1)], holder),
                        conflict.then_some(RefusalCode::CapacityDoubleAllocated),
                    )
                }
                2 => {
                    next = Slot::Firm;
                    let refusal = match slot[actor] {
                        Slot::Unused => Some(RefusalCode::InfeasibleAction),
                        Slot::Option(deadline) if at < deadline => None,
                        _ => Some(RefusalCode::CapacityDoubleAllocated),
                    };
                    (Operation::Convert { allocation: id.into(), order: order.into() }, refusal)
                }
                3 => {
                    next = Slot::Cancelled;
                    (Operation::Cancel(id.into()), (!slot[actor].active(at)).then_some(RefusalCode::InfeasibleAction))
                }
                _ => (Operation::Tick, None),
            };
            let event = event(&at.to_string(), at, operation);
            match refusal {
                Some(code) => assert_eq!(book.apply(event).unwrap_err().code, code),
                None => {
                    assert!(book.apply(event.clone()).unwrap());
                    assert!(!book.apply(event).unwrap());
                    slot[actor] = next;
                    clock = at;
                }
            }
            let occupied = slot.iter().filter(|s| s.active(clock)).count() as u64;
            assert_eq!(book.clock(), T(clock));
            assert_eq!(book.available("pump", service).unwrap() + occupied, 1);
        }
    }
}
