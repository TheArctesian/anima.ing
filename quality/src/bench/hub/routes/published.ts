// Published names in a run database: public web routes that serve now, each with a certificate whose key is sealed for the hub of the run.
// Add them after the first round of the routes, which the hub does at its start: that round asks the DNS for each name.
import { generateKeyPairSync, randomBytes, randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { userInfo } from "node:os";
import { psql } from "../../postgres.ts";
import type { HubSession } from "../session.ts";
import { seal } from "./sealed-key.ts";

/** The names of one application: its page, and some more. */
const NAMES_EACH = 4;
/** A short certificate of a name and the one of its authority, as the hub keeps them; it does not read them. */
const CHAIN_BYTES = [950, 1200];

export interface Published {
  name: string;
  application: string;
}
export interface Target {
  address: string;
  port: number;
}
/** The environment that opens the door of the route proxy to this user, on a socket in `folder`. */
export function doorEnvironment(folder: string): { env: Record<string, string>; socket: string } {
  const socket = join(folder, "routes.sock");
  return { socket, env: { ANIMA_ROUTES_SOCKET: socket, ANIMA_ROUTES_PROXY_UID: String(userInfo().uid) } };
}
function pem(bytes: number): string {
  const lines = randomBytes(bytes).toString("base64").match(/.{1,64}/g) ?? [];
  return `-----BEGIN CERTIFICATE-----\n${lines.join("\n")}\n-----END CERTIFICATE-----\n`;
}
function newKey(): string {
  return generateKeyPairSync("ec", { namedCurve: "prime256v1" }).privateKey.export({ type: "pkcs8", format: "pem" }).toString();
}
/** Replaces all routes of the run with `count` that lead to `target`, on devices from the middle of the fleet. */
export function publish(hub: HubSession, count: number, target: Target): Published[] {
  const hubKey = Buffer.from(readFileSync(join(hub.folder, "key"), "utf8").trim(), "base64");
  const applications = Array.from({ length: Math.ceil(count / NAMES_EACH) }, () => randomUUID());
  const routes = Array.from({ length: count }, (_, i) => ({
    id: randomUUID(), name: `app-${String(i).padStart(3, "0")}.bench.test`, application: applications[Math.floor(i / NAMES_EACH)] ?? "", place: Math.floor(i / NAMES_EACH),
  }));
  const rows = routes.map((route) => {
    const sealed = seal(hubKey, newKey(), `anima/routes/certificate-key/v1/${route.id}/${route.name}`).toString("hex");
    return `('${route.id}'::uuid, '${route.name}', '${route.application}'::uuid, ${route.place}, '${CHAIN_BYTES.map(pem).join("")}', '${sealed}')`;
  });
  psql(hub.server, hub.database, `CREATE TEMP TABLE published (id uuid, name text, application uuid, place int, chain text, sealed text);
    INSERT INTO published VALUES ${rows.join(",\n")};
    DELETE FROM routes.route;
    INSERT INTO routes.route (id, name, application_id, device_id, port, address, token, proof, machine_consent, machine_consent_at, application_recorded, checked_at, created_at)
    SELECT p.id, p.name, p.application, d.id, ${target.port}, '${target.address}', md5(p.name) || md5(p.id::text), 'proven', true, now(), true, now(), now() - interval '30 days'
    FROM published p JOIN (SELECT id, row_number() OVER (ORDER BY name) - 1 AS place FROM devices.devices WHERE name >= 'device-00502') d USING (place);
    INSERT INTO routes.certificate (route_id, chain_pem, sealed_key, not_after, stored_at)
    SELECT id, chain, decode(sealed, 'hex'), now() + interval '60 days', now() - interval '30 days' FROM published;
    INSERT INTO routes.traffic (route_id, requests, bytes_in, bytes_out, updated_at) SELECT id, 5000, 4000000, 90000000, now() FROM published;
    ANALYZE routes.route, routes.certificate, routes.traffic;`);
  return routes;
}
