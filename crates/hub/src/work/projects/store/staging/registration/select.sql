-- Only the test owner can read these tables together. No credential material
-- is selected. Compare the source generations even after a detach and return.
SELECT sha256(convert_to(jsonb_build_array(
        h.epoch,r.association,r.forge,r.external_id,r.account_id,
        a.eligibility,a.instance_key,extract(epoch FROM x.changed_at)
    )::text,'UTF8'))
FROM staging_lab.authority h
JOIN access.permitted_networks n ON $4::text::inet <<= n.cidr
JOIN extensions.switches x ON x.key='projects' AND x.is_on
JOIN projects.projects p ON p.id=$1
JOIN projects.repositories r ON r.id=$2 AND r.project_id=p.id
JOIN sources.accounts a ON a.id=r.account_id AND a.source=r.forge
WHERE h.reviewer=$3 AND NOT h.held
    AND r.forge='github' AND r.external_id ~ '^[1-9][0-9]{0,19}$'
    AND NOT (r.private OR r.archived OR r.fork)
    AND r.gone_at IS NULL AND r.left_out_at IS NULL AND a.paused_at IS NULL
ORDER BY n.id LIMIT 1 FOR UPDATE OF h FOR SHARE OF n,x,p,r,a
