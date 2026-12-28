-- IT-3. A sign-in that the hub made itself with the person has no node: `device_id` is null and the
-- sealed value is bound to `bots.hub_sign_ins:<program>:hub`. A copy from a node keeps its node.
ALTER TABLE bots.hub_sign_ins ALTER COLUMN device_id DROP NOT NULL;
