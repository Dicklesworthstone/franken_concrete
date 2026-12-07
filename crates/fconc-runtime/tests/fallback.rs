//! Regression coverage for structured cancellation and fallback worker teardown.

use fconc_runtime::{FallbackCancelToken, RuntimeError, StdFallbackShell};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[test]
fn late_ancestor_cancellation_reaches_existing_and_future_descendants() {
    let root = FallbackCancelToken::default();
    let child = root.child();
    let grandchild = child.child();
    let great_grandchild = grandchild.child();
    let cloned_descendant = great_grandchild.clone();
    let sibling = root.child();

    assert!(!great_grandchild.is_cancelled());
    // The full ancestry must survive even after an intermediate handle is dropped.
    drop(child);
    root.cancel();

    for token in [&root, &grandchild, &great_grandchild, &cloned_descendant, &sibling] {
        assert!(token.is_cancelled());
        assert_eq!(token.checkpoint().unwrap_err().exit, 8);
    }
    assert!(grandchild.child().child().is_cancelled());
    assert!(root.child().is_cancelled());
}

#[test]
fn cancellation_stays_within_the_cancelled_subtree() {
    let root = FallbackCancelToken::default();
    let branch = root.child();
    let descendant = branch.child().child();
    let sibling = root.child();

    branch.cancel();

    assert!(branch.is_cancelled());
    assert!(descendant.is_cancelled());
    assert!(branch.child().child().is_cancelled());
    assert!(!root.is_cancelled());
    assert!(!sibling.is_cancelled());
    assert!(!sibling.child().is_cancelled());
    assert!(!root.child().is_cancelled());
}

struct Finished(Arc<AtomicUsize>);

impl Drop for Finished {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn check_later_worker_failure(panics: bool) {
    type Task = Box<dyn FnOnce(FallbackCancelToken) -> Result<(), RuntimeError> + Send>;
    let shell = StdFallbackShell::new();
    let observed_cancel = Arc::new(AtomicBool::new(false));
    let finished = Arc::new(AtomicUsize::new(0));
    let first_observed = Arc::clone(&observed_cancel);
    let first_finished = Arc::clone(&finished);
    let second_finished = Arc::clone(&finished);
    let err = shell
        .run_region("later-worker-failure", |scope| {
            let (started_tx, started_rx) = std::sync::mpsc::channel();
            let obligation = scope.reserve_obligation("waiting-worker-cleanup");
            let tasks: Vec<Task> = vec![
                Box::new(move |token| {
                    let _finished = Finished(first_finished);
                    started_tx.send(()).unwrap();
                    // A regression must fail an assertion, not leave cargo test hung on join.
                    let deadline = Instant::now() + Duration::from_secs(5);
                    while !token.is_cancelled() && Instant::now() < deadline {
                        std::thread::park_timeout(Duration::from_millis(1));
                    }
                    first_observed.store(token.is_cancelled(), Ordering::SeqCst);
                    obligation.abort();
                    Ok(())
                }),
                Box::new(move |_| {
                    let _finished = Finished(second_finished);
                    started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                    assert!(!panics, "later worker panicked");
                    Err(RuntimeError { exit: 8, detail: "later worker failed".to_owned() })
                }),
            ];
            scope.run_scoped_workers(tasks)
        })
        .unwrap_err();

    assert!(
        observed_cancel.load(Ordering::SeqCst),
        "a later failure must cancel the earlier waiting worker before joining it"
    );
    assert_eq!(finished.load(Ordering::SeqCst), 2, "both workers must finish teardown before the region returns");
    assert_eq!(err.exit, 8);
    assert!(err.detail.contains(if panics { "panicked" } else { "later worker failed" }));
    assert!(!shell.cancel_token().is_cancelled(), "worker failure must not cancel the parent shell");
    let (value, receipt) = shell
        .run_region("unrelated-followup", |scope| {
            scope.checkpoint()?;
            Ok(17)
        })
        .unwrap();
    assert_eq!(value, 17);
    assert!(!receipt.cancelled);
}

#[test]
fn later_error_cancels_an_earlier_waiting_worker_and_joins_every_worker() {
    check_later_worker_failure(false);
}

#[test]
fn later_panic_cancels_an_earlier_waiting_worker_and_joins_every_worker() {
    check_later_worker_failure(true);
}

#[test]
fn successful_workers_do_not_cancel_the_region() {
    let shell = StdFallbackShell::new();
    let (values, receipt) = shell
        .run_region("successful-workers", |scope| {
            scope.run_scoped_workers(vec![
                |token: FallbackCancelToken| {
                    token.checkpoint()?;
                    Ok(1)
                },
                |token: FallbackCancelToken| {
                    token.checkpoint()?;
                    Ok(2)
                },
            ])
        })
        .unwrap();
    assert_eq!(values, [1, 2]);
    assert!(!receipt.cancelled);
    assert!(!shell.cancel_token().is_cancelled());
}
