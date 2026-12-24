-- A5c. Only in this disposable database, put the proposed ordinary selection
-- in front of the real Hub readers. No SQL role isolation or dispatch is tested.
CREATE SCHEMA visibility;
ALTER TABLE jobs.jobs SET SCHEMA visibility;
ALTER TABLE visibility.jobs ADD COLUMN audience text CHECK (audience IN ('ordinary','automatic'));

ALTER TABLE visibility.jobs ADD COLUMN decision int UNIQUE;

-- Tied timestamps, hidden rows ahead of, between and after the manual jobs.
-- A missing classification is unknown. Trigger text is never authority.
INSERT INTO visibility.jobs(id,work_type,kind,os,architecture,project_id,forge,owner,name,
    parameters,limit_seconds,limit_idle_seconds,limit_memory_bytes,limit_disk_bytes,
    limit_orphan_seconds,state,created_at,state_changed_at,attempt,ended_at,audience,decision)
SELECT lpad(n::text,32,'0')::uuid,'build','container','linux','x86_64',
    '00000000-0000-0000-0000-000000000010'::uuid,'github','me','source',
    jsonb_build_object('recipe','source_image_v1','commit',repeat('ab',20),'target','linux-x86_64',
        'strategy','auto','trigger',CASE WHEN n=6 THEN 'push' ELSE 'operator' END,
        'origin',CASE WHEN n=6 THEN 'default_branch' ELSE 'other' END),
    3900,300,2147483648,22548578304,90,'done',now(),now(),1,now(),
    CASE WHEN n IN (2,4) THEN 'ordinary' WHEN n<>5 THEN 'automatic' END,
    CASE WHEN n IN (1,3,6) THEN n+65 END
FROM generate_series(1,6) n;

INSERT INTO jobs.log_parts(job_id,from_byte,text)
SELECT id,0,CASE WHEN audience='ordinary' THEN 'manual log' ELSE 'protected log' END
FROM visibility.jobs;

CREATE VIEW jobs.jobs WITH (security_barrier=true) AS
SELECT * FROM visibility.jobs WHERE audience='ordinary' AND decision IS NULL WITH LOCAL CHECK OPTION;
