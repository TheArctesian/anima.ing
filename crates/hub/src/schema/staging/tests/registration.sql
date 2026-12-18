-- The only accepted service is the registration from the same browser and
-- source generation. Neither a slot nor a later registration is sufficient.
CREATE VIEW staging_lab.current_registration AS
SELECT s.slot,p.reviewer,p.browser,p.attempt,p.name,p.evidence,extract(epoch FROM p.confirmed) AS confirmed,p.service,r.confirmation
FROM staging_lab.proposal p
JOIN staging_lab.registered g USING(service,project,repository,name)
JOIN staging_lab.receipt r USING(attempt,service,confirmation,confirmed)
JOIN staging_lab.service s ON (s.project,s.repository,s.service,s.registration)=
    (p.project,p.repository,p.service,r.confirmation) AND s.confirmed
JOIN staging_lab.authority h ON h.reviewer=p.reviewer AND NOT h.held
JOIN staging_lab.identity i ON i.epoch=h.epoch
JOIN staging_lab.issuer j ON j.browser=p.browser
JOIN access.api_tokens t ON t.id=p.browser AND t.operator_id=p.reviewer AND t.kind='browser'
JOIN extensions.switches x ON x.key='projects' AND x.is_on
JOIN projects.repositories repo ON (repo.project_id,repo.id,repo.account_id)=(s.project,s.repository,s.account)
JOIN sources.accounts a ON a.id=repo.account_id AND a.source=repo.forge
WHERE s.slot=1 AND repo.gone_at IS NULL AND repo.left_out_at IS NULL AND a.paused_at IS NULL
    AND NOT (repo.private OR repo.archived OR repo.fork)
    AND EXISTS(SELECT FROM access.permitted_networks WHERE '192.0.2.42'::inet <<= cidr)
    AND p.evidence=sha256(convert_to(jsonb_build_array(
        h.epoch,repo.association,repo.forge,repo.external_id,repo.account_id,
        a.eligibility,a.instance_key,extract(epoch FROM x.changed_at)
    )::text,'UTF8'));

-- Install before the first proposal and the supervised fence. Preserve the
-- original review and setup targets, but refuse an absent or replaced receipt.
ALTER VIEW staging_lab.available RENAME TO eligible_reviews;
CREATE VIEW staging_lab.available AS
SELECT a.* FROM staging_lab.eligible_reviews a JOIN staging_lab.current_registration USING(slot)
WHERE a.session_id=1;
ALTER VIEW staging_lab.setup_available RENAME TO eligible_setup;
CREATE VIEW staging_lab.setup_available AS
SELECT a.slot,a.action,c.browser AS required_browser,a.target
FROM staging_lab.eligible_setup a JOIN staging_lab.current_registration c USING(slot)
WHERE a.action IN ('enable','disable');
ALTER VIEW staging_lab.seal RENAME TO unbound;
CREATE VIEW staging_lab.seal AS
SELECT sha256(convert_to(jsonb_build_array(encode(u.fingerprint,'hex'),
    (SELECT to_jsonb(c) FROM staging_lab.current_registration c))::text,'UTF8')) AS fingerprint
FROM staging_lab.unbound u;
