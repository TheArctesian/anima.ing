// A shared table in this test's disposable database lets separate sessions
// contend for the same decision. Neither delivery kind nor review revision
// creates another slot for the same project, repository, SHA, recipe and target.
pub(super) const SETUP: &str = "
 CREATE TABLE decision_review AS
 SELECT 1::integer AS tenant, 'github.com'::text AS forge_instance,
        gen_random_uuid() AS recipe_revision, r.project_id, r.id AS repository, r.account_id, r.external_id, r.full_name,
        r.default_branch, a.instance_key, a.credential_id, gen_random_uuid() AS revision,
        repeat('ab',20) AS sha, 'source_image_v1'::text AS recipe,
        'linux-x86_64'::text AS target, true AS enabled
 FROM projects.repositories r JOIN sources.accounts a ON a.id=r.account_id
 WHERE r.full_name='me/source' AND r.external_id='1' AND r.default_branch='main';
 ALTER TABLE decision_review ADD PRIMARY KEY (repository);
 CREATE TABLE observed_head AS
 SELECT repository, account_id, external_id, default_branch, sha,
        clock_timestamp()+interval '5 minutes' AS valid_until FROM decision_review;
 ALTER TABLE observed_head ADD PRIMARY KEY (repository);
 CREATE TABLE decision_receipt (
    tenant integer CHECK (tenant=1), project_id uuid, forge_instance text, external_id text, sha text,
    recipe_revision uuid, target text, association bytea NOT NULL,
    revision uuid NOT NULL, receipt uuid UNIQUE DEFAULT gen_random_uuid(),
    first_signal text NOT NULL CHECK (first_signal IN ('push','poll')),
    PRIMARY KEY (tenant,project_id,forge_instance,external_id,sha,recipe_revision,target)
 );";

// Lock the exact review and its current eligibility before testing freshness.
// A second statement sees the winner's commit after waiting in READ COMMITTED.
pub(super) const ELIGIBLE: &str = "
 SELECT h.valid_until FROM decision_review d
 JOIN projects.repositories r ON r.id=d.repository AND r.account_id=d.account_id
   AND r.project_id=d.project_id AND r.external_id=d.external_id AND r.full_name=d.full_name
   AND r.default_branch=d.default_branch AND r.forge='github' AND d.forge_instance='github.com'
   AND r.external_id ~ '^[1-9][0-9]{0,19}$'
   AND NOT (r.private OR r.fork OR r.archived) AND r.gone_at IS NULL AND r.left_out_at IS NULL
 JOIN sources.accounts a ON a.id=d.account_id AND a.source=r.forge AND a.paused_at IS NULL
   AND a.instance_key=d.instance_key AND a.credential_id=d.credential_id
 JOIN extensions.switches s ON s.key='projects' AND s.is_on
 JOIN observed_head h ON h.repository=r.id AND h.account_id=a.id
   AND h.external_id=r.external_id AND h.default_branch=r.default_branch AND h.sha=d.sha
   AND isfinite(h.valid_until)
 WHERE d.tenant=1 AND d.enabled AND d.project_id=$1 AND d.repository=$2 AND d.account_id=$3
   AND d.revision=$4 AND d.sha=$5 AND d.recipe='source_image_v1' AND d.target=$6 AND d.recipe_revision=$7
 FOR UPDATE OF d FOR SHARE OF a,r,h,s";

// The association fingerprint is checked on replay only. Re-importing the same
// forge repository must neither reveal the old receipt nor reopen the slot.
// A NULL receipt is a consumed tombstone. Only synthetic test data is hashed.
pub(super) const RECORD: &str = "
 WITH fresh AS (
    SELECT tenant,project_id,forge_instance,external_id,sha,recipe_revision,target,
           sha256(convert_to(jsonb_build_array(repository,account_id,instance_key,
               credential_id,full_name,default_branch)::text,'UTF8')) AS association,revision
    FROM decision_review WHERE revision=$1 AND repository=$2 AND clock_timestamp()<$3
 ), recorded AS (
    INSERT INTO decision_receipt(tenant,project_id,forge_instance,external_id,sha,
        recipe_revision,target,association,revision,first_signal)
    SELECT *, $4 FROM fresh ON CONFLICT DO NOTHING RETURNING receipt
 )
 SELECT receipt FROM recorded
 UNION ALL SELECT receipt FROM decision_receipt JOIN fresh
 USING (tenant,project_id,forge_instance,external_id,sha,recipe_revision,target,association,revision)
 WHERE receipt IS NOT NULL";
