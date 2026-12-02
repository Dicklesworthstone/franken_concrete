#!/usr/bin/env python3
"""Record archive/forecasts/request.toml into a portable PPI tape directory for replay."""
import argparse
import datetime as dt
import functools
import os
from pathlib import Path
import sys
import tempfile
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
import preledger as pl


def pinned(path, expected):
    if not isinstance(expected, str) or not pl.DIGEST.fullmatch(expected):
        raise ValueError("expected a lowercase SHA-256 pin")
    data = path.read_bytes()
    if pl.sha(data) != expected:
        raise ValueError(f"{path.name} differs from its pinned SHA-256")
    return data


def object_bytes(directory, digest, suffix):
    if not isinstance(digest, str) or not pl.DIGEST.fullmatch(digest):
        raise ValueError("invalid evidence digest")
    return pinned(directory / (digest + suffix), digest)


def stage_evidence(archive, output, receipts, *, new_receipt=None, sealed=None):
    """Copy only reachable receipt and reviewed harness bytes, so the output replays on its own."""
    for reference in sorted(receipts):
        if sealed is not None and reference == sealed["sha256"]:
            # The witnessed lane record pins a different harness from the legacy --design rehearsal.
            data = pinned(pl.ROOT / sealed["path"], reference)
            harness = sealed["script_sha256"]
            source = object_bytes(pl.ROOT / "archive/forecasts/inference-size", harness, ".py")
        else:
            data = object_bytes(archive, reference, ".json")
            harness = pl.parse_json(data)["script_sha256"]
            if not isinstance(harness, str) or harness not in pl.binding.HARNESSES:
                raise ValueError("size receipt names an unreviewed forecast-size harness")
            if reference == new_receipt and not (archive / (harness + ".py")).exists():
                source = pinned(pl.HERE / "forecast_size.py", harness)
            else:
                source = object_bytes(archive, harness, ".py")
        pl.binding.publish(output, harness + ".py", source)
        pl.binding.publish(output, reference + ".json", data)


def record_request(request_path, output, now):
    """Publish only after full replay. A failed request leaves the destination reusable."""
    if output.exists() and any(output.iterdir()):
        raise ValueError("select an empty output directory for the forecast bundle")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temporary:
        stage = Path(temporary) / "bundle"
        stage.mkdir()
        tape = stage_request(request_path, stage, now)
        os.replace(stage, output)
    return output / tape.name


def stage_request(request_path, output, now):
    request = tomllib.loads(request_path.read_text())
    archive = request_path.parent
    day1 = request.get("day1", False)
    if type(day1) is not bool:
        raise ValueError("day1 must be a TOML boolean")
    spec_pin = request.get("test_spec_sha256")
    receipt_pin = request.get("size_receipt_sha256")
    if (spec_pin is None) != (receipt_pin is None):
        raise ValueError("test_spec_sha256 and size_receipt_sha256 must be pinned together")
    if day1 and spec_pin is not None:
        raise ValueError("day1 and explicit specification pins are mutually exclusive")
    spec = pl.parse_json(object_bytes(archive / "test-specs", spec_pin, ".json")) if spec_pin is not None else None
    if spec_pin is not None and not isinstance(spec, dict):
        raise ValueError("pinned test specification must be an object")
    committed = archive / "rl-con-03.jsonl"
    prior = request.get("prior_tape_sha256")
    tape = output / committed.name
    receipts = set()
    uses_seal = day1 or (spec is not None and spec.get("schema") == "FCST-DAY1-1")
    if committed.exists():
        original = pinned(committed, prior)
        for line in original.splitlines():
            registration = pl.parse_json(line)["registration"]
            ref = registration["size_receipt"]
            if ref is not None:
                if not isinstance(ref, str) or not pl.DIGEST.fullmatch(ref):
                    raise ValueError("invalid prior tape size receipt digest")
                receipts.add(ref)
                prior_spec = registration.get("test_spec")
                uses_seal |= isinstance(prior_spec, dict) and prior_spec.get("schema") == "FCST-DAY1-1"
        tape.write_bytes(original)
    elif prior is not None:
        raise ValueError("the request pins a prior tape that is missing")
    previous = set(receipts)
    if receipt_pin is not None:
        if not isinstance(receipt_pin, str) or not pl.DIGEST.fullmatch(receipt_pin):
            raise ValueError("invalid requested size receipt digest")
        receipts.add(receipt_pin)
    sealed = pl.day1_timeline()[0][1]["size_receipt"] if uses_seal else None
    if day1:
        receipts.add(sealed["sha256"])
    evidence = output / "inference-size"
    stage_evidence(archive / "inference-size", evidence, receipts,
                   new_receipt=receipt_pin if receipt_pin not in previous else None, sealed=sealed)
    receipt = object_bytes(evidence, receipt_pin, ".json") if receipt_pin is not None else None
    pl.append(tape, request["snapshot_sha256"], request["target"], pl.instant(request["release_at"]), now,
              test_spec=spec, size_receipt=receipt, day1=day1)
    if not pl.read_tape(tape, functools.lru_cache(maxsize=16)(pl.load_snapshot)):
        raise ValueError("empty PPI tape")
    return tape


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--request", type=Path, default=pl.ROOT / "archive/forecasts/request.toml")
    args = parser.parse_args()
    try:
        tape = record_request(args.request, args.output, lambda: dt.datetime.now(dt.timezone.utc))
        digest = pl.sha(tape.read_bytes())
        print(f"Tape SHA-256 {digest}")
        if "GITHUB_ENV" in os.environ:
            with open(os.environ["GITHUB_ENV"], "a") as env:
                print(f"TAPE_SHA256={digest}", file=env)
        print(tape.read_text(), end="")
    except (OSError, ValueError, TypeError, KeyError) as err:
        parser.exit(getattr(err, "exit_class", 2), f"record_ppi_request: {err}\n")
