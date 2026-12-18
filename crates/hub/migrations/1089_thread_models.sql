-- An offer replaces the previous model list, including on withdrawal.
alter table agent_threads.start_offers
    add column local_models text[] not null default '{}';
