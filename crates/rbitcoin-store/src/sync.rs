//! `std::sync` behind one import. `--cfg loom` swaps in loom's atomics,
//! mutex, and rwlock so a model can see Class C sequence counters, the
//! `VarTable` publish counter, the UTXO view word, and `ShDirty`'s scope.
//! Production is `std`. Shuttle does not rebuild this crate's locks:
//! its model is the script-pool idle turn.

#[cfg(loom)]
pub use loom::sync::{atomic, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[cfg(not(loom))]
pub use std::sync::{atomic, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Pause a reader while a writer is in the odd section. A model has to yield
/// the thread here. Production is a processor hint.
#[cfg(loom)]
pub fn spin() {
    atomic::spin_loop_hint();
}

#[cfg(not(loom))]
pub fn spin() {
    std::hint::spin_loop();
}
