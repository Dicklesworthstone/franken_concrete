# Week-1 BLS forecast tape

`preledger.py` records forecasts for RL-CON-03 from a local, timestamped BLS snapshot in the first-print manifest. Each run writes one month of forecasts for WPU1322 and WPU1331–WPU1335. Use a POSIX filesystem with advisory locking and atomic rename for the tape.

Supply the SHA-256 of a successful BLS capture, the next reference month after the last index in that capture, and the UTC time on the posted BLS release calendar. The operator supplies the release time. The writer derives the cutoff 48 hours earlier and takes the actual recording time from the system clock.

```sh
python3 -I tools/week1/preledger.py record --snapshot "$BLS_SNAPSHOT_SHA256" \
    --target "$REFERENCE_MONTH" --release-at "$POSTED_RELEASE_UTC" /path/to/ppi.jsonl
python3 -I tools/week1/preledger.py verify /path/to/ppi.jsonl
python3 -I tools/week1/test_preledger.py
```

The forecast target is the log of the ratio of two consecutive monthly index values, measured from the target month's first release. Historical indices used to form the prediction come from one snapshot, which may include previously revised inputs. The writer requires thirteen consecutive published indices ending immediately before the target month. It excludes annual averages and non-lane series.

Each series has two protocols, both scored by an equally weighted sum of pinball losses at levels 0.1, 0.5, and 0.9.

- The empirical protocol sorts the twelve trailing monthly log changes and takes their 2nd, 6th and 11th order statistics.
- The seasonal-naive NULL-0 comparator uses the log change twelve months before the target for every quantile. Its predictive distribution is a point mass.

The script evaluates the log ratio with 50-digit decimal arithmetic and rounds predictions half-even to twelve decimal places. Each JSONL row stores canonical decimal strings, the input and script SHA-256, both clocks, the protocol and the score. Its SHA-256 covers the complete registration object as sorted compact ASCII JSON without a trailing newline.

The entire twelve-row batch is published atomically. Repeating a registration preserves the original timestamps and bytes. Changing the snapshot or release time for the same target is refused. Verification replays the forecast from captured bytes and checks the wire encoding, digest, batch completeness and derived fields. Proof of when a row existed comes from the external witness below, not from the tape.

Each row's `counted` field records its state when it was written: `Unwitnessed` on time, `Late` at or beyond cutoff. The tape is never rewritten, so a later witness does not change that field. All rows contribute zero to a skill count, because no inference-size receipt is sealed with any registration (GATE-FCST-SIZE-01). This is the unsealed Week-1 writer for one lane. The inference-size gate, additional lanes and ledger import are separate remaining work.

## Witness each registration (RFC 3161)

The owner chose an RFC 3161 timestamp authority for OPEN-FCST-1 on 2026-12-01 (`registries/owner_decisions.toml`). `witness.py` sends each registration's SHA-256 to the TSA as the message imprint, with a random nonce. Only that digest leaves the machine. It checks the signed token at once and appends it to `<tape>.witness.jsonl` beside the tape:

```
python3 -I tools/week1/witness.py stamp --tsa digicert archive/forecasts/rl-con-03.jsonl
python3 -I tools/week1/witness.py verify archive/forecasts/rl-con-03.jsonl
```

`verify` needs only the Python standard library. It re-checks every token from its bytes:

- the imprint and nonce;
- the CMS signed attributes and the RSA signature;
- the timestamping EKU and the CA flag of every issuer;
- the chain to the root pinned by SHA-256 in `tools/week1/tsa/`;
- validity at genTime.

A registration is witnessed when its `recorded_at` <= genTime + accuracy < `information_cutoff`. `stamp` skips registrations that already have a token from that TSA.

DigiCert (`http://timestamp.digicert.com`, root DigiCert Trusted Root G4) is the only TSA configured. FreeTSA's 2026 signing key is ECDSA P-384, which this RSA-only verifier does not check. Revocation is not checked, and neither is the ESS signing-certificate attribute that `openssl ts -verify` requires. A witness is necessary for a registration to count, but not sufficient.

The 12 RL-CON-03 registrations were stamped on 2026-12-01. Their cutoff is 2026-12-13T13:30Z. `openssl ts -verify` against the same pinned root accepts all 12 tokens.

## Record a public batch on GitHub

`archive/forecasts/request.toml` pins the target, posted release and snapshot. A change to this request on
`main` runs the writer on GitHub. The workflow starts from the existing committed tape when present, verifies
the complete batch, uploads the public JSONL, and checks that the Rust journal can replay the same bytes.
It has read-only repository permissions. The workflow log includes the tape's SHA-256. The recording time
comes from the runner clock. A GitHub run supplies no external witness token or skill credit.

For subsequent requests, pin the SHA-256 of the currently committed tape in `prior_tape_sha256`.
The recorder checks this pin before appending or accepting an idempotent retry.
