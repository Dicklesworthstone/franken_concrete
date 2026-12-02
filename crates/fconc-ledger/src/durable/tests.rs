use super::*;
use fconc_core::blake3::hash_bytes;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("fconc-crash-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}
fn author() -> Principal { Principal::Service(hash_bytes(b"crash-test")) }
fn stream() -> Stream { Stream { world: crate::journal::WorldKind::Sim, segment: hash_bytes(b"crash-segment") } }

#[test]
fn every_publish_boundary_preserves_exactly_one_committed_frontier() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    // Two distinct chunks exercise leaf/root publication, dedup and each fsync/rename.
    let mut payload = vec![11; CHUNK_SIZE + 37];
    payload[CHUNK_SIZE..].fill(29);
    let reference_path = Fixture::new();
    let mut reference = DurableJournal::create(&reference_path.0, CellId::MIN).unwrap();
    let writer = reference.writer();
    let before = reference.append(writer, author(), stream(), b"old").unwrap();
    let mut boundaries = Vec::new();
    let after = reference.append_with(writer, author(), stream(), &payload, &mut |point| { boundaries.push(point); Ok(()) }).unwrap();
    let expected_rows = reference.journal().unwrap().rows().to_vec();
    assert!(boundaries.contains(&Boundary::HeadRenamed));
    assert!(boundaries.contains(&Boundary::ObjectRenamed));
    assert!(boundaries.contains(&Boundary::FrameLengthWritten));
    drop(reference);

    for stop in 0..boundaries.len() {
        let fixture = Fixture::new();
        let mut writer = DurableJournal::create(&fixture.0, CellId::MIN).unwrap();
        writer.append(writer.writer(), author(), stream(), b"old").unwrap();
        let mut step = 0;
        let error = writer.append_with(writer.writer(), author(), stream(), &payload, &mut |_| {
            let hit = step == stop;
            step += 1;
            if hit { Err(io::Error::other("injected crash boundary")) } else { Ok(()) }
        }).unwrap_err();
        assert_eq!(error.refusal(), Some(RefusalCode::InterruptedPublishUnrecovered), "boundary {stop}");
        assert!(writer.journal().is_err());
        drop(writer);

        let plan = recovery_plan(&fixture.0).unwrap_or_else(|error| panic!("boundary {stop}: {error}"));
        assert!(plan.checkpoint == before || plan.checkpoint == after, "hybrid frontier at {stop}");
        if !plan.is_clean() {
            assert_eq!(verify(&fixture.0).unwrap_err().refusal(), Some(RefusalCode::InterruptedPublishUnrecovered));
        }
        recover(&fixture.0, plan.checkpoint).unwrap();
        assert_eq!(verify(&fixture.0).unwrap(), plan.checkpoint);
        let reopened = DurableJournal::open(&fixture.0).unwrap();
        let journal = reopened.journal().unwrap();
        assert_eq!(journal.rows(), &expected_rows[..plan.checkpoint.seq as usize]);
        for (_, body) in journal.projection().entries(stream()) {
            journal.cas().verify(*body).unwrap();
        }
    }
}

#[test]
fn root_is_published_after_every_child() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let mut journal = DurableJournal::create(&fixture.0, CellId::MIN).unwrap();
    let bytes = vec![5; CHUNK_SIZE + 17];
    let mut cas = Cas::default();
    let body = cas.put(&bytes);
    let root = fixture.0.join("objects").join(body.root.to_hex());
    journal.append_with(journal.writer(), author(), stream(), &bytes, &mut |point| {
        if point == Boundary::ObjectRenamed && root.exists() {
            for (key, _) in cas.objects() { assert!(fixture.0.join("objects").join(key.to_hex()).exists()); }
        }
        Ok(())
    }).unwrap();
}

#[test]
fn exhausted_epoch_does_not_modify_the_store() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let journal = DurableJournal::create(&fixture.0, CellId::MIN).unwrap();
    let mut head = journal.head;
    drop(journal);
    head.epoch = NonZeroU32::new(u32::MAX).unwrap();
    fs::write(fixture.0.join("HEAD"), head.encode()).unwrap();
    let before = fs::read(fixture.0.join("HEAD")).unwrap();
    assert_eq!(DurableJournal::open(&fixture.0).unwrap_err().refusal(), Some(RefusalCode::WriterFenced));
    assert_eq!(fs::read(fixture.0.join("HEAD")).unwrap(), before);
    assert!(!fixture.0.join("HEAD.next").exists());
}

#[test]
fn generation_cannot_precede_an_existing_row() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    drop(DurableJournal::create(&fixture.0, CellId::MIN).unwrap());
    let mut journal = DurableJournal::open(&fixture.0).unwrap();
    journal.append(journal.writer(), author(), stream(), b"epoch two").unwrap();
    let mut head = journal.head;
    drop(journal);
    head.epoch = NonZeroU32::MIN;
    fs::write(fixture.0.join("HEAD"), head.encode()).unwrap();
    assert_eq!(verify(&fixture.0).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
}
