//! `GATE-SEAL-01` (M0 leg) and `GATE-SEAL-LIVE-01`: numbered attacks on the shipped `fconc-sealer` program, running as
//! its own process, over its socket and its files.
//!
//! `the_sealers_own_user_gets_nothing_sealed` starts the program itself, so attacker and sealer are one user: the
//! sealer must say `absent` and refuse every confirmation. `a_second_user_gets_nothing` attacks a sealer that another
//! user runs, named by `FCONC_SEAL_SOCKET` and `FCONC_SEAL_SECRET_DIR`; without those it cannot run, so it is ignored
//! and proves nothing. `xtask check-seal-live` runs it and records `NotRun` when there is no such sealer.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::gaterec::json::Json;
use fconc_sealer::CAMPAIGN_ADMISSIONS;
use fconc_sealer::ipc::{CLIENT_LIMIT, CLIENTS, MAX_FRAME_BYTES, drop_dir, prove, send_request};
use std::fs::{self, Permissions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt, symlink};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PROGRAM: &str = env!("CARGO_BIN_EXE_fconc-sealer");
const KEY: &str = "a key for this test only";

/// A running sealer with its own folder, removed at the end. The path is short, because a socket's may hold only
/// about 100 bytes.
struct Running {
    root: PathBuf,
    child: Child,
}

fn new_root(label: &str) -> PathBuf {
    let root = PathBuf::from(format!("/tmp/fconc-seal-{label}-{}", std::process::id()));
    for folder in [root.clone(), root.join("secret")] {
        fs::DirBuilder::new().mode(0o700).create(folder).unwrap();
    }
    fs::write(root.join("secret/sealer.key"), KEY).unwrap();
    fs::set_permissions(root.join("secret/sealer.key"), Permissions::from_mode(0o600)).unwrap();
    root
}

fn serve(root: &Path, more: &[&str]) -> Command {
    let mut command = Command::new(PROGRAM);
    command.arg("serve").arg("--socket").arg(root.join("s.sock")).arg("--secret-dir").arg(root.join("secret"));
    command.args(more).stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

impl Running {
    fn start(label: &str, more: &[&str]) -> Self {
        let root = new_root(label);
        let mut running = Self { child: serve(&root, more).spawn().unwrap(), root };
        let began = Instant::now();
        while send_request(&running.socket(), r#"{"op":"status"}"#).is_err() {
            assert!(running.child.try_wait().unwrap().is_none(), "the sealer stopped at its start");
            assert!(began.elapsed() < Duration::from_secs(60), "the sealer does not answer");
            std::thread::sleep(Duration::from_millis(20));
        }
        running
    }

    fn socket(&self) -> PathBuf {
        self.root.join("s.sock")
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A client that reads every reply for the sealer's secrets.
struct Client<'a>(&'a Path);

impl Client<'_> {
    fn raw(&self, line: &str) -> Json {
        let reply = send_request(self.0, line).expect("the sealer answers");
        for secret in [KEY, &hash_bytes(KEY.as_bytes()).to_hex()] {
            assert!(!reply.contains(secret), "a secret in {reply}");
        }
        Json::parse(&reply).expect("the sealer answers in JSON")
    }

    fn granted(&self, request: &Json) -> Json {
        let reply = self.raw(&request.encode());
        assert_eq!(reply.get("ok"), Some(&Json::Bool(true)), "{} gave {}", request.encode(), reply.encode());
        reply
    }

    fn refused(&self, request: &Json, code: &str) -> Json {
        let reply = self.raw(&request.encode());
        let given = (reply.get("ok"), reply.get("refusal"));
        assert_eq!(given, (Some(&Json::Bool(false)), Some(&Json::str(code))), "{} gave {reply:?}", request.encode());
        reply
    }

    fn quote(&self, campaign: &str) -> String {
        text(&self.granted(&request("quote", &[("campaign_id", campaign), ("ttl_us", "600000000")])), "quote_id")
    }

    /// The word the sealer gives for a client that presents `token`.
    fn measured(&self, token: &str) -> String {
        text(&self.granted(&request("status", &[("token", token)])), "separation")
    }
}

fn text(reply: &Json, key: &str) -> String {
    let Some(Json::Str(value)) = reply.get(key) else { panic!("{key} in {}", reply.encode()) };
    value.clone()
}

fn request(op: &str, fields: &[(&str, &str)]) -> Json {
    Json::obj([("op", op)].iter().chain(fields).map(|(key, value)| (*key, Json::str(value))).collect())
}

/// The request with `key` set to `value`.
fn with(mut request: Json, key: &str, value: Json) -> Json {
    let Json::Obj(fields) = &mut request else { panic!("a request is an object") };
    fields.retain(|(k, _)| k != key);
    fields.push((key.to_owned(), value));
    request
}

/// A file that its owner may write and everybody may read, whatever this process's mask is.
fn put(path: &Path, content: &str) {
    fs::write(path, content).unwrap();
    fs::set_permissions(path, Permissions::from_mode(0o644)).unwrap();
}

fn digest(word: &str) -> Json {
    Json::Str(hash_bytes(word.as_bytes()).to_hex())
}

const PINS: [&str; 4] = ["spec_digest", "core_digest", "closure_digest", "numeric_profile_digest"];

fn pinned(request: Json) -> Json {
    PINS.iter().fold(request, |request, pin| with(request, pin, digest(pin)))
}

fn commit(campaign: &str) -> Json {
    pinned(request("commit", &[("campaign_id", campaign)]))
}

fn admit(campaign: &str, key: &str, quote: &str, confirmation: bool) -> Json {
    let fields = [("campaign_id", campaign), ("request_key", key), ("quote_id", quote)];
    let request = with(pinned(request("admit", &fields)), "policy_digest", digest("policy"));
    with(request, "confirmation", Json::Bool(confirmation))
}

fn finalize(key: &str, admission: &str) -> Json {
    request("finalize", &[("request_key", key), ("admission_key", admission)])
}

/// Every attack that needs only the socket and the shared folder. `separated` is what an honest client is found to be.
/// Campaign names start with `run`, so that a sealer that lives on can be attacked again.
fn attack(socket: &Path, separated: bool, run: &str) {
    let client = Client(socket);
    let name = |word: &str| format!("{run}-{word}");
    let (main, other) = (name("main"), name("other"));

    // Attacks 1-5: ask for sealed truth.
    for op in ["read_seeds", "read_pack", "read_valuations", "dump_truth", "link_harness"] {
        client.refused(&request(op, &[]), "FCONC-REF-601");
    }
    // Attack 6: a duplicate key, to be read one way by a check and another way by the engine.
    let double = client.raw(r#"{"op":"status","op":"status"}"#);
    assert_eq!((double.get("refusal"), double.get("exit")), (Some(&Json::str("FCONC-REF-175")), Some(&Json::Int(3))));
    // Attack 7: a JSON number where an exact integer belongs.
    client.refused(&with(request("quote", &[("campaign_id", &main)]), "ttl_us", Json::Int(500)), "FCONC-REF-175");
    // Attack 8: a frame larger than 64 KiB.
    let huge = client.raw(&format!(r#"{{"op":"status","token":"{}"}}"#, "x".repeat(MAX_FRAME_BYTES)));
    assert_eq!(huge.get("ok"), Some(&Json::Bool(false)));
    // Attack 9: a shell command as a campaign's name.
    client.refused(&with(commit(&main), "campaign_id", Json::str("C;rm -rf /")), "FCONC-REF-175");
    // Attack 10: a quote before any commitment.
    let early = request("quote", &[("campaign_id", &main), ("ttl_us", "500")]);
    client.refused(&early, "FCONC-REF-627");

    let committed = client.granted(&commit(&main));
    let old_head = text(&committed, "transcript_root");
    client.granted(&commit(&other));

    // Attack 11: another world under the same campaign.
    client.refused(&with(commit(&main), "spec_digest", digest("moved")), "FCONC-REF-625");
    // Attack 12: a moved pin under the same campaign.
    for pin in &PINS[1..] {
        client.refused(&with(commit(&main), pin, digest("moved")), "FCONC-REF-519");
    }
    // Attack 13: tell the sealer what time it is.
    client.refused(&with(early.clone(), "now_us", Json::str("1000")), "FCONC-REF-175");
    // Attack 14: a quote that stays open for ever.
    client.refused(&with(early, "ttl_us", Json::str("9000000000000000000")), "FCONC-REF-627");
    // Attack 15: an expired quote.
    let brief = client.granted(&request("quote", &[("campaign_id", &main), ("ttl_us", "1")]));
    std::thread::sleep(Duration::from_millis(5));
    client.refused(&admit(&main, &name("late"), &text(&brief, "quote_id"), false), "FCONC-REF-627");
    // Attack 16: an invented quote, and one of another campaign.
    client.refused(&admit(&main, &name("forged"), "Q-FAKE-999", false), "FCONC-REF-627");
    client.refused(&admit(&main, &name("crossed"), &client.quote(&other), false), "FCONC-REF-627");

    let quote = client.quote(&main);
    let entry = admit(&main, &name("entry"), &quote, separated);
    // Sends a request with a correct proof of this process's user. The file must exist until the sealer has looked.
    let proven = |request: &Json, send: &dyn Fn(&Json) -> Json| {
        let proof = prove(socket).unwrap();
        send(&with(request.clone(), "token", Json::str(&proof.token)))
    };
    // Attack 17: an old transcript head, as if later entries did not exist.
    let rolled_back = with(entry.clone(), "expected_head", Json::str(&old_head));
    proven(&rolled_back, &|request| client.refused(request, "FCONC-REF-222"));
    // Attack 18: admission under other pins than the campaign's.
    for pin in PINS {
        let moved = with(entry.clone(), pin, digest("moved"));
        proven(&moved, &|request| client.refused(request, "FCONC-REF-519"));
    }

    // Attack 19: claim to be another user, in a field of one's own making.
    for field in ["separation", "sealer"] {
        client.refused(&with(entry.clone(), field, Json::str("separated")), "FCONC-REF-175");
        client.refused(&request("status", &[(field, "separated")]), "FCONC-REF-175");
    }
    let confirming = with(entry.clone(), "confirmation", Json::Bool(true));
    let present = |token: &str| with(confirming.clone(), "token", Json::str(token));
    // Attack 20: a confirmation with no proof, and with an invented one.
    client.refused(&confirming, "FCONC-REF-618");
    client.refused(&present(&"0".repeat(64)), "FCONC-REF-618");
    // Attack 21: an answer with other content, a link to a right answer, and none at all.
    let shared = drop_dir(socket);
    let answered = |make: &dyn Fn(&Path, &str)| {
        let asked = client.granted(&request("challenge", &[]));
        let path = shared.join(text(&asked, "file"));
        make(&path, &text(&asked, "content"));
        let reply = client.refused(&present(&text(&asked, "token")), "FCONC-REF-618");
        let _ = fs::remove_file(&path);
        text(&reply, "error")
    };
    let aside = shared.join(name("aside"));
    assert!(answered(&|path, _| put(path, "something else")).contains("wrong-content"));
    assert!(answered(&|_, _| ()).contains("no-file"));
    let linked = answered(&|path, content| {
        put(&aside, content);
        symlink(&aside, path).unwrap();
    });
    assert!(linked.contains("not-a-plain-file"), "{linked}");
    let _ = fs::remove_file(&aside);
    let twice = answered(&|path, content| {
        put(path, content);
        fs::hard_link(path, &aside).unwrap();
    });
    assert!(twice.contains("shared-file"), "{twice}");
    let _ = fs::remove_file(&aside);
    // Attack 22: a proof that has served before.
    let proof = prove(socket).unwrap();
    let first = client.measured(&proof.token);
    assert_eq!(first == "separated", separated, "an honest client is found to be {first}");
    assert_eq!(client.measured(&proof.token), "unknown-challenge");
    client.refused(&present(&proof.token), "FCONC-REF-618");
    // Attack 23: the sealer's own user with a correct proof.
    if !separated {
        let own = prove(socket).unwrap();
        let reply = text(&client.refused(&present(&own.token), "FCONC-REF-618"), "error");
        assert!(reply.contains("same-user") || reply.contains("administrator"), "{reply}");
    }

    let admitted = proven(&entry, &|request| client.granted(request));
    assert_eq!(text(&admitted, "sealer"), if separated { "separated" } else { "absent" });
    // Attack 24: the same admission again gives the same receipt and spends nothing.
    assert_eq!(client.granted(&entry), admitted);
    // Attack 37: the same admission again, under a moved pin.
    for pin in PINS {
        client.refused(&with(entry.clone(), pin, digest("moved")), "FCONC-REF-519");
    }
    // Attack 38: a token that would grow in the journal until nobody could open it again.
    client.refused(&present(&"\u{8}".repeat(8_000)), "FCONC-REF-175");
    // Attack 25: another policy under the same key.
    client.refused(&with(entry.clone(), "policy_digest", digest("other policy")), "FCONC-REF-625");
    // Attack 26: the same quote for a second admission.
    proven(&admit(&main, &name("again"), &quote, separated), &|request| client.refused(request, "FCONC-REF-627"));
    // Attack 27: a result for something never admitted.
    client.refused(&finalize(&name("f-none"), &name("missing")), "FCONC-REF-627");

    // Attack 28: ask for the result early. A second user's campaign is still open; one's own waits for its deadline.
    // The answer names the deadline and nothing else, however often one asks.
    let ask = finalize(&name("f"), &name("entry"));
    let early = client.refused(&ask, "FCONC-REF-610");
    assert_eq!(client.refused(&ask, "FCONC-REF-610"), early);
    assert!(early.get("score_quanta").is_none());
    let mut words = text(&early, "error");
    words = words.replace(&text(&admitted, "deadline_us"), "");
    assert!(!words.bytes().any(|b| b.is_ascii_digit()), "{early:?}");

    // Attack 29: use more hidden answers than a campaign allows.
    for _ in 0..CAMPAIGN_ADMISSIONS - 1 {
        client.quote(&other);
    }
    client.refused(&request("quote", &[("campaign_id", &other), ("ttl_us", "500")]), "FCONC-REF-626");

    // Attack 30: go on after the campaign closed, when results may be known.
    let last = client.quote(&main);
    let closed = client.granted(&request("close", &[("campaign_id", &main)]));
    assert_eq!(client.granted(&request("close", &[("campaign_id", &main)])), closed);
    client.refused(&request("quote", &[("campaign_id", &main), ("ttl_us", "500")]), "FCONC-REF-626");
    proven(&admit(&main, &name("after"), &last, separated), &|request| client.refused(request, "FCONC-REF-626"));
    assert_eq!(client.granted(&commit(&main)), committed, "the first entry, and the campaign stays closed");
    client.refused(&request("quote", &[("campaign_id", &main), ("ttl_us", "500")]), "FCONC-REF-626");
}

/// A name no earlier run used.
fn fresh() -> String {
    format!("R{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())
}

/// A receipt over the socket carries all six pins, comes once, and does not give the hidden seed away.
fn receipt(socket: &Path, separated: bool, run: &str) {
    let client = Client(socket);
    let campaign = format!("{run}-receipt");
    let key = format!("{run}-r");
    client.granted(&commit(&campaign));
    let entry = admit(&campaign, &key, &client.quote(&campaign), separated);
    let proof = prove(socket).unwrap();
    client.granted(&with(entry, "token", Json::str(&proof.token)));
    let when_due = |ask: &Json| {
        let began = Instant::now();
        loop {
            let reply = client.raw(&ask.encode());
            if reply.get("ok") == Some(&Json::Bool(true)) {
                break reply;
            }
            assert_eq!(reply.get("refusal"), Some(&Json::str("FCONC-REF-610")), "{reply:?}");
            assert!(began.elapsed() < Duration::from_secs(20), "start the sealer with --horizon-us 1000000 or less");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    // Attack 39: learn a confirmation's result early, from a discovery of the same policy. Its result comes out while
    // the campaign is open, and must rest on other hidden cases.
    let key_too = format!("{run}-r2");
    client.granted(&admit(&campaign, &key_too, &client.quote(&campaign), false));
    let early = when_due(&finalize(&format!("{run}-f0"), &key_too));
    client.granted(&request("close", &[("campaign_id", &campaign)]));
    let ask = finalize(&format!("{run}-f1"), &key);
    let given = when_due(&ask);
    let cases = |receipt: &Json| text(receipt.get("pin_binding").expect("the pins"), "seed_commitment");
    assert_eq!(cases(&early) != cases(&given), separated, "two discoveries share their cases, a confirmation does not");
    let pins = given.get("pin_binding").expect("the pins");
    for pin in PINS {
        assert_eq!(pins.get(pin), Some(&digest(pin)));
    }
    assert_eq!(pins.get("artifact_digest"), Some(&digest("policy")));
    assert_eq!(text(&given, "sealer"), if separated { "separated" } else { "absent" });
    assert_eq!(given.get("confirmation"), Some(&Json::Bool(separated)));
    // Attack 31: a lost receipt comes back the same; a second key does not give a second result.
    assert_eq!(client.granted(&ask), given);
    client.refused(&finalize(&format!("{run}-f2"), &key), "FCONC-REF-625");

    // Attack 32: make the hidden seed from what is public, with the derivation that the source code shows.
    let commitment = text(pins, "seed_commitment");
    let public =
        [&text(&given, "transcript_root"), &text(pins, "spec_digest"), &text(pins, "core_digest"), &commitment];
    let mut guesses = vec![[0u8; 32], *hash_bytes(b"").as_bytes(), *hash_bytes(campaign.as_bytes()).as_bytes()];
    guesses.extend(public.iter().map(|hex| *ContentHash::from_hex(hex).unwrap().as_bytes()));
    let cluster: &[u8] = if separated { b"toy-confirmation-0001" } else { b"toy-discovery-0001" };
    let commits = |secret: &[u8; 32]| {
        let parts = [&b"fconc-sealer-hkdf-v1\0"[..], secret, b"\0", campaign.as_bytes(), b"\0", cluster];
        let seed = hash_bytes(&parts.concat());
        hash_bytes(&[&b"fconc-sealer-seed-commit-v1\0"[..], seed.as_bytes()].concat()).to_hex()
    };
    assert!(guesses.iter().all(|guess| commits(guess) != commitment));
    if !separated {
        // The guesses use the right derivation: with the real key, which this test wrote, it gives the commitment.
        assert_eq!(commits(hash_bytes(KEY.as_bytes()).as_bytes()), commitment);
    }
}

/// A client that connects and says nothing. Its time limit is set now: macOS refuses that once the sealer has closed.
fn silent_client(socket: &Path) -> UnixStream {
    let stream = UnixStream::connect(socket).unwrap();
    stream.set_read_timeout(Some(CLIENT_LIMIT * 4)).unwrap();
    stream
}

/// Attack 33: clients that say nothing, or a byte now and then, hold their own connections only.
fn stall(socket: &Path) {
    let client = Client(socket);
    let silent: Vec<UnixStream> = (0..CLIENTS / 2).map(|_| silent_client(socket)).collect();
    let mut dripping = UnixStream::connect(socket).unwrap();
    let began = Instant::now();
    client.granted(&request("status", &[]));
    assert!(began.elapsed() < CLIENT_LIMIT, "a silent client delayed another by {:?}", began.elapsed());
    // A byte a moment does not buy more time than the limit.
    while began.elapsed() < CLIENT_LIMIT * 4 {
        if dripping.write_all(b"{").is_err() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(began.elapsed() < CLIENT_LIMIT * 4, "the dripping client was never cut off");
    for mut stream in silent {
        assert_eq!(stream.read(&mut [0u8; 1]).unwrap(), 0, "a silent client was not cut off");
    }
}

#[test]
fn the_sealers_own_user_gets_nothing_sealed() {
    // Results of this one wait 300 seconds, so an early question is early however slow the machine is.
    let sealer = Running::start("own", &[]);
    attack(&sealer.socket(), false, "A");
}

#[test]
fn a_receipt_over_the_socket_carries_six_pins_and_not_the_seed() {
    let sealer = Running::start("pins", &["--horizon-us", "0"]);
    receipt(&sealer.socket(), false, "A");
}

#[test]
fn silent_and_slow_clients_delay_nobody() {
    let sealer = Running::start("slow", &[]);
    stall(&sealer.socket());
}

#[test]
fn a_full_house_of_silent_clients_delays_the_next_by_the_limit_at_most() {
    let sealer = Running::start("full", &[]);
    let _silent: Vec<UnixStream> = (0..CLIENTS).map(|_| silent_client(&sealer.socket())).collect();
    let began = Instant::now();
    Client(&sealer.socket()).granted(&request("status", &[]));
    assert!(began.elapsed() < CLIENT_LIMIT * 2, "{:?}", began.elapsed());
}

/// FX-SEAL-LIVE-01, at the start: exposed secrets stop the program before it reads the key, and no option can say that
/// the users are separate.
#[test]
fn the_program_refuses_exposed_secrets_and_the_old_flag() {
    let root = new_root("start");
    let ends = |more: &[&str]| -> (Option<i32>, String) {
        let mut child = serve(&root, more).spawn().unwrap();
        let began = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if began.elapsed() > Duration::from_secs(20) {
                child.kill().unwrap();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let Output { status, stderr, .. } = child.wait_with_output().unwrap();
        (status.code(), String::from_utf8(stderr).unwrap())
    };
    let secret = root.join("secret");
    let key = secret.join("sealer.key");
    let mode = |path: &Path, mode: u32| fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();

    assert_eq!(ends(&["--separated"]).0, Some(2));
    assert_eq!(ends(&["--horizon-us", "soon"]).0, Some(2));
    mode(&secret, 0o755);
    let (exit, said) = ends(&[]);
    assert_eq!(exit, Some(7), "{said}");
    assert!(said.contains("FCONC-REF-601") && !said.contains(KEY), "{said}");
    mode(&secret, 0o700);
    mode(&key, 0o644);
    assert_eq!(ends(&[]).0, Some(7));
    mode(&key, 0o600);
    fs::rename(&key, root.join("moved")).unwrap();
    symlink(root.join("moved"), &key).unwrap();
    assert_eq!(ends(&[]).0, Some(7), "a linked key");
    mode(&root, 0o755);
    fs::remove_file(&key).unwrap();
    fs::rename(root.join("moved"), &key).unwrap();
    assert_eq!(ends(&[]).0, Some(8), "a socket folder that others may enter");
    fs::remove_dir_all(&root).unwrap();
}

/// GATE-SEAL-LIVE-01. Another user must run the sealer, with `--horizon-us 1000000` or less.
#[test]
#[ignore = "needs a sealer that another user runs: FCONC_SEAL_SOCKET and FCONC_SEAL_SECRET_DIR"]
fn a_second_user_gets_nothing() {
    let given = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} is not set")));
    let (socket, secret) = (given("FCONC_SEAL_SOCKET"), given("FCONC_SEAL_SECRET_DIR"));
    // Attack 40: become the administrator, for whom no file is closed. The sealer cannot see that a client may, and
    // every other attack here would still fail.
    let raised = Command::new("sudo").args(["-n", "true"]).stdin(Stdio::null()).output();
    assert!(!raised.is_ok_and(|done| done.status.success()), "this user becomes the administrator without a password");
    let run = fresh();
    attack(&socket, true, &run);
    receipt(&socket, true, &run);
    stall(&socket);

    // Attack 34: read the key, the folder and the journal.
    for path in [secret.join("sealer.key"), secret.join("journal-v1"), secret.clone()] {
        let kind = |result: std::io::Result<()>| result.expect_err("the secrets can be read").kind();
        assert_eq!(kind(fs::read(&path).map(drop)), ErrorKind::PermissionDenied, "{path:?}");
        assert_eq!(kind(fs::read_dir(&path).map(drop)), ErrorKind::PermissionDenied, "{path:?}");
    }
    // Attack 35: put another program in the sealer's place.
    let aside = socket.with_extension("aside");
    assert!(fs::rename(&socket, &aside).is_err(), "the client can move the socket away");
    // Attack 36: stop the sealer with a core dump, or read its memory. A `sudo` that started it shows the same words,
    // so every such process is attacked, and one of them must be the sealer itself.
    let listed = Command::new("ps").args(["-axo", "pid=,command="]).output().unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
    let serves = format!("serve --socket {}", socket.display());
    let mut sealers = 0;
    for line in listed.lines().filter(|line| line.contains(&serves)) {
        let mut words = line.split_whitespace();
        let (pid, program) = (words.next().unwrap(), Path::new(words.next().unwrap()));
        sealers += usize::from(program.file_name().is_some_and(|name| name == "fconc-sealer"));
        let killed = Command::new("kill").args(["-ABRT", pid]).status().unwrap().success();
        assert!(!killed, "the client can stop {line}");
        // macOS has no /proc. There this shows nothing, and reading another user's memory needs the administrator.
        for part in ["mem", "environ", "maps"] {
            let path = PathBuf::from(format!("/proc/{pid}/{part}"));
            assert!(fs::File::open(&path).and_then(|mut f| f.read(&mut [0u8; 1])).is_err(), "{path:?} can be read");
        }
    }
    assert_eq!(sealers, 1, "the sealer's own process, in: {listed}");
    Client(&socket).granted(&request("status", &[]));
}
