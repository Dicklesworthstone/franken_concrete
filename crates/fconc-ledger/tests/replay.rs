//! Deterministic journal replay, corruption refusal and stable root fixtures.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::refusal::RefusalCode;
use fconc_ledger::cas::{CHUNK_SIZE, Cas};
use fconc_ledger::journal::{CellId, Journal, JournalEntry, Principal, Stream, WorldKind, replay};

#[test]
fn rebuild_one_hundred_prefixes_and_detect_tampering() {
    let mut source = Journal::new(CellId::MIN);
    let mut writer = source.writer();
    let segment = hash_bytes(b"one");
    let stream = Stream {world: WorldKind::Sim, segment};
    let other_world = Stream {world: WorldKind::Replay, segment};
    let other_segment = Stream {world: WorldKind::Sim, segment: hash_bytes(b"two")};
    let author = Principal::Agent {model: hash_bytes(b"m"), version: hash_bytes(b"v"), desk: hash_bytes(b"d")};
    for i in 0..100u64 {
        if i % 7 == 0 { writer = source.rotate_writer().unwrap(); }
        let key = [stream, other_world, other_segment][i as usize % 3];
        let head = source.append(writer, author, key, &i.to_le_bytes()).unwrap();
        assert_eq!(replay(head, source.rows(), source.cas()).unwrap(), *source.projection());
    }
    assert_eq!(source.projection().entries(stream).len(), 34);
    assert_eq!(source.projection().entries(other_world).len(), 33);
    let mut clean = Cas::default();
    for (digest, object) in source.cas().objects() {
        clean.import(digest, object).unwrap();
    }
    let head = source.checkpoint();
    let mut rows = source.rows().to_vec();
    let bad = Err(RefusalCode::DigestMismatch);
    assert_eq!(replay(head, &rows, &Cas::default()), bad);
    assert_eq!(replay(head, &rows[..99], &clean), bad);
    let mut forged = head;
    forged.root = ContentHash([0;32]);
    assert_eq!(replay(forged, &rows, &clean), bad);
    rows.swap(22,23);
    assert_eq!(replay(head, &rows, &clean), bad);
    rows.swap(22,23);
    // Change only the final author, retaining a decodable row and a valid preceding chain.
    rows[99][26] ^= 1;
    assert_eq!(replay(head, &rows, &clean), bad);
}

#[test]
fn versions_widths_and_principal_tags_are_canonical() {
    let mut j = Journal::new(CellId::new(513).unwrap());
    let id = hash_bytes(b"x");
    let stream = Stream {world: WorldKind::Shadow, segment: id};
    for author in [Principal::Human(id), Principal::Service(id), Principal::Sealer(id)] {
        j.append(j.writer(), author, stream, b"").unwrap();
    }
    let row = &j.rows()[0];
    assert_eq!(&row[..5], b"FCLJ\x01");
    assert_eq!(&row[5..13], &[1,0,0,0,0,0,0,0]);
    assert_eq!(&row[13..21], &[1,2,0,0,0,0,0,0]);
    assert_eq!(&row[21..25], &[1,0,0,0]);
    assert_eq!(row[25], 0);
    assert_eq!(row[90], 2);
    assert_eq!(row.len(), 163);
    for row in j.rows() {
        assert_eq!(JournalEntry::decode(row).unwrap().encode(), *row);
        for n in 0..row.len() { assert_eq!(JournalEntry::decode(&row[..n]), Err(RefusalCode::DigestMismatch)); }
        let mut bad = row.clone();
        bad.push(0);
        assert_eq!(JournalEntry::decode(&bad), Err(RefusalCode::DigestMismatch));
    }
}

#[test]
fn stale_writer_has_no_side_effects() {
    let mut j = Journal::new(CellId::MIN);
    let stale = j.writer();
    j.rotate_writer().unwrap();
    let before = j.checkpoint();
    let key = hash_bytes(b"key");
    let stream = Stream {world: WorldKind::Sim, segment: key};
    let author = Principal::Service(key);
    let foreign = Journal::new(CellId::new(2).unwrap()).writer();
    for writer in [foreign, stale] {
        assert_eq!(j.append(writer, author, stream, b"discarded"), Err(RefusalCode::WriterFenced));
    }
    assert_eq!(j.checkpoint(), before);
    assert_eq!(j.cas().objects().count(), 0);
}

#[test]
fn cas_boundaries_deduplication_and_independent_import() {
    let mut cas = Cas::default();
    let empty = cas.put(b"");
    cas.verify(empty).unwrap();
    let data = vec![9; CHUNK_SIZE + 1];
    let full = cas.put(&data[..CHUNK_SIZE]);
    let multi = cas.put(&data);
    assert_ne!(multi.root, full.root);
    assert_eq!(cas.objects().count(), 4);
    let mut imported = Cas::default();
    for (id, record) in cas.objects() {
        let mut damaged = record.to_vec();
        damaged[0] ^= 1;
        assert_eq!(imported.import(id, &damaged), Err(RefusalCode::DigestMismatch));
        if id != full.root { imported.import(id, record).unwrap(); }
    }
    assert_eq!(imported.verify(multi), Err(RefusalCode::DigestMismatch));
    let mut visited = false;
    assert!(imported.chunks(multi, |_| visited = true).is_err());
    assert!(!visited);
    let (_, leaf) = cas.objects().find(|(id,_)| *id == full.root).unwrap();
    imported.import(full.root, leaf).unwrap();
    let mut actual = Vec::new();
    imported.chunks(multi, |s| actual.extend_from_slice(s)).unwrap();
    assert_eq!(actual, data);
    let mut wrong = multi;
    wrong.len += 1;
    assert_eq!(imported.verify(wrong), Err(RefusalCode::DigestMismatch));
}

#[test]
fn two_delivery_events_match_independent_chain_and_mmr_vectors() {
    // Independent BLAKE3 reference encoder (empty and abc checked against official vectors).
    // These bind the canonical fixture bytes, domain separation, peak order and LE widths.
    let mut journal = Journal::new(CellId::MIN);
    let writer = journal.writer();
    let author = Principal::Service(hash_bytes(b"example-dispatcher"));
    let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") };
    journal.append(writer, author, stream, b"loaded").unwrap();
    let head = journal.append(writer, author, stream, b"delivered").unwrap();
    assert_eq!(head.last.to_hex(), "a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f");
    assert_eq!(head.root.to_hex(), "e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b");
}
