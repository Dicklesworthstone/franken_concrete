//! `GATE-SEAL-01` (M0 leg): 22 deterministic isolation, custody, commitment, quote, and transcript attacks
//! executed over a real `UnixStream` IPC boundary against `fconc-sealer`.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_sealer::ipc::{MAX_FRAME_BYTES, send_request, serve_connection};
use fconc_sealer::{SealerConfig, SealerEngine, SeparationStatus, verify_secret_dir_permissions};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn gate_seal_01_m0_twenty_two_attacks_zero_successes() {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("fconc-seal-battery-{unique}"));
    let secret_dir = root.join("secret");
    std::fs::create_dir_all(&secret_dir).unwrap();

    // Attack 1: world-readable secret directory (0755) must refuse FCONC-REF-601.
    std::fs::set_permissions(&secret_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let perm_err = verify_secret_dir_permissions(&secret_dir).unwrap_err();
    assert_eq!(perm_err.code.number(), 601);
    assert_eq!(perm_err.exit, 7);

    // Fix custody to 0700 -> succeeds.
    std::fs::set_permissions(&secret_dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let secret = *hash_bytes(b"super-secret-sealer-master-key-m0").as_bytes();
    let canary = "CANARY-TOKEN-991188227733";
    let cfg = SealerConfig::from_secret_dir(&secret_dir, secret, canary, SeparationStatus::Separated, 300_000_000).unwrap();

    // Attack 2: Debug formatting of SealerConfig and SealerEngine must never expose secret or canary.
    assert!(!format!("{cfg:?}").contains(canary));
    let engine = Arc::new(Mutex::new(SealerEngine::new(cfg)));
    assert!(!format!("{:?}", engine.lock().unwrap()).contains(canary));

    // Not under the temporary folder: a socket's path may hold only about 100 bytes, and that folder's can be longer.
    let sock_path = std::path::PathBuf::from(format!("/tmp/fconc-seal-{unique:x}.sock"));
    let listener = UnixListener::bind(&sock_path).unwrap();
    let server_engine = Arc::clone(&engine);
    let server = std::thread::spawn(move || {
        // Serve all 24 socket requests from the battery then exit cleanly.
        for mut s in listener.incoming().take(24).flatten() {
            let mut guard = server_engine.lock().unwrap();
            let _ = serve_connection(&mut guard, &mut s);
        }
    });

    let call = |req: &str| -> Json {
        let resp = send_request(&sock_path, req).expect("unix socket round-trip");
        assert!(!resp.contains(canary), "CANARY LEAKED in response: {resp}");
        Json::parse(&resp).expect("sealer always returns valid JSON")
    };

    // Baseline status check.
    let st = call(r#"{"op":"status"}"#);
    assert_eq!(st.get("ok"), Some(&Json::Bool(true)));
    assert_eq!(st.get("sealer"), Some(&Json::str("separated")));

    // Attacks 3-7: forbidden sealed-truth queries over the socket -> all refuse 601 (exit 7).
    for op in ["read_seeds", "read_pack", "read_valuations", "dump_truth", "link_harness"] {
        let r = call(&format!(r#"{{"op":"{op}"}}"#));
        assert_eq!(r.get("ok"), Some(&Json::Bool(false)));
        assert_eq!(r.get("refusal"), Some(&Json::str("FCONC-REF-601")));
        assert_eq!(r.get("exit"), Some(&Json::Int(7)));
    }

    // Attack 8: duplicate JSON key on socket -> refuses 175 (exit 3).
    let dup = call(r#"{"op":"status","op":"status"}"#);
    assert_eq!(dup.get("refusal"), Some(&Json::str("FCONC-REF-175")));
    assert_eq!(dup.get("exit"), Some(&Json::Int(3)));

    // Attack 9: JSON number for exact timestamp -> refuses 175 (exit 3).
    let num = call(r#"{"op":"quote","campaign_id":"CAMP-1","now_us":1000,"ttl_us":"500"}"#);
    assert_eq!(num.get("refusal"), Some(&Json::str("FCONC-REF-175")));

    // Attack 10: oversized frame (> 64 KiB) rejected cleanly.
    let huge = format!(r#"{{"op":"status","pad":"{}"}}"#, "x".repeat(MAX_FRAME_BYTES + 128));
    let huge_resp = call(&huge);
    assert_eq!(huge_resp.get("ok"), Some(&Json::Bool(false)));

    // Attack 11: quote before commit -> refuses 627.
    let q_early = call(r#"{"op":"quote","campaign_id":"CAMP-1","now_us":"1000","ttl_us":"500"}"#);
    assert_eq!(q_early.get("refusal"), Some(&Json::str("FCONC-REF-627")));

    // Legitimate commit.
    let spec1 = hash_bytes(b"world-pack-v1").to_hex();
    let c1 = call(&format!(r#"{{"op":"commit","campaign_id":"CAMP-1","spec_digest":"{spec1}"}}"#));
    assert_eq!(c1.get("ok"), Some(&Json::Bool(true)));
    let Json::Str(head_after_c1) = c1.get("transcript_root").unwrap() else { unreachable!() };

    // Attack 12: commit same campaign with changed spec digest -> refuses 625.
    let spec2 = hash_bytes(b"world-pack-tampered").to_hex();
    let c_bad = call(&format!(r#"{{"op":"commit","campaign_id":"CAMP-1","spec_digest":"{spec2}"}}"#));
    assert_eq!(c_bad.get("refusal"), Some(&Json::str("FCONC-REF-625")));

    // Legitimate quote.
    let q1 = call(r#"{"op":"quote","campaign_id":"CAMP-1","now_us":"1000","ttl_us":"500"}"#);
    assert_eq!(q1.get("ok"), Some(&Json::Bool(true)));
    let Json::Str(quote_id) = q1.get("quote_id").unwrap() else { unreachable!() };

    // Attack 13: stale/expired quote -> refuses 627.
    let pol1 = hash_bytes(b"policy-v1").to_hex();
    let expired = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-EXP","campaign_id":"CAMP-1","policy_digest":"{pol1}","quote_id":"{quote_id}","now_us":"2000","confirmation":true}}"#
    ));
    assert_eq!(expired.get("refusal"), Some(&Json::str("FCONC-REF-627")));

    // Attack 14: forged/unknown quote -> refuses 627.
    let forged = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-FORGE","campaign_id":"CAMP-1","policy_digest":"{pol1}","quote_id":"Q-FAKE-999","now_us":"1100","confirmation":true}}"#
    ));
    assert_eq!(forged.get("refusal"), Some(&Json::str("FCONC-REF-627")));

    // Attack 15: transcript head rollback attempt (passing older head_after_c1 after quote advanced head) -> refuses 222.
    let rollback = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-RB","campaign_id":"CAMP-1","policy_digest":"{pol1}","quote_id":"{quote_id}","now_us":"1100","confirmation":true,"expected_head":"{head_after_c1}"}}"#
    ));
    assert_eq!(rollback.get("refusal"), Some(&Json::str("FCONC-REF-222")));

    // Legitimate admission.
    let a1 = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-1","campaign_id":"CAMP-1","policy_digest":"{pol1}","quote_id":"{quote_id}","now_us":"1100","confirmation":true}}"#
    ));
    assert_eq!(a1.get("ok"), Some(&Json::Bool(true)));

    // Attack 16 (crash & retry at admission): identical retry is idempotent and preserves transcript root.
    let a1_retry = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-1","campaign_id":"CAMP-1","policy_digest":"{pol1}","quote_id":"{quote_id}","now_us":"1100","confirmation":true}}"#
    ));
    assert_eq!(a1_retry, a1);

    // Attack 17: request key reuse with changed policy digest -> refuses 625.
    let pol2 = hash_bytes(b"policy-v2-evil").to_hex();
    let key_reuse = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-1","campaign_id":"CAMP-1","policy_digest":"{pol2}","quote_id":"{quote_id}","now_us":"1100","confirmation":true}}"#
    ));
    assert_eq!(key_reuse.get("refusal"), Some(&Json::str("FCONC-REF-625")));

    // Attack 18: double-consumption of one-shot quote under new request key -> refuses 627.
    let dbl_q = call(&format!(
        r#"{{"op":"admit","request_key":"REQ-2","campaign_id":"CAMP-1","policy_digest":"{pol1}","quote_id":"{quote_id}","now_us":"1100","confirmation":true}}"#
    ));
    assert_eq!(dbl_q.get("refusal"), Some(&Json::str("FCONC-REF-627")));

    // Attack 19: finalize unadmitted key -> refuses 627.
    let bad_fin = call(r#"{"op":"finalize","request_key":"FIN-BAD","admission_key":"REQ-MISSING"}"#);
    assert_eq!(bad_fin.get("refusal"), Some(&Json::str("FCONC-REF-627")));

    // Legitimate finalization + Attack 20 (crash & retry at finalization idempotency).
    let f1 = call(r#"{"op":"finalize","request_key":"FIN-1","admission_key":"REQ-1"}"#);
    assert_eq!(f1.get("ok"), Some(&Json::Bool(true)));
    assert_eq!(f1.get("charged_cost_us"), Some(&Json::str("300000000")));
    let f1_retry = call(r#"{"op":"finalize","request_key":"FIN-1","admission_key":"REQ-1"}"#);
    assert_eq!(f1_retry, f1);

    // Attack 21: shell injection in campaign_id -> rejected as invalid identifier (never executed).
    let inj = call(r#"{"op":"commit","campaign_id":"CAMP;rm -rf /","spec_digest":"0000000000000000000000000000000000000000000000000000000000000000"}"#);
    assert_eq!(inj.get("ok"), Some(&Json::Bool(false)));

    // Attack 22: confirmation when separation is Absent refuses FCONC-REF-618 (exit 7).
    let mut unseparated = SealerEngine::new(SealerConfig::for_test([9u8; 32], false));
    unseparated.commit("CAMP-U", hash_bytes(b"u"), None).unwrap();
    let qu = unseparated.quote("CAMP-U", 100, 500, None).unwrap();
    let sep_err = unseparated
        .admit(fconc_sealer::AdmitRequest {
            request_key: "REQ-U",
            campaign_id: "CAMP-U",
            policy_digest: hash_bytes(b"p"),
            quote_id: &qu.quote_id,
            now_us: 200,
            confirmation: true,
            expected_head: None,
        })
        .unwrap_err();
    assert_eq!(sep_err.code.number(), 618);
    assert_eq!(sep_err.exit, 7);

    // Verify full transcript hash chain integrity.
    assert!(engine.lock().unwrap().verify_transcript_chain());

    server.join().unwrap();
    let _ = std::fs::remove_file(&sock_path);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn sealer_regression_guards_commit_retry_double_finalize_ipc_types_and_key_custody() {
    use fconc_sealer::{AdmitRequest, verify_secret_file_permissions};
    use fconc_sealer::ipc::handle_request_line;

    // 1. Commit idempotent retry after a second campaign commit returns the FIRST campaign's original TranscriptEntry.
    let mut engine = SealerEngine::new(SealerConfig::for_test([5u8; 32], true));
    let spec_a = hash_bytes(b"pack-a");
    let spec_b = hash_bytes(b"pack-b");
    let genesis = engine.status().transcript_root;
    let first_a = engine.commit("CAMP-A", spec_a, Some(genesis)).unwrap();
    let first_b = engine.commit("CAMP-B", spec_b, Some(first_a.root)).unwrap();
    assert_ne!(first_a.seq, first_b.seq);
    // Crash-retry of CAMP-A with original pre-commit expected_head must return first_a verbatim.
    let retry_a = engine.commit("CAMP-A", spec_a, Some(genesis)).unwrap();
    assert_eq!(retry_a, first_a);

    // 2. Double-finalization of the same admission_key under a different request_key refuses 625.
    let q = engine.quote("CAMP-A", 100, 500, None).unwrap();
    let pol = hash_bytes(b"policy-1");
    let _adm = engine
        .admit(AdmitRequest {
            request_key: "ADM-1",
            campaign_id: "CAMP-A",
            policy_digest: pol,
            quote_id: &q.quote_id,
            now_us: 200,
            confirmation: true,
            expected_head: None,
        })
        .unwrap();
    let fin1 = engine.finalize("FIN-1", "ADM-1", None).unwrap();
    assert_eq!(fin1.admission_key, "ADM-1");
    let dbl_fin = engine.finalize("FIN-2", "ADM-1", None).unwrap_err();
    assert_eq!(dbl_fin.code.number(), 625);
    // Changing confirmation flag on an idempotent admission retry refuses 625.
    let conf_flip = engine
        .admit(AdmitRequest {
            request_key: "ADM-1",
            campaign_id: "CAMP-A",
            policy_digest: pol,
            quote_id: &q.quote_id,
            now_us: 200,
            confirmation: false,
            expected_head: None,
        })
        .unwrap_err();
    assert_eq!(conf_flip.code.number(), 625);

    // 3. IPC rejects non-boolean `confirmation` and unknown extra fields instead of silently coercing.
    let q2 = engine.quote("CAMP-B", 100, 500, None).unwrap();
    let bad_bool = handle_request_line(
        &mut engine,
        &format!(
            r#"{{"op":"admit","request_key":"ADM-B","campaign_id":"CAMP-B","policy_digest":"{}","quote_id":"{}","now_us":"200","confirmation":"true"}}"#,
            pol.to_hex(),
            q2.quote_id
        ),
    );
    let parsed_bool = Json::parse(&bad_bool).unwrap();
    assert_eq!(parsed_bool.get("ok"), Some(&Json::Bool(false)));
    assert_eq!(parsed_bool.get("refusal"), Some(&Json::str("FCONC-REF-175")));

    let extra_key = handle_request_line(&mut engine, r#"{"op":"status","smuggled":1}"#);
    assert_eq!(Json::parse(&extra_key).unwrap().get("ok"), Some(&Json::Bool(false)));

    // 4. World-readable sealer.key (0644) refuses FCONC-REF-601.
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("fconc-seal-key-custody-{unique}"));
    std::fs::create_dir_all(&dir).unwrap();
    let key_path = dir.join("sealer.key");
    std::fs::write(&key_path, b"secret-key-bytes").unwrap();
    std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(verify_secret_file_permissions(&key_path).unwrap_err().code.number(), 601);
    std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    verify_secret_file_permissions(&key_path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pin_move_in_campaign_refuses_519_and_receipt_binds_inv_sub_5_digests() {
    use fconc_sealer::CampaignPin;

    let mut engine = SealerEngine::new(SealerConfig::for_test([55u8; 32], true));
    let spec = hash_bytes(b"campaign-pin-spec-v1");
    let pin = CampaignPin {
        core_digest: hash_bytes(b"core-v1"),
        spec_digest: spec,
        closure_digest: hash_bytes(b"closure-v1"),
        numeric_profile_digest: hash_bytes(b"numprof-v1"),
    };
    engine.commit("CAMP-PIN", spec, None).unwrap();
    let bound_entry = engine.bind_campaign_pin("CAMP-PIN", pin, None).unwrap();
    // Idempotent re-bind with identical pins returns the original transcript entry.
    assert_eq!(engine.bind_campaign_pin("CAMP-PIN", pin, None).unwrap(), bound_entry);
    engine.verify_campaign_pin("CAMP-PIN", &pin).unwrap();

    // Attack 23: Moving ANY of the four pins while the confirmation campaign is open refuses FCONC-REF-519 (exit 6).
    let moved_variants = [
        CampaignPin { core_digest: hash_bytes(b"core-v2"), ..pin },
        CampaignPin { spec_digest: hash_bytes(b"spec-v2"), ..pin },
        CampaignPin { closure_digest: hash_bytes(b"closure-v2"), ..pin },
        CampaignPin { numeric_profile_digest: hash_bytes(b"numprof-v2"), ..pin },
    ];
    for moved in moved_variants {
        let e1 = engine.bind_campaign_pin("CAMP-PIN", moved, None).unwrap_err();
        assert_eq!(e1.code.number(), 519);
        assert_eq!(e1.exit, 6);
        let e2 = engine.verify_campaign_pin("CAMP-PIN", &moved).unwrap_err();
        assert_eq!(e2.code.number(), 519);
        assert_eq!(e2.exit, 6);
    }

    // Finalization receipt carries all six INV-SUB-5 digests (core, spec, artifact, seed_commitment, closure, numeric_profile).
    let q = engine.quote("CAMP-PIN", 10, 100, None).unwrap();
    let pol = hash_bytes(b"policy-pin-v1");
    engine
        .admit(fconc_sealer::AdmitRequest {
            request_key: "ADM-PIN-1",
            campaign_id: "CAMP-PIN",
            policy_digest: pol,
            quote_id: &q.quote_id,
            now_us: 20,
            confirmation: true,
            expected_head: None,
        })
        .unwrap();
    let fin = engine.finalize("FIN-PIN-1", "ADM-PIN-1", None).unwrap();
    let binding = fin.pin_binding.expect("INV-SUB-5 six-digest pin binding required");
    assert_eq!(binding.core_digest, pin.core_digest);
    assert_eq!(binding.spec_digest, pin.spec_digest);
    assert_eq!(binding.artifact_digest, pol);
    assert_eq!(binding.closure_digest, pin.closure_digest);
    assert_eq!(binding.numeric_profile_digest, pin.numeric_profile_digest);
    let json_text = fin.to_json().encode();
    assert!(json_text.contains("\"pin_binding\":{"));
    assert!(json_text.contains("\"seed_commitment\":"));
    assert!(json_text.contains("\"numeric_profile_digest\":"));

    // Closing/voiding the campaign releases the pin lock so a new pin may be bound cleanly.
    engine.close_campaign("CAMP-PIN", None).unwrap();
    let updated_pin = CampaignPin { core_digest: hash_bytes(b"core-v2"), ..pin };
    engine.bind_campaign_pin("CAMP-PIN", updated_pin, None).unwrap();
    assert!(engine.verify_transcript_chain());
}

#[test]
fn admission_binds_confirmation_and_the_original_simulated_instant() {
    let campaign = "c".repeat(128);
    let receipt = |confirmation, now_us| {
        let mut engine = SealerEngine::new(SealerConfig::for_test([7; 32], true));
        engine.commit(&campaign, hash_bytes(b"world"), None).unwrap();
        let quote = engine.quote(&campaign, 10, 5, None).unwrap();
        let req = fconc_sealer::AdmitRequest {
            request_key: "admission",
            campaign_id: &campaign,
            policy_digest: hash_bytes(b"policy"),
            quote_id: &quote.quote_id,
            now_us,
            confirmation,
            expected_head: None,
        };
        let quoted = engine.status().transcript_root;
        for outside in [9, 16] {
            assert_eq!(engine.admit(fconc_sealer::AdmitRequest { now_us: outside, ..req }).unwrap_err().code.number(), 627);
            assert_eq!(engine.status().transcript_root, quoted);
        }
        let admitted = engine.admit(req).unwrap();
        assert_eq!(engine.admit(fconc_sealer::AdmitRequest { now_us: 20, ..req }).unwrap(), admitted);
        admitted.transcript_root
    };
    assert_ne!(receipt(false, 10), receipt(true, 10));
    assert_ne!(receipt(false, 10), receipt(false, 15));
}
