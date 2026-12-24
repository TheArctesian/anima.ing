-- Join only the requested confirmation. A project or a matching name alone
-- cannot authorize the service. The existing synthetic slot supplies a machine.
WITH attached AS (
    UPDATE staging_lab.service s SET service=p.service, registration=r.confirmation, confirmed=true
    FROM staging_lab.proposal p JOIN staging_lab.registered g USING(service,project,repository,name)
    JOIN staging_lab.receipt r USING(attempt,service,confirmation,confirmed)
    JOIN staging_lab.authority h ON h.reviewer=p.reviewer AND NOT h.held
    JOIN staging_lab.identity i ON i.epoch=h.epoch
    JOIN staging_lab.entitlement e ON e.project=p.project AND NOT e.eligible
    WHERE p.attempt=$1 AND p.service=$2 AND r.confirmation=$3 AND p.browser=$4
        AND s.slot=1 AND NOT s.confirmed AND s.project=p.project AND s.repository=p.repository
        AND e.actor=11 AND e.service=s.service
    RETURNING s.project,s.service,e.service AS previous
)
UPDATE staging_lab.entitlement e SET service=a.service
FROM attached a WHERE e.project=a.project AND e.service=a.previous AND e.actor=11 AND NOT e.eligible
