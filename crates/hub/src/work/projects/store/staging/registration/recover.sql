SELECT r.confirmation
FROM staging_lab.proposal p
JOIN staging_lab.registered s USING(service,project,repository,name)
JOIN staging_lab.receipt r USING(attempt,service,confirmation,confirmed)
WHERE p.attempt=$1 AND p.service=$2 AND p.project=$3 AND p.repository=$4 AND p.name=$5
    AND p.reviewer=$6 AND p.browser=$7 AND p.evidence=$8 AND r.confirmed<=$9
