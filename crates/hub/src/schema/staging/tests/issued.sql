-- A2i. Map exactly one synthetic service, owner and machine to the A2t
-- observation types. No second copy of the issuer's eligibility or reviews.
INSERT INTO jobs.application_machines(application_id,device_id,history_known,history_installed,history_generation)
VALUES ('00000000-0000-0000-0000-000000000008','0190a000-0000-7000-8002-000000000002',
        true,true,'00000000-0000-0000-0000-000000000009');
INSERT INTO metrics.daemons(device_id,token_sha256,expires_at,threshold_enrollment_generation)
VALUES ('0190a000-0000-7000-8002-000000000002',decode(repeat('11',32),'hex'),'2031-01-01',
        '00000000-0000-0000-0000-00000000000a');

-- An intent falls out of the projection as soon as the exact service,
-- registration, source, operator or installation is no longer available.
CREATE VIEW projects.staging_reviews AS
SELECT r.review, s.registration AS binding, r.revision, s.project, s.service,
    registration.reviewer AS owner, registration.browser, 'staging' AS environment,
    '00000000-0000-0000-0000-000000000008'::uuid AS application,
    '0190a000-0000-7000-8002-000000000002'::uuid AS device,
    '00000000-0000-0000-0000-000000000009'::uuid AS installation,
    '00000000-0000-0000-0000-00000000000a'::uuid AS enrollment,
    s.registration, repo.association, witness.epoch, e.generation AS entitlement
FROM staging_lab.reviews r
JOIN staging_lab.intents i USING(intent,slot)
JOIN staging_lab.available a USING(slot,target,session_id)
JOIN staging_lab.service s USING(slot)
JOIN staging_lab.current_registration registration ON registration.slot=s.slot
JOIN staging_lab.entitlement e ON (e.project,e.service)=(s.project,s.service)
JOIN staging_lab.installation machine USING(app)
JOIN projects.repositories repo ON repo.id=s.repository
CROSS JOIN staging_lab.identity identity
JOIN staging_lab.witness witness USING(epoch)
CROSS JOIN staging_lab.seal seal
WHERE s.slot=1 AND i.session_id=1 AND e.actor=11 AND s.app=31
    AND machine.device=41 AND machine.installation=51 AND machine.enrollment=61
    AND witness.state='ready' AND witness.stamp=seal.fingerprint;

-- Check the latest pointer before filtering. An unavailable successor must
-- never revive the previous review.
CREATE VIEW projects.staging_scope AS
SELECT r.*, l.review AS current_review, true AS confirmed, true AS eligible, true AS settled
FROM staging_lab.latest l JOIN projects.staging_reviews r USING(review);
REVOKE ALL ON projects.staging_reviews, projects.staging_scope FROM anima_runtime;
