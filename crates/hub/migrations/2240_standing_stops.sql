-- A stop with no end time for a thread that the hub started (WKS-054 to WKS-056, K10 Section 6.5 C, task WK9
-- of docs/proposals/workstreams.md). It stands while the launch can have a thread that the hub controls: the
-- other columns of the row say when that ends, so no second state is kept.
alter table agent_threads.launches add column stop_asked_at timestamptz;

create index agent_thread_standing_stops on agent_threads.launches (device_id)
    where stop_asked_at is not null and not control_closed;

create index agent_thread_stops_of_launch on agent_threads.remote_commands (account_id, launch_id, created_at)
    where kind = 'stop';

-- The person stopped the workstream while this start waited for its computer: it is no failure of its piece.
alter table workstreams.piece_starts add column stopped boolean not null default false;

-- Whether the Anima.ing of a computer can end a thread with each thread below it (WKS-058). False for a
-- computer that does not say it: an older one refuses that command.
alter table agent_threads.start_offers add column tree_stops boolean not null default false;

-- The end of the threads below the thread of a launch that the person stopped, until the computer answers for it
-- (WKS-058). It does not depend on the thread of the launch, which can end first.
alter table agent_threads.launches add column tree_stop_asked_at timestamptz;

-- The computer does not know the thread of the launch any more, so it cannot find the threads below it. The hub
-- does not ask again, and says that the person stops them at the computer.
alter table agent_threads.launches add column tree_stop_refused boolean not null default false;

create index agent_thread_tree_stops on agent_threads.launches (device_id)
    where tree_stop_asked_at is not null;
