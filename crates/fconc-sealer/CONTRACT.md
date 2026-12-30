# fconc-sealer CONTRACT (`M0:AP`)

Standalone, std-only sealer engine and `UnixStream` IPC server (`ADR-GYM-02`, `INV-P1`, `INV-GYM-1`,
`BD-014`, `GATE-SEAL-01` M0 leg; plan §44.7, `BD-096`, `GATE-SEAL-LIVE-01`). Unix only.

## Inputs

- A private key file `sealer.key` (mode `0600`) inside a `0700` secret directory. Both belong to the user that runs
  the sealer; another owner refuses `601`.
- One newline-delimited strict JSON request per connection over a Unix domain socket, bounded to 64 KiB, with
  canonical decimal-string integers and no duplicate or unknown keys:

| `op` | Fields | Answer |
|---|---|---|
| `challenge` | none | `file`, `content` and `token` for one proof of the client's user |
| `status` | `token`? | the head, the counts, and what the sealer measured about this client |
| `commit` | `campaign_id`, the four pins | the transcript entry |
| `quote` | `campaign_id`, `ttl_us` (at most one hour) | a one-shot quote |
| `admit` | `request_key`, `campaign_id`, `policy_digest`, the four pins, `quote_id`, `confirmation`?, `token`? | the admission receipt with its deadline |
| `finalize` | `request_key`, `admission_key` | the result, once it is due |
| `close` | `campaign_id` | the transcript entry |

The four pins are `spec_digest`, `core_digest`, `closure_digest` and `numeric_profile_digest`. All requests that change
the state also take `expected_head`. A `token` is 64 lowercase hexadecimal digits; anything else refuses `175`. A
refusal repeats at most 512 bytes of text.

- `serve --socket PATH --secret-dir DIR [--horizon-us N]` runs it. `--horizon-us` (default 300 s) is how long a result
  is held back after its admission, and what it is charged.

## Outputs

- Chained `FMT-TRANSCRIPT-1` transcript entries (`root_i = BLAKE3(root_{i-1} || "\0" || canonical_entry)`).
- Domain-separated cluster seeds derived strictly internally via `BLAKE3("fconc-sealer-hkdf-v1\0" || secret || ...)`
  and never exposed on any wire surface or `Debug` output.
- Idempotent admission and finalization receipts keyed by `(request_key, policy_digest)`. Each says what the sealer
  measured about the client's user. A result carries the six `INV-SUB-5` digests: the four pins, `artifact_digest` and
  `seed_commitment`.

## How separation is measured

Nothing sets it: the old `--separated` flag is gone, and a request that names it refuses `175`.

1. The client asks for a `challenge`: a random file name, random content and a token.
2. It creates that file in the folder `drop` beside the socket, which the sealer made (`1770`, in the group of the
   folder around it).
3. It sends the token with one `status` or `admit`. The token is never in the file, so whoever reads the file cannot
   use it. A challenge serves once and lasts 30 seconds. The sealer makes challenges from a random number of its own
   and keeps no list of open ones, so a client that asks for many takes nobody else's.
4. The sealer opens the file once, without following a link or waiting on a pipe, and judges that one handle.

`separated` needs a plain file with one link that only its owner may write, the right content, and an owner that is
neither the sealer's user, nor the administrator, nor an id that `/etc/subuid` lends to users for containers; and the
secret directory and key must still be the sealer's own and closed to others. Everything else is `absent`, with the
finding in one word: `no-proof`, `unknown-challenge`, `no-file`, `not-a-plain-file`, `shared-file`, `wrong-content`,
`same-user`, `administrator`, `lent-id`, `secrets-exposed` or `unsupported-system`.

On macOS `drop` must be on the same volume as the secrets, else the start refuses `601`. A volume mounted with
`noowners` shows every user as the owner of every file, so `0700` keeps nobody out. On that same volume the clients'
files look like the sealer's own, and the finding is `same-user`.

It cannot see a person who uses both accounts, a client who later becomes the administrator, access that an ACL grants,
or ids lent by a directory service instead of `/etc/subuid`. It says who wrote a file, not who is behind that user.
A client that can become the administrator without a password is measured as `separated` and can still read the key.
So the second user's test tries `sudo -n true` first and fails if that works.

## Invariants

- Zero third-party dependencies (`external = []`); no `asupersync` (`P5A §30.6`).
- Secret directory permissions are enforced (`mode & 0o077 == 0`, else `FCONC-REF-601`).
- The IPC socket's immediate parent must be a real, non-symlink directory that others cannot enter and its group cannot
  change (`mode & 0o027 == 0`), so **not** `/tmp`. Use `2750` with the clients' group: they need to enter it, and if
  they could write in it they could put another program in the sealer's place. The socket (`0660`) and `drop` get that
  directory's group: macOS and the `2` see to it, and without them the sealer's user must be a member. A failure to
  inspect the directory or restrict the socket is a fail-closed exit `8`.
- Any query for hidden seeds, members, packs, exposure states, or valuations refuses `FCONC-REF-601` (exit 7).
- Confirmation requires a client measured as `separated`; else it refuses `FCONC-REF-618` (exit 7).
- Request-key reuse with a changed digest refuses `FCONC-REF-625` (exit 6); identical retries under the campaign's pins
  are idempotent and need no new proof.
- Missing commit, unknown/consumed/expired/cross-campaign quotes refuse `FCONC-REF-627` (exit 6).
- **The sealer owns time.** No request carries an instant. Issue, expiry and release use the sealer's clock, which never
  falls behind the latest instant in its own history, even when the machine's clock is set back.
- **Results wait.** `finalize` refuses `FCONC-REF-610` (exit 6) before the admission's deadline and, for a confirmation,
  until the campaign is closed. The refusal names the deadline and nothing else.
- **A confirmation has hidden cases of its own.** Discovery results of the same campaign come out while it is open, so
  they rest on other cases and tell nothing about it.
- **A closed campaign stays closed.** It takes no quote, admission or new pin again (`FCONC-REF-626`, exit 6): whoever
  has read results must not choose what is scored next on the same hidden cases.
- **A campaign allows 16 scored admissions.** An open quote holds one until it expires. The best of 16 candidates of
  equal worth looks about 1.8 standard errors better than it is. The number is a toy value.
- Every admission repeats the campaign's four pins. A moved pin refuses `FCONC-REF-519` (exit 6), at commit, at
  admission and at its retry; another specification under the same campaign name refuses `625`.
- Transcript payloads hash ordered JSON fields, including the pins, quote issue time and cost, the admission instant and
  deadline, the confirmation flag, the measured separation, and the final charged cost.
- Transcript head rollback refuses `FCONC-REF-222` (exit 8).
- **One client cannot hold up another.** Each has its own thread and 5 seconds for its whole request, however it spreads
  its bytes. 64 are served at once; the next one waits for a place. Many clients that keep connecting can still use up
  the places: the socket's group is who is trusted not to.

## Restarting the private service

The standalone `serve` command owns one durable journal at `SECRET_DIR/journal-v1`.
It takes the journal's exclusive writer lock before serving. Each accepted state
change commits one CAS body before the socket response is written. A status
request, a challenge, a refusal, or an idempotent retry appends no row. After a restart,
admission and finalization retries return the original receipts, quote numbers
continue, and previously consumed quotes stay consumed. Open challenges are forgotten.

Each private FCSJ v2 body contains five header bytes (`FCSJ` and version 2),
the 32-byte resulting transcript root, the 32-byte BLAKE3 digest of the canonical
response, and one JSON object: the validated request with sorted object keys, and what the sealer observed for it
(`now_us` and `separation`). Journal author and stream references bind the configured key and horizon charge. Opening
checks every committed row through the same service dispatcher. The operation must advance the transcript exactly once
and reproduce both digests. Version 1, whose instants came from the client, refuses 222.
The store stays under the private directory. The public socket does not export its rows.

An uncertain write withholds the receipt and disables the live service (240), as does a request that stopped half way.
Stop the process, inspect the committed checkpoint with the durable-ledger tools,
recover interrupted publication if necessary, then reopen and retry with the
same admission or finalization key. A wrong key/configuration or inconsistent
nonempty history refuses 222. The service starts a fresh history when this
directory has no journal. Detecting removal or rollback of an entire valid store
requires an independently retained checkpoint. An IPC accept failure stops serving rather than silently skipping a
failed listener; individual client failures are logged without repeating an already committed request.

## Refusals

Owns `FCONC-REF-519` (`PinMoveInCampaign`), `FCONC-REF-601` (`SealedTruthOutsideSealer`), `FCONC-REF-610`
(`OutcomeUnreleased`), `FCONC-REF-618` (`SealerSeparationAbsent`), `FCONC-REF-625` (`RequestKeyDigestChanged`),
`FCONC-REF-626` (`CampaignNotOpen`), and `FCONC-REF-627` (`ScoredBeforeCommit`); forwards `FCONC-REF-172` and
`FCONC-REF-175` from `fconc-core` and `FCONC-REF-222` from `fconc-ledger`.

## Tests

- `tests/seal_battery.rs` attacks the shipped program as its own process, from the sealer's own user. Its ignored test
  does the same, and more, against a sealer that another user runs; `cargo run -p xtask -- check-seal-live` runs both.
- `tools/seal_host.sh` gives the sealer an account of its own on a Mac and starts it there. A person runs it with
  `sudo`; `--print` only shows its commands. It has not been run yet.
- `tests/engine.rs` checks the rules at chosen instants, and `tests/restart.rs` the journal.

## What it does not claim

- **That a second user was ever tried.** `GATE-SEAL-LIVE-01` is `NotRun` until the owner provides one (`OPEN-SEAL-HOST`).
- A real score. The result is a number derived from the hidden seed and the policy's digest: nobody plays the policy
  yet (`BD-105`).
- Limits on how many campaigns, quotes or status requests a trusted client makes, or on the journal's size.
- Protection of one client from another. Campaigns have no owner: whoever may use the socket may quote, admit, read and
  close under any campaign's name, and a close is final.
- M1+ quality/RMX worlds (`FX-NONINT-01`) or `VoiLedger` privacy-budget differential queries.
