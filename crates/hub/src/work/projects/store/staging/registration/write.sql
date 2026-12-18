-- Consume exactly one preview. A missing receipt is never evidence of failure.
WITH selected AS (
    SELECT * FROM staging_lab.proposal WHERE attempt=$1 AND service=$2
        AND project=$3 AND repository=$4 AND name=$5
        AND reviewer=$6 AND browser=$7 AND evidence=$8 AND confirmation IS NULL
        AND NOT EXISTS(SELECT FROM staging_lab.reserved_names WHERE project=$3 AND name=$5)
        AND previewed<=$9 AND $9<previewed+interval '5 minutes'
), added AS (
    INSERT INTO staging_lab.registered(service,project,repository,name)
    SELECT service,project,repository,name FROM selected
    ON CONFLICT DO NOTHING RETURNING service
), spent AS (
    UPDATE staging_lab.proposal p SET confirmation=gen_random_uuid(),confirmed=$9 FROM added
    WHERE p.service=added.service RETURNING p.attempt,p.service,p.confirmation,p.confirmed
)
INSERT INTO staging_lab.receipt(attempt,service,confirmation,confirmed)
SELECT attempt,service,confirmation,confirmed FROM spent RETURNING confirmation
