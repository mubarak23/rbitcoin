//! A failed scripthash publish holds the mark before it drops the scope.
//! `flush` waits on that scope, so it cannot unlink `scripthash.dirty`
//! while `held` is still false.

use std::sync::Arc;

#[test]
fn a_failed_publish_keeps_the_dirty_mark() {
    super::engine::check_at_most(2, || {
        let dir = std::env::temp_dir().join(format!("rbtc-sh-dirty-model-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let table =
            Arc::new(rbitcoin_store::scripthash::ScriptHashTable::create_tiny(&dir).unwrap());
        let publishing = Arc::clone(&table);
        let writer = loom::thread::spawn(move || publishing.publish_that_fails());
        let flushing = Arc::clone(&table);
        let flusher = loom::thread::spawn(move || flushing.flush());
        let published = writer.join().unwrap();
        let flushed = flusher.join().unwrap();
        assert!(published.is_err(), "the model publish returned Ok");
        assert!(flushed.is_ok(), "flush failed: {flushed:?}");
        let mark = dir.join(rbitcoin_store::scripthash::SH_DIRTY_NAME);
        if !mark.is_file() {
            panic!("flush unlinked scripthash.dirty for a publish that failed");
        }
        let _ = std::fs::remove_dir_all(&dir);
    });
}
