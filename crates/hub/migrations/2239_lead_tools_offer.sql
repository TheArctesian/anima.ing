-- Whether the Anima.ing of a computer can give a run the tools of the lead of a workstream (WKS-049, K10
-- Section 6.5 E). False for a computer that does not say it: an older one drops such a start.
alter table agent_threads.start_offers add column lead_tools boolean not null default false;
