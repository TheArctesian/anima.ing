//! The root fields that no API key may select (D-23).

/// The root fields an API key may never select, in any operation (D-23, WP-43 A-6): managing
/// keys, signing a browser in or out, sessions, files and device credentials. `logout` would
/// delete the key, which is managing it. `enrolDaemon` and `revokeDaemonToken` are refused by
/// name before their resolvers exist (R-084, CR-8). A key may not pin a device identity, or
/// move or delete a device: moving a device and accepting the new host key would send its
/// stored password to another host (R-100). Enrolling or revoking a builder, and publishing or
/// cancelling a release, are supply-chain actions only a login or browser token may take: a
/// builder token outlives the key that enrolled it (D-23, R-107). Queuing a desktop build of a
/// project is the first part of a release: login or browser token only (R-809). A VPN
/// key, a registration or a renewal admits a computer to the network: login or browser token only (VP-7, VP-10). Switching an
/// extension on starts requests to outside services: login or browser token only (EXT-011).
/// Connecting a source takes its private key, and removing one can delete what it imported:
/// login or browser token only (PRJ-018, ITG-004). Connecting GitHub from the hub makes and keeps
/// an App key, and its one-time link binds a browser: login or browser token only (PRJ-039,
/// PRJ-041). A file of a repository's code can hold a secret the hub does not look for: login or
/// browser token only (PRJ-033, K-E1 Section 13.5).
/// Running a workflow again, starting one or cancelling one makes code run with a repository's
/// secrets or stops it, and a commit status can satisfy a required check: login or browser
/// token only (PRJ-034, PRJ-035, PRO-010, K-E1 Section 13.5).
/// A pull request merge runs code with the repository's secrets: login or browser token only.
/// A link invite admits a device to the hub, and a revocation is a trust decision: login or
/// browser token only (FRN-009, OR-S6-3). An operational key change takes a secret or is a
/// trust decision (a grant): login or browser token only (R-147, K-E5 Section 2.2).
/// The log of a container can hold a secret, as private code can, and so can the command or a
/// label in its details: login or browser token only (HOST-001, HOST-017, MCP-004, R-149, R-150).
/// Applying operator Compose can send environment secrets (K10 Section 6.4.12), and so can the
/// apply of a file from a repository or of a newer commit of its branch, while a follow mode
/// decides who chooses what a machine runs (task H23).
/// The work of an application names the person who queued each item: login or browser token
/// only (HOST-036, R-691).
/// Making an application public on the internet, checking its proof and removing it is for a
/// person with a second factor (HOST-046, SF-232, task H21).
/// What a daemon waits for is reported by the signed-in desktop app of its computer: login or
/// browser token only (R-364). The token of the command line comes only from the app's own
/// login token, never from an API key (R-383).
/// "Who may ask" of a bot of Code opens the bot to the events of GitHub accounts, a trust
/// decision of the person: login, browser or command-line token only (THR-268, MCP-005). The
/// copies of sign-ins that the hub keeps for its bots name the place of a secret, and their
/// removal stops each bot on the hub: login, browser or command-line token only (THR-264, TH204).
/// Confirming, rotating or removing the key of a device is a trust decision: login or browser
/// token only (K10 Section 15.10, R-750).
/// Connecting a cloud account takes its credentials, and disconnecting it forgets them: login,
/// browser or command-line token only. The servers in it are open to a key with the permission
/// `CLOUD_SERVERS` (CVM-030, `Permission::gating`).
/// Connecting a DNS account takes its token, disconnecting it forgets the token, and approving a
/// change of a record is the decision of a person: login, browser or command-line token only. The
/// reads and the proposals are open to a key with the permission `DNS` (HOST-076).
/// Connecting a model provider takes its key and lets prompts go there; its catalogue is read with
/// that key: login, browser or command-line token only (MGW-018, MGW-022).
/// Confirming the terms of an agent, or withdrawing it, is the answer of a person: login,
/// browser or command-line token only (THR-233, MCP-005).
/// `setDevicePolicy` is not here: a key that holds the permission `DEVICE_POLICY` may select
/// it, and any other key may not (R-335, `Permission::gating`).
pub(in crate::fleet::access) const API_KEY_REFUSED_ROOTS: [&str; 188] = [
    "connectModelUpstream",
    "disconnectModelUpstream",
    "setModelUpstreamModels",
    "modelUpstreamCatalogue",
    "connectDnsAccount",
    "disconnectDnsAccount",
    "approveDnsChange",
    "answerAgentTerms",
    "connectCloudAccount",
    "disconnectCloudAccount",
    "setCloudAccountLimits",
    "setCloudServerEnd",
    "importCloudServer",
    "forgetCloudServer",
    "libraryLookup",
    "libraryConnections",
    "libraryIncoming",
    "libraryFilms",
    "libraryRegions",
    "librarySearch",
    "manageLibraryConnection",
    "correctLibraryRegion",
    "saveLibraryFilm",
    "libraryImportLinks",
    "libraryBooks",
    "libraryNotes",
    "saveLibraryBook",
    "scanLibrary",
    "addLibraryNote",
    "deviceMap",
    "setDeviceGroup",
    "setStorageFolders",
    "setDevicePlacement",
    "createApiKey",
    "revokeApiKey",
    "apiKeys",
    "signInBrowser",
    "logout",
    "issueCommandLineToken",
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
    // A Compose file from a repository and the follow of its branch (task H23, R-760).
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
    // Only a person starts an adopted project from its own files (R-823).
    "queueAdoptedApply",
    "createLocationIngestToken",
    "connectDawarich",
    "addApplicationRoute",
    "checkApplicationRoute",
    "removeApplicationRoute",
    // The approved model sources: only a person changes them (R-343).
    "addApprovedModelSource",
    "setModelPublisherApproval",
    // The community search of Hugging Face: only a person turns it on (R-746).
    "setModelHubCommunitySearch",
    // What a daemon waits for: set by the app of its computer (R-364).
    "setDaemonNeed",
    "agentThreadStartTargets",
    "agentThreadLocalModels",
    "agentThreadTools",
    "agentThreadConnection",
    "agentThreadLaunch",
    "agentThreadControl",
    "agentThreadCommand",
    // A key of scope WRITE may send a prompt to and stop a thread (OD-THR152 A); an answer to a
    // request stays a trust decision of the person (MCP-005, THR-031).
    "startAgentThread",
    "uploadAgentThreadPart",
    "installAgentThreadTool",
    "answerAgentThreadRequest",
    // Only the person hides a thread from the list, as in the runner (TH61, MCP-005).
    "markAgentThread",
    "stopJob",
    "setDeviceWork",
    "setProjectWorkDevices",
    "setProjectWorkMachine",
    "setDeviceWorkExcluded",
    "setBotAskers",
    "hubAgentSignIns",
    "removeHubAgentSignIn",
    // The hub signs in to a vendor with the person at the page of that vendor (IT-3, R-771).
    "hubAgentSignIn",
    "replyHubAgentSignIn",
    // The copy of a sign-in from a node and the nodes that can give one: a person only (R-770).
    "copyAgentSignInToHub",
    // A key of a vendor for the runs of the hub: a person only (THR-344).
    "addHubAgentAccountKey",
    "agentSignInSources",
    // The content of an agent session can hold a secret: a person reads it (THR-029, MCP-004).
    "agentSessionContent",
    // A rollout replaces the program of the machines of the hub, a hold and a new try decide
    // what a machine runs, and the setting starts rollouts by itself: a person only (OD-ROL-9,
    // ROL-052, R-900).
    "startRollout",
    "pauseRollout",
    "stopRollout",
    "rollBackRollout",
    "holdDeviceUpdate",
    "tryDeviceUpdateAgain",
    "setUpdateSetting",
    // Only the person makes, changes and decides a workstream: the level and the branches of it
    // are what the hub may do with no person (WKS-001, WKS-020, WKS-030).
    "makeWorkstream",
    "changeWorkstream",
    "setWorkstreamState",
    "deleteWorkstream",
    "addWorkstreamPiece",
    "decideWorkstreamPiece",
    "orderWorkstreamPieces",
    "linkWorkstreamPiece",
    "decideWorkstreamQuestion",
    "tellWorkstreamLead",
    "stopWorkstream",
];
