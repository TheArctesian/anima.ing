-- Retrying a lost preview never replaces a target or extends its lifetime.
WITH fresh AS (
    INSERT INTO staging_lab.proposal(attempt,project,repository,name,reviewer,browser,evidence,previewed)
    SELECT $1,$2,$3,$4,$5,$6,$7,$8
    WHERE NOT EXISTS(SELECT FROM staging_lab.reserved_names WHERE project=$2 AND name=$4)
    ON CONFLICT(attempt) DO NOTHING RETURNING service
)
SELECT service FROM fresh
UNION ALL
SELECT service FROM staging_lab.proposal
WHERE attempt=$1 AND project=$2 AND repository=$3 AND name=$4
    AND reviewer=$5 AND browser=$6 AND evidence=$7 AND confirmation IS NULL
    AND previewed<=$8 AND $8<previewed+interval '5 minutes'
    AND NOT EXISTS(SELECT FROM staging_lab.reserved_names WHERE project=$2 AND name=$4)
