#!/usr/bin/env python3
"""What each batch of concrete left over, worked out by other code than `fconc recon margin` (plan 22.9, BD-035).

    python3 -I tools/recon/margin.py run LOADS BILLING COSTS [agreed]     print the answer, without its words
    python3 -I tools/recon/margin.py --write | --check                    make or compare the files in fixtures/recon

`plan_*.json` are the three loads that the plan works out: $491.80, $323.80, and a small one that was billed $913 and
got $30 back. `margin_answers.json` holds the answers for them, for the invented morning and for the loads which
`leaks.py` drew at random, each by what was billed and by what was agreed. `busy_loads.json` are thirty of those loads
moved to two days and four trucks. `crates/fconc-cli/tests/recon_margin.rs` holds the command to all of them.
"""
import argparse
import collections
from fractions import Fraction
import importlib.util
import json
import math
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("leaks", HERE / "leaks.py")
leaks = importlib.util.module_from_spec(spec)
spec.loader.exec_module(leaks)

FOLDER = leaks.FOLDER
MINUTE, HOUR = 60_000_000, 3_600_000_000
# Micrograms.
UNITS = {"short_ton": 907_184_740_000, "tonne": 10**12, "lb": 453_592_370, "kg": 10**9}


def nearest(value):
    """The whole number next to an exact one, a half upwards."""
    return math.floor(value + Fraction(1, 2))


def money(cents):
    return ("-" if cents < 0 else "") + leaks.money(abs(cents))


def minutes(us):
    """To the tenth."""
    tenths = nearest(Fraction(us * 10, MINUTE))
    return f"{tenths // 10}.{tenths % 10}"


def yards(size):
    return f"{float(size):.3f}".rstrip("0").rstrip(".")


class Stay:
    """A truck's time with one batch: from its loading to the last time that it was done, and its ways out."""

    def __init__(self, truck, since, whole):
        self.truck, self.since, self.whole = truck, since, whole
        self.until, self.ways, self.done = None, [], False


def stays(family):
    """Each truck's time with a batch, and the microseconds that trucks stood at sites."""
    found, site = {}, 0
    for load in family:
        whole, own = load is family[0], []
        left = arrived = None
        for event in load["events"]:
            at, name = int(event["at_us"]), event["event"]
            if name == "Allocated":
                if not own or own[-1].done:
                    own.append(Stay(event["truck_id"], at, whole and not own))
                else:
                    own[-1].truck = event["truck_id"]
            elif name == "Batched":
                own[-1].since = at
            elif name == "Departed":
                left, own[-1].done = at, False
            elif name == "Arrived":
                own[-1].ways.append(at - left)
                left, arrived = None, at
            elif name in ("Discharged", "Rejected", "Returned", "Split") and not own[-1].done:
                own[-1].ways += [] if left is None else [at - left]
                site += 0 if arrived is None else at - arrived
                left = arrived = None
                own[-1].until, own[-1].done = at, True
        for stay in own:
            if stay.truck not in found:
                found[stay.truck] = stay
                continue
            both = found[stay.truck]
            both.since, both.whole = min(both.since, stay.since), both.whole or stay.whole
            both.done = both.done and stay.done
            both.until = max(both.until, stay.until) if both.done else None
            both.ways = both.ways + stay.ways
    return list(found.values()), site


def families(book):
    """Each batch with the parts that it was divided into."""
    by_id = {load["load_id"]: load for load in book["loads"]}

    def parts(load):
        yield load
        for event in load["events"]:
            for child in event.get("children", ()):
                yield from parts(by_id[child["load_id"]])
    return [list(parts(load)) for load in book["loads"] if any(event["event"] == "Batched" for event in load["events"])]


def stated(load, family):
    """The first ticket of a load, or those of its parts when it was divided before it had one."""
    for event in load["events"]:
        if event["event"] == "Ticketed":
            return [event]
        if event["event"] == "Split":
            names = {child["load_id"] for child in event["children"]}
            found = [stated(part, family) for part in family if part["load_id"] in names]
            return None if None in found else sum(found, [])
    return None


def price_of(costs, part):
    """The dollars for a material that was weighed, or nothing."""
    for key in ("lot_id", "name"):
        for row in costs["materials"]:
            if row[key] is not None and row[key] == part.get(key):
                return Fraction(row["usd"]) * int(part["mass_ug"]) / UNITS[row["per"]]
    return None


def answer(book, billing, costs, agreed=False):
    clock = leaks.Clock(billing["clock"])
    trips = leaks.tickets(book)
    terms = {contract["contract_id"]: contract for contract in billing["contracts"]}
    of_load = collections.defaultdict(list)
    for entry in trips:
        found = [each["contract_id"] for each in leaks.covering(entry, billing, clock)]
        entry["contract"], entry["end"] = (found or [None])[0], leaks.ended(entry)
        of_load[entry["load"]].append(entry)
    charged, credited = collections.Counter(), collections.Counter()
    for line in (line for invoice in billing["invoices"] for line in invoice["lines"]):
        charged[line["ticket_id"]] += leaks.cents(line["usd"])
    for credit in billing["credits"]:
        credited[credit["ticket_id"]] += leaks.cents(credit["usd"])
    customers = collections.defaultdict(set)
    for load in book["loads"]:
        for event in load["events"]:
            if event["event"] == "Ordered":
                customers[event["order_id"]].add(event["customer_id"])
    batches = [(family, *stays(family)) for family in families(book)]
    starts = collections.defaultdict(list)
    for number, (_, trucks, _) in enumerate(batches):
        for stay in trucks:
            starts[stay.truck].append((stay.since, number))
    rows, seen = [], set()
    for number, (family, trucks, site) in enumerate(batches):
        root = family[0]
        own = [entry for load in family for entry in of_load[load["load_id"]]]
        names = list(dict.fromkeys(entry["id"] for entry in own))
        seen.update(names)
        orders = list(dict.fromkeys(entry["order"] for entry in own)) or [
            event["order_id"] for event in root["events"] if event["event"] == "Ordered"][-1:]
        known = all(entry["end"][0] != "open" for entry in own)
        # What it was sold for.
        amount, back = sum(charged[name] for name in names), sum(credited[name] for name in names)
        if agreed:
            told = [None] * any(entry["end"][0] == "yes" and entry["contract"] is None for entry in own)
            for entry in own:
                if entry["end"][0] == "yes" and entry["contract"] is not None:
                    dues = leaks.due(entry, entry["end"][1], terms[entry["contract"]], clock).values()
                    told += [due and due[0] for due, _ in dues]
            amount, back = None if None in told else sum(told), 0
        # What is in it.
        weighed = [part for load in family for event in load["events"] for part in event.get("components", ())]
        weighed += [event for load in family for event in load["events"] if event["event"] == "AdmixtureAdded"]
        prices = [price_of(costs, part) for part in weighed] if costs["materials"] else []
        materials = None if None in prices else nearest(sum(prices) * 100)
        # What took it there.
        time = 0
        for stay in trucks:
            later = min((start for start, other in starts[stay.truck] if other != number and start >= stay.since),
                        default=None)
            if time is None or not stay.done or later is not None and later < stay.until:
                time = None
                continue
            home = max(stay.ways, default=0)
            if stay.whole:
                home += math.floor(Fraction(costs["truck"]["plant_min"]) * MINUTE)
            time += stay.until - stay.since + (home if later is None else min(home, later - stay.until))
        truck = None if time is None else nearest(Fraction(time, HOUR) * Fraction(costs["truck"]["usd_per_hour"]) * 100)
        # Everything else.
        other = sum((Fraction(row["usd"]) for row in costs["each_batch"]), Fraction(0))
        if costs["each_yd3"]:
            prints = stated(root, family)
            if prints is None or any(event["quantity"]["unit"] != "yd3" for event in prints):
                other = None
            else:
                other += sum(Fraction(row["usd"]) * int(event["quantity"]["thousandths"]) / 1000 for event in prints
                             for row in costs["each_yd3"] if row["mix_code"] in (None, event["mix_code"]))
        other = None if other is None else nearest(other * 100)
        known = known and None not in (amount, materials, truck, other)
        rows.append({
            "load": root["load_id"], "orders": orders, "tickets": names, "open": not known,
            "size": sum((entry["end"][1] or 0 for entry in own), Fraction(0)), "charged": amount, "credited": back,
            "materials": materials, "time": time, "site": site, "truck": truck, "other": other,
            "left": amount - back - materials - truck - other if known else None})
    fees = collections.defaultdict(list)
    for name, contract in terms.items() if agreed else ():
        if contract["short_load"] and contract["short_load"]["per"] == "order":
            for order in contract["orders"]:
                fee = leaks.size_fee(order, contract, trips)
                if fee != ():
                    fees[order].append(fee and fee[0])

    def total(own, orders):
        """The sums of the batches that are settled, with the charges for whole orders."""
        good = [row for row in own if not row["open"]]
        extra = [fee for order in orders for fee in fees[order]]
        add = {key: sum(row[key] for row in good) for key in
               ("size", "charged", "credited", "materials", "time", "site", "truck", "other", "left")}
        for key in ("charged", "left"):
            add[key] += sum(fee for fee in extra if fee is not None)
        return add, len(own) - len(good), extra.count(None)

    def per(cents, count, unit):
        return money(nearest(Fraction(cents * unit) / count)) if count else None

    def shown(own, orders):
        add, unknown, no_fee = total(own, orders)
        return {"batches": str(len(own)), "open": str(unknown), "open_order_charges": str(no_fee),
                "delivered_yd3": yards(add["size"]), "charged_usd": money(add["charged"]),
                "credited_usd": money(add["credited"]), "materials_usd": money(add["materials"]),
                "truck_min": minutes(add["time"]), "site_min": minutes(add["site"]), "truck_usd": money(add["truck"]),
                "other_usd": money(add["other"]), "left_usd": money(add["left"]),
                "left_usd_per_truck_hour": per(add["left"], add["time"], HOUR),
                "left_usd_per_yd3": per(add["left"], add["size"], 1)}

    def rank(own, orders):
        add = total(own, orders)[0]
        return Fraction(add["left"], add["time"]) if add["time"] else math.inf

    groups, between = collections.defaultdict(list), []
    for row in rows:
        (groups[row["orders"][0]] if len(row["orders"]) == 1 else between).append(row)
    buyer = {order: next(iter(names)) if len(names) == 1 else None for order, names in customers.items()}
    by_buyer = collections.defaultdict(list)
    for order in groups:
        by_buyer[buyer[order]].append(order)
    ordered = [dict(order_id=order, customer_id=buyer[order], **shown(own, [order])) for order, own in
               sorted(groups.items(), key=lambda pair: (rank(pair[1], [pair[0]]), pair[0]))]
    bought = []
    for name, orders in by_buyer.items():
        own = [row for order in orders for row in groups[order]]
        bought.append((rank(own, orders), name is None, name or "",
                       dict(customer_id=name, orders=str(len(orders)), **shown(own, orders))))
    useless = [row for row in rows if not row["open"] and not row["size"]]
    closed = [row for row in rows if row["open"]]
    strangers = {name for name in (*charged, *credited) if name not in seen}
    # A charge for an order of which no batch is its own stands with the batches between orders.
    apart = [order for order in fees if order not in groups]
    summary = shown(rows, [*groups, *apart])
    summary["nothing_delivered"] = {"batches": str(len(useless)), "left_usd": money(sum(r["left"] for r in useless))}
    summary["between_orders"] = {"batches": str(len(between)), "left_usd": money(
        sum(row["left"] for row in between if not row["open"]) + sum(fee or 0 for o in apart for fee in fees[o]))}
    summary["not_counted"] = None if agreed else {
        "charged_usd": money(sum(row["charged"] for row in closed) + sum(charged[name] for name in strangers)),
        "credited_usd": money(sum(row["credited"] for row in closed) + sum(credited[name] for name in strangers))}

    def maybe(value, how=money):
        return None if value is None else how(value)
    return {"summary": summary, "customers": [row[-1] for row in sorted(bought, key=lambda row: row[:3])],
            "orders": ordered,
            "batches": [{
                "load_id": row["load"], "order_ids": row["orders"], "ticket_ids": row["tickets"],
                "delivered_yd3": yards(row["size"]), "charged_usd": maybe(row["charged"]),
                "credited_usd": money(row["credited"]), "materials_usd": maybe(row["materials"]),
                "truck_min": maybe(row["time"], minutes), "site_min": minutes(row["site"]),
                "truck_usd": maybe(row["truck"]), "other_usd": maybe(row["other"]), "left_usd": maybe(row["left"]),
                "left_usd_per_truck_hour": None if row["open"] else per(row["left"], row["time"], HOUR)}
                for row in rows]}


def plan():
    """The loads of KAT-CON-13 and the plan's 19.1: events, contracts with their bills, and costs."""
    morning = json.loads(leaks.MORNING.read_text())
    model = next(load for load in morning["loads"] if load["load_id"].endswith("1f"))
    first = {event["event"]: event for event in model["events"]}
    book, billing = dict(morning, loads=[]), json.loads((FOLDER / "morning.json").read_text())
    start = int(first["Allocated"]["at_us"])
    contract = {"contract_id": "P-1", "orders": [], "from": "2026-06-13", "until": "2026-06-14",
                "prices": [{"mix_code": "4000-AE", "from": "2026-06-13", "usd_per_yd3": "185.00"}], "short_load": None,
                "waiting": None, "winter": None, "after_hours": None, "returned": None, "each_load": []}
    small = dict(contract, contract_id="P-2",
                 short_load={"per": "load", "below_yd3": "6", "steps": [], "usd_per_missing_yd3": "40.00"},
                 waiting={"free_min": "30", "free_min_per_yd3": "0", "usd": "100.00", "per": "hour"},
                 each_load=[{"charge": "fuel", "usd": "12.00"}, {"charge": "environmental", "usd": "6.00"}])
    lines, number = [], iter(range(0x31, 0x100))
    # The size, the minutes of the way out and those at the site, and the lines besides the concrete.
    for size, way, stay, terms, more in (
            (8500, 25, 35, contract, ()), (7000, 35, 60, contract, ()),
            (4000, 20, 75, small, (("short_load", "2", "40.00", "80.00"), ("waiting", "0.75", "100.00", "75.00"),
                                   ("fuel", "1", "12.00", "12.00"), ("environmental", "1", "6.00", "6.00")))):
        load, order, ticket, batch, truck, driver = (leaks.identity(kind, next(number)) for kind in (
            "load", "order", "ticket", "batch", "truck", "driver"))
        story, quantity = leaks.Story(start), {"thousandths": str(size), "unit": "yd3"}
        parts = [dict(part, mass_ug=str(int(part["mass_ug"]) * size // 9000))
                 for part in first["Batched"]["components"]]
        for name, wait, changed in (
                ("Ordered", 0, {"order_id": order}), ("Allocated", 0, {"truck_id": truck, "driver_id": driver}),
                ("Batched", 5, {"batch_id": batch, "first_contact_us": str(start), "components": parts}),
                ("Ticketed", 2, {"ticket_id": ticket, "quantity": quantity}), ("Departed", 2, {}), ("Arrived", way, {}),
                ("PourStarted", 5, {}), ("Discharged", stay - 5, {"quantity": quantity})):
            same = {key: value for key, value in first[name].items() if key not in ("at_us", "revolutions", "event")}
            story.happens(name, wait, **{**same, **changed})
        book["loads"].append({"load_id": load, "events": story.events})
        terms["orders"] = [*terms["orders"], order]
        for charge, count, each, usd in (("concrete", yards(Fraction(size, 1000)), "185.00", money(size * 185 // 10)),
                                         *more):
            lines.append({"ticket_id": ticket, "charge": charge, "quantity": count, "usd_each": each, "usd": usd})
    credit = {"credit_id": "K-1", "ticket_id": lines[-1]["ticket_id"], "charge": "waiting", "usd": "30.00",
              "cause": "goodwill"}
    billing.update(contracts=[contract, small], invoices=[{"invoice_id": "I-1", "lines": lines}], credits=[credit])
    costs = {"schema": "fconc.recon.costs.v1", "world": "Sim", "materials": [],
             "truck": {"usd_per_hour": "78.00", "plant_min": "10"}, "each_batch": [],
             "each_yd3": [{"cost": "materials", "mix_code": None, "usd": "112.00"}]}
    return book, billing, costs


def busy(book, count, days, trucks):
    """The first batches of a book on a few days from 15 June 2026 on and in a few trucks, so that a truck is loaded
    again and again, now and then before it can be back."""
    day, monday, kept = 1440 * MINUTE, 20_619, []
    for number, family in enumerate(families(book)[:count]):
        old = int(family[0]["events"][0]["at_us"]) // day
        later = (monday + old % days - old) * day
        for load in family:
            events = [dict(event, at_us=str(int(event["at_us"]) + later)) for event in load["events"]]
            for event in events:
                if event["event"] == "Allocated":
                    # A part of a divided load may stay in its truck or change into another.
                    own = number + int(event["truck_id"][-1], 16) % 2
                    event["truck_id"] = leaks.identity("truck", own % trucks + 1)
                if event["event"] == "Batched":
                    event["first_contact_us"] = str(int(event["first_contact_us"]) + later)
            kept.append(dict(load, events=events))
    return dict(book, loads=kept)


def files():
    """Every generated file and its text."""
    def read(name):
        return json.loads((FOLDER / name).read_text())

    def compact(value):
        return json.dumps(value, separators=(",", ":")) + "\n"
    book, billing, costs = plan()
    morning, own = json.loads(leaks.MORNING.read_text()), read("costs.json")
    crowded = busy(read("drawn_loads.json"), 30, 2, 4)
    told = {name: {"billed": answer(*three), "agreed": answer(*three, True)} for name, three in (
        ("plan", (book, billing, costs)), ("morning", (morning, read("morning.json"), own)),
        ("drawn", (read("drawn_loads.json"), read("drawn_billing.json"), own)),
        ("busy", (crowded, read("drawn_billing.json"), own)))}
    return {"plan_loads.json": compact(book), "busy_loads.json": compact(crowded),
            "plan_billing.json": json.dumps(billing, indent=1) + "\n",
            "plan_costs.json": json.dumps(costs, indent=1) + "\n", "margin_answers.json": compact(told)}


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("words", nargs="*")
    args = parser.parse_args(argv)
    if len(args.words) in (4, 5) and args.words[0] == "run" and args.words[4:] in ([], ["agreed"]):
        three = [json.loads(Path(path).read_text()) for path in args.words[1:4]]
        print(json.dumps(answer(*three, len(args.words) == 5), indent=1))
        return 0
    if args.words or args.write == args.check:
        parser.error("use run LOADS BILLING COSTS [agreed], --write or --check")
    made = files()
    stale = [name for name, text in made.items()
             if not (FOLDER / name).exists() or (FOLDER / name).read_text() != text]
    if args.write:
        for name in stale:
            (FOLDER / name).write_text(made[name])
    print(f"{len(stale)} of {len(made)} files {'written' if args.write else 'differ'}", *stale)
    return 1 if args.check and stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
