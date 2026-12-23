// Verdicts on hub refusals (SEC-002, API-003, D-3, D-4, D-23, D-24, R-100): `undefined` when refused as it should.
// A reason names a status or a K7 error code, never a value or body the hub sent (A-2).

/** A copy of `CLIENT_ORIGINS` in `crates/hub/src/fleet/access/origin.rs`. */
export const CLIENT_ORIGINS: readonly string[] = ["tauri://localhost", "http://tauri.localhost"];

export const FOREIGN_ORIGIN = "https://evil.example";

/**
 * A copy of `API_KEY_REFUSED_ROOTS` in `crates/hub/src/fleet/access/guard/refused.rs`, in its order (D-23, R-107),
 * with the VPN roots (VP-7, VP-10) and without the recording roots (R-113).
 */
export const REFUSED_ROOTS: readonly string[] = [
  "connectCloudAccount", "disconnectCloudAccount",
  "libraryLookup", "libraryConnections", "libraryIncoming", "libraryFilms", "libraryRegions", "librarySearch",
  "manageLibraryConnection", "correctLibraryRegion", "saveLibraryFilm", "libraryImportLinks", "libraryBooks", "libraryNotes",
  "saveLibraryBook", "scanLibrary", "addLibraryNote",
  "deviceMap", "setDeviceGroup", "setStorageFolders", "setDevicePlacement",
  "createApiKey", "revokeApiKey", "apiKeys",
  "signInBrowser", "logout", "issueCommandLineToken",
  "selectHostingDomainZone",
  "selectHostingDomainIngress",
  "startSession",
  "openFiles",
  "setSshCredential",
  "clearSshCredential",
  "setRdpCredential",
  "clearRdpCredential",
  "setVncCredential",
  "clearVncCredential",
  "enrolDaemon",
  "recoverExpiredDaemon",
  "revokeDaemonToken",
  "acceptHostKey",
  "acceptServerCertificate",
  "acceptVncServerCertificate",
  "acceptWebCertificate",
  "updateDevice",
  "deleteDevice",
  "confirmDeviceKey",
  "rotateDeviceKey",
  "removeDeviceKey",
  "setRetention",
  "enrolBuilder",
  "revokeBuilder",
  "createRelease",
  "cancelBuildJob",
  "createVpnInvite",
  "createRouterKey",
  "registerVpnNode",
  "renewVpnKey",
  "approveSiteRoute",
  "setExtension",
  "connectGithubApp",
  "removeSourceAccount",
  "startGithubConnect",
  "openGithubConnect",
  "cancelGithubConnect",
  "codeFile",
  "rerunWorkflowRun",
  "rerunFailedWorkflowJobs",
  "cancelWorkflowRun",
  "dispatchWorkflow",
  "setCommitStatus",
  "queueSourceBuild",
  "queueProjectBuild",
  "sourceBuild",
  "sourceBuildRecovery",
  "projectBuildPlacement",
  "setProjectBuildPin",
  "mergePullRequest",
  "mergePullRequests",
  "openInternetExit",
  "createLinkInvite",
  "createComputerInstall",
  "androidApplications",
  "revokeLinkDevice",
  "createOperationalKey",
  "updateOperationalKey",
  "removeOperationalKey",
  "rotateOperationalKey",
  "revokeOperationalKey",
  "grantOperationalKey",
  "ungrantOperationalKey",
  "revealModelKey",
  "rotateModelKey",
  "issueModelAddressCredential",
  "revokeModelAddressCredential",
  "revokeModelKey",
  "containerLog",
  "containerFollowStatus",
  "startContainerFollow",
  "pageContainerFollow",
  "stopContainerFollow",
  "containerDetail",
  "queueApplicationApply",
  "queueApplicationApplyFromRepository",
  "setApplicationFollow",
  "applyPendingSource",
  "queueApplicationRemove",
  "queueDockerPrune",
  "hostingReview",
  "approveHostingRequest",
  "hostingRouteReview",
  "approveHostingRouteRequest",
  "hostingRouteCheckReview",
  "approveHostingRouteCheck",
  "hostingRouteRemovalReview",
  "approveHostingRouteRemoval",
  "catalogueOverrideReview",
  "checkCatalogueOverrideAdmission",
  "approveCatalogueOverride",
  "deviceThresholdReview",
  "approveDeviceThresholdChange",
  "applicationWork",
  "queueAdoptedApply",
  "createLocationIngestToken",
  "connectDawarich",
  "addApplicationRoute",
  "checkApplicationRoute",
  "removeApplicationRoute",
  "addApprovedModelSource",
  "setModelPublisherApproval",
  "setModelHubCommunitySearch",
  "setDaemonNeed",
  "agentThreadStartTargets", "agentThreadLocalModels", "agentThreadTools", "agentThreadConnection",
  "agentThreadLaunch",
  "agentThreadControl",
  "agentThreadCommand",
  "startAgentThread", "uploadAgentThreadPart", "installAgentThreadTool",
  "answerAgentThreadRequest",
  "stopJob",
  "setDeviceWork",
  "setProjectWorkDevices",
  "setProjectWorkMachine",
  "setDeviceWorkExcluded",
  "setBotAskers",
  "hubAgentSignIns",
  "removeHubAgentSignIn",
  // The copy of a sign-in from a node and the nodes that can give one: a person only (R-770).
  "copyAgentSignInToHub",
  "agentSignInSources",
  // The content of an agent session can hold a secret: a person reads it (THR-029, MCP-004).
  "agentSessionContent",
  // A rollout, a hold, a new try and the update setting decide what the machines run (OD-ROL-9, ROL-052).
  "startRollout", "pauseRollout", "stopRollout", "rollBackRollout", "holdDeviceUpdate", "tryDeviceUpdateAgain", "setUpdateSetting",
];

/**
 * The roots that the hub refuses to an API key that does not hold the permission they need (R-335,
 * `Permission::gating` in `crates/hub/src/fleet/access/keys/permission.rs`). The probe's key holds none.
 */
export const PERMISSION_GATED_ROOTS: readonly string[] = [
  "setDevicePolicy",
  "hostingCapabilities",
  "prepareHostingRequest",
  "hostingRequest",
  "prepareHostingRouteRequest",
  "hostingRouteRequest",
  "prepareHostingRouteCheck",
  "hostingRouteCheckRequest",
  "prepareHostingDomainConnection",
  "hostingDomainZones",
  "hostingDomainStatus",
  "prepareHostingDomainIngress",
  "hostingDomainIngress",
  "hostingDomainWildcardPreview",
  "hostingRouteRemovalCapability",
  "hostingRouteRemovalRequest",
  "prepareHostingRouteRemoval",
  "hostingApplyRecovery",
  "applicationHistorySummary",
  "catalogueOverridePlan",
  "prepareCatalogueOverride",
  "catalogueOverrideRequest",
  "managedApplicationConfig",
  "deviceThresholdAlerts",
  "deviceThresholdChange",
  "prepareDeviceThresholdChange",
  "cloudAccounts",
  "cloudAccountOptions",
  "cloudServers",
  "createCloudServer",
  "deleteCloudServer",
];

export const QUERY_ROOTS: readonly string[] = [
  "cloudAccounts", "cloudAccountOptions", "cloudServers",
  "libraryLookup", "libraryConnections", "libraryIncoming", "libraryFilms", "libraryRegions", "librarySearch",
  "libraryImportLinks", "libraryBooks", "libraryNotes",
  "deviceMap",
  "deviceThresholdAlerts",
  "deviceThresholdChange",
  "deviceThresholdReview",
  "applicationHistorySummary",
  "managedApplicationConfig",
  "apiKeys", "codeFile", "sourceBuild", "sourceBuildRecovery", "projectBuildPlacement", "containerLog", "containerFollowStatus", "containerDetail",
  "agentThreadStartTargets", "agentThreadLocalModels", "agentThreadTools", "agentThreadConnection", "agentThreadLaunch", "agentThreadControl", "agentThreadCommand",
  "applicationWork", "hubAgentSignIns", "agentSignInSources", "agentSessionContent",
  "hostingCapabilities", "hostingRequest", "hostingReview", "hostingRouteRequest", "hostingRouteReview",
  "hostingRouteCheckRequest", "hostingRouteCheckReview",
  "hostingApplyRecovery",
  "hostingDomainZones", "hostingDomainStatus", "hostingDomainIngress", "hostingDomainWildcardPreview",
  "hostingRouteRemovalCapability", "hostingRouteRemovalRequest", "hostingRouteRemovalReview",
  "catalogueOverridePlan", "catalogueOverrideRequest", "catalogueOverrideReview",
];

/** No field has this argument, so the document never reaches a resolver; the guard refuses by root name first. */
const NO_SUCH_ARGUMENT = "animaProbeOnly: true";

const NO_SUCH_CHECK = "00000000-0000-7000-8000-000000000000";

export function refusedRootDocument(root: string): string {
  return `${QUERY_ROOTS.includes(root) ? "query" : "mutation"} { ${root}(${NO_SUCH_ARGUMENT}) }`;
}

export const ORDINARY_MUTATION = `mutation { setCheckPaused(id: "${NO_SUCH_CHECK}", paused: true, ${NO_SUCH_ARGUMENT}) { id } }`;

export const IDENTITY_QUERY = "{ me { __typename } }";

/** The text of `access::Error::ReadOnly`. */
export const READ_ONLY_MESSAGE = "This token may only read.";

const K7_CODES = new Set(["UNAUTHENTICATED", "FORBIDDEN", "NOT_FOUND", "VALIDATION", "CONFLICT", "UNAVAILABLE", "INTERNAL"]);

interface GraphqlAnswer {
  data: unknown;
  errors: { code: unknown; message: unknown }[];
}

function graphqlAnswer(body: string): GraphqlAnswer | undefined {
  let parsed: unknown;
  try {
    parsed = JSON.parse(body);
  } catch {
    return undefined;
  }
  if (typeof parsed !== "object" || parsed === null) {
    return undefined;
  }
  const { data, errors } = parsed as { data?: unknown; errors?: unknown };
  const list = Array.isArray(errors) ? (errors as unknown[]) : [];
  return {
    data: data ?? null,
    errors: list.map((error) => {
      const { message, extensions } = (error ?? {}) as { message?: unknown; extensions?: { code?: unknown } };
      return { code: extensions?.code, message };
    }),
  };
}

function firstCode(answer: GraphqlAnswer): string {
  const code = answer.errors[0]?.code;
  if (code === undefined) {
    return answer.errors.length === 0 ? "no error" : "an error without a code";
  }
  return typeof code === "string" && K7_CODES.has(code) ? code : "an unknown code";
}

function refusedWith(status: number, body: string, code: string): { answer?: GraphqlAnswer; reason?: string } {
  const answer = graphqlAnswer(body);
  if (status !== 200 || answer === undefined) {
    return { reason: `answered status ${String(status)}, not a GraphQL answer` };
  }
  if (answer.errors[0]?.code !== code) {
    return { answer, reason: `answered ${firstCode(answer)}, not ${code}` };
  }
  return answer.data === null ? { answer } : { answer, reason: `answered ${code} but with data` };
}

export function foreignCookieVerdict(status: number, headers: Headers, body: string): string | undefined {
  const allowed = headers.get("access-control-allow-origin");
  if (allowed === "*" || allowed === FOREIGN_ORIGIN) {
    return "the foreign origin got CORS permission";
  }
  if (headers.has("set-cookie")) {
    return "the hub set a cookie for the foreign origin";
  }
  if (status === 401 || status === 403) {
    return undefined;
  }
  return refusedWith(status, body, "UNAUTHENTICATED").reason;
}

export function keyAcceptedVerdict(status: number, body: string): string | undefined {
  const answer = graphqlAnswer(body);
  const me = (answer?.data as { me?: { __typename?: unknown } } | null)?.me;
  if (status === 200 && me?.__typename === "Operator") {
    return undefined;
  }
  return answer === undefined ? `answered status ${String(status)}` : `the hub did not take the key (${firstCode(answer)})`;
}

export function readOnlyVerdict(status: number, body: string): string | undefined {
  const { answer, reason } = refusedWith(status, body, "FORBIDDEN");
  const code = answer?.errors[0]?.code;
  if (reason === undefined || answer === undefined || code === "FORBIDDEN" || code === "UNAUTHENTICATED") {
    return reason;
  }
  return `not refused (${firstCode(answer)}): the key is a WRITE key, or the hub lets a READ key write; use a READ key`;
}

export function refusedRootVerdict(status: number, body: string): string | undefined {
  const { answer, reason } = refusedWith(status, body, "FORBIDDEN");
  if (reason !== undefined) {
    return reason;
  }
  return answer?.errors[0]?.message === READ_ONLY_MESSAGE ? "refused only as a read, not by the key-kind rule" : undefined;
}

export function clientPreflightVerdict(headers: Headers, origin: string): string | undefined {
  if (headers.get("access-control-allow-origin") !== origin) {
    return `the preflight from ${origin} is not allowed for that origin`;
  }
  const methods = (headers.get("access-control-allow-methods") ?? "").split(",").map((method) => method.trim());
  return methods.includes("POST") ? undefined : `the preflight from ${origin} does not allow POST`;
}

export function foreignPreflightVerdict(headers: Headers): string | undefined {
  const allowed = headers.get("access-control-allow-origin");
  if (allowed === "*" || allowed === FOREIGN_ORIGIN) {
    return "the foreign origin is allowed";
  }
  return headers.get("access-control-allow-credentials") === "true" ? "the foreign origin may send credentials" : undefined;
}

export function metricsRefusedVerdict(status: number): string | undefined {
  return status === 401 ? undefined : `answered status ${String(status)}, not 401`;
}

export type SocketOutcome =
  | { kind: "not-opened" }
  | { kind: "closed"; code: number }
  | { kind: "message"; acknowledged: boolean }
  | { kind: "silent" };

/** A foreign-origin socket is closed with 4403 at `connection_init` (D-3). */
export function socketVerdict(outcome: SocketOutcome): string | undefined {
  switch (outcome.kind) {
    case "not-opened":
      return "the socket never opened, so no 4403 at connection_init";
    case "closed":
      return outcome.code === 4403 ? undefined : `closed with ${String(outcome.code)}, not 4403`;
    case "message":
      return outcome.acknowledged ? "connection_init was acknowledged" : "answered connection_init with a message, not 4403";
    case "silent":
      return "no answer to connection_init";
  }
}
