-- A2n. Only the disposable owner role can reach staging_lab. The coordinator
-- supplies the trusted self-hosted operator and a supervised recovery epoch.
INSERT INTO extensions.switches VALUES ('projects',true,now(),'fixture');
INSERT INTO access.operators(id,username,password_hash,created_at)
VALUES ('00000000-0000-0000-0000-000000000001','fixture','unused','2029-01-01');
INSERT INTO access.api_tokens(id,operator_id,token_hash,scope,kind,created_at,expires_at)
SELECT lpad(n::text,32,'0')::uuid,'00000000-0000-0000-0000-000000000001',
       decode(repeat(lpad(n::text,2,'0'),32),'hex'),'write','browser','2029-01-01','2031-01-01'
FROM generate_series(2,3) n;
INSERT INTO access.permitted_networks(id,cidr,label) VALUES(gen_random_uuid(),'192.0.2.0/24','fixture');
INSERT INTO staging_lab.authority VALUES(true,'00000000-0000-0000-0000-000000000001',gen_random_uuid(),false);
