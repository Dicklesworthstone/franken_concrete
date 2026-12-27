#!/usr/bin/env python3
"""The same check of bills against tickets as `fconc recon run`, worked out by other code (plan 19.11, BD-041).

    python3 -I tools/recon/leaks.py run LOADS BILLING     print the answer, without its words
    python3 -I tools/recon/leaks.py --write | --check     make or compare the files in fixtures/recon

`morning_answer.json` is the answer for the invented morning. `drawn_*.json` are sixty loads that were drawn at random,
bills for them with random mistakes, and their answer: `crates/fconc-cli/tests/recon_run.rs` holds the command to both.
"""
import argparse
import collections
import copy
import datetime
from fractions import Fraction
import json
import math
from pathlib import Path
import random
import sys

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / "fixtures/recon"
MORNING = ROOT / "fixtures/tickets/morning.json"
MINUTE = 60_000_000
UNDER = ("ticket_not_billed", "charge_missing", "billed_short", "credit_too_large")
OVER = ("billed_over", "not_due", "no_such_ticket")


def money(cents):
    return f"{cents // 100}.{cents % 100:02d}"


def cents(text):
    whole = Fraction(text) * 100
    assert whole.denominator == 1 and whole >= 0
    return int(whole)


def span(dollars):
    """The cents below and above an exact amount."""
    return math.floor(dollars * 100), math.ceil(dollars * 100)


class Clock:
    def __init__(self, rows):
        self.rows = [(int(row["at_us"]), datetime.datetime.fromisoformat(row["local"])) for row in rows]

    def local(self, at):
        since, shown = max(row for row in self.rows if row[0] <= at)
        return shown + datetime.timedelta(microseconds=at - since)


def tickets(book):
    """One entry for each ticket and trip, with the events from the ticket's last print to the next one of its load."""
    found = []
    for load in book["loads"]:
        prints = [place for place, event in enumerate(load["events"]) if event["event"] == "Ticketed"]
        if not prints:
            continue
        whole = any(event["event"] == "Batched" for event in load["events"])
        state = {} if whole else inherited(book, load["load_id"])
        for number, place in enumerate(prints):
            until = prints[number + 1] if number + 1 < len(prints) else len(load["events"])
            begin = prints[number - 1] if number else 0
            for event in load["events"][begin:place]:
                if event["event"] in ("Ordered", "Allocated", "Arrived"):
                    state[event["event"]] = event
                if event["event"] == "Batched":
                    state["contact"] = int(event["first_contact_us"])
                    state["mass"] = sum(int(part["mass_ug"]) for part in event["components"])
                if event["event"] in ("WaterAdded", "AdmixtureAdded"):
                    state["mass"] += int(event["mass_ug"])
                if event["event"] == "Returned":
                    # It goes to another order, whose trip has not begun.
                    state["mass"] = int(event["mass_ug"])
                    state.pop("Arrived", None)
            own = load["events"][place:until]
            after = {event["event"]: event for event in own}
            arrived = after.get("Arrived", state.get("Arrived"))
            found.append({
                "load": load["load_id"], "id": own[0]["ticket_id"], "print": own[0], "after": after,
                "own": own if "Arrived" in after or not arrived else [arrived, *own],
                "order": state["Ordered"]["order_id"], "plant": state["Allocated"]["plant_id"],
                "arrived": arrived and int(arrived["at_us"]), "contact": state["contact"], "mass": state["mass"],
                "replaced": number + 1 < len(prints)})
    last = {entry["id"]: entry for entry in found}
    # A ticket that is printed again after its trip was over stands for two trips.
    kept = [entry for entry in found if last[entry["id"]] is entry or over(entry)]
    count = collections.Counter(entry["id"] for entry in kept)
    return [dict(entry, twice=count[entry["id"]] > 1) for entry in kept]


def over(entry):
    return bool(entry["after"].keys() & {"Discharged", "Rejected", "Returned"})


def inherited(book, load_id):
    """What a part of a divided load got from it."""
    for load in book["loads"]:
        for event in load["events"]:
            for child in event.get("children", ()):
                if child["load_id"] == load_id:
                    batches = [each for each in load["events"] if each["event"] == "Batched"]
                    contact = (int(batches[0]["first_contact_us"]) if batches
                               else inherited(book, load["load_id"])["contact"])
                    return {"mass": int(child["mass_ug"]), "contact": contact}
    raise KeyError(load_id)


def ended(entry):
    """`yes` with the volume, `no`, or `open`."""
    after = entry["after"]
    if entry["twice"]:
        return ("open", None)
    if "Discharged" in after:
        volume = after["Discharged"]["quantity"]
        return ("yes", Fraction(int(volume["thousandths"]), 1000)) if volume["unit"] == "yd3" else ("open", None)
    if "Rejected" in after:
        return ("open", None) if "PourStarted" in after else ("no", None)
    if "Returned" in after or "Split" in after or entry["replaced"]:
        return ("no", None)
    return ("open", None)


def covering(entry, billing, clock):
    """The contracts for a ticket's order on its day."""
    day = clock.local(int(entry["print"]["at_us"])).date().isoformat()
    return [each for each in billing["contracts"]
            if entry["order"] in each["orders"] and each["from"] <= day < each["until"]]


def size_fee(order, contract, trips):
    """The cents for a small order, `None` where nobody knows them, or nothing at all when the contract has no load.

    `trips` have their `end` and `contract`."""
    rule = contract["short_load"]
    counted = [entry for entry in trips if entry["order"] == order and entry["end"][0] != "no"]
    if not any(entry["contract"] == contract["contract_id"] for entry in counted):
        return ()
    size = sum(entry["end"][1] or 0 for entry in counted)
    if size >= Fraction(rule["below_yd3"]):
        return (0, 0)
    if any(entry["end"][0] == "open" or entry["contract"] != contract["contract_id"] for entry in counted):
        return None
    fee = small(rule, size)
    return None if fee is None else span(fee)


def small(rule, size):
    """The dollars for a small load or order, or nothing when the steps don't reach it."""
    if size >= Fraction(rule["below_yd3"]):
        return Fraction(0)
    if rule["usd_per_missing_yd3"] is not None:
        return (Fraction(rule["below_yd3"]) - size) * Fraction(rule["usd_per_missing_yd3"])
    return next((Fraction(step["usd"]) for step in rule["steps"] if size <= Fraction(step["up_to_yd3"])), None)


def due(entry, size, terms, clock):
    """For each charge the least and the most cents, or nothing where they are unknown, and the events that count."""
    day = clock.local(int(entry["print"]["at_us"])).date()
    dues = {}
    prices = [row for row in terms["prices"]
              if row["mix_code"] == entry["print"]["mix_code"] and datetime.date.fromisoformat(row["from"]) <= day]
    price = max(prices, key=lambda row: row["from"], default=None)
    dues["concrete"] = (price and span(size * Fraction(price["usd_per_yd3"])), ("Ticketed", "Discharged"))
    rule = terms["short_load"]
    if rule and rule["per"] == "load":
        fee = small(rule, size)
        dues["short_load"] = (None if fee is None else span(fee), ("Discharged",))
    if rule := terms["waiting"]:
        stood = Fraction(int(entry["after"]["Discharged"]["at_us"]) - entry["arrived"], MINUTE)
        over = stood - max(Fraction(rule["free_min"]), Fraction(rule["free_min_per_yd3"]) * size)
        rate = Fraction(rule["usd"]) / (60 if rule["per"] == "hour" else 1)
        amount = (0, 0) if over <= 0 else (span(math.floor(over) * rate)[0], span(math.ceil(over) * rate)[1])
        dues["waiting"] = (amount, ("Arrived", "Discharged"))
    if rule := terms["winter"]:
        today, first, end = day.strftime("%m-%d"), rule["from"], rule["until"]
        cold = first <= today < end if first <= end else today >= first or today < end
        dues["winter"] = (span(size * Fraction(rule["usd_per_yd3"])) if cold else (0, 0),
                          ("Ticketed", "Discharged") if cold else ("Ticketed",))
    if rule := terms["after_hours"]:
        when = clock.local(entry["arrived"])
        hour = when.strftime("%H:%M")
        odd = (when.weekday() == 5 and rule["saturday"] or when.weekday() == 6 and rule["sunday"]
               or rule["after"] is not None and hour >= rule["after"]
               or rule["before"] is not None and hour < rule["before"])
        fee = Fraction(rule["usd"]) * (size if rule["per"] == "yd3" else 1)
        dues["after_hours"] = (span(fee) if odd else (0, 0), ("Arrived",))
    if rule := terms["returned"]:
        back = entry["after"].get("Returned")
        amount = (0, 0)
        if back and back["reason_code"] == "Leftover" and entry["print"]["quantity"]["unit"] != "yd3":
            amount = None
        elif back and back["reason_code"] == "Leftover":
            volume = Fraction(int(entry["print"]["quantity"]["thousandths"]), 1000)
            share = min(Fraction(int(back["mass_ug"]), entry["mass"]), 1) * volume
            share = Fraction(math.floor(share * 1000 + Fraction(1, 2)), 1000)
            sizes = Fraction(math.floor(share * 4), 4), Fraction(math.ceil(share * 4), 4)
            fees = [Fraction(rule["usd"]) * (each if rule["per"] == "yd3" else 1) for each in sizes]
            start = Fraction(rule["from_yd3"])
            amount = (span(fees[0])[0] if sizes[0] >= start and sizes[0] > 0 else 0,
                      span(fees[1])[1] if sizes[1] >= start else 0)
        dues["returned"] = (amount, ("Ticketed", "Discharged", "Returned") if back else ("Discharged",))
    for row in terms["each_load"]:
        dues[row["charge"]] = (span(Fraction(row["usd"])), ("Discharged",))
    return dues


def answer(book, billing):
    clock = Clock(billing["clock"])
    trips = tickets(book)
    place = {entry["id"]: number for number, entry in enumerate(trips)}
    terms = {contract["contract_id"]: contract for contract in billing["contracts"]}
    for entry in trips:
        found = [each["contract_id"] for each in covering(entry, billing, clock)]
        assert len(found) < 2
        entry["contract"], entry["end"] = (found or [None])[0], ended(entry)
    lines = [dict(line, invoice=invoice["invoice_id"], number=number + 1)
             for invoice in billing["invoices"] for number, line in enumerate(invoice["lines"])]

    def account(entry, charge):
        """Where a line or a credit of a ticket counts, or nothing."""
        if entry["contract"] is None:
            return None
        rule = terms[entry["contract"]]["short_load"]
        if charge == "short_load" and rule and rule["per"] == "order":
            return ("order", entry["contract"], entry["order"]), charge
        return None if entry["end"][0] == "open" else (("ticket", entry["id"]), charge)

    dues, members = {}, collections.defaultdict(list)
    for entry in trips:
        if entry["contract"] is None:
            continue
        members["order", entry["contract"], entry["order"]].append(entry)
        members["ticket", entry["id"]] = [entry]
        if entry["end"][0] == "yes":
            for charge, told in due(entry, entry["end"][1], terms[entry["contract"]], clock).items():
                dues[("ticket", entry["id"]), charge] = told
    for key in list(members):
        rule = terms[key[1]]["short_load"] if key[0] == "order" else None
        if rule and rule["per"] == "order" and (fee := size_fee(key[2], terms[key[1]], trips)) != ():
            dues[key, "short_load"] = (fee, ("Discharged",))

    items, conceded, unsettled = [], [], []

    def item(kind, amount, entry, **more):
        side = "undercharged" if kind in UNDER else "overcharged" if kind in OVER else "ask"
        row = {"kind": kind, "side": side, "usd": None if amount is None else money(amount), "charge": None,
               "contract_id": entry and entry["contract"], "order_id": entry and entry["order"],
               "plant_id": entry and entry["plant"], "ticket_ids": [entry["id"]] if entry else [], "due_usd": None,
               "billed_usd": "0.00", "events": [], "invoice_lines": [], "credit_ids": []}
        row.update(more)
        items.append(row)

    def evidence(entries, names):
        return [{"load_id": entry["load"], "event": event["event"], "at_us": event["at_us"],
                 "local": clock.local(int(event["at_us"])).isoformat(timespec="seconds")}
                for entry in entries for event in entry["own"] if event["event"] in names]

    posted, loose = collections.defaultdict(list), collections.Counter()
    for line in lines:
        where = {"invoice_id": line["invoice"], "line": str(line["number"])}
        if line["ticket_id"] not in place:
            item("no_such_ticket", cents(line["usd"]), None, charge=line["charge"], ticket_ids=[line["ticket_id"]],
                 billed_usd=money(cents(line["usd"])), invoice_lines=[where])
        elif key := account(trips[place[line["ticket_id"]]], line["charge"]):
            posted[key].append((cents(line["usd"]), where))
        else:
            loose[line["ticket_id"]] += cents(line["usd"])
    for number, entry in enumerate(trips):
        if entry["end"][0] == "open" or entry["contract"] is None:
            # Of a ticket's two trips the last one shows what was billed.
            billed = loose[entry["id"]] if place[entry["id"]] == number else 0
            unsettled.append({"load_id": entry["load"], "ticket_id": entry["id"], "charge": None,
                              "billed_usd": money(billed)})
    settled = collections.defaultdict(list)
    for credit in billing["credits"]:
        amount, name = cents(credit["usd"]), credit["credit_id"]
        entry = trips[place[credit["ticket_id"]]] if credit["ticket_id"] in place else None
        both = [each for each in trips if each["id"] == credit["ticket_id"]]
        more = {"charge": credit["charge"], "ticket_ids": [credit["ticket_id"]], "credit_ids": [name]}
        key = entry and account(entry, credit["charge"])
        if entry is None:
            item("credit_not_borne_out", amount, entry, **more)
        elif credit["cause"] is None:
            item("credit_without_cause", amount, entry, **more)
        elif credit["cause"] == "goodwill" or credit["cause"] == "late" and any(map(is_late, both)):
            conceded.append({"credit_id": name, "ticket_id": credit["ticket_id"], "charge": credit["charge"],
                             "usd": money(amount), "cause": credit["cause"]})
        elif credit["cause"] == "late" or credit["cause"] == "rejected" and not any("Rejected" in each["after"]
                                                                                    for each in both):
            item("credit_not_borne_out", amount, entry, **more)
        elif key is None:
            same = [cents(line["usd"]) for line in lines
                    if (line["ticket_id"], line["charge"]) == (credit["ticket_id"], credit["charge"])]
            unsettled.append({"load_id": entry["load"], "ticket_id": entry["id"], "charge": credit["charge"],
                              "billed_usd": money(sum(same))})
        else:
            most = dues.get(key, ((0, 0), ()))[0]
            charged = sum(row[0] for row in posted[key])
            if credit["cause"] == "over_billed" and most is not None and charged <= most[1]:
                item("credit_not_borne_out", amount, entry, **more)
            else:
                settled[key].append((amount, name))

    named = {line["ticket_id"] for line in lines} | {credit["ticket_id"] for credit in billing["credits"]}
    forgotten = collections.defaultdict(list)
    keys = sorted({key for book_of in (dues, posted, settled) for key in book_of if book_of[key]},
                  key=lambda key: (key[0][0] == "order", key))
    for key in keys:
        entries = members[key[0]]
        told, names = dues.get(key, ((0, 0), ("Ticketed", "Rejected", "Returned")))
        billed = sum(row[0] for row in posted[key])
        if told is None:
            unsettled.append({"load_id": entries[0]["load"], "ticket_id": entries[0]["id"], "charge": key[1],
                              "billed_usd": money(billed)})
            continue
        if key[0][0] == "ticket" and key in dues and key[0][1] not in named:
            forgotten[key[0][1]].append(told)
            continue
        net = billed - sum(row[0] for row in settled[key])
        if told[0] <= net <= told[1]:
            continue
        if net < told[0]:
            kind = ("credit_too_large" if billed >= told[0] else
                    "billed_short" if posted[key] else "charge_missing")
            amount = told[0] - net
        else:
            kind, amount = "billed_over" if told[1] else "not_due", net - told[1]
        item(kind, amount, entries[0], charge=key[1], ticket_ids=[entry["id"] for entry in entries],
             due_usd={"least": money(told[0]), "most": money(told[1])}, billed_usd=money(billed),
             events=evidence(entries, names), invoice_lines=[row[1] for row in posted[key]],
             credit_ids=[row[1] for row in settled[key]])
    for ticket, owed in sorted(forgotten.items(), key=lambda pair: place[pair[0]]):
        least, most = (sum(told[end] for told in owed) for end in (0, 1))
        if most:
            entry = trips[place[ticket]]
            item("ticket_not_billed", least, entry, due_usd={"least": money(least), "most": money(most)},
                 events=evidence([entry], ("Ticketed", "Arrived", "Discharged", "Returned")))
    for entry in trips:
        if entry["after"].get("Returned", {}).get("reason_code") == "Uncoded":
            item("return_without_reason", None, entry, events=evidence([entry], ("Returned",)))
    parts = {child["load_id"] for load in book["loads"] for event in load["events"]
             for child in event.get("children", ())}
    for load in book["loads"]:
        names = {event["event"] for event in load["events"]}
        if not names & {"Ticketed", "Split"} and ("Batched" in names or load["load_id"] in parts):
            unsettled.append({"load_id": load["load_id"], "ticket_id": None, "charge": None, "billed_usd": "0.00"})
    items.sort(key=lambda row: place.get(row["ticket_ids"][0], len(trips)))
    unsettled.sort(key=lambda row: place.get(row["ticket_id"], len(trips)))
    return {"summary": summary(trips, lines, billing, items, conceded, unsettled),
            "contracts": [dict(contract_id=name, **sums(trips, items, conceded, lambda e, n=name: e["contract"] == n,
                                                        lambda row, n=name: row["contract_id"] == n))
                          for name in sorted(terms)],
            "plants": [dict(plant_id=name, **sums(trips, items, conceded, lambda e, n=name: e["plant"] == n,
                                                  lambda row, n=name: row["plant_id"] == n))
                       for name in sorted({entry["plant"] for entry in trips})],
            "items": items, "conceded": conceded, "unsettled": unsettled}


def is_late(entry):
    """Whether discharge began or ended after the limit that the ticket states."""
    limit = entry["print"]["discharge_limit"]
    if limit["limit_revolutions"] is not None or limit["clock"] != "FirstContact":
        raise NotImplementedError("only time from first contact is compared here")
    times = [int(entry["after"][name]["at_us"]) for name in ("PourStarted", "Discharged") if name in entry["after"]]
    return any(at - entry["contact"] > int(limit["limit_min"]) * MINUTE for at in times)


def sums(trips, items, conceded, has, belongs):
    delivered = [entry["end"][1] for entry in trips if entry["end"][0] == "yes" and has(entry)]
    by_id = {entry["id"]: entry for entry in trips}

    def total(kinds):
        return money(sum(cents(row["usd"]) for row in items if row["usd"] and belongs(row) and kinds(row["kind"])))
    given = sum(cents(row["usd"]) for row in conceded if has(by_id[row["ticket_id"]]))
    volume = f"{float(sum(delivered)):.3f}".rstrip("0").rstrip(".")
    return {"delivered": str(len(delivered)), "yd3": volume,
            "undercharged_usd": total(lambda kind: kind in UNDER),
            "overcharged_usd": total(lambda kind: kind in OVER),
            "to_ask_usd": total(lambda kind: kind not in UNDER + OVER), "conceded_usd": money(given)}


def summary(trips, lines, billing, items, conceded, unsettled):
    whole = sums(trips, items, conceded, lambda entry: True, lambda row: True)
    size = sum(entry["end"][1] for entry in trips if entry["end"][0] == "yes")
    # Tenths of a cent, half up.
    each = size and math.floor(Fraction(cents(whole["undercharged_usd"]) * 10) / size + Fraction(1, 2))
    return {"tickets": str(len({entry["id"] for entry in trips})), **whole,
            "undercharged_usd_per_yd3": f"{each // 1000}.{each % 1000:03d}" if size else None,
            "billed_usd": money(sum(cents(line["usd"]) for line in lines)),
            "credited_usd": money(sum(cents(credit["usd"]) for credit in billing["credits"])),
            "items": str(len(items)), "unsettled": str(len(unsettled))}


def identity(kind, number):
    return f"{kind}:{1:016x}{number:016x}"


class Story:
    """The events of one load."""

    def __init__(self, at):
        self.at, self.prints, self.events = at, 0, []

    def happens(self, name, wait, **more):
        self.at += round(wait * MINUTE)
        self.events.append({"at_us": str(self.at), "revolutions": None, "event": name, **more})


def draw(seed, count=60):
    """A valid story of `count` loads at random, and bills for them that are right but for random mistakes."""
    dice = random.Random(seed)
    morning = json.loads(MORNING.read_text())
    load = next(each for each in morning["loads"] if each["load_id"].endswith("1f"))
    batched = next(event for event in load["events"] if event["event"] == "Batched")
    printed = next(event for event in load["events"] if event["event"] == "Ticketed")
    start = int(datetime.datetime(2026, 1, 1, tzinfo=datetime.UTC).timestamp()) * 1_000_000
    year = 365 * 86_400_000_000
    mixes = []
    for code in ("4000-AE", "5000", "FLOW"):
        mixes.append(dict(copy.deepcopy(morning["mixes"][1]), code=code, from_us=str(start), until_us=str(start + year)))
    limit = {"source": "Purchaser", "source_id": None, "edition": "C94-21", "clock": "FirstContact",
             "edition_id": printed["discharge_limit"]["edition_id"], "valid_from_us": str(start),
             "valid_until_us": str(start + year), "limit_min": "90", "limit_revolutions": None}
    next_id = iter(range(1, 10_000))
    plants = [identity("plant", next(next_id)) for _ in range(2)]
    # The last order is a small one under two contracts.
    *orders, apart = [identity("order", next(next_id)) for _ in range(19)]
    # Bidders' decimals differ, so the prices have two to four.
    prices = ("121.50", "138", "146.375", "157.2505")
    contracts = []
    for number, name in enumerate(("A", "B", "C", "D")):
        own = orders[4 * number:4 * number + 4] + [apart] * (number == 0)
        by_step = dice.random() < 0.5
        contracts.append({
            "contract_id": name, "orders": own, "from": "2026-01-01", "until": "2026-12-20",
            "prices": [{"mix_code": code, "from": day, "usd_per_yd3": dice.choice(prices)}
                       for code in ("4000-AE", "5000") for day in ("2026-01-01", "2026-06-01")],
            "short_load": None if number == 3 else {
                "per": ("order", "load", "order")[number], "below_yd3": "6",
                "steps": [{"up_to_yd3": top, "usd": fee} for top, fee in
                          (("2.75", "100"), ("3.75", "75"), ("4.75", "50"), ("5.75", "25"))] if by_step else [],
                "usd_per_missing_yd3": None if by_step else "40"},
            "waiting": {"free_min": dice.choice(("0", "30")), "free_min_per_yd3": dice.choice(("5", "3.5")),
                        "usd": ("2", "100")[number % 2], "per": ("minute", "hour")[number % 2]},
            "winter": {"from": "12-01", "until": "04-01", "usd_per_yd3": "5"} if number != 1 else None,
            "after_hours": {"after": "15:30", "before": "06:00" if number else None, "saturday": True,
                            "sunday": number != 2, "usd": "7.25", "per": ("load", "yd3")[number % 2]},
            "returned": {"from_yd3": ("0", "1")[number % 2], "usd": "60", "per": ("yd3", "load")[number // 2]},
            "each_load": [{"charge": "haul", "usd": "25"}] * (number != 3)})
    # The first contract is followed by another one for the same orders.
    contracts[0]["until"] = "2026-07-01"
    contracts.append(dict(copy.deepcopy(contracts[0]), contract_id="E", **{"from": "2026-07-01", "until": "2026-12-20"}))
    loads = []
    away = {"code": "Disposal", "permit": None}

    def ordered(story, order, wait):
        story.happens("Ordered", wait, order_id=order, rev="1", customer_id=None, project_id=None)

    def seat(story):
        story.happens("Allocated", 5, plant_id=dice.choice(plants), truck_id=identity("truck", next(next_id)),
                      driver_id=identity("driver", next(next_id)))

    def ticket(story, volume, number=None):
        """Prints a ticket, under a number that it had before or a new one."""
        story.prints += 1
        number = number or identity("ticket", next(next_id))
        story.happens("Ticketed", 1, ticket_id=number, rev=str(story.prints), mix_version_id=printed["mix_version_id"],
                      mix_code=dice.choice(("4000-AE", "4000-AE", "5000", "FLOW")),
                      quantity={"thousandths": str(volume), "unit": "m3" if dice.random() < 0.06 else "yd3"},
                      discharge_limit=limit, e_ticket_ref=None)
        return number

    def again(story, volume, number, chance):
        """Perhaps the ticket is printed once more."""
        if dice.random() < chance:
            return ticket(story, volume, number if dice.random() < 0.5 else None)
        return number

    def on(story, order, volume, mass, number):
        """The rest of what an order did not take goes to another one, half of the time under the old number."""
        other = dice.choice([each for each in orders if each != order])
        story.happens("Returned", 5, mass_ug=str(mass), reason_code="Leftover",
                      disposition={"code": "Reassign", "order_id": other})
        ordered(story, other, 1)
        trip(story, other, volume, mass, ticket(story, volume, number if dice.random() < 0.5 else None))

    def trip(story, order, volume, mass, number):
        story.happens("Departed", 2)
        fate = dice.random()
        if fate < 0.05:
            return story.happens("Returned", 20, mass_ug=str(mass), reason_code="OrderCancelled", disposition=away)
        if fate < 0.09:
            return None
        if fate < 0.15 and volume >= 5000:
            halves = (volume // 2, volume - volume // 2), (mass // 2, mass - mass // 2)
            parts = [(identity("load", next(next_id)), *half) for half in zip(*halves)]
            story.happens("Split", 1, children=[{"load_id": part, "mass_ug": str(own)} for part, _, own in parts])
            for part, size, own in parts:
                half = Story(story.at)
                loads.append({"load_id": part, "events": half.events})
                ordered(half, order, 1)
                seat(half)
                trip(half, order, size, own, ticket(half, size))
            return None
        story.happens("Arrived", dice.uniform(8, 40))
        number = again(story, volume, number, 0.1)
        if fate < 0.24:
            story.happens("Rejected", 4, reason={"code": "PastTerm"})
            if fate < 0.18:
                return on(story, order, volume, mass, number)
            return story.happens("Returned", 2, mass_ug=str(mass), reason_code="SiteRejected",
                                 disposition={"code": "AggregateReclaim"})
        story.happens("PourStarted", dice.choice((2, 9.5, 31)))
        if fate < 0.27:
            return story.happens("Rejected", 7, reason={"code": "PastTerm"})
        left = dice.choice([each for each in (0, 0, 0, 0, 300, 500, 1250) if each < volume])
        story.happens("Discharged", dice.uniform(10, 55), quantity={
            "thousandths": str(volume - left), "unit": "m3" if fate > 0.97 else "yd3"})
        if left and dice.random() < 0.3:
            return on(story, order, left, mass * left // volume, number)
        if left:
            story.happens("Returned", 5, mass_ug=str(mass * left // volume),
                          reason_code=dice.choice(("Leftover", "Leftover", "Leftover", "Uncoded")),
                          disposition={"code": "AggregateReclaim"})
        return None

    def batch(at, order, volume):
        """A load in its truck, and its mass."""
        story = Story(at)
        loads.append({"load_id": identity("load", next(next_id)), "events": story.events})
        ordered(story, order, 0)
        seat(story)
        story.happens("Batched", 5, batch_id=identity("batch", next(next_id)), scale_id="scale 1",
                      first_contact_us=str(story.at),
                      components=[dict(part, mass_ug=str(int(part["mass_ug"]) * volume // 9000))
                                  for part in batched["components"]])
        return story, sum(int(part["mass_ug"]) for part in story.events[-1]["components"])

    for _ in range(count):
        at = start + dice.randrange(355 * 24 * 60) * MINUTE + dice.randrange(60) * 1_000_000
        volume, order = dice.choice((2500, 3750, 5000, 5750, 8000, 9250, 10000)), dice.choice(orders)
        story, mass = batch(at, order, volume)
        if dice.random() < 0.04:
            story.happens("Returned", 9, mass_ug=str(mass), reason_code="OrderCancelled", disposition=away)
        else:
            trip(story, order, volume, mass, again(story, volume, ticket(story, volume), 0.12))
    # Noon in Greenwich on June 30 and on July 1.
    for day in (180, 181):
        story, _ = batch(start + (day * 24 + 12) * 60 * MINUTE, apart, 2500)
        ticket(story, 2500)
        for name in ("Departed", "Arrived", "PourStarted"):
            story.happens(name, 5)
        story.happens("Discharged", 20, quantity={"thousandths": "2500", "unit": "yd3"})
    book = {"schema": "FMT-LOADEV-1", "world": "Sim", "mixes": mixes, "loads": loads}
    # Central time, with its two changes of 2026.
    utc = [datetime.datetime(2025, 12, 1, 6), datetime.datetime(2026, 3, 8, 8), datetime.datetime(2026, 11, 1, 7)]
    clock = [{"at_us": str(int(at.replace(tzinfo=datetime.UTC).timestamp()) * 1_000_000),
              "local": (at - datetime.timedelta(hours=hours)).isoformat(timespec="minutes")}
             for at, hours in zip(utc, (6, 5, 6))]
    billing = {"schema": "fconc.recon.billing.v1", "world": "Sim", "clock": clock, "contracts": contracts, "invoices": [],
               "credits": []}
    billing["invoices"], billing["credits"] = bills(book, billing, dice)
    return book, billing


def bills(book, billing, dice):
    """Lines that charge what an answer without any says is due, and then mistakes."""
    clock, rows, credits = Clock(billing["clock"]), [], []

    def line(ticket, charge, amount):
        rows.append({"ticket_id": ticket, "charge": charge, "quantity": "1", "usd_each": money(amount),
                     "usd": money(amount)})
    for entry in tickets(book):
        entry["end"], contract = ended(entry), next(iter(covering(entry, billing, clock)), None)
        if entry["end"][0] != "yes" or contract is None or dice.random() < 0.08:
            if dice.random() < 0.3:
                line(entry["id"], "concrete", 90_000)
            continue
        for charge, (told, _) in due(entry, entry["end"][1], contract, clock).items():
            chance = dice.random()
            if told is None or not told[1] or chance < 0.08:
                if chance < 0.04:
                    line(entry["id"], charge, 4_000)
                continue
            wrong = dice.choice((-1_250, 900, -1, 1)) if chance > 0.88 else 0
            line(entry["id"], charge, max(0, dice.choice(told) + wrong))
            if chance > 0.97:
                line(entry["id"], charge, told[1])
    line(identity("ticket", 9_999), "concrete", 50_000)
    line(rows[0]["ticket_id"], "washing", 1_500)
    line(rows[1]["ticket_id"], "short_load", 5_000)
    causes = ("rejected", "late", "over_billed", "goodwill", None)
    for number, row in enumerate(dice.sample(rows, 24)):
        amount = dice.choice((cents(row["usd"]), 900, 2_000))
        credits.append({"credit_id": f"K-{number + 1}", "ticket_id": row["ticket_id"], "charge": row["charge"],
                        "usd": money(amount), "cause": causes[number % 5]})
    invoices = [{"invoice_id": f"I-{number + 1}", "lines": rows[number::7]} for number in range(7)]
    return invoices, credits


def files():
    """Every generated file and its text."""
    book, billing = draw(7)
    morning = json.loads((FOLDER / "morning.json").read_text())

    def compact(value):
        return json.dumps(value, separators=(",", ":")) + "\n"
    return {"morning_answer.json": json.dumps(answer(json.loads(MORNING.read_text()), morning), indent=1) + "\n",
            "drawn_loads.json": compact(book), "drawn_billing.json": compact(billing),
            "drawn_answer.json": compact(answer(book, billing))}


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("words", nargs="*")
    args = parser.parse_args(argv)
    if len(args.words) == 3 and args.words[0] == "run":
        book, billing = (json.loads(Path(path).read_text()) for path in args.words[1:])
        print(json.dumps(answer(book, billing), indent=1))
        return 0
    if args.words or args.write == args.check:
        parser.error("use run LOADS BILLING, --write or --check")
    stale = [name for name, text in files().items()
             if not (FOLDER / name).exists() or (FOLDER / name).read_text() != text]
    if args.write:
        for name, text in files().items():
            (FOLDER / name).write_text(text)
    print(f"{len(stale)} of {len(files())} files {'written' if args.write else 'differ'}", *stale)
    return 1 if args.check and stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
