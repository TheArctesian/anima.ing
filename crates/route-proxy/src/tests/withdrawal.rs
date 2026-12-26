//! An open connection ends when its route leaves the table (K10 Section 4, version 0.8).

mod follow;

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use crate::withdrawal::Table;

#[tokio::test]
async fn a_connection_ends_at_the_read_that_takes_its_route_away() {
    let table = Arc::new(Table::default());
    let serves = Arc::new(AtomicBool::new(true));
    let waiting = {
        let (table, serves) = (Arc::clone(&table), Arc::clone(&serves));
        tokio::spawn(async move {
            table
                .until_withdrawn(|| serves.load(Ordering::SeqCst))
                .await;
        })
    };
    table.read_again();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(
        !waiting.is_finished(),
        "a read that keeps the route keeps the connection"
    );
    serves.store(false, Ordering::SeqCst);
    table.read_again();
    tokio::time::timeout(Duration::from_secs(2), waiting)
        .await
        .expect("the connection ends")
        .unwrap();
}
