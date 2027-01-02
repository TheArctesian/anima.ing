//! The K1 root fields the command line never uses, each with its reason (CMD-031).

pub const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "Query.agentThreadTools",
        "only a Login or Browser session may review private device package offers (TH232)",
    ),
    (
        "Mutation.installAgentThreadTool",
        "only a Login or Browser session may approve the exact package shown on the phone (TH232)",
    ),
    (
        "Mutation.recoverExpiredDaemon",
        "only a signed-in human using a Login or Browser session may renew an expired enrollment on the local computer (TH232, MET-013)",
    ),
    (
        "Query.catalogueOverrideReview",
        "the separate self-hosted browser sees exact reviewed settings and private collision reasons; the originating CLI reads its scoped receipt (H75)",
    ),
    (
        "Mutation.checkCatalogueOverrideAdmission",
        "a separate authorized self-hosted browser explicitly requests the bounded admission check for the reviewed revision (H75)",
    ),
    (
        "Mutation.approveCatalogueOverride",
        "execution requires the separate self-hosted browser, a fresh action-bound factor and the current exact admission observation (H75)",
    ),
    (
        "Query.deviceThresholdReview",
        "the independently signed-in Browser reviews the exact disposable threshold proposal (H125)",
    ),
    (
        "Mutation.approveDeviceThresholdChange",
        "only the same-origin Browser can confirm the exact device threshold review intent (H125)",
    ),
    (
        "Query.hostingRouteReview",
        "the separate browser owner reviews exact private route preparation while the originating CLI reads scoped status (H109)",
    ),
    (
        "Mutation.approveHostingRouteRequest",
        "exact private route registration requires browser approval with a fresh factor (H109)",
    ),
    (
        "Query.hostingRouteRemovalCapability",
        "optional eligibility probe; CLI and MCP prepare the exact removal request or read its retained receipt and blocker (H113)",
    ),
    (
        "Query.hostingRouteRemovalReview",
        "the separate operator browser reviews the exact route removal while the originating CLI reads its scoped receipt (H113)",
    ),
    (
        "Mutation.approveHostingRouteRemoval",
        "route removal handoff execution requires the separate self-hosted browser and a fresh factor (H113)",
    ),
    (
        "Query.hostingRouteCheckReview",
        "the separate operator browser reviews the exact route and policy (H111)",
    ),
    (
        "Mutation.approveHostingRouteCheck",
        "the separate self-hosted browser operator approves one bounded observation with a fresh factor (H111)",
    ),
    (
        "Query.hostingReview",
        "the separate operator browser sees the proposal, while command-line requesters read their scoped status (H65)",
    ),
    (
        "Mutation.approveHostingRequest",
        "the separate self-hosted browser operator supplies a fresh action-bound factor (H65)",
    ),
    (
        "Mutation.selectHostingDomainIngress",
        "the signed-in Hub browser operator confirms the exact manual ingress guidance (H116)",
    ),
    (
        "Mutation.selectHostingDomainZone",
        "the signed-in Hub browser operator confirms the exact manual zone; the CLI and MCP prepare or read it (H115)",
    ),
    (
        "Mutation.setBotAskers",
        "a person in the Anima app or a browser only; the hub refuses the command-line token, and `anima code bot askers` says so (R-771)",
    ),
    (
        "Query.hubAgentSignIns",
        "a person in the Anima app or a browser only; the hub refuses the command-line token, and `anima code bot sign-ins` says so (R-771)",
    ),
    (
        "Mutation.removeHubAgentSignIn",
        "a person in the Anima app or a browser only; the hub refuses the command-line token, and `anima code bot remove-sign-in` says so (R-771)",
    ),
    (
        "Mutation.removeHubAgentAccount",
        "a person in the Anima app or a browser only; the hub refuses the command-line token, and `anima code account remove` says so (R-771, THR-349)",
    ),
    (
        "Subscription.hubAgentSignIn",
        "a person in the Anima app or a browser only, at the page of the vendor; `anima code bot sign-in` prints where (R-771, IT-3)",
    ),
    (
        "Mutation.replyHubAgentSignIn",
        "only the app or browser session that opened the sign-in gives its one-time code (R-771, IT-3)",
    ),
    (
        "Mutation.login",
        "password sign-in belongs to the app; the command uses browser approval (CMD-010)",
    ),
    (
        "Mutation.commandLineSignIn",
        "approval details are for the signed-in app or browser, never an agent (SGN-NEW-approve)",
    ),
    (
        "Mutation.approveCommandLineSignIn",
        "a person approves in the app or browser, never through the CLI or MCP (SGN-NEW-approve)",
    ),
    (
        "Mutation.managedCodePreviewHandoff",
        "Code app browser/native handoff only: returns a one-use secret transferred directly to the isolated preview origin (contracts/managed-code.md)",
    ),
    (
        "Mutation.hostedDeviceInvite",
        "the Anima.ing cloud only: takes the cloud key, a secret (R-129)",
    ),
    (
        "Mutation.hostedLinkAddress",
        "the Anima.ing cloud only: takes the cloud key, a secret (HMD-082)",
    ),
    (
        "Mutation.hostedBrowserTicket",
        "the Anima.ing cloud only: takes the cloud key, a secret (HMD-061)",
    ),
    (
        "Mutation.hostedBrowserSignIn",
        "the gateway of the pool only: sets the __Host-anima cookie for a browser (HMD-061)",
    ),
    (
        "Mutation.endHostedBrowserSession",
        "the gateway of the pool only: takes the ticket that it traded, a secret (HMD-062)",
    ),
    (
        "Mutation.claimDeviceToken",
        "the desktop app's silent join through the link only: returns a token (R-129, HMD-037)",
    ),
    (
        "Mutation.hostedCommandLineClaim",
        "the account site only: a cloud-authorized browser approval (SGN-NEW-hosted)",
    ),
    (
        "Mutation.hostedComputerInstall",
        "the Anima.ing cloud only: takes the cloud key, a secret (HM-T70)",
    ),
    (
        "Mutation.signInBrowser",
        "browser only: sets the __Host-anima cookie (K7)",
    ),
    (
        "Mutation.claimBuildJob",
        "builder token only: the desktop builder (BLD-022)",
    ),
    (
        "Mutation.reportBuildJob",
        "builder token only: the desktop builder (BLD-022)",
    ),
    (
        "Mutation.buildUploadUrls",
        "builder token only: the desktop builder (BLD-022)",
    ),
    (
        "Mutation.reportBuildUploaded",
        "builder token only: the desktop builder (BLD-022)",
    ),
    (
        "Mutation.offerVaultKey",
        "client work: a client adds a client by QR code; no command takes part in a key offer \
         (K-E5 Section 3, a trust decision)",
    ),
    (
        "Mutation.recordReveal",
        "client work: only the client that opens a sealed record asks for its reveal; no \
         command can open a record (K-E5 Section 3, a trust decision)",
    ),
    (
        "Query.vaultKeyOffer",
        "client work: a client adds a client by QR code; no command takes part in a key offer \
         (K-E5 Section 3, a trust decision)",
    ),
];
