//! Background device barrier for spend replay stems.
//!
//! Confirm records a snapshot height and does not `sync_data`. This thread
//! does, about every ten minutes, and publishes only the height it read
//! before the barrier.

use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rbitcoin_store::{spend_sync_due, SPEND_DURABLE_INTERVAL_MS};

/// Park after a failed checkpoint while the edge cap still wants another one.
/// A full ten-minute park would leave confirm blocked on that cap.
#[doc(hidden)]
pub const SPEND_FAIL_BACKOFF_MS: u64 = 1000;
/// How long a repeatedly failing checkpoint waits between WARN lines.
const SPEND_FAIL_WARN_GAP_MS: u64 = 60_000;

/// What one checkpoint failure should log.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointFailAction {
    /// First failure since the last success.
    First,
    /// The 60s reminder while it keeps failing.
    Again,
    /// Inside the gap; no line.
    Quiet,
}

/// Rate-limit the checkpoint failure WARN without hiding that it is still
/// failing. A recovery line is emitted once after any failure.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CheckpointFailLog {
    failures: u32,
    next_warn_ms: u64,
}

impl CheckpointFailLog {
    pub fn on_failure(&mut self, now_ms: u64) -> CheckpointFailAction {
        self.failures = self.failures.saturating_add(1);
        if self.failures == 1 {
            self.next_warn_ms = now_ms.saturating_add(SPEND_FAIL_WARN_GAP_MS);
            return CheckpointFailAction::First;
        }
        if now_ms >= self.next_warn_ms {
            self.next_warn_ms = now_ms.saturating_add(SPEND_FAIL_WARN_GAP_MS);
            return CheckpointFailAction::Again;
        }
        CheckpointFailAction::Quiet
    }

    /// Consecutive failures this success clears, if any.
    pub fn on_success(&mut self) -> Option<u32> {
        let failures = self.failures;
        self.failures = 0;
        self.next_warn_ms = 0;
        (failures > 0).then_some(failures)
    }
}

use crate::Query;

/// No park. The edge cap wants a checkpoint now, or the durable interval
/// has already elapsed (`wait == 0` does not sleep).
#[doc(hidden)]
pub fn checkpoint_wait_ms(elapsed_ms: u64, early: bool) -> Option<u64> {
    if early {
        return None;
    }
    let wait = SPEND_DURABLE_INTERVAL_MS.saturating_sub(elapsed_ms);
    if wait == 0 {
        return None;
    }
    Some(wait)
}

/// Due on the first catch-up, or once [`spend_sync_due`] says the interval elapsed.
#[doc(hidden)]
pub fn checkpoint_due(elapsed_ms: u64, early: bool) -> bool {
    if early {
        return true;
    }
    spend_sync_due(elapsed_ms)
}

/// What the thread does after one checkpoint attempt.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterCheckpoint {
    /// The publish landed. The next interval starts now.
    Reset,
    /// Shutdown asked the thread to leave. Do not park.
    Stop,
    /// The publish failed. Park this many milliseconds.
    Park(u64),
}

#[doc(hidden)]
pub fn after_checkpoint(published: bool, stop: bool, early: bool) -> AfterCheckpoint {
    if published {
        return AfterCheckpoint::Reset;
    }
    if stop {
        return AfterCheckpoint::Stop;
    }
    if early {
        return AfterCheckpoint::Park(SPEND_FAIL_BACKOFF_MS);
    }
    AfterCheckpoint::Park(SPEND_DURABLE_INTERVAL_MS)
}

/// A failed publish parks only while shutdown has not set the flag.
#[doc(hidden)]
pub fn park_while_running(stop_flag: bool) -> bool {
    !stop_flag
}

pub struct SpendSync {
    pub wake: Arc<(Mutex<bool>, Condvar)>,
    pub join: Option<JoinHandle<()>>,
}

impl SpendSync {
    pub fn spawn(query: Arc<Query>) -> Self {
        let wake = Arc::new((Mutex::new(false), Condvar::new()));
        query.store().bind_spend_sync_wake(Arc::clone(&wake));
        let flag = Arc::clone(&wake);
        let join = std::thread::Builder::new()
            .name("rbtc-spend-sync".into())
            .spawn(move || run(query, flag))
            .expect("spawn spend sync");
        Self {
            wake,
            join: Some(join),
        }
    }

    /// One checkpoint at the current snapshot, then join.
    pub fn shutdown(mut self) {
        self.stop_and_join();
    }

    #[doc(hidden)]
    pub fn stop_and_join(&mut self) {
        {
            let (lock, cv) = &*self.wake;
            let mut stop = lock.lock().unwrap();
            *stop = true;
            cv.notify_one();
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for SpendSync {
    fn drop(&mut self) {
        self.stop_and_join();
    }
}

#[doc(hidden)]
pub fn run(query: Arc<Query>, wake: Arc<(Mutex<bool>, Condvar)>) {
    let (lock, cv) = &*wake;
    let started = Instant::now();
    let mut fail_log = CheckpointFailLog::default();
    let mut since_ok = Instant::now();
    loop {
        let stop = {
            let guard = lock.lock().unwrap();
            if *guard {
                true
            } else {
                let elapsed = since_ok.elapsed().as_millis() as u64;
                let early = query.store().spend_checkpoint_early();
                if let Some(wait) = checkpoint_wait_ms(elapsed, early) {
                    let (guard, _) = cv.wait_timeout(guard, Duration::from_millis(wait)).unwrap();
                    *guard
                } else {
                    false
                }
            }
        };
        let elapsed = since_ok.elapsed().as_millis() as u64;
        let early = query.store().spend_checkpoint_early();
        if !stop && !checkpoint_due(elapsed, early) {
            continue;
        }
        let published = match checkpoint(&query) {
            Ok(()) => {
                if let Some(failures) = fail_log.on_success() {
                    rbitcoin_log::info!(
                        "store: spend checkpoint recovered after {failures} failure(s)"
                    );
                }
                true
            }
            Err(e) => {
                let now_ms = started.elapsed().as_millis() as u64;
                match fail_log.on_failure(now_ms) {
                    CheckpointFailAction::First => {
                        rbitcoin_log::warn!("store: spend checkpoint: {e}");
                    }
                    CheckpointFailAction::Again => {
                        rbitcoin_log::warn!(
                            "store: spend checkpoint still failing ({failures} in a row): {e}",
                            failures = fail_log.failures
                        );
                    }
                    CheckpointFailAction::Quiet => {}
                }
                false
            }
        };
        query.store().relax_spend_pace();
        // A failed publish stays due. While the edge cap is armed, wait
        // one second. Otherwise wait the full interval, even when this
        // attempt started with a fresh timer. Shutdown does not park.
        match after_checkpoint(published, stop, query.store().spend_checkpoint_early()) {
            AfterCheckpoint::Reset => since_ok = Instant::now(),
            AfterCheckpoint::Stop => {}
            AfterCheckpoint::Park(park) => {
                let guard = lock.lock().unwrap();
                if park_while_running(*guard) {
                    let _ = cv.wait_timeout(guard, Duration::from_millis(park)).unwrap();
                }
            }
        }
        if stop {
            break;
        }
    }
}

#[doc(hidden)]
pub fn checkpoint(query: &Query) -> Result<(), rbitcoin_store::StoreError> {
    let started = Instant::now();
    let result = query.store().checkpoint_observed_spend();
    if result.is_ok() {
        let notes = query.store().txs.spend_delta_stats().notes_bytes;
        query
            .confirm_stats()
            .note_spend_checkpoint(started.elapsed().as_millis() as u64, notes);
    }
    result
}
