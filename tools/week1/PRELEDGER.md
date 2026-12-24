# Week-1 BLS forecast tape

`preledger.py` records forecasts for RL-CON-03 from a local, timestamped BLS snapshot in the first-print manifest. Each run writes one month of forecasts for WPU1322 and WPU1331–WPU1335. Use a POSIX filesystem with advisory locking and atomic rename for the tape.

Supply the SHA-256 of a successful BLS capture, the next reference month after the last index in that capture, and the UTC time on the posted BLS release calendar. The operator supplies the release time, and it must equal the target's entry in `preledger.py`'s `RELEASES`, which is transcribed from BLS's PPI schedule (October 2026 to November 2027, 08:30 ET). The writer and the reader both refuse any other time (222), and they refuse a target the table lacks. A release time that the row could choose would set a later cutoff. A registration made after the real release could then be witnessed "before its cutoff" (PX-FCST-01). The writer derives the cutoff 48 hours earlier and takes the actual recording time from the system clock.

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

Each row's `counted` field records its state when it was written: `Unwitnessed` on time, `Late` at or beyond cutoff. The tape is never rewritten, so a later witness does not change that field. The existing public registrations contribute zero to skill counts. The first 12 BLS rows were written without an inference specification or size receipt. The lane-level Day-1 TestSpecs sealed on 2026-12-01 are described under Day-1 TestSpecs below.

## Rehearse a monthly primary-lane test

Supply a candidate design to evaluate the six forecast-size regimes with its actual analysis window, series
count, horizon-aware Bartlett bandwidth and target alternative. For example, the following is a candidate
design for the six-series BLS panel. Its `delta_min_sd` is in standard deviations of the monthly mean loss
differential. The equally weighted loss differential is the seasonal-naive baseline loss less the candidate
forecast loss, so a positive value favors the candidate.

```json
{"lane":"RL-CON-03","test":"DM-HAC-Bartlett","test_family":"FixedSingleLook","sample_unit":"calendar_month","analysis_month":24,"horizon_months":1,"hac_lag":3,"alpha":"1/120","delta_min_sd":"0.3","series":["WPU1322","WPU1331","WPU1332","WPU1333","WPU1334","WPU1335"]}
```

```sh
python3 -I -S tools/week1/forecast_size.py --design design.json --seed 1 > size.json
```

The receipt carries the design, calibrated critical value and power in each regime. Exit 4 means a fresh null
simulation exceeded the exact binomial band. The historical no-design invocation still rehearses the 24-month,
19-district fixture. This command rehearses candidates; the owner chooses the protocol before registration.

To compute the corresponding descriptive statistic for a completed window, pass `--design design.json
--panel losses.json`. The panel object has `lane`, `sample_unit`, `time_units`, and a `months` array of
consecutive `{"month":"YYYY-MM","loss_differences":{...}}` rows. Each map supplies all design series as decimal
strings, or the entire map is `null` for a missing month. Missing months retain their calendar positions in the
HAC lag calculation. A declared count of panel cells or an effective sample size refuses with FCONC-REF-246
(exit 3). The output carries the observed and calendar-month counts and gives zero skill credit.

### Bind the witnessed Day-1 design to a new BLS forecast

```sh
python3 -I -S tools/week1/preledger.py record --snapshot "$BLS_SNAPSHOT_SHA256" \
  --target "$REFERENCE_MONTH" --release-at "$POSTED_RELEASE_UTC" \
  --day1 /path/to/ppi.jsonl
python3 -I -S tools/week1/preledger.py verify /path/to/ppi.jsonl
```

The registration records the complete RL-CON-03 TestSpec effective at its clock and the SHA-256 of the
lane's size receipt. Both recording and replay verify the authoritative Day-1 record, its bound tape prefix,
the receipt and the RFC 3161 evidence. The base and amendment each take effect at the upper bound of
their verified timestamp interval, including its precision. A retry uses the original registration clock.
Registration still needs to precede the forecast's own information cutoff. Witnessing the new row and
assessing forecast skill are subsequent operations.

For explicit file inputs, `--test-spec` and `--size-receipt` must match the effective specification and the
exact archived receipt. Historical rows recorded before the first Day-1 witness can replay their independent
pre-seal rehearsal from the sibling `inference-size/` directory. Its archived files must match their hashes.
Independent reruns require exact counts, decisions and field types, with relative tolerance of 1e-9 for
floating-point results.

## Replay the PPI batch and inspect incoming observations

```sh
tape=archive/forecasts/rl-con-03.jsonl
pin=$(shasum -a 256 "$tape" | cut -d' ' -f1)
python3 -I tools/week1/ppi_observations.py "$tape" "$pin" --target 2026-11
python3 -I tools/week1/ppi_observations.py "$tape" "$pin" --target 2026-11 --replay > /tmp/ppi-panel.json
fconc forecast replay --input /tmp/ppi-panel.json
```

The tape grows by twelve rows a month, so the example computes the pin. To detect a changed tape, use a SHA-256 you
kept yourself; the first batch alone, recorded on November 30, is
`d02e3247a00b9c71d8c4ba32adc512276b51413a88fe4296763bb8dff4b8a472`. The audit verifies registrations, their timestamp sidecar and archived BLS API responses.
For each successful dated poll it shows which target indices were visible. When both indices are present, it
computes the log change from that response and rounds half-even to twelve decimal places. For a pair witnessed
before cutoff it also reports exact candidate and baseline weighted pinball losses. Later captures keep their own
digest, operands and losses so revisions can be inspected.

A BLS poll also captures the official monthly Detailed Report workbook and its dated news release for the
latest registered reference month in the API. To retrieve a particular edition independently of the API, run

```sh
python3 -I tools/week1/capture.py --ppi-edition 2026-11
```

The original-edition resolver checks the news release's reference month and embargo time against the
registered schedule. It verifies the workbook cover, link to that news release, Table 9's NSA commodity
codes and adjacent month headers. The two displayed index levels come from the same workbook. On the
published October 2026 edition, for example, ready-mix concrete goes from 395.309 to 394.843.
Source: U.S. Bureau of Labor Statistics, [PPI Detailed Report archive](https://www.bls.gov/ppi/detailed-report/).

For paired settlement the workbook must have been captured on release day in New York, with a release-day
HTTP Last-Modified timestamp and one unambiguous edition digest. A later first retrieval stays
`RetrospectiveEdition`. Conflicting eligible versions, missing indices or a missing on-time witness keep
affected pairs open. In the audit, `first_print` contains the publisher evidence, and
`resolved_outcomes` binds each eligible outcome to the workbook digest. The replay exports those same
outcomes as `FirstPrint`; claims of skill require separate inference evidence. Nobody captured the November edition
on its release day, December 15, 2026, so that batch's six pairs stay open for good. The December edition is due on
January 14, 2027: `python3 -I tools/week1/tape_due.py` lists this and every other act the tapes owe. API responses continue to support descriptive revision comparisons.

## Settle a batch

`settle.py` scores any lane's registrations against the first print they named:

```sh
python3 -I tools/week1/settle.py show rl-con-07-rmx 2026-10
python3 -I tools/week1/settle.py record rl-con-07-rmx 2026-10
python3 -I tools/week1/settle.py verify
python3 -I tools/week1/settle.py show rl-con-07-rmx 2026-10 --replay > /tmp/panel.json
fconc forecast replay --input /tmp/panel.json
```

Every registered pair gets a status, so none disappears. The head of the script lists the statuses and how each
publisher's first print is recognized. `record` appends the final ones to `archive/forecasts/settlements/` with the
clock it ran at, and `verify` recomputes them from the evidence that existed then. After recording, run
`forecast_lanes.py --write`. The first scored batch is described in the README.

Two captures need care:
- MSHA: the first hours file captured after the cutoff is the one that counts. Before you capture, check that the
  file's Last-Modified date is not before the cutoff, or the quarter cannot be scored.
- USGS: the listing must have been polled at or after the cutoff while it still lacked the report. `tape_due.py`
  asks for a poll every 7 days.

## RL-CON-01 and RL-CON-02 (USGS MIS)

`mis_preledger.py` writes the two MIS lanes from a captured MIS workbook (`USGS-14` in the capture manifest):

```
python3 -I tools/week1/mis_preledger.py record --lane RL-CON-01 --target 2026-10 \
  --snapshot <workbook sha256> archive/forecasts/rl-con-01.jsonl
python3 -I tools/week1/mis_preledger.py verify archive/forecasts/rl-con-01.jsonl
```

The lanes follow the plan's lane table:
- RL-CON-01 covers Table 1a shipments for the 19 origin districts and the U.S. total, plus Table 4 clinker by
  district (Table 4 prints no national total).
- RL-CON-02 covers Tables 2a + 2b combined for the 58 destinations and the total. Foreign countries are excluded,
  and Table 2a is never used alone.

The measurand is ln(X[t]/X[t-12]), with both values taken from the first report that publishes month t. A
workbook holds the current year by month and the whole prior year, so one capture yields the year-over-year changes
from January to its latest month.

Each series gets two protocols:
- the empirical quantiles of those changes (the ceil(T·q)-th smallest at 0.1, 0.5 and 0.9);
- persistence of the latest change, as a point mass.

Rules:
- A series with any withheld (W), missing or zero cell is not registered. Replay reproduces the same set.
- The cutoff is 00:00 UTC on the 45th day after the target month ("M+45d"), and the target must be 1 to 3 months
  after the capture's latest month.
- MIS releases are not scheduled, so no posted release time is recorded.
- Footnote markers are superscript runs in the workbook, and are dropped from labels.

Limitation: reports for January to May hold fewer than six changes, so the empirical protocol refuses them. With the
three-month limit, targets in April, May and June never get a forecast.

What the past says about this rule (`tools/data_rho/mis_replay.py`, every report since 2005 as issued):
- Its ranges from 0.1 to 0.9 held 68% of the outcomes in RL-CON-01 and 64% in RL-CON-02, not 80%.
- It beats the baseline mainly because the baseline has no range. Against the quantiles of the last 36 first-printed
  changes it loses a little: 0.2009 to 0.1931 in RL-CON-01, and 0.1611 to 0.1584 in RL-CON-02 (lower is better).

A January report prints two years on one page. The forecaster's reader does not know that layout, and it makes no
forecast from such a report. `settle.py` and `tape_due.py` read it with `mis_pages.py`.

Recorded on 2026-12-01 from the August 2026 report (captured 2026-11-30), target October 2026, cutoff
2026-12-15T00:00Z:
- RL-CON-01: 38 series, 76 rows (Puerto Rico's clinker is withheld);
- RL-CON-02: 59 series, 118 rows.

All 194 rows are witnessed. November 2026 was registered on 2026-12-24 from the same report, because USGS had posted no
newer one: 76 and 118 rows, cutoff 2027-01-14T00:00Z, all witnessed and bound to the sealed tests (`--day1`).

Check the additional timing rule for an unscheduled MIS release with the registration tape and its witness sidecar.

```sh
python3 -I tools/week1/mis_poll.py archive/forecasts/rl-con-01.jsonl
```

`fconc forecast lanes` exposes the same counts and poll evidence in `registration_timing` for each MIS lane.
The report verifies the archived USGS cement listings and compares each valid on-time witness's upper bound with
the last listing that still showed an earlier reporting period. It includes the times and SHA-256 digests of
that listing and the first listing at or past the target. Registrations between those polls are `HindcastOnly`.
If the witness is later than the last absent poll and the target has yet to appear, it reports `AwaitingAbsentPoll`.
For polls carrying HTTP clocks, `last_absent_poll.absence_bound_at` is the conservative time of the
listing, bounded by its HTTP Date, Age and local capture time. Missing or inconsistent HTTP clocks on these
polls exclude them as absence evidence. Legacy polls retain their original local-clock basis. The Dec 6
UTC poll observed the August listing after all 194 October witnesses (76 origin and 118 destination).
It supplies their timing evidence while October outcomes are pending. Timestamping a registration by M+45d, passing this
listing check, and admitting a forecast for a skill test are separate decisions.

## RL-CON-04 (Census C30)

`c30_preledger.py` writes RL-CON-04 from a captured C30 release workbook (`CEN-08`). It reuses `mis_preledger.py`'s
workbook reader and tape engine.

The seven categories are R6's eight less the total (claim C079: k = 7):
- residential;
- private nonresidential;
- public;
- highway and street;
- manufacturing;
- commercial;
- office.

They come from Table 1 at a seasonally adjusted annual rate. Table 1 repeats labels in its private and public
blocks, so each category is read from its named block.

The measurand is the month-over-month log change, with both values taken from the release that first publishes
month t. A release shows five consecutive months, which gives four changes.

The two protocols are:
- the 1st, 2nd and 4th smallest of those changes (the ceil(4q)-th order statistic);
- no change, as a point mass.

The target is the month after the capture's latest. Its posted release time comes from `RELEASES`, transcribed
from the Census Bureau's 2027 economic indicator calendar (10:00 ET). The cutoff is two days before it.

Recorded on 2026-12-01 from the release of that day (October data): target November 2026, release
2027-01-04T15:00Z, cutoff 2027-01-02T15:00Z. 7 series, 14 rows, all witnessed.

## RL-CON-07 (Statistics Canada)

`statcan_preledger.py` writes RL-CON-07 from the captured StatCan vector pulls. Each table has its own release and
capture, so each goes on its own tape:
- `rl-con-07-rmx.jsonl`: 16-10-0048 ready-mix concrete sales (NAICS 3273, dollars, unadjusted) for Quebec, Ontario,
  Alberta and British Columbia (capture CA-02);
- `rl-con-07-rail.jsonl`: 23-10-0216 rail carloadings of cement, tonnes, Eastern and Western divisions (CA-10).

Neither series is seasonally adjusted, so the measurand is the year-over-year log change. Both values come from the
release that first publishes month t.

The two protocols are:
- the ceil(12q)-th of the 12 latest changes;
- the latest change, as a point mass.

A series is registered only when each of its 24 latest months has a positive value graded normal or A to E.
Grade F ("too unreliable to be published") and missing cells drop the series. On 2026-12-01 Alberta drops (15 of 24
months missing). Ontario stays, but 10 of its 24 months are grade E ("use with caution").

The 16-10-0048 release times are the Monthly Survey of Manufacturing dates on StatCan's key-indicator schedule, at
08:30 ET. October 2026 is registered from the 2026-11-30 capture: release 2026-12-14T13:30Z, cutoff
2026-12-12T13:30Z, 3 series, 6 rows, all witnessed.

Railway carloadings is not on the key-indicator schedule. On 2026-12-01 the all-releases schedule ran only to
2026-12-11, so no October release time was posted, and `record` refuses the rail target. Past rail releases came
on the 18th to the 28th of the second month after the reference month.

## RL-CON-08 (MSHA mill hours)

`msha_preledger.py` writes RL-CON-08 from MSHA's quarterly employment and hours by mine and subunit. The lane is
subunit 30 (mill operation) at the 83 active cement facilities: the Mines.zip rows with primary SIC 324100, status
Active and type Facility. The hours are an activity covariate only, never tonnage.

MinesProdQuarterly.zip (capture `MSHA-02`) is about 54 MB, so `capture.py` keeps it in the local store and commits
only its manifest row. `msha_preledger.py extract --prodq SHA --mines SHA` writes the committed input,
`cement_mill_hours.psv`. It holds the ProdQ header and the byte-exact lines for those facilities at subunit 30. It is
recorded in the manifest as `first-print-derived/1` with both parents' digests and the filter. Its information time
is the later of the two parents' captures. Tapes replay from the extract. `verify --rederive` rebuilds it from the
parents where the local zip exists.

The measurand is the year-over-year log change of a facility's quarterly hours, because kiln maintenance makes
hours seasonal. The two protocols are:
- the ceil(8q)-th of the 8 latest changes;
- the latest change, as a point mass.

A facility needs positive hours in each of the 12 latest quarters. The target is the quarter after the extract's
latest, and the cutoff is 15 days after the target quarter ends ("Q+15d").

Recorded on 2026-12-01: the 2026-12-01 captures give 83 facilities through 2026-Q3, and all 83 qualify. Target
2026-Q4, cutoff 2027-01-15T00:00Z, 166 rows, all witnessed.

## RL-CON-BID-01 (Caltrans bids)

`bids_preledger.py` writes the first of the plan's three IW-11 lanes. It forecasts what California's highway agency
will pay for concrete in place next month, compared with what it paid in the past year for the same item in jobs of
about the same size. There are six groups of items: structures, pavement, bases, minor structures, slopes and
ditches, and curbs and sidewalks. The script's header gives the exact rule.

Both protocols state a range, unlike the other lanes, whose baselines are single points:
- the baseline says "no change", give or take the usual miss;
- the candidate shifts that by half of what all groups drifted in the last six months.

On past months the candidate won by 1.2%, 1.9 standard errors, as the best of eight rules tried.

`bids_testspec.py` sealed the lane's test on 2026-12-23, before its first month: the primary lanes' design at
α = 0.025/3, in a family with the other two IW-11 lanes. The owner ruled that design for the primary lanes, not for
this one, and the record says so. The seal has its own tape, `archive/forecasts/day1-iw11.jsonl`.

The test will most likely settle nothing. A lead of 0.3 SD a month would pass it in at most 4 of 100 tries, and over
the 274 months since 2004 the lead was 0.12 SD. `record` binds every registration from February 2027 on to that test.
January's came before the seal and counts zero. `xtask check-fcst` holds this lane to the
same rules as the primary ones, and to exactly 1/120.

Once a month, after about the 18th, one capture serves both the next registration and the outcome of the month that
ended 45 days ago:

```bash
python3 -I tools/week1/bids_preledger.py fetch FOLDER --target 2027-02     # a new folder outside the repository
python3 -I tools/week1/bids_preledger.py keep FOLDER                       # prints the snapshot's SHA-256
python3 -I tools/week1/bids_preledger.py record --target 2027-02 --snapshot SHA archive/forecasts/rl-con-bid-01.jsonl
python3 -I tools/week1/bids_preledger.py stamp archive/forecasts/rl-con-bid-01.jsonl
python3 -I tools/week1/settle.py record rl-con-bid-01 2027-01              # from March 18, 2027
python3 -I tools/week1/forecast_lanes.py --write
```

The script has its own `stamp`, because `witness.py` is part of the primary lanes' version digest and stays as it is.
This lane's own digest covers `bids_table.py`, `market_table.py` and `plant_table.py` in `tools/twin`. Once February
2027 is registered, a change to one of them would count as a new forecaster, so put new work in another file.

Recorded on 2026-12-23: 61 pages with 4,770 rows since 2021. Target January 2027, cutoff 2027-01-01T00:00Z, 12 rows,
all witnessed.

## RL-CON-01-WX and RL-CON-02-WX (cement from its weather)

`wx_preledger.py` registers a second rule on the outcomes of RL-CON-01 and RL-CON-02. By the cutoff, 45 days after the
month, its working days and weather are known and USGS has not printed it yet. `wx_model.py` is the rule and
`tools/twin/state_weather.py` reads NOAA's weather. Both lanes cover every month, also April to June.

The baseline is the 0.1, 0.5 and 0.9 quantiles of the series' own changes in the 36 newest reports. It has a range,
so a win means more than a win over the first lanes' point.

`wx_testspec.py` sealed the tests on 2026-12-24, before the first row. The plan lets a later registration spend
α₂ = α₁/3 = 1/360 on the lane's claim (ADR-FCST-05); the rest is the primary lanes' design. The owner has not ruled on
it, and the record says so. The seal has its own tape, `archive/forecasts/day1-wx.jsonl`. Never edit `wx_testspec.py`:
the sealed records must rebuild from it.

Once a month, after new USGS reports and NOAA's files are in, and before the cutoff:

```bash
python3 -I tools/data_rho/mis_archive.py fetch              # after adding the new report to mis_files.json
python3 -I tools/data_rho/mis_archive.py --write
python3 -I tools/twin/state_weather.py fetch
python3 -I tools/week1/wx_preledger.py keep                 # prints the snapshot's SHA-256
python3 -I tools/week1/wx_preledger.py record --target 2026-12 --snapshot SHA
python3 -I tools/week1/wx_preledger.py stamp
python3 -I tools/week1/forecast_lanes.py --write
```

`settle.py` scores them from the same USGS report as the first lanes. `tools/data_rho/wx_replay.py` replays the rule on
the months since 2009; the README has the results, and why they are no proof of skill.

Recorded on 2026-12-24: target November 2026, cutoff 2027-01-14T00:00Z, 37 series and 74 rows by origin, 59 series and
118 rows by destination, all witnessed.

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

Each record stores t_hi = genTime + accuracy. RFC 3161 states genTime to whole seconds or finer, and DigiCert truncates it, so the token was made before t_hi + 1 s. A registration is witnessed when its `recorded_at` < t_hi + 1 s <= `information_cutoff`. `stamp` skips registrations that already have a token from that TSA.

DigiCert (`http://timestamp.digicert.com`, root DigiCert Trusted Root G4) is the only TSA configured. FreeTSA's 2026 signing key is ECDSA P-384, which this RSA-only verifier does not check. Revocation is not checked, and neither is the ESS signing-certificate attribute that `openssl ts -verify` requires. A witness is necessary for a registration to count, but not sufficient.

The 12 RL-CON-03 registrations were stamped on 2026-12-01; their cutoff is 2026-12-13T13:30Z. The 194 RL-CON-01/02 registrations were stamped the same day; their cutoff is 2026-12-15T00:00Z. The 14 RL-CON-04 registrations followed; their cutoff is 2027-01-02T15:00Z. The 6 RL-CON-07 ready-mix registrations came next; their cutoff is 2026-12-12T13:30Z. The 166 RL-CON-08 registrations followed; their cutoff is 2027-01-15T00:00Z. The 7 Day-1 rows (below) followed; the earliest cutoff among them is 2026-12-13T13:30Z. `openssl ts -verify` against the same pinned root accepts all 399 tokens.

The first rule compared `recorded_at` with t_hi itself. The ready-mix batch was stamped within a second of being recorded, and a token requested 0.25 s after its registration stated an earlier whole-second genTime. The rule was then corrected to the end of that second. The stored t_hi values are unchanged. `witness.py` replays each tape with its lane's script (`READERS`), or by its rows' schema (`SCHEMAS`) for the Day-1 tape.

### Planted backdates (GATE-ANCHOR-01)

```bash
python3 -I -S tools/week1/anchor_gate.py      # one JSON receipt; cargo run -p xtask -- check-anchor records it
```

`anchor_gate.py` replays every registration tape and checks every token again. It counts a registration only by the rule above, and each lane's count must equal `lanes.json`'s `witnessed_before_cutoff`: 808 of 808 on 2026-12-24. It then plants five backdates into a copy of each tape, 45 in all. PX-FCST-01 says a backdated registration claims a time before its cutoff but was made after it:

| Vector | What the copy holds | Defense | Verdict |
| --- | --- | --- | --- |
| no-witness | the registration without its token | a witness is required | Unwitnessed |
| late-token | a token minted an hour after the cutoff | t_hi + 1 s <= cutoff | Unwitnessed |
| edited-times | that late token, its line claiming earlier gen_time and t_hi | times are read from the token | Refused |
| borrowed-token | another registration's on-time token | the token's message imprint | Refused |
| forged-cutoff | the batch claiming a release and cutoff 90 days later | the lane's calendar or cutoff rule | Refused |

The late tokens come from `fixture_pki.py`'s seeded TSA, which is trusted only inside the gate. Two controls per tape must count: the registration's own token, and an on-time token from the fixture TSA. Without them, every plant result would be vacuous. The forged-cutoff plant found the one gap so far. The RL-CON-03 reader accepted a release time chosen by the row until `RELEASES` pinned BLS's schedule; the C30 and StatCan calendars and the MIS and MSHA cutoff rules already refused it. The anchor gate uses the lane table's M+45d cutoff for RL-CON-01/02 and Q+15d for RL-CON-08. Run `mis_poll.py` on a MIS tape to check the additional last-absent-poll condition.

## Day-1 TestSpecs (GATE-FCST-01)

GATE-FCST-01 wants each lane's efficacy test fixed before any of its resolutions exist, together with the lane's FX-INF-NULL-01 size receipt. On 2026-12-01 the owner ruled to seal as the plan sets out (`registries/owner_decisions.toml`, FCST-DAY1-SEAL). `day1_testspec.py` writes one record per lane to `archive/forecasts/day1.jsonl`:

```
python3 -I tools/week1/day1_testspec.py seal
python3 -I tools/week1/day1_testspec.py verify --rerun
python3 -I tools/week1/witness.py verify archive/forecasts/day1.jsonl
```

RL-CON-01, 02 and 03 register:
- a one-sided DM-HAC test (Bartlett, lag 3) on d_t, the mean over the lane's series of baseline minus forecaster quantile score. The calendar month is the sample unit;
- one look at month 24 and α_i = 1/120 (0.025/3, ADR-FCST-05);
- δ_min = 0.3 SD of d_t, no interim futility rule, and nuisance re-estimation at months 12 and 18.

A record binds the length and SHA-256 of the registration-tape prefix it read, so later registrations do not disturb it, and its receipt by path and SHA-256. `verify` rebuilds every record from those, and `--rerun` re-runs each receipt from seed 1. Every count, flag and string must match, and every float must agree to 1e-9 relative. The harness draws Gaussians through the platform's libm, so the receipts, sealed on macOS, do not re-run byte for byte on the Linux build workers.

Each receipt was made at 24 months, the lane's own series count (38, 59 and 6) and lag 3, by the harness frozen at `archive/forecasts/inference-size/ff601859….py`. That is `forecast_size.py` as it stood at the seal, before its `--design` interface. `day1_testspec.py` refuses to run a copy that does not hash to its name. In all three, the normal critical value 2.394 over-rejects in every regime: 246 to 1,154 screen rejections in 10,000, where the exact band allows 111. Each registers the calibrated value 5.861, the worst regime's (1 − α_i) null quantile, and the fresh null runs stay within the band. Power at δ_min is 0.0047 to 0.041, and every record carries `power_shortfall: true`. With 24 months, a forecaster that is better by 0.3 SD would almost never be detected. The lanes are scored and published regardless, but a skill verdict at month 24 is effectively out of reach. The three receipts differ only in the common-factor regime's counts, because the harness standardizes each month's cross-sectional mean. The series count barely matters; T = 24 and the HAC lag decide the result.

RL-CON-08 is an activity covariate lane. Its record says `NoSkillClaim` and spends no α.

For new primary-lane forecasts, pass `--day1` to `mis_preledger.py record` (RL-CON-01 and RL-CON-02) or
`preledger.py record` (RL-CON-03). Each row carries its lane's witnessed specification effective at registration
and the SHA-256 of the sealed size receipt. Replay verifies that binding against the authority's witness times,
including for batches recorded between the original seal and its amendment. An existing target retains its
original binding on retry. The new registrations still require their own timestamp witnesses and admission.

The records sealed at 23:51Z fixed the re-estimation months but not the procedure the gate also names. A sealed record is never rewritten, so each tested lane got one amendment at 23:57Z. An amendment binds its record's digest, adds only a field the record lacks, and is sealed and witnessed before the lane's cutoff. The procedure re-estimates ρ_d (the cross-sectional correlation of the loss differentials), φ (their lag-1 autocorrelation), n_eff and n_req from witnessed first prints. These are planning labels only and never change the sealed test (plan App. D; GATE-DATA-RHO-01).

All 7 rows were stamped by DigiCert before RL-CON-03's 2026-12-13T13:30Z cutoff, the earliest of the four lanes.

### The gate (GATE-FCST-01)

```bash
python3 -I -S tools/week1/fcst_gate.py     # one JSON receipt; cargo run -p xtask -- check-fcst records the gate
```

`fcst_gate.py` reuses the anchor gate's count, which re-verifies every token. It also rebuilds and re-runs the Day-1 records as `verify --rerun` does, and it re-checks their tokens. It decides nothing. `xtask check-fcst` holds the rule:
- RL-CON-01, 02 and 03 (role `primary` in `lanes.json`), RL-CON-08 (`activity_covariate`) RL-CON-BID-01 (`experimental`), and RL-CON-01-WX and RL-CON-02-WX (`second_registration`) are registered.
- Every registration is counted, and none was recorded at or after its cutoff. The tape's own `Late` marker must agree.
- Every series pairs one forecaster with one NULL-0 baseline, and each tested lane's TestSpec names those two protocols.
- α_i is 1/120 at ledger index 1 for each primary lane, and the three sum to exactly 1/40 (FWER 0.025). RL-CON-BID-01 spends exactly 1/120 of the IW-11 family's own 0.025, and RL-CON-01-WX and RL-CON-02-WX exactly 1/360 each, at ledger index 2 of the lane they repeat.
- Each size receipt hashes to its sealed digest; xtask recomputes the SHA-256 from the file. Its fields agree with the record, and its fresh null rejections fall within the exact-binomial band, which xtask also recomputes (K = 111).
- Every Day-1 record and amendment was witnessed with t_hi + 1 s ≤ its lane's earliest information cutoff.

These scripts are the counting authority at M0. `fconc forecast import-preledger` checks a tape and its tokens with a
separate verifier in Rust and keeps the lines in a ledger cell (BD-009). `xtask check-anchor` requires the same counts of
both.

## Record a PPI batch from a request file

`archive/forecasts/request.toml` pins the target, the posted release time and the snapshot. `record_ppi_request.py`
starts from the committed tape, verifies the complete batch and writes the public JSONL to an empty folder:

```sh
python3 -I -S tools/week1/record_ppi_request.py /path/to/empty-output
```

Someone has to run it. The repository has no GitHub Actions workflow and may not have one (ADR-SUB-13), so nothing
records a batch by itself; `tape_due.py` lists what is due. The recording time comes from the machine's clock and
earns no skill credit without an external witness.

- **The tape's history.** For each new request, pin the SHA-256 of the committed tape in `prior_tape_sha256`. The
  recorder checks it before it appends or accepts a repeat.
- **The witnessed design.** `day1 = true` selects the witnessed RL-CON-03 design. To pin another, set
  `test_spec_sha256` and `size_receipt_sha256` together and put the specification in
  `archive/forecasts/test-specs/<test_spec_sha256>.json`. The script finds the witnessed receipt through the path
  sealed in the Day-1 record. A design from before the seal keeps its receipt in
  `archive/forecasts/inference-size/<size_receipt_sha256>.json`.
- **The output** holds only the receipts its tape uses and their reviewed harnesses.
