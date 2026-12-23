//! The sealer's rules at chosen instants, on the engine itself. The shipped program gives it its own clock and its own
//! measurement of the client; `seal_battery.rs` attacks that program.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_sealer::separation::Separation;
use fconc_sealer::{
    AdmitRequest, CAMPAIGN_ADMISSIONS, CampaignPin, MAX_QUOTE_LIFE_US, SealerConfig, SealerEngine, SealerError,
    verify_secret_dir_permissions, verify_secret_file_permissions,
};
use std::fs::Permissions;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

const HORIZON_US: i64 = 1_000;

fn engine() -> SealerEngine {
    SealerEngine::new(SealerConfig::for_test([5; 32], HORIZON_US as u64))
}

fn pin(world: &str) -> CampaignPin {
    CampaignPin {
        spec_digest: hash_bytes(world.as_bytes()),
        core_digest: hash_bytes(b"core"),
        closure_digest: hash_bytes(b"closure"),
        numeric_profile_digest: hash_bytes(b"numeric profile"),
    }
}

fn admission<'a>(campaign_id: &'a str, request_key: &'a str, quote_id: &'a str, now_us: i64) -> AdmitRequest<'a> {
    AdmitRequest {
        request_key,
        campaign_id,
        policy_digest: hash_bytes(b"policy"),
        pin: pin(campaign_id),
        quote_id,
        now_us,
        separation: Separation::Separated,
        confirmation: true,
        expected_head: None,
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, SealerError>) -> u16 {
    result.unwrap_err().code.number()
}

#[test]
fn a_repeated_commit_returns_the_first_entry_and_moved_pins_refuse() {
    let mut engine = engine();
    let genesis = engine.status(Separation::NoProof).transcript_root;
    let first = engine.commit("A", pin("A"), Some(genesis)).unwrap();
    let second = engine.commit("B", pin("B"), Some(first.root)).unwrap();
    assert_ne!(first.seq, second.seq);
    // A retry after a crash still names the head it saw before the first commit.
    assert_eq!(engine.commit("A", pin("A"), Some(genesis)).unwrap(), first);
    assert_eq!(code(engine.commit("A", pin("another world"), None)), 625);
    let moved = hash_bytes(b"moved");
    let quote = engine.quote("A", 10, 100, None).unwrap().quote_id;
    for (changed, at_commit) in [
        (CampaignPin { spec_digest: moved, ..pin("A") }, 625),
        (CampaignPin { core_digest: moved, ..pin("A") }, 519),
        (CampaignPin { closure_digest: moved, ..pin("A") }, 519),
        (CampaignPin { numeric_profile_digest: moved, ..pin("A") }, 519),
    ] {
        let head = engine.status(Separation::NoProof).transcript_root;
        assert_eq!(code(engine.commit("A", changed, None)), at_commit);
        assert_eq!(code(engine.admit(AdmitRequest { pin: changed, ..admission("A", "k", &quote, 10) })), 519);
        assert_eq!(engine.status(Separation::NoProof).transcript_root, head, "a refusal leaves no trace");
    }
    assert!(engine.verify_transcript_chain());
}

#[test]
fn a_quote_admits_only_inside_its_interval_and_the_history_binds_the_instant() {
    let campaign = "c".repeat(128);
    let head = |confirmation, now_us| {
        let mut engine = engine();
        engine.commit(&campaign, pin(&campaign), None).unwrap();
        let quote = engine.quote(&campaign, 10, 5, None).unwrap().quote_id;
        let request = AdmitRequest { confirmation, ..admission(&campaign, "k", &quote, now_us) };
        for outside in [9, 16] {
            assert_eq!(code(engine.admit(AdmitRequest { now_us: outside, ..request })), 627);
        }
        let admitted = engine.admit(request).unwrap();
        assert_eq!(admitted.deadline_us, now_us + HORIZON_US);
        // A later retry, without a new proof, gives the same receipt.
        let retry = AdmitRequest { now_us: 20, separation: Separation::NoProof, ..request };
        assert_eq!(engine.admit(retry).unwrap(), admitted);
        assert_eq!(code(engine.admit(AdmitRequest { confirmation: !confirmation, ..request })), 625);
        let moved = CampaignPin { core_digest: hash_bytes(b"moved"), ..pin(&campaign) };
        assert_eq!(code(engine.admit(AdmitRequest { pin: moved, ..request })), 519, "a retry under another pin");
        admitted.transcript_root
    };
    assert_ne!(head(false, 10), head(true, 10));
    assert_ne!(head(false, 10), head(false, 15));
    assert_eq!(head(true, 12), head(true, 12));
    let mut engine = engine();
    engine.commit("A", pin("A"), None).unwrap();
    for life in [i64::MIN, -1, 0, MAX_QUOTE_LIFE_US + 1, i64::MAX] {
        assert_eq!(code(engine.quote("A", 10, life, None)), 627, "{life}");
    }
}

#[test]
fn only_a_separated_client_confirms_and_the_receipt_says_what_was_measured() {
    let mut engine = engine();
    engine.commit("A", pin("A"), None).unwrap();
    let quote = engine.quote("A", 10, 100, None).unwrap().quote_id;
    for separation in [Separation::NoProof, Separation::SameUser, Separation::Administrator, Separation::SharedFile] {
        let refusal = engine.admit(AdmitRequest { separation, ..admission("A", "k", &quote, 10) }).unwrap_err();
        assert_eq!((refusal.code.number(), refusal.exit), (618, 7));
    }
    let discovery =
        AdmitRequest { separation: Separation::SameUser, confirmation: false, ..admission("A", "k", &quote, 10) };
    let admitted = engine.admit(discovery).unwrap();
    let result = engine.finalize("f", "k", admitted.deadline_us, None).unwrap();
    for json in [admitted.to_json(), result.to_json()] {
        assert_eq!(json.get("sealer"), Some(&Json::str("absent")));
        assert_eq!(json.get("separation"), Some(&Json::str("same-user")));
    }
}

#[test]
fn a_result_waits_for_its_deadline_and_a_confirmation_for_the_close_too() {
    let mut engine = engine();
    engine.commit("A", pin("A"), None).unwrap();
    let quotes: Vec<String> = (0..2).map(|_| engine.quote("A", 10, 100, None).unwrap().quote_id).collect();
    let discovery = AdmitRequest { confirmation: false, ..admission("A", "open", &quotes[0], 10) };
    let deadline = engine.admit(discovery).unwrap().deadline_us;
    engine.admit(admission("A", "sealed", &quotes[1], 10)).unwrap();
    let head = engine.status(Separation::NoProof).transcript_root;
    for admission in ["open", "sealed"] {
        let refusal = engine.finalize("f", admission, deadline - 1, None).unwrap_err();
        assert_eq!((refusal.code.number(), refusal.exit), (610, 6));
    }
    assert_eq!(code(engine.finalize("f-sealed", "sealed", i64::MAX, None)), 610, "the campaign is still open");
    assert_eq!(engine.status(Separation::NoProof).transcript_root, head, "a refusal leaves no trace");
    let open = engine.finalize("f-open", "open", deadline, None).unwrap();
    assert_eq!(code(engine.finalize("f-other", "open", deadline, None)), 625, "a second result for one admission");

    let closed = engine.close("A", None).unwrap();
    assert_eq!(engine.close("A", None).unwrap(), closed);
    assert_eq!(code(engine.finalize("f-sealed", "sealed", deadline - 1, None)), 610, "closed, but too early");
    let sealed = engine.finalize("f-sealed", "sealed", deadline, None).unwrap();
    // An earlier question about a result that is out gives the same receipt.
    assert_eq!(engine.finalize("f-open", "open", 0, None).unwrap(), open);
    assert_eq!((open.confirmation, sealed.confirmation), (false, true));
    // Both scored the same policy. The one that came out early must tell nothing about the one that waited.
    assert_eq!(open.policy_digest, sealed.policy_digest);
    assert_ne!(open.pin_binding.seed_commitment, sealed.pin_binding.seed_commitment, "the same hidden cases");
    assert_ne!(open.score_quanta, sealed.score_quanta);
    assert_eq!(sealed.pin_binding.core_digest, pin("A").core_digest);
    assert_eq!(sealed.pin_binding.artifact_digest, hash_bytes(b"policy"));
    assert_eq!(code(engine.close("never-committed", None)), 627);
    assert!(engine.verify_transcript_chain());
}

/// Whoever has read results must not choose what is scored next on the same hidden cases.
#[test]
fn a_closed_campaign_never_opens_again() {
    let mut engine = engine();
    engine.commit("A", pin("A"), None).unwrap();
    let quote = engine.quote("A", 10, 100, None).unwrap().quote_id;
    engine.close("A", None).unwrap();
    engine.commit("A", pin("A"), None).unwrap();
    assert_eq!(code(engine.quote("A", 10, 100, None)), 626);
    assert_eq!(code(engine.admit(admission("A", "k", &quote, 10))), 626);
    assert_eq!(code(engine.commit("A", CampaignPin { core_digest: hash_bytes(b"new"), ..pin("A") }, None)), 519);
}

#[test]
fn a_campaign_gives_sixteen_scores_and_an_expired_quote_gives_its_place_back() {
    let mut engine = engine();
    engine.commit("A", pin("A"), None).unwrap();
    let quotes: Vec<String> =
        (0..CAMPAIGN_ADMISSIONS).map(|_| engine.quote("A", 10, 5, None).unwrap().quote_id).collect();
    assert_eq!(code(engine.quote("A", 15, 5, None)), 626, "all places are quoted");
    engine.admit(admission("A", "k0", &quotes[0], 15)).unwrap();
    // At 16 the other quotes have expired: 15 places are free again, and the used one is not.
    let later: Vec<String> =
        (1..CAMPAIGN_ADMISSIONS).map(|_| engine.quote("A", 16, 5, None).unwrap().quote_id).collect();
    assert_eq!(code(engine.quote("A", 16, 5, None)), 626);
    for (n, quote) in later.iter().enumerate() {
        engine.admit(admission("A", &format!("k{}", n + 1), quote, 16)).unwrap();
    }
    assert_eq!(code(engine.quote("A", 1_000_000, 5, None)), 626, "a used place never comes back");
    // Another campaign has other hidden cases and its own places.
    engine.commit("B", pin("B"), None).unwrap();
    engine.quote("B", 1_000_000, 5, None).unwrap();
}

#[test]
fn a_clock_that_was_set_back_does_not_turn_the_history_back() {
    let mut engine = engine();
    engine.commit("A", pin("A"), None).unwrap();
    assert_eq!(engine.instant(7), 7);
    engine.quote("A", 50, 5, None).unwrap();
    assert_eq!((engine.instant(7), engine.instant(60)), (50, 60));
}

#[test]
fn others_must_not_read_the_secret_folder_or_the_key() {
    let dir = std::env::temp_dir().join(format!("fconc-seal-custody-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let key = dir.join("sealer.key");
    std::fs::write(&key, b"secret-key-bytes").unwrap();
    for (mode, open) in [(0o755, true), (0o750, true), (0o701, true), (0o700, false)] {
        std::fs::set_permissions(&dir, Permissions::from_mode(mode)).unwrap();
        let checked = verify_secret_dir_permissions(&dir);
        assert_eq!(checked.err().map(|e| (e.code.number(), e.exit)), open.then_some((601, 7)), "{mode:o}");
    }
    for (mode, open) in [(0o644, true), (0o640, true), (0o600, false)] {
        std::fs::set_permissions(&key, Permissions::from_mode(mode)).unwrap();
        let checked = verify_secret_file_permissions(&key);
        assert_eq!(checked.err().map(|e| (e.code.number(), e.exit)), open.then_some((601, 7)), "{mode:o}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
    // A key of this user's in a folder of the administrator's.
    let key = std::path::PathBuf::from(format!("/tmp/fconc-key-{}", std::process::id()));
    std::fs::write(&key, b"secret-key-bytes").unwrap();
    std::fs::set_permissions(&key, Permissions::from_mode(0o600)).unwrap();
    let (own, folder) = (std::fs::metadata(&key).unwrap().uid(), std::fs::symlink_metadata("/tmp").unwrap().uid());
    let checked = verify_secret_file_permissions(&key);
    std::fs::remove_file(&key).unwrap();
    assert_eq!(checked.err().map(|e| (e.code.number(), e.exit)), (own != folder).then_some((601, 7)));
}

#[test]
fn printing_the_engine_shows_no_secret() {
    let config = SealerConfig::for_test([5; 32], 0);
    let shown = format!("{config:?} {:?}", SealerEngine::new(config.clone()));
    assert!(shown.contains("[REDACTED]") && !shown.contains("5, 5"), "{shown}");
}
