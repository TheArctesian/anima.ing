//! Waiting prompts are private to the person on the local runner socket (THR-196).

use agent_threads::control::{Change, Outcome, Reply, Update};

pub(super) fn without_queue(reply: &Reply) -> Option<Reply> {
    match reply {
        Reply::Done {
            id,
            result: Outcome::Threads { threads, holder },
        } => {
            let mut threads = threads.clone();
            for row in &mut threads {
                row.queued.clear();
            }
            Some(Reply::Done {
                id: *id,
                result: Outcome::Threads {
                    threads,
                    holder: holder.clone(),
                },
            })
        }
        Reply::Done {
            id,
            result: Outcome::Earlier { updates },
        } => {
            let mut updates = updates.clone();
            for update in &mut updates {
                clear_update(update);
            }
            Some(Reply::Done {
                id: *id,
                result: Outcome::Earlier { updates },
            })
        }
        Reply::Update(update) if matches!(&update.change, Change::State { row, .. } if !row.queued.is_empty()) =>
        {
            let mut update = update.clone();
            clear_update(&mut update);
            Some(Reply::Update(update))
        }
        _ => None,
    }
}

fn clear_update(update: &mut Update) {
    if let Change::State { row, .. } = &mut update.change {
        row.queued.clear();
    }
}
