// The stand-in as a device of the hub: a site, a device with its host, a key credential, and its host key accepted.
import { graphql, type Answer, type HubSession } from "../hub/session.ts";
import type { StandIn } from "./sshd.ts";

export class SetupFailed extends Error {
  constructor(step: string, detail: string) {
    super(`bench: session setup, ${step}: ${detail}`);
    this.name = "SetupFailed";
  }
}

/** The `data` of a GraphQL answer; an `errors` list or a status other than 200 is a failure of the step. */
export function answerBody<T>(step: string, answer: Answer): T {
  const body = answer.body as { data?: T; errors?: { message: string }[] };
  if (answer.status !== 200 || body.errors !== undefined || body.data === undefined) throw new SetupFailed(step, JSON.stringify(body).slice(0, 500));
  return body.data;
}

export async function addStandIn(hub: HubSession, standIn: StandIn): Promise<string> {
  const site = answerBody<{ createSite: { id: string } }>("createSite", await graphql(hub,
    "mutation($subnet: Cidr!) { createSite(name: \"bench-stand-in\", subnet: $subnet) { id } }", { subnet: `${standIn.address}/32` }));
  const device = answerBody<{ createDevice: { id: string } }>("createDevice", await graphql(hub,
    "mutation($input: CreateDeviceInput!) { createDevice(input: $input) { id } }",
    { input: { siteId: site.createSite.id, name: "bench-stand-in", host: standIn.address, os: "LINUX", addDefaultCheck: false,
      ssh: { enabled: true, port: standIn.port, username: standIn.username, auth: "PRIVATE_KEY" } } }));
  const id = device.createDevice.id;
  answerBody("setSshCredential", await graphql(hub,
    "mutation($id: ID!, $credential: SshCredentialInput!) { setSshCredential(deviceId: $id, credential: $credential) { credentialStored } }",
    { id, credential: { privateKey: { key: standIn.privateKey } } }));
  const tested = answerBody<{ testConnection: { reachable: boolean; authenticated: boolean; message?: string; hostKey?: { fingerprintSha256: string } } }>(
    "testConnection", await graphql(hub,
      "mutation($id: ID!) { testConnection(input: { deviceId: $id }) { reachable authenticated message hostKey { fingerprintSha256 } } }", { id }));
  const fingerprint = tested.testConnection.hostKey?.fingerprintSha256;
  if (!tested.testConnection.reachable || fingerprint === undefined) throw new SetupFailed("testConnection", JSON.stringify(tested.testConnection));
  answerBody("acceptHostKey", await graphql(hub,
    "mutation($id: ID!, $fingerprint: String!) { acceptHostKey(deviceId: $id, fingerprintSha256: $fingerprint) { fingerprintSha256 } }", { id, fingerprint }));
  return id;
}
