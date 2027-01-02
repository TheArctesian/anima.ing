/* eslint-disable */
import * as types from './graphql';
import type { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';

/**
 * Map of all GraphQL operations in the project.
 *
 * This map has several performance disadvantages:
 * 1. It is not tree-shakeable, so it will include all operations in the project.
 * 2. It is not minifiable, so the string of a GraphQL query will be multiple times inside the bundle.
 * 3. It does not support dead code elimination, so it will add unused operations.
 *
 * Therefore it is highly recommended to use the babel or swc plugin for production.
 * Learn more about it here: https://the-guild.dev/graphql/codegen/plugins/presets/preset-client#reducing-bundle-size
 */
type Documents = {
    "\n  mutation Login($input: LoginInput!) {\n    login(input: $input) {\n      token\n    }\n  }\n": typeof types.LoginDocument,
    "\n  mutation SignInBrowser($input: LoginInput!) {\n    signInBrowser(input: $input) {\n      expiresAt\n    }\n  }\n": typeof types.SignInBrowserDocument,
    "\n  mutation ClaimDeviceToken($claim: String!) {\n    claimDeviceToken(claim: $claim) {\n      token\n    }\n  }\n": typeof types.ClaimDeviceTokenDocument,
    "\n  mutation IssueCommandLineToken($computer: String!) {\n    issueCommandLineToken(computer: $computer) {\n      token\n    }\n  }\n": typeof types.IssueCommandLineTokenDocument,
    "\n  mutation Logout {\n    logout\n  }\n": typeof types.LogoutDocument,
    "\n  query Me {\n    me {\n      id\n      username\n      totpEnabled\n    }\n  }\n": typeof types.MeDocument,
    "\n  mutation CommandLineSignInDetails($userCode: String!) {\n    commandLineSignIn(userCode: $userCode) { computer address createdAt expiresAt }\n  }\n": typeof types.CommandLineSignInDetailsDocument,
    "\n  mutation ApproveCommandLineSignIn($userCode: String!, $approve: Boolean!) {\n    approveCommandLineSignIn(userCode: $userCode, approve: $approve)\n  }\n": typeof types.ApproveCommandLineSignInDocument,
    "\n  query CommandLineSessions($offset: Int!) {\n    commandLineSessions(offset: $offset) { id computer createdAt lastUsedAt expiresAt linked current }\n  }\n": typeof types.CommandLineSessionsDocument,
    "\n  mutation RevokeCommandLineSession($id: ID!) { revokeCommandLineSession(id: $id) }\n": typeof types.RevokeCommandLineSessionDocument,
    "\n  fragment MobileThreadSummary on AgentThreadSummary {\n    id\n    deviceId\n    onHub\n    program\n    state\n    title\n    activityAt\n    repository\n    question { request text choices }\n  }\n": typeof types.MobileThreadSummaryFragmentDoc,
    "\n  fragment MobileMarkedThread on AgentThreadSummary {\n    ...MobileThreadSummary\n    promptedAt\n    marks { settledAt unsettledAt snoozedAt snoozedUntil wokeAt }\n  }\n": typeof types.MobileMarkedThreadFragmentDoc,
    "\n  query MobileThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileMarkedThread }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.MobileThreadInboxDocument,
    "\n  query MobileLegacyThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileThreadSummary }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.MobileLegacyThreadInboxDocument,
    "\n  query MobileThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n": typeof types.MobileThreadSnapshotDocument,
    "\n  query MobileLegacyThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n": typeof types.MobileLegacyThreadSnapshotDocument,
    "\n  query MobileThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      lastSequence\n    }\n  }\n": typeof types.MobileThreadSummaryRefreshDocument,
    "\n  query MobileLegacyThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      lastSequence\n    }\n  }\n": typeof types.MobileLegacyThreadSummaryRefreshDocument,
    "\n  query MobileThreadHistory($id: ID!, $beforeSequence: String!) {\n    agentThreadHistory(id: $id, beforeSequence: $beforeSequence) { sequence content }\n  }\n": typeof types.MobileThreadHistoryDocument,
    "\n  mutation MobileMarkThread($thread: ID!, $change: AgentThreadMarkInput!) {\n    markAgentThread(thread: $thread, change: $change) { ...MobileMarkedThread }\n  }\n": typeof types.MobileMarkThreadDocument,
    "\n  subscription MobileThreadEntries($id: ID!, $afterSequence: String!) {\n    agentThreadEntries(id: $id, afterSequence: $afterSequence) {\n      sequence\n      content\n    }\n  }\n": typeof types.MobileThreadEntriesDocument,
    "\n  query AgentUsage($filter: AgentUsageFilter, $everything: AgentUsageFilter, $everyone: AgentUsageFilter) {\n    days: agentUsage(filter: $filter, by: [DAY, SOURCE, MODEL]) {\n      firstDay\n      lastDay\n      pricesAsOf\n      rows {\n        ...AgentUsageSums\n        source\n        model\n        day\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    models: agentUsage(filter: $filter, by: [SOURCE, MODEL]) {\n      rows {\n        ...AgentUsageSums\n        source\n        model\n      }\n    }\n    devices: agentUsage(filter: $filter, by: [DEVICE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    repositories: agentUsage(filter: $everything, by: [REPOSITORY]) {\n      rowsLeftOut\n      rows {\n        ...AgentUsageSums\n        repository\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    newest: agentUsage(filter: $everything, by: [REPOSITORY, DAY]) {\n      rows {\n        repository\n        day\n      }\n    }\n    shares: agentUsage(filter: $filter, by: [DEVICE, SOURCE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n        source\n      }\n    }\n    everyone: agentUsage(filter: $everyone, by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    sessions: agentSessions(filter: $filter, first: 50) {\n      sessionsLeftOut\n      sessions {\n        id\n        device {\n          id\n          name\n          os\n          distribution\n        }\n        source\n        model\n        repository\n        startedAt\n        lastUseAt\n        recent\n        prompts\n        toolCalls\n        inputTokens\n        outputTokens\n        cacheReadTokens\n        cacheWriteTokens\n        estimatedCostUsd\n        unpricedTokens\n      }\n    }\n  }\n": typeof types.AgentUsageDocument,
    "\n  fragment AgentUsageSums on AgentUsageRow {\n    sessions\n    prompts\n    toolCalls\n    inputTokens\n    outputTokens\n    cacheReadTokens\n    cacheWriteTokens\n    estimatedCostUsd\n    unpricedTokens\n  }\n": typeof types.AgentUsageSumsFragmentDoc,
    "\n  query ApiKeys {\n    apiKeys {\n      id\n      name\n      scope\n      madeFor\n      prefix\n      expiresAt\n      createdAt\n      lastUsedAt\n    }\n  }\n": typeof types.ApiKeysDocument,
    "\n  mutation CreateApiKey($input: ApiKeyInput!) {\n    createApiKey(input: $input) {\n      key {\n        id\n        name\n        scope\n        madeFor\n        prefix\n        expiresAt\n        createdAt\n        lastUsedAt\n      }\n      secret\n    }\n  }\n": typeof types.CreateApiKeyDocument,
    "\n  mutation RevokeApiKey($id: ID!) {\n    revokeApiKey(id: $id)\n  }\n": typeof types.RevokeApiKeyDocument,
    "\n  query RouteMachines {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          ssh {\n            enabled\n          }\n        }\n      }\n    }\n  }\n": typeof types.RouteMachinesDocument,
    "\n  mutation AddApplicationRoute($input: ApplicationRouteInput!) {\n    addApplicationRoute(input: $input) {\n      route {\n        ...RouteFields\n      }\n      sameSiteAsHub\n    }\n  }\n": typeof types.AddApplicationRouteDocument,
    "\n  fragment RouteFields on ApplicationRoute {\n    id\n    name\n    kind\n    access\n    applicationId\n    deviceId\n    port\n    listenPort\n    protocol\n    redirectTo\n    proof\n    failedReads\n    proofRecordName\n    proofRecordValue\n    machineConsent\n    certificateNotAfter\n    waitsFor\n    checkedAt\n    requests\n    bytesIn\n    bytesOut\n    refused\n    createdAt\n  }\n": typeof types.RouteFieldsFragmentDoc,
    "\n  query ApplicationRoutes {\n    applicationRoutes {\n      ...RouteFields\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n        }\n      }\n    }\n  }\n": typeof types.ApplicationRoutesDocument,
    "\n  mutation CheckApplicationRoute($id: ID!) {\n    checkApplicationRoute(id: $id) {\n      ...RouteFields\n    }\n  }\n": typeof types.CheckApplicationRouteDocument,
    "\n  mutation RemoveApplicationRoute($id: ID!) {\n    removeApplicationRoute(id: $id)\n  }\n": typeof types.RemoveApplicationRouteDocument,
    "\n  fragment DnsAccountFields on DnsAccount {\n    id label fault connectedAt\n    provider { key name }\n  }\n": typeof types.DnsAccountFieldsFragmentDoc,
    "\n  fragment DnsContentFields on DnsRecordContent {\n    kind name value ttl proxied\n  }\n": typeof types.DnsContentFieldsFragmentDoc,
    "\n  fragment DnsChangeFields on DnsChange {\n    id account domain domainName action digest state fault byPerson expiresAt\n    before { ...DnsContentFields }\n    after { ...DnsContentFields }\n  }\n": typeof types.DnsChangeFieldsFragmentDoc,
    "\n  query DnsAccounts {\n    dnsProviders { key name tokenLink }\n    dnsAccounts { ...DnsAccountFields }\n  }\n": typeof types.DnsAccountsDocument,
    "\n  query DnsDomains($account: ID!) {\n    dnsDomains(account: $account) { id name state owner }\n  }\n": typeof types.DnsDomainsDocument,
    "\n  query DnsRecords($account: ID!, $domain: ID!) {\n    dnsRecords(account: $account, domain: $domain) {\n      id madeByAnima\n      content { ...DnsContentFields }\n    }\n  }\n": typeof types.DnsRecordsDocument,
    "\n  query DnsChanges {\n    dnsChanges { ...DnsChangeFields }\n  }\n": typeof types.DnsChangesDocument,
    "\n  query DnsChange($id: ID!) {\n    dnsChange(id: $id) { ...DnsChangeFields }\n  }\n": typeof types.DnsChangeDocument,
    "\n  mutation ConnectDnsAccount($input: ConnectDnsAccountInput!) {\n    connectDnsAccount(input: $input) { ...DnsAccountFields }\n  }\n": typeof types.ConnectDnsAccountDocument,
    "\n  mutation DisconnectDnsAccount($id: ID!) {\n    disconnectDnsAccount(id: $id)\n  }\n": typeof types.DisconnectDnsAccountDocument,
    "\n  mutation PrepareDnsChange($input: DnsChangeInput!) {\n    prepareDnsChange(input: $input) { ...DnsChangeFields }\n  }\n": typeof types.PrepareDnsChangeDocument,
    "\n  mutation ApproveDnsChange($input: ApproveDnsChangeInput!) {\n    approveDnsChange(input: $input) { ...DnsChangeFields }\n  }\n": typeof types.ApproveDnsChangeDocument,
    "fragment HostingRouteCheckReviewFields on HostingRouteCheckRequest {\n  id revision expiresAt state blocker routeId name kind access applicationId deviceId\n  port listenPort protocol rule\n  receipt { routeId checkedAt observation proof failedReads waitsFor }\n}": typeof types.HostingRouteCheckReviewFieldsFragmentDoc,
    "query ReviewHostingRouteCheck($id: ID!) {\n  hostingRouteCheckReview(id: $id) { ...HostingRouteCheckReviewFields }\n}": typeof types.ReviewHostingRouteCheckDocument,
    "query SavedProofForReview($id: ID!) {\n  applicationRoute(id: $id) {\n    id name kind access applicationId deviceId port listenPort protocol proof checkedAt\n  }\n}": typeof types.SavedProofForReviewDocument,
    "mutation ApproveHostingRouteCheck($input: HostingRouteCheckApprovalInput!) {\n  approveHostingRouteCheck(input: $input) { ...HostingRouteCheckReviewFields }\n}": typeof types.ApproveHostingRouteCheckDocument,
    "fragment HostingRouteRemovalRequestFields on HostingRouteRemovalRequest {\n  id revision expiresAt reviewPath state blocker receipt { routeId removedAt }\n}": typeof types.HostingRouteRemovalRequestFieldsFragmentDoc,
    "query ReviewHostingRouteRemoval($id: ID!) {\n  hostingRouteRemovalReview(id: $id) {\n    request { ...HostingRouteRemovalRequestFields }\n    target {\n      routeId name kind access applicationId deviceId port listenPort protocol redirectHost waitsFor localRecords\n    }\n    reviewDigest\n    issue\n  }\n}": typeof types.ReviewHostingRouteRemovalDocument,
    "mutation ApproveExactHostingRouteRemoval($input: HostingRouteRemovalApproval!) {\n  approveHostingRouteRemoval(input: $input) { ...HostingRouteRemovalRequestFields }\n}": typeof types.ApproveExactHostingRouteRemovalDocument,
    "query VerifyRemovedHostingRoute($id: ID!) {\n  applicationRoute(id: $id) { id }\n}": typeof types.VerifyRemovedHostingRouteDocument,
    "fragment HostingRouteRequestReviewFields on HostingRouteRequest {\n  id revision expiresAt state blocker name applicationId deviceId deviceName\n  publishedPort access sameSiteAsHub routeId waitsFor\n}": typeof types.HostingRouteRequestReviewFieldsFragmentDoc,
    "query ReviewPrivateHostingRoute($id: ID!) {\n  hostingRouteReview(id: $id) { ...HostingRouteRequestReviewFields }\n}": typeof types.ReviewPrivateHostingRouteDocument,
    "mutation RegisterPrivateHostingRoute($input: HostingRouteApprovalInput!) {\n  approveHostingRouteRequest(input: $input) { ...HostingRouteRequestReviewFields }\n}": typeof types.RegisterPrivateHostingRouteDocument,
    "\n  query Builders {\n    builders {\n      id\n      name\n      platform {\n        os\n        arch\n      }\n      online\n    }\n  }\n": typeof types.BuildersDocument,
    "\n  mutation EnrolBuilder($name: String!, $platform: BuilderPlatformInput!) {\n    enrolBuilder(name: $name, platform: $platform) {\n      builder {\n        id\n      }\n      token\n    }\n  }\n": typeof types.EnrolBuilderDocument,
    "\n  mutation RevokeBuilder($id: ID!) {\n    revokeBuilder(id: $id)\n  }\n": typeof types.RevokeBuilderDocument,
    "\n  mutation ClaimBuildJob($platform: BuilderPlatformInput!) {\n    claimBuildJob(platform: $platform) {\n      id\n      target\n      version\n      commit\n    }\n  }\n": typeof types.ClaimBuildJobDocument,
    "\n  mutation ReportBuildJob($id: ID!, $state: BuildJobState, $logLines: [String!]!, $failureReason: String) {\n    reportBuildJob(id: $id, state: $state, logLines: $logLines, failureReason: $failureReason) {\n      id\n      state\n    }\n  }\n": typeof types.ReportBuildJobDocument,
    "\n  mutation BuildUploadUrls($id: ID!, $files: [BuildFileInput!]!) {\n    buildUploadUrls(id: $id, files: $files) {\n      name\n      url\n      headers {\n        name\n        value\n      }\n      expiresAt\n    }\n  }\n": typeof types.BuildUploadUrlsDocument,
    "\n  query ReleasePublishing {\n    releasePublishing\n  }\n": typeof types.ReleasePublishingDocument,
    "\n  mutation ReportBuildUploaded($id: ID!, $files: [BuildFileInput!]!, $feed: String!) {\n    reportBuildUploaded(id: $id, files: $files, feed: $feed) {\n      id\n      state\n    }\n  }\n": typeof types.ReportBuildUploadedDocument,
    "\n  query Releases($first: Int) {\n    releases(first: $first) {\n      edges {\n        node {\n          id\n          version\n          commit\n          createdAt\n          createdBy\n          jobs {\n            id\n            releaseId\n            target\n            state\n            failureReason\n            attempts\n            builderName\n            stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n          }\n        }\n      }\n    }\n  }\n": typeof types.ReleasesDocument,
    "\n  query NextReleaseVersion {\n    nextReleaseVersion\n  }\n": typeof types.NextReleaseVersionDocument,
    "\n  mutation CreateRelease($version: String!, $commit: String!, $targets: [BuildTarget!]!) {\n    createRelease(version: $version, commit: $commit, targets: $targets) {\n      id\n    }\n  }\n": typeof types.CreateReleaseDocument,
    "\n  mutation CancelBuildJob($id: ID!) {\n    cancelBuildJob(id: $id) {\n      id\n      state\n    }\n  }\n": typeof types.CancelBuildJobDocument,
    "\n  query BuildJobLog($id: ID!, $after: Int, $first: Int) {\n    buildJobLog(id: $id, after: $after, first: $first) {\n      sequence\n      text\n    }\n  }\n": typeof types.BuildJobLogDocument,
    "\n  subscription BuildJobUpdated($jobId: ID) {\n    buildJobUpdated(jobId: $jobId) {\n      job {\n        id\n        releaseId\n        target\n        state\n        failureReason\n        attempts\n        builderName\n        stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n      }\n      logLines {\n        sequence\n        text\n      }\n    }\n  }\n": typeof types.BuildJobUpdatedDocument,
    "\n  fragment CatalogueRecipe on CatalogueEntry {\n    id\n    name\n    description\n    kind\n    version\n    author\n    tags\n    documentationUrl\n    marks\n    networkPorts {\n      port\n      protocols\n    }\n    class\n    tier\n    origin {\n      publisher\n      read\n    }\n    reviewedBy\n    reviewedOn\n    streams {\n      port\n      protocols\n    }\n    optionalParts {\n      kind\n      path\n      on\n      needsMachineSetting\n    }\n    lastMachineTest\n    pinned\n    install {\n      refusal\n      reason\n      needsOpenToNetwork\n    }\n    environmentVariables\n    composeFile\n    digests\n    needs {\n      memoryMib\n      diskGib\n      gpu\n      gpuMemoryMib\n    }\n    paidHosting {\n      license\n      allowed\n      note\n      read\n    }\n  }\n": typeof types.CatalogueRecipeFragmentDoc,
    "\n  query CatalogueRecipes {\n    catalogueEntries {\n      ...CatalogueRecipe\n    }\n  }\n": typeof types.CatalogueRecipesDocument,
    "\n  query CatalogueEntries {\n    catalogueEntries {\n      ...CatalogueRecipe\n      signIn {\n        kind\n        variable\n        service\n        note\n      }\n    }\n  }\n": typeof types.CatalogueEntriesDocument,
    "\n  query CatalogueHardware {\n    capabilities {\n      device {\n        id\n      }\n      hardware {\n        systemMemoryBytes\n        dedicatedMemoryBytes\n        freeDiskBytes\n        backends {\n          name\n          usable\n        }\n      }\n    }\n  }\n": typeof types.CatalogueHardwareDocument,
    "\n  mutation CatalogueInstallEntry($entryId: String!, $deviceId: ID!, $digest: String) {\n    installCatalogueEntry(entryId: $entryId, deviceId: $deviceId, digest: $digest) {\n      refusal\n      reason\n      apply { id applicationId deviceId state reason health }\n      shownOnce { variable label value }\n    }\n  }\n": typeof types.CatalogueInstallEntryDocument,
    "\n  query CatalogueAddresses($id: ID!) {\n    device(id: $id) { webInterfaces { id label url } }\n  }\n": typeof types.CatalogueAddressesDocument,
    "\n  query CatalogueInstallApply($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n": typeof types.CatalogueInstallApplyDocument,
    "fragment OverrideSlotValue on CatalogueOverrideValue {\n  __typename\n  ... on CatalogueOverridePortValue { service publishedPort containerPort protocol bindScope }\n  ... on CatalogueOverrideBooleanValue { enabled }\n  ... on CatalogueOverrideIntegerValue { number }\n  ... on CatalogueOverrideChoiceValue { choice }\n}": typeof types.OverrideSlotValueFragmentDoc,
    "fragment ExactCatalogueOverridePlan on CatalogueOverridePlan {\n  digest entryId entryName entryVersion recipeRevision deviceId deviceName imageDigests\n  effective { slot label default { ...OverrideSlotValue } effective { ...OverrideSlotValue } }\n}": typeof types.ExactCatalogueOverridePlanFragmentDoc,
    "fragment CatalogueBrowserOverrideRequest on CatalogueOverrideRequest {\n  id revision expiresAt state blocker reviewPath applicationId\n  plan { ...ExactCatalogueOverridePlan }\n  admission { state reason readAt expiresAt }\n  jobId jobState outcome health\n}": typeof types.CatalogueBrowserOverrideRequestFragmentDoc,
    "query CatalogueOverrideDiscovery($id: String!) {\n  catalogueEntry(id: $id) { id overrideSlots { id } }\n}": typeof types.CatalogueOverrideDiscoveryDocument,
    "query CatalogueOverrideRecipe($id: String!) {\n  catalogueEntry(id: $id) {\n    id name version hostingRevision\n    overrideSlots { id label kind minimum maximum choices { id label } default { ...OverrideSlotValue } }\n  }\n}": typeof types.CatalogueOverrideRecipeDocument,
    "query PreviewCatalogueOverride($input: CatalogueOverrideProposalInput!) {\n  catalogueOverridePlan(input: $input) { ...ExactCatalogueOverridePlan }\n}": typeof types.PreviewCatalogueOverrideDocument,
    "mutation PrepareCatalogueOverride($input: CatalogueOverridePreparationInput!) {\n  prepareCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}": typeof types.PrepareCatalogueOverrideDocument,
    "query CatalogueOverrideReview($id: ID!) {\n  catalogueOverrideReview(id: $id) { ...CatalogueBrowserOverrideRequest }\n}": typeof types.CatalogueOverrideReviewDocument,
    "mutation CheckCatalogueOverride($id: ID!, $revision: Int!) {\n  checkCatalogueOverrideAdmission(input: { id: $id, revision: $revision }) { ...CatalogueBrowserOverrideRequest }\n}": typeof types.CheckCatalogueOverrideDocument,
    "mutation ApproveCatalogueOverride($input: CatalogueOverrideApprovalInput!) {\n  approveCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}": typeof types.ApproveCatalogueOverrideDocument,
    "\n  query CataloguePlanRecipe($id: String!) {\n    catalogueEntry(id: $id) {\n      id name hostingRevision digests environmentVariables composeFile\n      install { refusal reason needsOpenToNetwork }\n    }\n  }\n": typeof types.CataloguePlanRecipeDocument,
    "\n  query CataloguePlanMachine($id: ID!) {\n    device(id: $id) { id name os status ssh { enabled credentialStored hostKey { algorithm } } }\n  }\n": typeof types.CataloguePlanMachineDocument,
    "\n  query CataloguePlanWork($id: ID!) {\n    device(id: $id) { id work { onInHub } }\n  }\n": typeof types.CataloguePlanWorkDocument,
    "\n  query CataloguePlanInventory($deviceId: ID!) {\n    containers(deviceId: $deviceId) { name ports }\n  }\n": typeof types.CataloguePlanInventoryDocument,
    "\n  query CataloguePlanTargets { applicationApplyTargets { id } }\n": typeof types.CataloguePlanTargetsDocument,
    "\n  query CataloguePlanForm($id: String!, $deviceId: ID!) {\n    catalogueEntry(id: $id) { installForm(deviceId: $deviceId) { file backend code reason } }\n  }\n": typeof types.CataloguePlanFormDocument,
    "\n  subscription HeartbeatAdded {\n    heartbeatAdded(deviceId: null) {\n      checkId\n      deviceId\n      heartbeat {\n        at\n        status\n        responseTimeMs\n      }\n    }\n  }\n": typeof types.HeartbeatAddedDocument,
    "\n  fragment CheckFields on Check {\n    id\n    parent {\n      id\n    }\n    type\n    name\n    intervalSeconds\n    retries\n    retryIntervalSeconds\n    degradedThresholdMs\n    invert\n    paused\n    status\n    certificateDaysLeft\n    domainDaysLeft\n    lastHeartbeat {\n      at\n      status\n      responseTimeMs\n      message\n    }\n    config {\n      __typename\n      ... on IcmpConfig {\n        timeoutMs\n        ipVersion\n      }\n      ... on TcpConfig {\n        port\n        timeoutMs\n      }\n      ... on TlsConfig {\n        port\n        serverName\n        timeoutMs\n      }\n      ... on HttpConfig {\n        url\n        method\n        headers {\n          name\n          value\n        }\n        body\n        maxRedirects\n        acceptedStatus {\n          from\n          to\n        }\n        keyword\n        jsonQuery\n        jsonExpected\n        authKind\n        verifyTls\n        timeoutMs\n      }\n      ... on DnsConfig {\n        name\n        recordType\n        resolver\n        expected\n      }\n      ... on PushConfig {\n        pushPath\n      }\n      ... on GroupConfig {\n        children {\n          id\n          name\n        }\n      }\n      ... on DomainExpiryConfig {\n        domain\n        warnDays\n        timeoutMs\n      }\n      ...DockerCheckConfig\n      ...SystemdCheckConfig\n      ...SnmpCheckConfig\n      ...TailscalePingCheckConfig\n    }\n  }\n": typeof types.CheckFieldsFragmentDoc,
    "\n  fragment DockerCheckConfig on DockerConfig {\n    __typename\n    container\n    timeoutMs\n  }\n": typeof types.DockerCheckConfigFragmentDoc,
    "\n  fragment SystemdCheckConfig on SystemdConfig {\n    __typename\n    unit\n    timeoutMs\n  }\n": typeof types.SystemdCheckConfigFragmentDoc,
    "\n  fragment SnmpCheckConfig on SnmpConfig {\n    __typename\n    port\n    version\n    oid\n    expected\n    username\n    timeoutMs\n  }\n": typeof types.SnmpCheckConfigFragmentDoc,
    "\n  fragment TailscalePingCheckConfig on TailscalePingConfig {\n    __typename\n    target\n    timeoutMs\n  }\n": typeof types.TailscalePingCheckConfigFragmentDoc,
    "\n  query CheckDefaults {\n    checkDefaults {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n": typeof types.CheckDefaultsDocument,
    "\n  mutation SetCheckDefaults($input: CheckDefaultsInput!) {\n    setCheckDefaults(input: $input) {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n": typeof types.SetCheckDefaultsDocument,
    "\n  query DeviceChecks($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        ...CheckFields\n      }\n    }\n  }\n": typeof types.DeviceChecksDocument,
    "\n  query CheckHeartbeats($id: ID!, $first: Int, $after: String) {\n    check(id: $id) {\n      id\n      heartbeats(first: $first, after: $after) {\n        pageInfo {\n          hasNextPage\n          endCursor\n        }\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n": typeof types.CheckHeartbeatsDocument,
    "\n  mutation CreateCheck($input: CreateCheckInput!) {\n    createCheck(input: $input) {\n      ...CheckFields\n    }\n  }\n": typeof types.CreateCheckDocument,
    "\n  mutation UpdateCheck($id: ID!, $input: UpdateCheckInput!) {\n    updateCheck(id: $id, input: $input) {\n      ...CheckFields\n    }\n  }\n": typeof types.UpdateCheckDocument,
    "\n  mutation DeleteCheck($id: ID!) {\n    deleteCheck(id: $id)\n  }\n": typeof types.DeleteCheckDocument,
    "\n  mutation SetCheckPaused($id: ID!, $paused: Boolean!) {\n    setCheckPaused(id: $id, paused: $paused) {\n      ...CheckFields\n    }\n  }\n": typeof types.SetCheckPausedDocument,
    "\n  query CheckNotifications($id: ID!) {\n    check(id: $id) {\n      notifications {\n        channels {\n          id\n        }\n        resendEveryBeats\n      }\n    }\n  }\n": typeof types.CheckNotificationsDocument,
    "\n  mutation SetCheckNotifications($checkId: ID!, $input: CheckNotificationsInput!) {\n    setCheckNotifications(checkId: $checkId, input: $input) {\n      channels {\n        id\n      }\n      resendEveryBeats\n    }\n  }\n": typeof types.SetCheckNotificationsDocument,
    "\n  fragment CodeFixedBotFields on Bot {\n    id\n    name\n    handle\n    program\n    projectId\n    repositoryId\n    place { deviceId folder }\n    instructions\n    schedule { time days everyHours timeZone }\n    events\n    askers { account login }\n    workers\n    workerCaution\n    state\n    reason\n    reasonUntil\n    nextAt\n    upcoming\n    activeRun\n    activeWorkers\n    skippedWhilePaused\n    terms { confirmedAt revision program place { deviceId folder } }\n    hubLoadWarning\n    revision\n    createdAt\n    changedAt\n  }\n": typeof types.CodeFixedBotFieldsFragmentDoc,
    "\n  fragment CodeBotFields on Bot {\n    ...CodeFixedBotFields\n    localModel\n    pauseCause\n    pauseReason\n    place { anyDevice }\n    terms { place { anyDevice } }\n  }\n": typeof types.CodeBotFieldsFragmentDoc,
    "\n  fragment CodeBotTriggerFields on BotTrigger {\n    id\n    bot\n    kind\n    reference\n    repositoryId\n    author\n    authorLogin\n    at\n    outcome\n    reason\n    thread\n  }\n": typeof types.CodeBotTriggerFieldsFragmentDoc,
    "\n  query CodeBots {\n    bots { ...CodeBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n": typeof types.CodeBotsDocument,
    "\n  query CodeFixedBots {\n    bots { ...CodeFixedBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n": typeof types.CodeFixedBotsDocument,
    "\n  query CodeBotTriggers($bot: ID!) {\n    botTriggers(bot: $bot, first: 100) { nodes { ...CodeBotTriggerFields } }\n  }\n": typeof types.CodeBotTriggersDocument,
    "\n  query CodeHubRunner {\n    hubRunner { state version slots activeRuns programs { program version installed } memoryMib processors seenAt egress }\n  }\n": typeof types.CodeHubRunnerDocument,
    "\n  query CodeHubSignIns {\n    hubAgentSignIns { program deviceId copiedAt }\n  }\n": typeof types.CodeHubSignInsDocument,
    "\n  query CodeSignInSources($program: AgentThreadLaunchProgram) {\n    agentSignInSources(program: $program) { deviceId program state copy reportedAt }\n  }\n": typeof types.CodeSignInSourcesDocument,
    "\n  query CodeBotChoices {\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n": typeof types.CodeBotChoicesDocument,
    "\n  query CodeBotImportPreview($input: BotImportInput!) {\n    botImportPreview(input: $input) {\n      drafts { origin name program instructions schedule { time days everyHours timeZone } events leftOut }\n      skipped { origin reason }\n    }\n  }\n": typeof types.CodeBotImportPreviewDocument,
    "query CodeBotExport($id: ID!) { botExport(id: $id) }": typeof types.CodeBotExportDocument,
    "mutation CodeBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeBotFields } }": typeof types.CodeBotMakeDocument,
    "mutation CodeFixedBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeFixedBotFields } }": typeof types.CodeFixedBotMakeDocument,
    "\n  mutation CodeBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeBotFields } }\n": typeof types.CodeBotChangeDocument,
    "\n  mutation CodeFixedBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeFixedBotFields } }\n": typeof types.CodeFixedBotChangeDocument,
    "\n  mutation CodeBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeBotFields } }\n": typeof types.CodeBotConfirmDocument,
    "\n  mutation CodeFixedBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeFixedBotFields } }\n": typeof types.CodeFixedBotConfirmDocument,
    "mutation CodeBotPause($id: ID!) { pauseBot(id: $id) { ...CodeBotFields } }": typeof types.CodeBotPauseDocument,
    "mutation CodeFixedBotPause($id: ID!) { pauseBot(id: $id) { ...CodeFixedBotFields } }": typeof types.CodeFixedBotPauseDocument,
    "mutation CodeBotResume($id: ID!) { resumeBot(id: $id) { ...CodeBotFields } }": typeof types.CodeBotResumeDocument,
    "mutation CodeFixedBotResume($id: ID!) { resumeBot(id: $id) { ...CodeFixedBotFields } }": typeof types.CodeFixedBotResumeDocument,
    "mutation CodeBotStop($id: ID!) { stopBot(id: $id) { ...CodeBotFields } }": typeof types.CodeBotStopDocument,
    "mutation CodeFixedBotStop($id: ID!) { stopBot(id: $id) { ...CodeFixedBotFields } }": typeof types.CodeFixedBotStopDocument,
    "mutation CodeBotDelete($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }": typeof types.CodeBotDeleteDocument,
    "\n  mutation CodeBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeBotFields } }\n": typeof types.CodeBotAskersDocument,
    "\n  mutation CodeFixedBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeFixedBotFields } }\n": typeof types.CodeFixedBotAskersDocument,
    "\n  mutation CodeHubSignInCopy($program: AgentThreadLaunchProgram!, $device: ID!) { copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }\n": typeof types.CodeHubSignInCopyDocument,
    "mutation CodeHubSignInRemove($program: AgentThreadLaunchProgram!) { removeHubAgentSignIn(program: $program) }": typeof types.CodeHubSignInRemoveDocument,
    "\n  subscription CodeHubSignIn($program: AgentThreadLaunchProgram!) { hubAgentSignIn(program: $program) { session state url code expiresAt } }\n": typeof types.CodeHubSignInDocument,
    "mutation CodeHubSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }": typeof types.CodeHubSignInReplyDocument,
    "\n  query CodeLimits {\n    agentUsage(by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n    }\n  }\n": typeof types.CodeLimitsDocument,
    "\n  query MobileCodeConnection($device: ID!) {\n    agentThreadConnection(device: $device) { lastPollAt fresh files }\n  }\n": typeof types.MobileCodeConnectionDocument,
    "\n  mutation MobileRemotePart($input: AgentThreadPartInput!) {\n    uploadAgentThreadPart(input: $input)\n  }\n": typeof types.MobileRemotePartDocument,
    "\n  fragment MobileLaunchReceipt on AgentThreadLaunchReceipt {\n    launch state cause thread binding firstCommand\n  }\n": typeof types.MobileLaunchReceiptFragmentDoc,
    "\n  fragment MobileCommandReceipt on AgentThreadCommandReceipt {\n    command state cause\n  }\n": typeof types.MobileCommandReceiptFragmentDoc,
    "\n  query MobileRemoteOperator {\n    me { id }\n  }\n": typeof types.MobileRemoteOperatorDocument,
    "\n  query MobileHubWorkspaces {\n    hubRunner { persistentWorkspaces }\n  }\n": typeof types.MobileHubWorkspacesDocument,
    "\n  mutation MobileHubStart($input: AgentSessionStartInput!) {\n    startAgentSession(input: $input) { ...MobileLaunchReceipt }\n  }\n": typeof types.MobileHubStartDocument,
    "\n  query MobileRemoteTargets {\n    agentThreadStartTargets { nativeProfile device project folder program expiresAt }\n  }\n": typeof types.MobileRemoteTargetsDocument,
    "\n  query MobileLegacyTargets {\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n": typeof types.MobileLegacyTargetsDocument,
    "\n  query MobileRemoteModels($device: ID!) {\n    agentThreadLocalModels(device: $device)\n  }\n": typeof types.MobileRemoteModelsDocument,
    "\n  query MobileRemoteLaunch($launch: ID!) {\n    agentThreadLaunch(launch: $launch) { ...MobileLaunchReceipt }\n  }\n": typeof types.MobileRemoteLaunchDocument,
    "\n  query MobileRemoteCommand($command: ID!) {\n    agentThreadCommand(command: $command) { ...MobileCommandReceipt }\n  }\n": typeof types.MobileRemoteCommandDocument,
    "\n  query MobileRemoteControl($thread: ID!) {\n    agentThreadControl(thread: $thread) {\n      thread\n      offer {\n        process revision actions\n        stopTargets { kind process turn }\n        requests {\n          kind id subject details decisions rules { selector label }\n          questions { key text choices { id label } many freeText }\n        }\n      }\n    }\n  }\n": typeof types.MobileRemoteControlDocument,
    "\n  mutation MobileRemoteStart($input: AgentThreadStartInput!) {\n    startAgentThread(input: $input) { ...MobileLaunchReceipt }\n  }\n": typeof types.MobileRemoteStartDocument,
    "\n  mutation MobileRemotePrompt($input: AgentThreadPromptInput!) {\n    sendAgentThreadPrompt(input: $input) { ...MobileCommandReceipt }\n  }\n": typeof types.MobileRemotePromptDocument,
    "\n  mutation MobileRemoteAnswer($input: AgentThreadAnswerInput!) {\n    answerAgentThreadRequest(input: $input) { ...MobileCommandReceipt }\n  }\n": typeof types.MobileRemoteAnswerDocument,
    "\n  mutation MobileRemoteStop($input: AgentThreadStopInput!) {\n    stopAgentThread(input: $input) { ...MobileCommandReceipt }\n  }\n": typeof types.MobileRemoteStopDocument,
    "\n    query PhoneCodeTools($device: ID!) {\n      agentThreadTools(device: $device) { name version source sha256 }\n    }\n  ": typeof types.PhoneCodeToolsDocument,
    "\n    mutation PhoneInstallTool($device: ID!, $sha256: String!) {\n      installAgentThreadTool(device: $device, sha256: $sha256)\n    }\n  ": typeof types.PhoneInstallToolDocument,
    "\n  query ChatCatalog {\n    modelAddressModels { id }\n  }\n": typeof types.ChatCatalogDocument,
    "\n  query CodeNodes {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          os\n          status\n        }\n      }\n    }\n  }\n": typeof types.CodeNodesDocument,
    "\n  query CodeNodeWorkspaces($device: ID!) { managedCodeWorkspaces(device: $device) }\n": typeof types.CodeNodeWorkspacesDocument,
    "\n  mutation CodeNodeEnable($device: ID!, $workspace: ID!, $enabled: Boolean!) {\n    setManagedCodeWorkspaceEnabled(device: $device, input: { workspace: $workspace, enabled: $enabled })\n  }\n": typeof types.CodeNodeEnableDocument,
    "\n  mutation CodeNodeSubmit($device: ID!, $input: ManagedCodeInput!) {\n    queueManagedCodeCommand(device: $device, input: $input)\n  }\n": typeof types.CodeNodeSubmitDocument,
    "\n  query CodeNodeReceipt($request: ID!) { managedCodeCommand(request: $request) }\n": typeof types.CodeNodeReceiptDocument,
    "\n  query CodeNodePreviews($device: ID!, $workspace: ID!) { managedCodePreviews(device: $device, workspace: $workspace) }\n": typeof types.CodeNodePreviewsDocument,
    "\n  mutation CodeNodeOpenPreview($device: ID!, $input: ManagedCodePreviewInput!) { openManagedCodePreview(device: $device, input: $input) }\n": typeof types.CodeNodeOpenPreviewDocument,
    "\n  mutation CodeNodeClosePreview($endpoint: ID!) { closeManagedCodePreview(endpoint: $endpoint) }\n": typeof types.CodeNodeClosePreviewDocument,
    "\n  mutation CodeNodePreviewHandoff($endpoint: ID!) { managedCodePreviewHandoff(endpoint: $endpoint) }\n": typeof types.CodeNodePreviewHandoffDocument,
    "query CodeWorkspaceInventory($device: ID!) { managedNodeWorkspaces(device: $device) }": typeof types.CodeWorkspaceInventoryDocument,
    "query CodeWorkspaceReceipt($request: ID!) { managedWorkspaceRequest(request: $request) }": typeof types.CodeWorkspaceReceiptDocument,
    "mutation CodeWorkspaceSubmit($device: ID!, $input: ManagedWorkspaceInput!) { queueManagedWorkspaceRequest(device: $device, input: $input) }": typeof types.CodeWorkspaceSubmitDocument,
    "\n  query CodeWorkspaceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName private archived leftOut gone access } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.CodeWorkspaceRepositoriesDocument,
    "\n  subscription CodeNodeProviderLogin($device: ID!, $workspace: ID!, $generation: String!, $provider: String) {\n    managedCodeProviderLogin(device: $device, input: { workspace: $workspace, generation: $generation, provider: $provider })\n  }\n": typeof types.CodeNodeProviderLoginDocument,
    "mutation CodeNodeProviderReply($session: ID!, $code: String!) { replyManagedCodeProviderLogin(session: $session, code: $code) }": typeof types.CodeNodeProviderReplyDocument,
    "\n  query CodeMobileInventory {\n    capabilities {\n      device { id }\n      mobileTools {\n        receivedAt\n        apple {\n          simulatorRuntimes { state entries { identifier version available } }\n          deviceTypes { state entries { identifier } }\n        }\n        android {\n          sdkPackages { state entries { path revision } }\n          emulator { state version }\n        }\n      }\n    }\n  }\n": typeof types.CodeMobileInventoryDocument,
    "\n  query CodeInboxNodes($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name os distribution status macAddress metricsSource } }\n    }\n  }\n": typeof types.CodeInboxNodesDocument,
    "\n  fragment CodeSessionFields on AgentSessionReference {\n    id\n    deviceId\n    program\n    sessionId\n    localModel\n    repository\n    title\n    startedAt\n    activityAt\n    importedAt\n    listed\n  }\n": typeof types.CodeSessionFieldsFragmentDoc,
    "\n  query CodeSessionReferences($imported: Boolean, $first: Int!, $after: String) {\n    agentSessionReferences(imported: $imported, first: $first, after: $after) {\n      nodes { ...CodeSessionFields }\n      pageInfo { hasNextPage endCursor }\n    }\n    devices(first: 200) { edges { node { id name } } }\n  }\n": typeof types.CodeSessionReferencesDocument,
    "\n  query CodeSessionContent($id: ID!, $after: String) {\n    agentSessionContent(id: $id, after: $after) {\n      reference { ...CodeSessionFields }\n      state\n      entries { sequence content }\n      more\n    }\n  }\n": typeof types.CodeSessionContentDocument,
    "\n  query CodeSessionStartChoices {\n    agentThreadStartTargets { device project folder program expiresAt }\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n  }\n": typeof types.CodeSessionStartChoicesDocument,
    "mutation CodeSessionImport($reference: ID!) { importAgentSession(reference: $reference) { ...CodeSessionFields } }": typeof types.CodeSessionImportDocument,
    "mutation CodeSessionForget($reference: ID!) { removeAgentSessionImport(reference: $reference) }": typeof types.CodeSessionForgetDocument,
    "\n  mutation CodeSessionStart($input: AgentSessionStartInput!) { startAgentSession(input: $input) { launch state cause thread } }\n": typeof types.CodeSessionStartDocument,
    "\n  fragment AgentTermsFields on AgentTerms { program vendor verdict checkedOn url revision confirmedAt }\n": typeof types.AgentTermsFieldsFragmentDoc,
    "\n  query AgentTermsOn($device: ID) { agentTerms(device: $device) { ...AgentTermsFields } }\n": typeof types.AgentTermsOnDocument,
    "\n  query AgentTermsOnDevice($device: ID!) {\n    agentTerms(device: $device) { ...AgentTermsFields }\n    device(id: $device) { name }\n  }\n": typeof types.AgentTermsOnDeviceDocument,
    "\n  mutation AgentTermsAnswer($input: AgentTermsInput!) { answerAgentTerms(input: $input) { ...AgentTermsFields } }\n": typeof types.AgentTermsAnswerDocument,
    "\n  mutation QueueContainerAction($input: ContainerActionInput!) {\n    queueContainerAction(input: $input) { id state reason }\n  }\n": typeof types.QueueContainerActionDocument,
    "\n  query ContainerActionStatus($id: ID!) {\n    containerAction(id: $id) { id state reason }\n  }\n": typeof types.ContainerActionStatusDocument,
    "\n  query Containers($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n    }\n  }\n\n  fragment ContainerInventory on Container {\n    id\n    actionsAvailable\n    managedApplicationId\n    name\n    image\n    state\n    status\n    health\n    ports\n    createdAt\n    composeProject\n    composeService\n    composeWorkingDir\n    composeFiles\n    composeProjectState\n    composeAdopted\n    composeAdoptedWorkingDir\n    composeAdoptedFiles\n  }\n": typeof types.ContainersDocument,
    "\n  query ContainersWithUsage($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n      usage: use {\n        cpuPercent\n        memoryBytes\n        memoryLimitBytes\n        at\n      }\n    }\n  }\n": typeof types.ContainersWithUsageDocument,
    "\n  query ContainerLog($deviceId: ID!, $containerId: String!, $lines: Int) {\n    containerLog(deviceId: $deviceId, containerId: $containerId, lines: $lines) {\n      lines {\n        at\n        text\n      }\n      cut\n    }\n  }\n": typeof types.ContainerLogDocument,
    "\n  query ContainerDetail($deviceId: ID!, $containerId: String!) {\n    containerDetail(deviceId: $deviceId, containerId: $containerId) {\n      id\n      name\n      image\n      imageId\n      command\n      workingDir\n      user\n      restartPolicy\n      state\n      exitCode\n      startedAt\n      finishedAt\n      restartCount\n      healthCheck {\n        test\n        intervalSeconds\n      }\n      health\n      failingStreak\n      lastHealthRun {\n        endedAt\n        exitCode\n      }\n      mounts {\n        type\n        name\n        source\n        destination\n        readOnly\n      }\n      networks {\n        network\n        ipv4\n        ipv6\n        gateway\n        macAddress\n      }\n      labels {\n        name\n        value\n      }\n      environmentNames\n      processes {\n        pid\n        user\n        command\n      }\n    }\n  }\n": typeof types.ContainerDetailDocument,
    "\n  query ContainerStorage($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      images {\n        id\n        repository\n        tag\n        size\n        sharedSize\n        uniqueSize\n        created\n        containerCount\n        containers\n      }\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n      }\n      usage {\n        type\n        totalCount\n        activeCount\n        size\n        reclaimable\n      }\n    }\n  }\n": typeof types.ContainerStorageDocument,
    "\n  query ContainerNetworks($deviceId: ID!) {\n    containerNetworks(deviceId: $deviceId) {\n      id\n      name\n      driver\n      scope\n      internal\n      containers\n    }\n  }\n": typeof types.ContainerNetworksDocument,
    "\n  query ContainerImageUpdates($deviceId: ID!) {\n    containerImageUpdates(deviceId: $deviceId) {\n      containerId\n      container\n      image\n      state\n      reason\n      localDigest\n      registryDigest\n    }\n  }\n": typeof types.ContainerImageUpdatesDocument,
    "\n  mutation StartContainerFollow($deviceId: ID!, $containerId: ID!, $requestId: ID!, $tail: Int!) {\n    startContainerFollow(deviceId: $deviceId, containerId: $containerId, requestId: $requestId, tail: $tail) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n": typeof types.StartContainerFollowDocument,
    "\n  query ContainerFollowStatus($requestId: ID!) {\n    containerFollowStatus(requestId: $requestId) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n": typeof types.ContainerFollowStatusDocument,
    "\n  mutation ContainerFollowPage($followId: ID!, $after: String) {\n    pageContainerFollow(followId: $followId, after: $after) {\n      receipt {\n        followId\n        deviceId\n        containerId\n        state\n        expiresAt\n        reason\n      }\n      entries {\n        sequence\n        text\n        cut\n      }\n      gap {\n        reason\n        earliestSequence\n      }\n      nextCursor\n    }\n  }\n": typeof types.ContainerFollowPageDocument,
    "\n  mutation StopContainerFollow($followId: ID!) {\n    stopContainerFollow(followId: $followId) { followId state reason }\n  }\n": typeof types.StopContainerFollowDocument,
    "\n  query ContainerInventorySummary($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      containerId: id\n      name\n      image\n      observedState: state\n      observedHealth: health\n      ports\n      createdAt\n      managedApplicationId\n    }\n  }\n": typeof types.ContainerInventorySummaryDocument,
    "\n  query DeviceHosts($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          host\n          metricsSource\n        }\n      }\n    }\n  }\n": typeof types.DeviceHostsDocument,
    "\n  query DeviceKinds($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { host kind } }\n    }\n  }\n": typeof types.DeviceKindsDocument,
    "\n  query DeviceNames($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name } }\n    }\n  }\n": typeof types.DeviceNamesDocument,
    "\n  query Devices($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n          expectedOfflineUntil\n        }\n      }\n    }\n  }\n": typeof types.DevicesDocument,
    "\n  query DevicesOnOlderHub($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n        }\n      }\n    }\n  }\n": typeof types.DevicesOnOlderHubDocument,
    "\n  fragment CardDeviceFields on Device {\n    id\n    site { id name }\n    name\n    host\n    ip\n    kind\n    tags\n    maintenance\n    status\n    uptime(window: DAY)\n    os\n    distribution\n    macAddress\n    metricsSource\n    readings {\n      ...CardReadings\n    }\n    batteries {\n      name\n      state\n    }\n    accessWarnings\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    rdp {\n      enabled\n    }\n    vnc {\n      enabled\n      username\n    }\n    ssh {\n      enabled\n      hostKey {\n        fingerprintSha256\n      }\n    }\n    checks {\n      id\n      name\n      status\n      paused\n      heartbeats(first: 50) {\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n": typeof types.CardDeviceFieldsFragmentDoc,
    "\n  query Tags {\n    tags\n  }\n": typeof types.TagsDocument,
    "\n  subscription DeviceStatusChanged {\n    deviceStatusChanged(deviceId: null) {\n      deviceId\n      status\n      at\n    }\n  }\n": typeof types.DeviceStatusChangedDocument,
    "\n  subscription CardReadingsAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      readings {\n        ...CardReadings\n      }\n    }\n  }\n": typeof types.CardReadingsAddedDocument,
    "\n  fragment CardReadings on Readings {\n    at\n    cpuPercent\n    memoryPercent\n    diskPercent\n    diskMount\n    otherDrives\n    vramPercent\n    vramGpu {\n      index\n      name\n      vendor\n      hasVram\n    }\n  }\n": typeof types.CardReadingsFragmentDoc,
    "\n  query Sites {\n    sites {\n      id\n      name\n      subnet\n    }\n  }\n": typeof types.SitesDocument,
    "\n  mutation CreateSite($name: String!, $subnet: Cidr!) {\n    createSite(name: $name, subnet: $subnet) {\n      id\n      name\n      subnet\n    }\n  }\n": typeof types.CreateSiteDocument,
    "\n  mutation DeleteDevice($id: ID!) {\n    deleteDevice(id: $id)\n  }\n": typeof types.DeleteDeviceDocument,
    "\n  query AtlasPlaces {\n    places { id parentId title latitude longitude siteIds }\n  }\n": typeof types.AtlasPlacesDocument,
    "\n  mutation AssignSite($site: ID!, $place: ID) {\n    setSitePlace(site: $site, place: $place) { id }\n  }\n": typeof types.AssignSiteDocument,
    "\n  mutation CreateAtlasPlace($input: PlaceInput!) {\n    createPlace(input: $input) { id parentId title latitude longitude siteIds }\n  }\n": typeof types.CreateAtlasPlaceDocument,
    "\n  query ReadDeviceMap {\n    deviceMap { deviceId automaticLocation groupName pinName pinLatitude pinLongitude category source observedAt latitude longitude accuracy }\n  }\n": typeof types.ReadDeviceMapDocument,
    "\n  mutation EditDeviceGroup($deviceIds: [ID!]!, $name: String) {\n    setDeviceGroup(deviceIds: $deviceIds, name: $name)\n  }\n": typeof types.EditDeviceGroupDocument,
    "\n  mutation EditDevicePlacement($deviceId: ID!, $input: DevicePlacementInput) {\n    setDevicePlacement(deviceId: $deviceId, input: $input)\n  }\n": typeof types.EditDevicePlacementDocument,
    "\n  mutation SetSshCredential($deviceId: ID!, $credential: SshCredentialInput!) {\n    setSshCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n": typeof types.SetSshCredentialDocument,
    "\n  mutation ClearSshCredential($deviceId: ID!) {\n    clearSshCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n": typeof types.ClearSshCredentialDocument,
    "\n  mutation ClearRdpCredential($deviceId: ID!) {\n    clearRdpCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n": typeof types.ClearRdpCredentialDocument,
    "\n  mutation ClearVncCredential($deviceId: ID!) {\n    clearVncCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n": typeof types.ClearVncCredentialDocument,
    "\n  fragment DeviceDetailFields on Device {\n    id\n    name\n    host\n    ip\n    kind\n    os\n    distribution\n    tags\n    maintenance\n    status\n    site {\n      id\n      name\n    }\n    ssh {\n      enabled\n      port\n      username\n      auth\n      credentialStored\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n    }\n    macAddress\n    metricsSource\n    metricsStale\n    daemonVersion\n    daemonNeed\n    sessionLimit\n    accessWarnings\n    rdp {\n      enabled\n      port\n      username\n      domain\n      security\n      ignoreCertificate\n      resizeMethod\n      audioOut\n      microphone\n      sharedDrive\n      credentialStored\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    vnc {\n      enabled\n      port\n      username\n      credentialStored\n      credentialSource\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    transfer {\n      upload\n      download\n      copy\n      paste\n    }\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    webInterfaceSuggestions {\n      ...WebInterfaceSuggestionFields\n    }\n    day: uptime(window: DAY)\n    week: uptime(window: WEEK)\n    month: uptime(window: MONTH)\n  }\n": typeof types.DeviceDetailFieldsFragmentDoc,
    "\n  fragment NewerDeviceFields on Device {\n    expectedOfflineUntil\n    macAddressSource\n    daemonBuild {\n      versionKnown\n      commit\n      architecture\n      updater\n    }\n    update {\n      state\n    }\n  }\n": typeof types.NewerDeviceFieldsFragmentDoc,
    "\n  query Device($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n": typeof types.DeviceDocument,
    "\n  query DeviceOnOlderHub($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n    }\n  }\n": typeof types.DeviceOnOlderHubDocument,
    "\n  mutation CreateDevice($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n": typeof types.CreateDeviceDocument,
    "\n  mutation CreateDeviceOnOlderHub($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n": typeof types.CreateDeviceOnOlderHubDocument,
    "\n  mutation UpdateDevice($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n": typeof types.UpdateDeviceDocument,
    "\n  mutation UpdateDeviceOnOlderHub($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n": typeof types.UpdateDeviceOnOlderHubDocument,
    "\n  query KeepAwakeSetting($id: ID!) {\n    device(id: $id) {\n      keepAwake {\n        effective\n        state\n      }\n    }\n  }\n": typeof types.KeepAwakeSettingDocument,
    "\n  mutation SetDeviceKeepAwake($deviceId: ID!, $mode: KeepAwakeMode) {\n    setDeviceKeepAwake(deviceId: $deviceId, mode: $mode) {\n      effective\n      state\n    }\n  }\n": typeof types.SetDeviceKeepAwakeDocument,
    "\n  query DeviceMachineCheck($id: ID!) {\n    device(id: $id) {\n      machineCheck {\n        checkedAt\n        outOfDate\n        checks {\n          id\n          title\n          state\n          help\n        }\n      }\n    }\n  }\n": typeof types.DeviceMachineCheckDocument,
    "\n  query CloudProviders {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required pasted help link choices { value label } }\n      setups { choice page steps rights command }\n    }\n  }\n": typeof types.CloudProvidersDocument,
    "\n  query CloudProvidersBefore {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required help link choices { value label } }\n    }\n  }\n": typeof types.CloudProvidersBeforeDocument,
    "\n  query CloudAccounts {\n    cloudAccounts { id label state fault currency monthlyLimit mostServers monthlyCost unpricedServers provider { key name sizedByHand } }\n  }\n": typeof types.CloudAccountsDocument,
    "\n  query CloudAccountOptions($account: ID!) {\n    cloudAccountOptions(account: $account) {\n      currency\n      locations { id name }\n      types { id name cores memoryMb diskGb prices { location hourly monthly } }\n      images { id name location }\n      sshKeys { id name }\n    }\n  }\n": typeof types.CloudAccountOptionsDocument,
    "\n  query CloudServers {\n    cloudServers { id name providerId imported location type state fault takesInstall deleteAt idleMinutes endFault device { id } account { id label provider { name } } }\n  }\n": typeof types.CloudServersDocument,
    "\n  query CloudFoundServers($account: ID!) {\n    cloudFoundServers(account: $account) { id name suggestedName location type state device { id name } }\n  }\n": typeof types.CloudFoundServersDocument,
    "\n  mutation ImportCloudServer($input: ImportCloudServerInput!) {\n    importCloudServer(input: $input) { install { line code expiresAt } }\n  }\n": typeof types.ImportCloudServerDocument,
    "\n  mutation ForgetCloudServer($id: ID!) {\n    forgetCloudServer(id: $id)\n  }\n": typeof types.ForgetCloudServerDocument,
    "\n  mutation ConnectCloudAccount($input: ConnectCloudAccountInput!) {\n    connectCloudAccount(input: $input) { id }\n  }\n": typeof types.ConnectCloudAccountDocument,
    "\n  mutation DisconnectCloudAccount($id: ID!) {\n    disconnectCloudAccount(id: $id)\n  }\n": typeof types.DisconnectCloudAccountDocument,
    "\n  mutation SetCloudAccountLimits($id: ID!, $input: CloudAccountLimitsInput!) {\n    setCloudAccountLimits(id: $id, input: $input) { id }\n  }\n": typeof types.SetCloudAccountLimitsDocument,
    "\n  mutation SetCloudServerEnd($id: ID!, $input: CloudServerEndInput!) {\n    setCloudServerEnd(id: $id, input: $input) { id }\n  }\n": typeof types.SetCloudServerEndDocument,
    "\n  mutation CreateCloudServer($input: CreateCloudServerInput!) {\n    createCloudServer(input: $input) { id }\n  }\n": typeof types.CreateCloudServerDocument,
    "\n  query CloudServersPlan($input: CloudServersPlanInput!) {\n    cloudServersPlan(input: $input) { order names monthlyEach monthly refusal account { currency monthlyLimit } }\n  }\n": typeof types.CloudServersPlanDocument,
    "\n  query CloudServersOrder($id: ID!) {\n    cloudServersOrder(id: $id) { id lines { name state fault server { id state fault takesInstall device { id } } } }\n  }\n": typeof types.CloudServersOrderDocument,
    "\n  mutation CreateCloudServers($input: CreateCloudServersInput!) {\n    createCloudServers(input: $input) { id }\n  }\n": typeof types.CreateCloudServersDocument,
    "\n  mutation RetryCloudServers($order: ID!) {\n    retryCloudServers(order: $order) { id }\n  }\n": typeof types.RetryCloudServersDocument,
    "\n  mutation DeleteCloudServer($id: ID!, $confirm: String!) {\n    deleteCloudServer(id: $id, confirm: $confirm)\n  }\n": typeof types.DeleteCloudServerDocument,
    "\n  query DeviceBeats($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        id\n        heartbeats(first: 50) {\n          edges {\n            node {\n              at\n              status\n              responseTimeMs\n            }\n          }\n        }\n      }\n    }\n  }\n": typeof types.DeviceBeatsDocument,
    "\n  query PhoneRequests($after: String) {\n    agentThreads(state: \"needs_you\", after: $after) {\n      nodes { id deviceId program title activityAt state }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.PhoneRequestsDocument,
    "\n  query PhoneProblems($after: String) {\n    devices(filter: { status: [DOWN, DEGRADED] }, after: $after) {\n      edges { node { id name status expectedOfflineUntil checks { id name status paused lastHeartbeat { at } } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.PhoneProblemsDocument,
    "\n  query PhoneThreadComputer($thread: ID!, $device: ID!) {\n    agentThread(id: $thread) { summary { id deviceId onHub } }\n    device(id: $device) {\n      id name kind os distribution\n      ssh { enabled hostKey { fingerprintSha256 } }\n      rdp { enabled }\n      vnc { enabled }\n    }\n  }\n": typeof types.PhoneThreadComputerDocument,
    "\n  query PhoneMachines($after: String) {\n    devices(after: $after) {\n      edges { node { id name work { heldOffUntil } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.PhoneMachinesDocument,
    "\n  query PhoneFailedJobs($after: String) {\n    jobs(state: FAILED, first: 10, after: $after) {\n      nodes { id deviceId type attempt endedAt changedAt }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.PhoneFailedJobsDocument,
    "\n  query PhoneFailedJob($id: ID!) {\n    job(id: $id) {\n      job { id state deviceId attempt type repository reason endedAt changedAt }\n    }\n  }\n": typeof types.PhoneFailedJobDocument,
    "\n  query DevicePolicy($id: ID!) {\n    device(id: $id) {\n      sessionLimit\n    }\n  }\n": typeof types.DevicePolicyDocument,
    "\n  mutation SetDevicePolicy($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      sessionLimit\n    }\n  }\n": typeof types.SetDevicePolicyDocument,
    "\n  mutation SetUpScreenSharing($deviceId: ID!) {\n    setUpScreenSharing(deviceId: $deviceId) {\n      state\n      message\n    }\n  }\n": typeof types.SetUpScreenSharingDocument,
    "\n  query ScreenSharingSetupOf($id: ID!) {\n    device(id: $id) {\n      screenSharingSetup {\n        state\n        message\n      }\n    }\n  }\n": typeof types.ScreenSharingSetupOfDocument,
    "\n  query ExpectedOfflineOf($id: ID!) {\n    device(id: $id) {\n      expectedOfflineUntil\n    }\n  }\n": typeof types.ExpectedOfflineOfDocument,
    "\n  query MachineWork($id: ID!) {\n    device(id: $id) {\n      work {\n        onAtMachine\n        onInHub\n        heldOffUntil\n        excluded\n      }\n    }\n  }\n": typeof types.MachineWorkDocument,
    "\n  mutation SetMachineWork($id: ID!, $on: Boolean!) {\n    setDeviceWork(deviceId: $id, on: $on)\n  }\n": typeof types.SetMachineWorkDocument,
    "\n  mutation SetMachineWorkExcluded($id: ID!, $excluded: Boolean!) {\n    setDeviceWorkExcluded(deviceId: $id, excluded: $excluded)\n  }\n": typeof types.SetMachineWorkExcludedDocument,
    "\n  query Events($filter: EventFilter, $first: Int, $after: String) {\n    events(filter: $filter, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          at\n          severity\n          source\n          deviceId\n          deviceName\n          message\n        }\n      }\n    }\n  }\n": typeof types.EventsDocument,
    "\n  query IntervalCounts($filter: EventFilter) {\n    events(filter: $filter, first: 1) { timeline { start end info warning error } }\n  }\n": typeof types.IntervalCountsDocument,
    "\n  subscription EventAdded($minSeverity: Severity) {\n    eventAdded(minSeverity: $minSeverity) {\n      id\n      at\n      severity\n      source\n      deviceId\n      deviceName\n      message\n    }\n  }\n": typeof types.EventAddedDocument,
    "\n  query Extensions {\n    extensions {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n": typeof types.ExtensionsDocument,
    "\n  mutation SetExtension($key: String!, $on: Boolean!) {\n    setExtension(key: $key, on: $on) {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n": typeof types.SetExtensionDocument,
    "\n  query HardwareProfiles {\n    hardwareProfiles {\n      name\n      vendor\n      pciVendor\n      firmware\n      graphicsPackages\n      reviewed\n      notice\n    }\n  }\n": typeof types.HardwareProfilesDocument,
    "\n  query HubKeptCounts($after: String) {\n    devices(first: 200, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          checks {\n            id\n          }\n        }\n      }\n    }\n  }\n": typeof types.HubKeptCountsDocument,
    "\n  mutation HostingQueueAdoptedApply($input: AdoptedApplyInput!) {\n    queueAdoptedApply(input: $input) { id deviceId project action pull state reason health }\n  }\n": typeof types.HostingQueueAdoptedApplyDocument,
    "\n  query HostingAdoptedApplyStatus($id: ID!) {\n    adoptedApply(id: $id) { id deviceId project action pull state reason health }\n  }\n": typeof types.HostingAdoptedApplyStatusDocument,
    "\n  query HostingMachines($after: String, $diagnose: Boolean! = false) {\n    devices(first: 100, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          status\n          os\n          host\n          metricsSource\n          metricsStale\n          readings {\n            ...CardReadings\n          }\n          ssh {\n            enabled\n            credentialStored @include(if: $diagnose)\n            hostKey @include(if: $diagnose) { __typename }\n          }\n          work @include(if: $diagnose) {\n            onAtMachine\n            onInHub\n            heldOffUntil\n          }\n        }\n      }\n    }\n  }\n": typeof types.HostingMachinesDocument,
    "\n  mutation HostingQueuePrune($input: DockerPruneInput!) {\n    queueDockerPrune(input: $input) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n": typeof types.HostingQueuePruneDocument,
    "\n  query HostingPruneStatus($id: ID!) {\n    dockerPrune(id: $id) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n": typeof types.HostingPruneStatusDocument,
    "\n  mutation HostingQueueApply($input: ApplicationApplyInput!) {\n    queueApplicationApply(input: $input) { id applicationId deviceId state reason health }\n  }\n": typeof types.HostingQueueApplyDocument,
    "\n  query HostingApplyStatus($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n": typeof types.HostingApplyStatusDocument,
    "\n  query HostingApplies($deviceId: ID!) {\n    applicationApplies(deviceId: $deviceId) { id applicationId deviceId state reason health }\n  }\n": typeof types.HostingAppliesDocument,
    "\n  query HostingApplyLog($id: ID!) {\n    applicationApply(id: $id) { id log }\n  }\n": typeof types.HostingApplyLogDocument,
    "\n  query HostingApplyTargets {\n    applicationApplyTargets { id name }\n  }\n": typeof types.HostingApplyTargetsDocument,
    "\n  mutation HostingQueueApplyFromRepository($input: ApplicationSourceInput!) {\n    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state reason health }\n  }\n": typeof types.HostingQueueApplyFromRepositoryDocument,
    "\n  query HostingSourceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName access gone leftOut } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": typeof types.HostingSourceRepositoriesDocument,
    "\n  query HostingCheckCompose($file: String!) {\n    composeFileCheck(file: $file) {\n      syntaxValid\n      problems { code severity line column serviceNumber key }\n      cut\n    }\n  }\n": typeof types.HostingCheckComposeDocument,
    "\n  query HostingComposeFromRun($command: String!) {\n    composeFromDockerRun(command: $command) { composeFile refusal refusedAt notes notConverted }\n  }\n": typeof types.HostingComposeFromRunDocument,
    "\n  mutation HostingQueueBack($applicationId: ID!) {\n    queueApplicationBack(applicationId: $applicationId) { id applicationId deviceId state reason health dataNotRestored }\n  }\n": typeof types.HostingQueueBackDocument,
    "\n  query HostingBackStatus($id: ID!) {\n    applicationBack(id: $id) { id applicationId deviceId state reason health dataNotRestored }\n  }\n": typeof types.HostingBackStatusDocument,
    "\n  query HostingApplicationConfiguration($applicationId: ID!, $deviceId: ID!) {\n    managedApplicationConfig(applicationId: $applicationId, deviceId: $deviceId) {\n      applicationId deviceId state\n      recorded {\n        version recordedAt\n        services { service restartPolicy { mode failureLimit } }\n      }\n    }\n  }\n": typeof types.HostingApplicationConfigurationDocument,
    "\n  query HostingIngressInspect($connection: ID!, $request: ID) {\n    hostingDomainIngress(connectionId: $connection, requestId: $request) {\n      connectionId\n      zone\n      modes { mode available reason }\n      current { id state mode revision record { kind value } configurationMatches guidanceState }\n      proposal { id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState }\n      dnsProof\n      originReachability\n      certificate\n      serving\n    }\n  }\n": typeof types.HostingIngressInspectDocument,
    "\n  mutation HostingIngressPrepare($input: HostingDomainIngressInput!) {\n    prepareHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n": typeof types.HostingIngressPrepareDocument,
    "\n  mutation HostingIngressSelect($input: HostingDomainIngressSelection!) {\n    selectHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n": typeof types.HostingIngressSelectDocument,
    "\n  query HostingWildcardPreview($connection: ID!, $revision: Int!) {\n    hostingDomainWildcardPreview(connectionId: $connection, expectedIngressRevision: $revision) {\n      connectionId\n      zone\n      ingressRevision\n      digest\n      state\n      action\n      desired { owner kind value ttlSeconds }\n      evidence { ownership wildcard apex explicitRecords delegation originReachability certificateCoverage serving }\n    }\n  }\n": typeof types.HostingWildcardPreviewDocument,
    "\n  query HostingDomainZones {\n    hostingDomainZones { id zone state }\n  }\n": typeof types.HostingDomainZonesDocument,
    "\n  query HostingDomainStatus($id: ID!) {\n    hostingDomainStatus(id: $id) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n": typeof types.HostingDomainStatusDocument,
    "\n  mutation PrepareHostingDomain($input: HostingDomainInput!) {\n    prepareHostingDomainConnection(input: $input) { id reviewPath }\n  }\n": typeof types.PrepareHostingDomainDocument,
    "\n  mutation SelectHostingDomainZone($id: ID!, $zone: String!) {\n    selectHostingDomainZone(id: $id, zone: $zone) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n": typeof types.SelectHostingDomainZoneDocument,
    "\n  query HostingApplicationWork($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first, includeBack: true) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n": typeof types.HostingApplicationWorkDocument,
    "\n  query HostingApplicationWorkLegacy($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n": typeof types.HostingApplicationWorkLegacyDocument,
    "\n  query HostingComputePolicies {\n    devicePolicies {\n      ...HostingComputePolicy\n    }\n  }\n": typeof types.HostingComputePoliciesDocument,
    "\n  mutation HostingSetComputePolicy($deviceId: ID!, $input: DevicePolicyInput!) {\n    setDevicePolicy(deviceId: $deviceId, input: $input) {\n      ...HostingComputePolicy\n    }\n  }\n": typeof types.HostingSetComputePolicyDocument,
    "\n  fragment HostingComputePolicy on DevicePolicy {\n    device { id }\n    memorySharePercent\n    diskSharePercent\n    quietHours { start end timeZone }\n    mainsOnly\n    idleOnly\n    localOnly\n    isDefault\n    takesModelWork\n    stopReason\n  }\n": typeof types.HostingComputePolicyFragmentDoc,
    "\n  query HostingMachineTools {\n    capabilities {\n      device { id }\n      foundAt\n      os\n      tools { name usable version reason }\n    }\n  }\n": typeof types.HostingMachineToolsDocument,
    "\n  query HostingDaemonVersion($id: ID!) {\n    device(id: $id) { id metricsSource metricsStale daemonVersion daemonNeed }\n  }\n": typeof types.HostingDaemonVersionDocument,
    "query HostingApplyRecoveryPage($input: HostingApplyRecoveryInput!) {\n  hostingApplyRecovery(input: $input) {\n    rows { operationId requestId applicationId deviceId queuedAt source state failure observedHealth }\n    nextCursor\n  }\n}": typeof types.HostingApplyRecoveryPageDocument,
    "\n  mutation AndroidApplications($key: String!, $action: String!) {\n    androidApplications(key: $key, action: $action) {\n      active\n      running\n      alpineEnabled\n      installed\n      bundled\n      paused\n    }\n  }\n": typeof types.AndroidApplicationsDocument,
    "\n  mutation AndroidJobs($key: String!, $action: String!, $job: AlpineJobInput) {\n    androidApplications(key: $key, action: $action, job: $job) {\n      jobs { id steps state completed output }\n    }\n  }\n": typeof types.AndroidJobsDocument,
    "\n  mutation HostingQueueRemoval($input: ApplicationRemoveInput!) {\n    queueApplicationRemove(input: $input) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n": typeof types.HostingQueueRemovalDocument,
    "\n  query HostingRemovalStatus($id: ID!) {\n    applicationRemove(id: $id) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n": typeof types.HostingRemovalStatusDocument,
    "\n  query HostingRemovalMembers($deviceId: ID!) {\n    containers(deviceId: $deviceId) { id name image managedApplicationId }\n  }\n": typeof types.HostingRemovalMembersDocument,
    "\n  query HostingRemovalRoutes($applicationId: ID!) {\n    applicationRoutes(applicationId: $applicationId) { id name applicationId deviceId }\n  }\n": typeof types.HostingRemovalRoutesDocument,
    "query HostingReview($id: ID!) {\n  hostingReview(id: $id) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}": typeof types.HostingReviewDocument,
    "mutation ApproveHostingReview($input: HostingApprovalInput!) {\n  approveHostingRequest(input: $input) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}": typeof types.ApproveHostingReviewDocument,
    "query HostingInstallObservation($id: ID!) {\n  applicationApply(id: $id) { id applicationId deviceId state health }\n}": typeof types.HostingInstallObservationDocument,
    "\n  mutation HostingSkipUpdate($target: UpdateSkipTarget!, $skipped: String!) {\n    skipUpdate(target: $target, skipped: $skipped) { subject skipped }\n  }\n": typeof types.HostingSkipUpdateDocument,
    "\n  mutation HostingUnskipUpdate($target: UpdateSkipTarget!) {\n    unskipUpdate(target: $target)\n  }\n": typeof types.HostingUnskipUpdateDocument,
    "\n  query HostingRecordedApplicationSource($applicationId: ID!) {\n    applicationSource(applicationId: $applicationId) {\n      applicationId repository path branch commit follow pending held checkedAt problem\n    }\n  }\n": typeof types.HostingRecordedApplicationSourceDocument,
    "\n  query HostingAppliedRepositorySource($applicationId: ID!, $deviceId: ID!) {\n    applicationAppliedSource(applicationId: $applicationId, deviceId: $deviceId) {\n      commit settledAt\n    }\n  }\n": typeof types.HostingAppliedRepositorySourceDocument,
    "\n  query HostingVolumeDetail($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n        observedConsumers { containerId name }\n      }\n    }\n  }\n": typeof types.HostingVolumeDetailDocument,
    "query DeviceThresholdMachineAlerts($device: ID!) {\n  deviceThresholdAlerts(deviceId: $device) {\n    id revision metric thresholdBasisPoints muteUntil deliveryMuted\n    incident { id openedWindowEnd }\n    evidence { state windowEnd observedAt expectedSlots observedSlots minuteMeansPercent }\n  }\n}": typeof types.DeviceThresholdMachineAlertsDocument,
    "query DeviceThresholdRequestReview($id: ID!) {\n  deviceThresholdReview(requestId: $id) {\n    request { id deviceId ruleId ruleRevision revision operation state expiresAt }\n    metric previousThresholdBasisPoints proposedThresholdBasisPoints\n    previousMuteUntil proposedMuteUntil destinationIds approvalIntent\n  }\n}": typeof types.DeviceThresholdRequestReviewDocument,
    "mutation DeviceThresholdApprovalForReview($id: ID!, $revision: ID!, $intent: String!) {\n  approveDeviceThresholdChange(requestId: $id, expectedRevision: $revision, approvalIntent: $intent) {\n    id deviceId ruleId ruleRevision revision operation state expiresAt\n  }\n}": typeof types.DeviceThresholdApprovalForReviewDocument,
    "\n  query CodeHubAccounts {\n    hubAgentAccounts { id program label kind deviceId isDefault state failure lastWorkedAt lastFailedAt testing addedAt signedInAt bots }\n  }\n": typeof types.CodeHubAccountsDocument,
    "mutation CodeHubAccountRename($id: ID!, $label: String!) { renameHubAgentAccount(id: $id, label: $label) { id } }": typeof types.CodeHubAccountRenameDocument,
    "mutation CodeHubAccountDefault($id: ID!) { setDefaultHubAgentAccount(id: $id) { id } }": typeof types.CodeHubAccountDefaultDocument,
    "mutation CodeHubAccountRemove($id: ID!) { removeHubAgentAccount(id: $id) }": typeof types.CodeHubAccountRemoveDocument,
    "mutation CodeHubAccountTest($id: ID!) { testHubAgentAccount(id: $id) { id } }": typeof types.CodeHubAccountTestDocument,
    "\n  mutation CodeHubAccountCopy($program: AgentThreadLaunchProgram!, $device: ID!, $account: ID, $label: String) {\n    copyAgentSignInToHub(program: $program, device: $device, account: $account, label: $label) { copiedAt }\n  }\n": typeof types.CodeHubAccountCopyDocument,
    "\n  mutation CodeHubAccountKey($program: String!, $key: String!, $account: ID, $label: String) {\n    addHubAgentAccountKey(program: $program, key: $key, account: $account, label: $label) { id }\n  }\n": typeof types.CodeHubAccountKeyDocument,
    "\n  subscription CodeHubAccountSignIn($program: AgentThreadLaunchProgram!, $account: ID, $label: String) {\n    hubAgentSignIn(program: $program, account: $account, label: $label) { session state url code expiresAt }\n  }\n": typeof types.CodeHubAccountSignInDocument,
    "mutation CodeHubAccountSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }": typeof types.CodeHubAccountSignInReplyDocument,
    "query ModelProviders { modelUpstreams { name kind place models connectedAt } }": typeof types.ModelProvidersDocument,
    "query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }": typeof types.ModelProviderCatalogueDocument,
    "mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }": typeof types.ModelProviderConnectDocument,
    "mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }": typeof types.ModelProviderOfferDocument,
    "mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }": typeof types.ModelProviderDisconnectDocument,
    "\n  query LibraryList($after: String) {\n    libraryBooks(after: $after) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n": typeof types.LibraryListDocument,
    "\n  query LibraryLookup($isbn: String!) {\n    libraryLookup(isbn: $isbn) {\n      isbn\n      title\n      author\n      editionYear\n      pages\n      coverJpeg\n    }\n  }\n": typeof types.LibraryLookupDocument,
    "\n  mutation LibrarySave($input: LibraryBookInput!, $proposalId: String, $tracker: LibraryImportInput) {\n    saveLibraryBook(input: $input, proposalId: $proposalId, tracker: $tracker) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n": typeof types.LibrarySaveDocument,
    "\n  mutation LibraryScan($model: String!, $kind: String!, $image: String!) {\n    scanLibrary(model: $model, kind: $kind, image: $image) {\n      batchId\n      proposalId\n      bounds\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n": typeof types.LibraryScanDocument,
    "\n  query LibraryNotes($copyId: String!) {\n    libraryNotes(copyId: $copyId) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n": typeof types.LibraryNotesDocument,
    "\n  mutation LibraryAnnotate($input: LibraryNoteInput!) {\n    addLibraryNote(input: $input) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n": typeof types.LibraryAnnotateDocument,
    "\n  mutation LibraryDiscard($id: ID!) {\n    rejectExtraction(id: $id) {\n      id\n    }\n  }\n": typeof types.LibraryDiscardDocument,
    "\n  query LibraryPlaces {\n    places {\n      id\n      title\n    }\n  }\n": typeof types.LibraryPlacesDocument,
    "\n  mutation LibraryShelf($input: PlaceInput!) {\n    createPlace(input: $input) {\n      id\n      title\n    }\n  }\n": typeof types.LibraryShelfDocument,
    "\n  query LibraryResume {\n    extractionProposals(state: PROPOSED) {\n      id\n      owner\n      form\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n": typeof types.LibraryResumeDocument,
    "\n  query LibraryImportLinks($provider: String!, $account: String!) {\n    libraryImportLinks(provider: $provider, account: $account) {\n      externalId\n      copyId\n    }\n  }\n": typeof types.LibraryImportLinksDocument,
    "\n  query LibraryCoverFiles($owner: String!) {\n    attachments(owner: $owner) {\n      id\n      name\n      mediaType\n      key\n      size\n    }\n  }\n": typeof types.LibraryCoverFilesDocument,
    "\n  query LibraryConnections {\n    libraryConnections {\n      id\n      label\n      provider\n      state\n      checked\n      nextRun\n    }\n  }\n": typeof types.LibraryConnectionsDocument,
    "\n  query LibraryIncoming($account: String!) {\n    libraryIncoming(account: $account) {\n      externalId\n      title\n      author\n      isbn\n      status\n      rating\n      finished\n      released\n    }\n  }\n": typeof types.LibraryIncomingDocument,
    "\n  query LibraryFilms {\n    libraryFilms {\n      id\n      title\n      released\n      format\n      placeId\n      revision\n      watched\n    }\n  }\n": typeof types.LibraryFilmsDocument,
    "\n  query LibraryRegions($copyId: String!) {\n    libraryRegions(copyId: $copyId) {\n      batchId\n      copyId\n      placeId\n      bounds\n      ordinal\n      captured\n    }\n  }\n": typeof types.LibraryRegionsDocument,
    "\n  query LibrarySearch($model: String!, $query: String!) {\n    librarySearch(model: $model, query: $query) {\n      copyId\n      locator\n      excerpt\n      score\n    }\n  }\n": typeof types.LibrarySearchDocument,
    "\n  mutation LibraryFilm($input: LibraryFilmInput!) {\n    saveLibraryFilm(input: $input)\n  }\n": typeof types.LibraryFilmDocument,
    "\n  mutation LibraryConnection($input: LibraryConnectionInput!) {\n    manageLibraryConnection(input: $input) {\n      id\n      code\n    }\n  }\n": typeof types.LibraryConnectionDocument,
    "\n  mutation LibraryRemind($input: ReminderRuleInput!) {\n    createReminderRule(input: $input) {\n      id\n    }\n  }\n": typeof types.LibraryRemindDocument,
    "\n  mutation LibraryCorrect($input: LibraryRegionInput!) {\n    correctLibraryRegion(input: $input)\n  }\n": typeof types.LibraryCorrectDocument,
    "\n  query LinkDevices {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n      sentBytes\n      receivedBytes\n      lastHandshake\n    }\n  }\n": typeof types.LinkDevicesDocument,
    "\n  query LinkDevicesWithPresence {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n    }\n  }\n": typeof types.LinkDevicesWithPresenceDocument,
    "\n  query LinkDevicesBasic {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      streams\n    }\n  }\n": typeof types.LinkDevicesBasicDocument,
    "\n  mutation OpenInternetExit($target: String!, $caller: String!) {\n    openInternetExit(target: $target, caller: $caller)\n  }\n": typeof types.OpenInternetExitDocument,
    "\n  query LinkRelay {\n    linkRelay {\n      relay {\n        name\n        nodes\n        kind\n      }\n      next {\n        name\n        nodes\n        kind\n      }\n      moveStartedAt\n    }\n  }\n": typeof types.LinkRelayDocument,
    "\n  mutation CreateLinkInvite($name: String!) {\n    createLinkInvite(name: $name) {\n      invite\n      expiresAt\n    }\n  }\n": typeof types.CreateLinkInviteDocument,
    "\n  mutation RevokeLinkDevice($key: String!) {\n    revokeLinkDevice(key: $key)\n  }\n": typeof types.RevokeLinkDeviceDocument,
    "\n  mutation CreateComputerInstall($name: String!) {\n    createComputerInstall(name: $name) {\n      invite\n      claim\n      expiresAt\n    }\n  }\n": typeof types.CreateComputerInstallDocument,
    "\n  query DeviceMetrics($id: ID!, $range: MetricRange!) {\n    device(id: $id) {\n      id\n      metricsSource\n      gpus {\n        index\n        name\n        vendor\n        hasVram\n      }\n      batteries {\n        name\n        state\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n      storage {\n        drives {\n          name\n          kind\n          sizeBytes\n          mounted\n          mounts {\n            path\n            usedBytes\n            sizeBytes\n            percent\n          }\n          readBps\n          writeBps\n          busyPercent\n        }\n      }\n      metrics(range: $range) {\n        kind\n        label\n        gpuIndex\n        points {\n          at\n          value\n          min\n          max\n        }\n      }\n    }\n  }\n": typeof types.DeviceMetricsDocument,
    "\n  subscription MetricsAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      at\n      samples {\n        kind\n        label\n        value\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n    }\n  }\n": typeof types.MetricsAddedDocument,
    "\n  query DaemonStatus($id: ID!) {\n    device(id: $id) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n      readings {\n        at\n      }\n    }\n  }\n": typeof types.DaemonStatusDocument,
    "\n  mutation RecoverExpiredDaemon($deviceId: ID!) {\n    recoverExpiredDaemon(deviceId: $deviceId) { code expiresAt }\n  }\n": typeof types.RecoverExpiredDaemonDocument,
    "\n  mutation EnrolDaemon($deviceId: ID!) {\n    enrolDaemon(deviceId: $deviceId) {\n      code\n      expiresAt\n    }\n  }\n": typeof types.EnrolDaemonDocument,
    "\n  mutation RevokeDaemonToken($deviceId: ID!) {\n    revokeDaemonToken(deviceId: $deviceId) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n    }\n  }\n": typeof types.RevokeDaemonTokenDocument,
    "\n  mutation SetDaemonNeed($deviceId: ID!, $need: DaemonNeed) {\n    setDaemonNeed(deviceId: $deviceId, need: $need) {\n      id\n      daemonNeed\n    }\n  }\n": typeof types.SetDaemonNeedDocument,
    "\n  subscription BatteryChargesAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n": typeof types.BatteryChargesAddedDocument,
    "\n  subscription ContainerSamplesAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n": typeof types.ContainerSamplesAddedDocument,
    "\n  query DeviceStorageReport($id: ID!) {\n    device(id: $id) {\n      storage { folderIds savedFolderIds folderPaths report { sampledAt dockerMount folders { id path mount bytes } } }\n    }\n  }\n": typeof types.DeviceStorageReportDocument,
    "\n  query BrowseStorageFolders($id: ID!, $parent: String, $offset: Int!) {\n    device(id: $id) {\n      storageDirectory(parentId: $parent, offset: $offset) {\n        path more children { id path }\n      }\n    }\n  }\n": typeof types.BrowseStorageFoldersDocument,
    "\n  mutation SaveStorageFolders($deviceId: ID!, $folderIds: [String!]) {\n    setStorageFolders(deviceId: $deviceId, folderIds: $folderIds)\n  }\n": typeof types.SaveStorageFoldersDocument,
    "\n  fragment CopyFields on ModelCopy {\n    id\n    place {\n      kind\n      id\n      name\n    }\n    address\n    origin\n    format\n    quantisation\n    repository\n    speed { low high basis }\n    pool { worker localLayers peerLayers remoteBytes measuredTps }\n    sizeBytes\n    fileCount\n    state\n    progress {\n      bytes\n      totalBytes\n      bytesPerSecond\n      secondsLeft\n    }\n    reason\n    load {\n      state\n      idleSeconds\n      pinned\n      readAt\n    }\n    createdAt\n  }\n": typeof types.CopyFieldsFragmentDoc,
    "\n  query HostingModelCopies {\n    modelCopies {\n      ...CopyFields\n    }\n  }\n": typeof types.HostingModelCopiesDocument,
    "\n  query ModelPullChoices {\n    devicePolicies {\n      device {\n        id\n        name\n      }\n      takesModelWork\n      stopReason\n    }\n    libraryModels {\n      variants {\n        address\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n": typeof types.ModelPullChoicesDocument,
    "\n  mutation HostingPullModel($deviceId: ID!, $model: String!) {\n    pullModel(deviceId: $deviceId, model: $model) {\n      ...CopyFields\n    }\n  }\n": typeof types.HostingPullModelDocument,
    "\n  mutation HostingRemoveModelCopy($id: ID!) {\n    removeModelCopy(id: $id) {\n      ...CopyFields\n    }\n  }\n": typeof types.HostingRemoveModelCopyDocument,
    "\n  query HostingModelKeepJob($id: ID!) {\n    job(id: $id) {\n      job { id kind type deviceId state reason endedAt }\n    }\n  }\n": typeof types.HostingModelKeepJobDocument,
    "\n  mutation HostingKeepModelCopy($id: ID!, $keep: ModelKeepInput!) {\n    keepModelCopy(id: $id, keep: $keep)\n  }\n": typeof types.HostingKeepModelCopyDocument,
    "\n  query HostingFoundModels {\n    foundModels {\n      found\n      place {\n        kind\n        id\n        name\n      }\n      tool\n      name\n      format\n      fileCount\n      sizeBytes\n      speed { low high basis }\n      usable\n      readAt\n    }\n  }\n": typeof types.HostingFoundModelsDocument,
    "\n  mutation HostingFindModels($deviceId: ID!) {\n    findModels(deviceId: $deviceId)\n  }\n": typeof types.HostingFindModelsDocument,
    "\n  query HostingModelScanTargets {\n    devicePolicies {\n      device { id name }\n      stopReason\n    }\n  }\n": typeof types.HostingModelScanTargetsDocument,
    "\n  query HostingModelScan($id: ID!) {\n    job(id: $id) { job { id type state endedAt } }\n  }\n": typeof types.HostingModelScanDocument,
    "\n  mutation HostingUseFoundModel($deviceId: ID!, $found: String!) {\n    useFoundModel(deviceId: $deviceId, found: $found) {\n      ...CopyFields\n    }\n  }\n": typeof types.HostingUseFoundModelDocument,
    "\n  mutation HostingValidateModelCopy($id: ID!) {\n    validateModelCopy(id: $id) { id state reason }\n  }\n": typeof types.HostingValidateModelCopyDocument,
    "\n  query HostingModelCombinations {\n    modelCombinations { copyId deviceId runtime version backend state validatedAt }\n  }\n": typeof types.HostingModelCombinationsDocument,
    "\n  query HostingModelHubSearch($text: String!, $scope: ModelHubScope!, $sort: ModelHubSort!, $first: Int!) {\n    modelHubSearch(text: $text, scope: $scope, sort: $sort, first: $first) {\n      repositories {\n        repository\n        organisation\n        approved\n        featured\n        formats\n        downloads\n        likes\n        task\n        baseModel\n        licence\n        createdAt\n      }\n      readAt\n      organisationsLeftOut\n    }\n  }\n": typeof types.HostingModelHubSearchDocument,
    "\n  query HostingModelHubSettings {\n    featuredModelRepositories\n    modelHubCommunitySearch\n    libraryModels {\n      name\n      sourceRepositories\n    }\n  }\n": typeof types.HostingModelHubSettingsDocument,
    "\n  query HostingModelSourcePolicy {\n    approvedModelSources\n    modelPublisherApproval\n  }\n": typeof types.HostingModelSourcePolicyDocument,
    "\n  mutation HostingSetModelHubCommunity($on: Boolean!) {\n    setModelHubCommunitySearch(on: $on)\n  }\n": typeof types.HostingSetModelHubCommunityDocument,
    "\n  mutation HostingAddLibraryModel($repository: String!, $confirmUntrusted: Boolean!, $name: String) {\n    addLibraryModel(repository: $repository, confirmUntrusted: $confirmUntrusted, name: $name) {\n      name\n    }\n  }\n": typeof types.HostingAddLibraryModelDocument,
    "\n  query HostingLibrary {\n    libraryModels {\n      name\n      family\n      parameterCount\n      contextLength\n      capabilities\n      licence\n      publisher\n      aliases\n      variants {\n        address\n        tag\n        format\n        quantisation\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n": typeof types.HostingLibraryDocument,
    "\n  query HostingLibraryModel($name: String!) {\n    libraryModel(name: $name) {\n      name\n      variants {\n        address\n        sourceRepository\n        revision\n        files { path sizeBytes sha256 }\n      }\n    }\n  }\n": typeof types.HostingLibraryModelDocument,
    "\n  query HostingModelFits($model: String!, $filter: ModelFitFilter) {\n    modelFits(model: $model, filter: $filter) {\n      variant\n      address\n      place {\n        kind\n        id\n        name\n      }\n      state\n      placement\n      backend\n      contextTokens\n      largestContext\n      speed { low high basis }\n      sizeBytes\n      neededBytes\n      usableBytes\n      reason\n    }\n  }\n": typeof types.HostingModelFitsDocument,
    "\n  query HostingModelEndpointMachines {\n    devicePolicies { device { id name } }\n  }\n": typeof types.HostingModelEndpointMachinesDocument,
    "\n  query HostingModelEndpoint($device: ID!, $target: String!) {\n    device(id: $device) { id name os }\n    libraryModel(name: $target) { name aliases variants { tag address } }\n    modelAddressModels {\n      id\n      anima {\n        alias\n        variants { tag copies { node { id } load } }\n      }\n    }\n  }\n": typeof types.HostingModelEndpointDocument,
    "\n    query PhoneCodeAttention {\n      agentThreads(state: \"needs_you\", first: 10) {\n        nodes { id }\n      }\n    }\n  ": typeof types.PhoneCodeAttentionDocument,
    "\n  fragment DeliveryFields on Delivery {\n    id\n    channelId\n    kind\n    at\n    ok\n    reason\n    code\n  }\n": typeof types.DeliveryFieldsFragmentDoc,
    "\n  fragment NotificationChannelFields on NotificationChannel {\n    id\n    name\n    kind\n    onByDefault\n    settings {\n      __typename\n      ... on WebhookSettings {\n        origin\n        method\n        headerNames\n      }\n      ... on NtfySettings {\n        server\n        priority\n        tokenStored\n      }\n      ... on EmailSettings {\n        host\n        port\n        security\n        username\n        from\n        to\n        passwordStored\n      }\n      ... on AppriseSettings {\n        server\n        mode\n        tags\n      }\n    }\n    template {\n      title\n      body\n    }\n    lastDelivery {\n      ...DeliveryFields\n    }\n  }\n": typeof types.NotificationChannelFieldsFragmentDoc,
    "\n  fragment NotificationSettingsFields on NotificationSettings {\n    certificateDays\n    template {\n      title\n      body\n    }\n    placeholders\n  }\n": typeof types.NotificationSettingsFieldsFragmentDoc,
    "\n  query NotificationChannels {\n    notificationChannels {\n      ...NotificationChannelFields\n    }\n  }\n": typeof types.NotificationChannelsDocument,
    "\n  query NotificationSettings {\n    notificationSettings {\n      ...NotificationSettingsFields\n    }\n  }\n": typeof types.NotificationSettingsDocument,
    "\n  mutation CreateNotificationChannel($input: NotificationChannelInput!) {\n    createNotificationChannel(input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n": typeof types.CreateNotificationChannelDocument,
    "\n  mutation UpdateNotificationChannel($id: ID!, $input: NotificationChannelInput!) {\n    updateNotificationChannel(id: $id, input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n": typeof types.UpdateNotificationChannelDocument,
    "\n  mutation DeleteNotificationChannel($id: ID!) {\n    deleteNotificationChannel(id: $id)\n  }\n": typeof types.DeleteNotificationChannelDocument,
    "\n  mutation SendTestNotification($id: ID!) {\n    sendTestNotification(id: $id) {\n      ...DeliveryFields\n    }\n  }\n": typeof types.SendTestNotificationDocument,
    "\n  mutation SetNotificationSettings($input: NotificationSettingsInput!) {\n    setNotificationSettings(input: $input) {\n      ...NotificationSettingsFields\n    }\n  }\n": typeof types.SetNotificationSettingsDocument,
    "\n  query DeviceOsUpdateStatus($deviceId: ID!) {\n    deviceOsUpdate(deviceId: $deviceId)\n  }\n": typeof types.DeviceOsUpdateStatusDocument,
    "\n  mutation DeviceOsUpdateRequest($deviceId: ID!, $action: OsUpdateAction!, $confirmed: Boolean!, $reviewRevision: String) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: { action: $action, confirmed: $confirmed, reviewRevision: $reviewRevision })\n  }\n": typeof types.DeviceOsUpdateRequestDocument,
    "\n  mutation DeviceOsUpdateWindow($deviceId: ID!, $input: OsUpdateRequest!) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: $input)\n  }\n": typeof types.DeviceOsUpdateWindowDocument,
    "\n  fragment ActivityPage on CommitConnection {\n    activity { partial days { date count } }\n    edges { node { sha committedAt } }\n    pageInfo { hasNextPage }\n    read { stale at }\n  }\n": typeof types.ActivityPageFragmentDoc,
    "\n  query LegacyActivity($repository: ID!) {\n    commits(repository: $repository, first: 100) {\n      edges { node { sha committedAt } }\n      pageInfo { hasNextPage }\n      read { stale at }\n    }\n  }\n": typeof types.LegacyActivityDocument,
    "\n  query ProjectActivity($a: ID!, $b: ID!, $c: ID!, $d: ID!, $second: Boolean!, $third: Boolean!, $fourth: Boolean!) {\n    a: commits(repository: $a, first: 1) { ...ActivityPage }\n    b: commits(repository: $b, first: 1) @include(if: $second) { ...ActivityPage }\n    c: commits(repository: $c, first: 1) @include(if: $third) { ...ActivityPage }\n    d: commits(repository: $d, first: 1) @include(if: $fourth) { ...ActivityPage }\n  }\n": typeof types.ProjectActivityDocument,
    "\n  fragment ResourceFields on ProjectResource {\n    id\n    kind\n    state\n    foundAt\n    confirmedAt\n    evidence {\n      sign\n      path\n    }\n  }\n": typeof types.ResourceFieldsFragmentDoc,
    "\n  fragment ProjectFields on Project {\n    id\n    slug\n    name\n    subjectKey\n    syncedAt\n    repositories {\n      id\n      fullName\n      url\n      defaultBranch\n      private\n      archived\n      fork\n      description\n      leftOut\n      gone\n      primaryLanguage\n      stars\n      sizeKib\n      lastCommitAt\n      commitCount\n      createdAt\n    }\n    resources {\n      ...ResourceFields\n    }\n  }\n": typeof types.ProjectFieldsFragmentDoc,
    "\n  fragment PreviewSizes on Project {\n    repositories {\n      id\n      preview {\n        mediaType\n        byteSize\n      }\n    }\n  }\n": typeof types.PreviewSizesFragmentDoc,
    "\n  query Projects($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n          ...PreviewSizes\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n": typeof types.ProjectsDocument,
    "\n  query ProjectsPlain($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n": typeof types.ProjectsPlainDocument,
    "\n  query Project($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n": typeof types.ProjectDocument,
    "\n  query ProjectPlain($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n    }\n  }\n": typeof types.ProjectPlainDocument,
    "\n  query ProjectPreview($slug: String!) {\n    project(slug: $slug) {\n      id\n      repositories {\n        id\n        preview {\n          mediaType\n          data\n        }\n      }\n    }\n  }\n": typeof types.ProjectPreviewDocument,
    "\n  mutation LeaveOutRepository($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n": typeof types.LeaveOutRepositoryDocument,
    "\n  mutation LeaveOutRepositoryPlain($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n": typeof types.LeaveOutRepositoryPlainDocument,
    "\n  mutation RestoreRepository($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n": typeof types.RestoreRepositoryDocument,
    "\n  mutation RestoreRepositoryPlain($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n": typeof types.RestoreRepositoryPlainDocument,
    "\n  mutation ConfirmProjectResource($id: ID!) {\n    confirmProjectResource(id: $id) {\n      ...ResourceFields\n    }\n  }\n": typeof types.ConfirmProjectResourceDocument,
    "\n  mutation QueueProjectSourceBuild($input: SourceBuildInput!) {\n    queueSourceBuild(input: $input) { id state attempt reason }\n  }\n": typeof types.QueueProjectSourceBuildDocument,
    "\n  query ProjectSourceBuildRecovery($input: SourceBuildInput!) {\n    me { id }\n    sourceBuildRecovery(input: $input) { id state attempt }\n  }\n": typeof types.ProjectSourceBuildRecoveryDocument,
    "\n  query ProjectSourceBuildStatus($id: ID!) {\n    me { id }\n    sourceBuild(id: $id) { id state attempt reason }\n  }\n": typeof types.ProjectSourceBuildStatusDocument,
    "\n  query ProjectBuildPlacement($project: ID!) {\n    projectBuildPlacement(project: $project) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n": typeof types.ProjectBuildPlacementDocument,
    "\n  mutation SetProjectBuildPin($project: ID!, $device: ID) {\n    setProjectBuildPin(project: $project, device: $device) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n": typeof types.SetProjectBuildPinDocument,
    "\n  mutation QueueProjectDesktopBuild($input: ProjectRecipeBuildInput!) {\n    queueProjectBuild(input: $input) { id state attempt deviceId placement reason createdAt build { recipe commit target version } }\n  }\n": typeof types.QueueProjectDesktopBuildDocument,
    "\n  query ProjectBuildList($project: ID!, $first: Int!, $after: String) {\n    jobs(projectId: $project, first: $first, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      nodes { id projectId repository type state attempt deviceId placement reason createdAt claimedAt endedAt build { recipe commit target version } }\n    }\n  }\n": typeof types.ProjectBuildListDocument,
    "\n  query ProjectBuildLog($id: ID!) {\n    job(id: $id) { job { id projectId type attempt } log }\n  }\n": typeof types.ProjectBuildLogDocument,
    "\n  query ForgeCodeDirectory($repository: ID!, $ref: String, $path: String, $fresh: Boolean) {\n    codeDirectory(repository: $repository, ref: $ref, path: $path, fresh: $fresh) {\n      ref\n      path\n      entries {\n        name\n        path\n        kind\n        size\n      }\n      partial\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeCodeDirectoryDocument,
    "\n  query ForgeCodeFile($repository: ID!, $ref: String, $path: String!) {\n    codeFile(repository: $repository, ref: $ref, path: $path) {\n      path\n      name\n      size\n      content\n      text\n      url\n    }\n  }\n": typeof types.ForgeCodeFileDocument,
    "\n  fragment ForgeReadFields on ForgeRead {\n    at\n    stale\n    problem\n  }\n": typeof types.ForgeReadFieldsFragmentDoc,
    "\n  fragment ForgePageFields on PageInfo {\n    hasNextPage\n    endCursor\n  }\n": typeof types.ForgePageFieldsFragmentDoc,
    "\n  fragment CommitChecksFields on CommitChecks {\n    state\n    passed\n    failed\n    pending\n    failing\n  }\n": typeof types.CommitChecksFieldsFragmentDoc,
    "\n  query ProjectAccess($slug: String!) {\n    project(slug: $slug) {\n      repositories {\n        id\n        access\n      }\n    }\n  }\n": typeof types.ProjectAccessDocument,
    "\n  query SharedProjectGroups {\n    projectGroups { id name projectIds }\n  }\n": typeof types.SharedProjectGroupsDocument,
    "\n  mutation CreateSharedProjectGroup($name: String!, $projects: [ID!]!) {\n    createProjectGroup(name: $name, projects: $projects) { id }\n  }\n": typeof types.CreateSharedProjectGroupDocument,
    "\n  mutation RenameSharedProjectGroup($id: ID!, $name: String!) {\n    renameProjectGroup(id: $id, name: $name) { id }\n  }\n": typeof types.RenameSharedProjectGroupDocument,
    "\n  mutation MoveSharedProjects($projects: [ID!]!, $group: ID) {\n    setProjectsGroup(projects: $projects, group: $group)\n  }\n": typeof types.MoveSharedProjectsDocument,
    "\n  mutation DeleteSharedProjectGroup($id: ID!) {\n    deleteProjectGroup(id: $id)\n  }\n": typeof types.DeleteSharedProjectGroupDocument,
    "\n  mutation ImportDeviceProjectGroup($input: ProjectGroupImportInput!) {\n    importProjectGroup(input: $input)\n  }\n": typeof types.ImportDeviceProjectGroupDocument,
    "\n  fragment CommitFields on Commit {\n    sha\n    parents\n    title\n    authorName\n    authorLogin\n    committedAt\n    url\n  }\n": typeof types.CommitFieldsFragmentDoc,
    "\n  query ForgeDiff($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha diff { files { path status additions deletions patch truncated } truncated read { at stale } } } }\n    }\n  }\n": typeof types.ForgeDiffDocument,
    "\n  query ForgeCommitDetail($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha message checks { ...CommitChecksFields } } }\n    }\n  }\n": typeof types.ForgeCommitDetailDocument,
    "\n  query ForgeCommits($repository: ID!, $ref: String, $after: String, $fresh: Boolean) {\n    commits(repository: $repository, ref: $ref, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...CommitFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeCommitsDocument,
    "\n  query ForgeBranches($repository: ID!, $after: String, $fresh: Boolean) {\n    branches(repository: $repository, first: 100, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          name\n          sha\n          protected\n          default\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeBranchesDocument,
    "\n  query ForgeReleases($repository: ID!, $after: String, $fresh: Boolean) {\n    repositoryReleases(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          id\n          tag\n          name\n          draft\n          prerelease\n          publishedAt\n          createdAt\n          url\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeReleasesDocument,
    "\n  fragment PullRequestFields on PullRequest {\n    repository\n    number\n    title\n    state\n    draft\n    authorLogin\n    headBranch\n    headSha\n    baseBranch\n    fromFork\n    headRepository\n    labels\n    updatedAt\n    url\n    mergeability {\n      state\n      canMerge\n    }\n    checks {\n      ...CommitChecksFields\n    }\n  }\n": typeof types.PullRequestFieldsFragmentDoc,
    "\n  fragment IssueFields on Issue {\n    repository\n    number\n    title\n    open\n    closeReason\n    authorLogin\n    labels\n    assignees\n    comments\n    updatedAt\n    url\n    body\n    bodyCut\n  }\n": typeof types.IssueFieldsFragmentDoc,
    "\n  fragment IssueCommentFields on IssueComment {\n    id\n    authorLogin\n    body\n    bodyCut\n    createdAt\n    url\n  }\n": typeof types.IssueCommentFieldsFragmentDoc,
    "\n  fragment WorkflowRunFields on WorkflowRun {\n    repository\n    id\n    name\n    runNumber\n    event\n    status\n    conclusion\n    branch\n    headSha\n    commitTitle\n    actorLogin\n    fromFork\n    createdAt\n    url\n    rerunnable\n    failedJobsRerunnable\n    cancellable\n  }\n": typeof types.WorkflowRunFieldsFragmentDoc,
    "\n  query ForgePullRequests($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    pullRequests(repository: $repository, state: $state, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...PullRequestFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n      mergeMethods\n    }\n  }\n": typeof types.ForgePullRequestsDocument,
    "\n  query ForgeIssues($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    issues(repository: $repository, state: $state, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeIssuesDocument,
    "\n  query ForgeIssueComments($repository: ID!, $number: Int!, $after: String, $fresh: Boolean) {\n    issueComments(repository: $repository, number: $number, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueCommentFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeIssueCommentsDocument,
    "\n  query ForgeWorkflows($repository: ID!, $fresh: Boolean) {\n    workflows(repository: $repository, fresh: $fresh) {\n      id\n      name\n      path\n      active\n    }\n  }\n": typeof types.ForgeWorkflowsDocument,
    "\n  query ForgeWorkflowRuns($repository: ID!, $after: String, $fresh: Boolean) {\n    workflowRuns(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...WorkflowRunFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": typeof types.ForgeWorkflowRunsDocument,
    "\n  mutation ForgeCreateIssue($input: NewIssueInput!) {\n    createIssue(input: $input) {\n      ...IssueFields\n    }\n  }\n": typeof types.ForgeCreateIssueDocument,
    "\n  mutation ForgeAddIssueComment($repository: ID!, $number: Int!, $body: String!) {\n    addIssueComment(repository: $repository, number: $number, body: $body) {\n      ...IssueCommentFields\n    }\n  }\n": typeof types.ForgeAddIssueCommentDocument,
    "\n  mutation ForgeSetIssueOpen($repository: ID!, $number: Int!, $open: Boolean!, $reason: IssueCloseReason) {\n    setIssueOpen(repository: $repository, number: $number, open: $open, reason: $reason) {\n      ...IssueFields\n    }\n  }\n": typeof types.ForgeSetIssueOpenDocument,
    "\n  mutation ForgeMergePullRequest($input: MergePullRequestInput!) {\n    mergePullRequest(input: $input) {\n      ...PullRequestFields\n    }\n  }\n": typeof types.ForgeMergePullRequestDocument,
    "\n  mutation ForgeMergePullRequests($pullRequests: [PullRequestTargetInput!]!, $method: MergeMethod!) {\n    mergePullRequests(pullRequests: $pullRequests, method: $method) {\n      number\n      outcome\n      message\n    }\n  }\n": typeof types.ForgeMergePullRequestsDocument,
    "\n  mutation ForgeRerunWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n": typeof types.ForgeRerunWorkflowRunDocument,
    "\n  mutation ForgeRerunFailedWorkflowJobs($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunFailedWorkflowJobs(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n": typeof types.ForgeRerunFailedWorkflowJobsDocument,
    "\n  mutation ForgeCancelWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    cancelWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n": typeof types.ForgeCancelWorkflowRunDocument,
    "\n  mutation ForgeDispatchWorkflow($input: DispatchWorkflowInput!) {\n    dispatchWorkflow(input: $input) {\n      workflowId\n      branch\n      acceptedAt\n    }\n  }\n": typeof types.ForgeDispatchWorkflowDocument,
    "\n  query Retention {\n    retention {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n": typeof types.RetentionDocument,
    "\n  mutation SetRetention($subject: RetentionSubject!, $days: Int!) {\n    setRetention(subject: $subject, days: $days) {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n": typeof types.SetRetentionDocument,
    "\n  mutation StartSession($input: StartSessionInput!) {\n    startSession(input: $input) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n      wakeSent\n    }\n  }\n": typeof types.StartSessionDocument,
    "\n  mutation EndSession($id: ID!) {\n    endSession(id: $id) {\n      id\n      deviceId\n      deviceName\n      protocol\n      startedAt\n      endedAt\n      endReason\n    }\n  }\n": typeof types.EndSessionDocument,
    "\n  mutation TestConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n    }\n  }\n": typeof types.TestConnectionDocument,
    "\n  mutation AcceptHostKey($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptHostKey(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      algorithm\n      fingerprintSha256\n      firstSeenAt\n    }\n  }\n": typeof types.AcceptHostKeyDocument,
    "\n  mutation TestRemoteConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n      certificateChanged\n      certificateMatched\n    }\n  }\n": typeof types.TestRemoteConnectionDocument,
    "\n  mutation AcceptServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n": typeof types.AcceptServerCertificateDocument,
    "\n  mutation AcceptVncServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptVncServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n": typeof types.AcceptVncServerCertificateDocument,
    "\n  query DeviceTransfer($id: ID!) {\n    device(id: $id) {\n      transfer {\n        copy\n        paste\n      }\n    }\n  }\n": typeof types.DeviceTransferDocument,
    "\n  mutation SetRdpCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setRdpCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n": typeof types.SetRdpCredentialDocument,
    "\n  mutation SetVncCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setVncCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n": typeof types.SetVncCredentialDocument,
    "\n  query DeviceSessions($deviceId: ID!, $first: Int, $after: String) {\n    sessions(deviceId: $deviceId, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          protocol\n          operatorName\n          startedAt\n          endedAt\n          endReason\n        }\n      }\n    }\n  }\n": typeof types.DeviceSessionsDocument,
    "\n  mutation OpenFiles($sessionId: ID!) {\n    openFiles(sessionId: $sessionId) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n    }\n  }\n": typeof types.OpenFilesDocument,
    "\n  query LiveSessions($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          deviceName\n          protocol\n          operatorName\n          startedAt\n          clientAddr\n        }\n      }\n    }\n  }\n": typeof types.LiveSessionsDocument,
    "\n  subscription LiveSessionChanged {\n    sessionChanged {\n      session {\n        id\n        deviceId\n        deviceName\n        protocol\n        operatorName\n        startedAt\n        clientAddr\n        endedAt\n        endReason\n      }\n    }\n  }\n": typeof types.LiveSessionChangedDocument,
    "\n  query LiveSessionRoutes($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          quality {\n            path\n            network\n            relay\n            deviceRoundTripMs\n          }\n        }\n      }\n    }\n  }\n": typeof types.LiveSessionRoutesDocument,
    "\n  query DeviceQualityPreset($id: ID!) {\n    device(id: $id) {\n      qualityPreset\n    }\n  }\n": typeof types.DeviceQualityPresetDocument,
    "\n  mutation WakeDevice($deviceId: ID!) {\n    wakeDevice(deviceId: $deviceId) {\n      sentAt\n      relayName\n      route\n    }\n  }\n": typeof types.WakeDeviceDocument,
    "\n  query AccountMacTestBuilders {\n    macTestBuilders { enabled excluded }\n    capabilities(buildTarget: \"aarch64-apple-darwin\") {\n      os architecture\n      device { id name status maintenance metricsStale work { onAtMachine onInHub heldOffUntil excluded } }\n    }\n  }\n": typeof types.AccountMacTestBuildersDocument,
    "\n  mutation ChangeMacTestBuilders($enabled: Boolean!, $deviceId: ID) {\n    setMacTestBuilders(enabled: $enabled, deviceId: $deviceId)\n  }\n": typeof types.ChangeMacTestBuildersDocument,
    "\n  query Sources {\n    sources {\n      key\n      name\n      accounts {\n        id\n        sourceKey\n        label\n        instanceKey\n        health\n        pausedBy\n        lastSyncAt\n        lastError\n        syncing\n        runs(first: 20) {\n          id\n          trigger\n          startedAt\n          endedAt\n          outcome\n          inserted\n          changed\n          unchanged\n          removed\n          error\n        }\n      }\n    }\n  }\n": typeof types.SourcesDocument,
    "\n  mutation ConnectGithubApp($input: GithubAppInput!) {\n    connectGithubApp(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": typeof types.ConnectGithubAppDocument,
    "\n  mutation ConnectDawarich($input: DawarichInput!) {\n    connectDawarich(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": typeof types.ConnectDawarichDocument,
    "\n  mutation SyncSourceAccount($id: ID!) {\n    syncSourceAccount(id: $id) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": typeof types.SyncSourceAccountDocument,
    "\n  mutation SetSourceAccountPaused($id: ID!, $paused: Boolean!) {\n    setSourceAccountPaused(id: $id, paused: $paused) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": typeof types.SetSourceAccountPausedDocument,
    "\n  mutation RemoveSourceAccount($id: ID!, $deleteRecords: Boolean!) {\n    removeSourceAccount(id: $id, deleteRecords: $deleteRecords)\n  }\n": typeof types.RemoveSourceAccountDocument,
    "\n  subscription SourceAccountChanged {\n    sourceAccountChanged {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": typeof types.SourceAccountChangedDocument,
    "\n  query GithubBrowserFlow {\n    sources {\n      key\n      connectPageUrl\n    }\n  }\n": typeof types.GithubBrowserFlowDocument,
    "\n  query GithubConnect {\n    githubConnect {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": typeof types.GithubConnectDocument,
    "\n  mutation StartGithubConnect($input: StartGithubConnectInput) {\n    startGithubConnect(input: $input) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": typeof types.StartGithubConnectDocument,
    "\n  mutation OpenGithubConnect($id: ID!) {\n    openGithubConnect(id: $id) {\n      url\n    }\n  }\n": typeof types.OpenGithubConnectDocument,
    "\n  mutation CancelGithubConnect($id: ID!) {\n    cancelGithubConnect(id: $id) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": typeof types.CancelGithubConnectDocument,
    "\n  subscription GithubConnectChanged {\n    githubConnectChanged {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": typeof types.GithubConnectChangedDocument,
    "\n  query CompatibilityVersion {\n    updates {\n      hubVersion\n    }\n  }\n": typeof types.CompatibilityVersionDocument,
    "\n  fragment RolloutFields on Rollout {\n    id\n    version\n    startedAt\n    automatic\n    state\n    firstDeviceId\n    stoppedFor\n    steps {\n      devices\n      startedAt\n      goodAt\n    }\n  }\n": typeof types.RolloutFieldsFragmentDoc,
    "\n  query MachineUpdates {\n    updates {\n      hubVersion\n      releases {\n        version\n        target\n        restoreNeeded\n      }\n      versionsInUse {\n        version\n        machines\n      }\n      rollout {\n        ...RolloutFields\n      }\n      setting {\n        automatically\n        window {\n          days\n          start\n          hours\n          timeZone\n        }\n      }\n      releaseHost {\n        at\n        fault\n        missing {\n          version\n          target\n        }\n      }\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          kind\n          metricsSource\n          metricsStale\n          daemonVersion\n          daemonBuild {\n            versionKnown\n            updater\n          }\n          update {\n            state\n            cause\n            told\n            available\n            tries\n            held\n          }\n        }\n      }\n    }\n  }\n": typeof types.MachineUpdatesDocument,
    "\n  query RolloutPlan($version: String!, $firstDeviceId: ID) {\n    rolloutPlan(version: $version, firstDeviceId: $firstDeviceId) {\n      version\n      refusal\n      steps {\n        machines {\n          deviceId\n          deviceName\n          connected\n          hubComputer\n        }\n      }\n    }\n  }\n": typeof types.RolloutPlanDocument,
    "\n  mutation StartRollout($version: String!, $firstDeviceId: ID) {\n    startRollout(version: $version, firstDeviceId: $firstDeviceId) {\n      ...RolloutFields\n    }\n  }\n": typeof types.StartRolloutDocument,
    "\n  mutation PauseRollout($id: ID!, $paused: Boolean!) {\n    pauseRollout(id: $id, paused: $paused) {\n      ...RolloutFields\n    }\n  }\n": typeof types.PauseRolloutDocument,
    "\n  mutation StopRollout($id: ID!) {\n    stopRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n": typeof types.StopRolloutDocument,
    "\n  mutation RollBackRollout($id: ID!) {\n    rollBackRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n": typeof types.RollBackRolloutDocument,
    "\n  mutation HoldDeviceUpdate($deviceId: ID!, $held: Boolean!) {\n    holdDeviceUpdate(deviceId: $deviceId, held: $held) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n": typeof types.HoldDeviceUpdateDocument,
    "\n  mutation TryDeviceUpdateAgain($deviceId: ID!) {\n    tryDeviceUpdateAgain(deviceId: $deviceId) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n": typeof types.TryDeviceUpdateAgainDocument,
    "\n  mutation SetUpdateSetting($automatically: UpdateAutomatically!, $window: UpdateWindowInput) {\n    setUpdateSetting(automatically: $automatically, window: $window) {\n      automatically\n      window {\n        days\n        start\n        hours\n        timeZone\n      }\n    }\n  }\n": typeof types.SetUpdateSettingDocument,
    "\n  query VoiceSpeechVariants {\n    libraryModels {\n      variants {\n        address\n        sourceRepository\n      }\n    }\n  }\n": typeof types.VoiceSpeechVariantsDocument,
    "\n  fragment VpnNodeFields on VpnNode {\n    name\n    address\n    os\n    role\n    tags\n    routes\n    waitingRoutes\n    online\n    lastSeen\n    keyExpiry\n    keyState\n    path\n    relayRegion\n    inAnima\n    device {\n      id\n      name\n    }\n  }\n": typeof types.VpnNodeFieldsFragmentDoc,
    "\n  fragment VpnPictureFields on VpnPicture {\n    readAt\n    fresh\n    hub {\n      ...VpnNodeFields\n    }\n    sites {\n      site {\n        id\n        name\n        subnet\n      }\n      router {\n        ...VpnNodeFields\n      }\n      state\n      path\n      relayRegion\n      hasPingCheck\n      waitingRouter {\n        ...VpnNodeFields\n      }\n    }\n    nodes {\n      ...VpnNodeFields\n    }\n    broker\n  }\n": typeof types.VpnPictureFieldsFragmentDoc,
    "\n  query Vpn {\n    vpn {\n      ...VpnPictureFields\n    }\n  }\n": typeof types.VpnDocument,
    "\n  query VpnLoginServer {\n    vpnLoginServer\n  }\n": typeof types.VpnLoginServerDocument,
    "\n  subscription VpnChanged {\n    vpnChanged {\n      ...VpnPictureFields\n    }\n  }\n": typeof types.VpnChangedDocument,
    "\n  mutation CreateVpnInvite {\n    createVpnInvite {\n      key\n      expiresAt\n      steps\n    }\n  }\n": typeof types.CreateVpnInviteDocument,
    "\n  mutation CreateRouterKey($siteId: ID!) {\n    createRouterKey(siteId: $siteId) {\n      key\n      expiresAt\n      steps\n    }\n  }\n": typeof types.CreateRouterKeyDocument,
    "\n  mutation RegisterVpnNode($authId: String!) {\n    registerVpnNode(authId: $authId) {\n      name\n      address\n      keyExpiry\n    }\n  }\n": typeof types.RegisterVpnNodeDocument,
    "\n  mutation RenewVpnKey($name: String!) {\n    renewVpnKey(name: $name) {\n      name\n      address\n      keyExpiry\n    }\n  }\n": typeof types.RenewVpnKeyDocument,
    "\n  mutation ApproveSiteRoute($siteId: ID!) {\n    approveSiteRoute(siteId: $siteId)\n  }\n": typeof types.ApproveSiteRouteDocument,
    "\n  fragment WebInterfaceSuggestionFields on WebInterfaceSuggestion {\n    checkId\n    url\n    label\n  }\n": typeof types.WebInterfaceSuggestionFieldsFragmentDoc,
    "\n  fragment WebInterfaceFields on WebInterface {\n    id\n    deviceId\n    label\n    url\n    openIn\n    pinnedFingerprintSha256\n    pinnedAt\n  }\n": typeof types.WebInterfaceFieldsFragmentDoc,
    "\n  mutation CreateWebInterface($deviceId: ID!, $input: WebInterfaceInput!) {\n    createWebInterface(deviceId: $deviceId, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n": typeof types.CreateWebInterfaceDocument,
    "\n  mutation UpdateWebInterface($id: ID!, $input: WebInterfaceInput!) {\n    updateWebInterface(id: $id, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n": typeof types.UpdateWebInterfaceDocument,
    "\n  mutation DeleteWebInterface($id: ID!) {\n    deleteWebInterface(id: $id)\n  }\n": typeof types.DeleteWebInterfaceDocument,
    "\n  mutation AcceptWebInterfaceSuggestion($checkId: ID!) {\n    acceptWebInterfaceSuggestion(checkId: $checkId) {\n      ...WebInterfaceFields\n    }\n  }\n": typeof types.AcceptWebInterfaceSuggestionDocument,
    "\n  mutation DismissWebInterfaceSuggestion($checkId: ID!) {\n    dismissWebInterfaceSuggestion(checkId: $checkId)\n  }\n": typeof types.DismissWebInterfaceSuggestionDocument,
    "\n  mutation AcceptWebCertificate($id: ID!, $fingerprintSha256: String!) {\n    acceptWebCertificate(id: $id, fingerprintSha256: $fingerprintSha256) {\n      id\n      pinnedFingerprintSha256\n      pinnedAt\n    }\n  }\n": typeof types.AcceptWebCertificateDocument,
    "\n  fragment RunningJob on WorkJob {\n    id\n    type\n    kind\n    projectId\n    repository\n    state\n    deviceId\n    createdAt\n    claimedAt\n    placement\n  }\n": typeof types.RunningJobFragmentDoc,
    "\n  query RunningWork($first: Int) {\n    queued: jobs(state: QUEUED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    claimed: jobs(state: CLAIMED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    preparing: jobs(state: PREPARING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    running: jobs(state: RUNNING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    finishing: jobs(state: FINISHING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n  }\n": typeof types.RunningWorkDocument,
};
const documents: Documents = {
    "\n  mutation Login($input: LoginInput!) {\n    login(input: $input) {\n      token\n    }\n  }\n": types.LoginDocument,
    "\n  mutation SignInBrowser($input: LoginInput!) {\n    signInBrowser(input: $input) {\n      expiresAt\n    }\n  }\n": types.SignInBrowserDocument,
    "\n  mutation ClaimDeviceToken($claim: String!) {\n    claimDeviceToken(claim: $claim) {\n      token\n    }\n  }\n": types.ClaimDeviceTokenDocument,
    "\n  mutation IssueCommandLineToken($computer: String!) {\n    issueCommandLineToken(computer: $computer) {\n      token\n    }\n  }\n": types.IssueCommandLineTokenDocument,
    "\n  mutation Logout {\n    logout\n  }\n": types.LogoutDocument,
    "\n  query Me {\n    me {\n      id\n      username\n      totpEnabled\n    }\n  }\n": types.MeDocument,
    "\n  mutation CommandLineSignInDetails($userCode: String!) {\n    commandLineSignIn(userCode: $userCode) { computer address createdAt expiresAt }\n  }\n": types.CommandLineSignInDetailsDocument,
    "\n  mutation ApproveCommandLineSignIn($userCode: String!, $approve: Boolean!) {\n    approveCommandLineSignIn(userCode: $userCode, approve: $approve)\n  }\n": types.ApproveCommandLineSignInDocument,
    "\n  query CommandLineSessions($offset: Int!) {\n    commandLineSessions(offset: $offset) { id computer createdAt lastUsedAt expiresAt linked current }\n  }\n": types.CommandLineSessionsDocument,
    "\n  mutation RevokeCommandLineSession($id: ID!) { revokeCommandLineSession(id: $id) }\n": types.RevokeCommandLineSessionDocument,
    "\n  fragment MobileThreadSummary on AgentThreadSummary {\n    id\n    deviceId\n    onHub\n    program\n    state\n    title\n    activityAt\n    repository\n    question { request text choices }\n  }\n": types.MobileThreadSummaryFragmentDoc,
    "\n  fragment MobileMarkedThread on AgentThreadSummary {\n    ...MobileThreadSummary\n    promptedAt\n    marks { settledAt unsettledAt snoozedAt snoozedUntil wokeAt }\n  }\n": types.MobileMarkedThreadFragmentDoc,
    "\n  query MobileThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileMarkedThread }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.MobileThreadInboxDocument,
    "\n  query MobileLegacyThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileThreadSummary }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.MobileLegacyThreadInboxDocument,
    "\n  query MobileThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n": types.MobileThreadSnapshotDocument,
    "\n  query MobileLegacyThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n": types.MobileLegacyThreadSnapshotDocument,
    "\n  query MobileThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      lastSequence\n    }\n  }\n": types.MobileThreadSummaryRefreshDocument,
    "\n  query MobileLegacyThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      lastSequence\n    }\n  }\n": types.MobileLegacyThreadSummaryRefreshDocument,
    "\n  query MobileThreadHistory($id: ID!, $beforeSequence: String!) {\n    agentThreadHistory(id: $id, beforeSequence: $beforeSequence) { sequence content }\n  }\n": types.MobileThreadHistoryDocument,
    "\n  mutation MobileMarkThread($thread: ID!, $change: AgentThreadMarkInput!) {\n    markAgentThread(thread: $thread, change: $change) { ...MobileMarkedThread }\n  }\n": types.MobileMarkThreadDocument,
    "\n  subscription MobileThreadEntries($id: ID!, $afterSequence: String!) {\n    agentThreadEntries(id: $id, afterSequence: $afterSequence) {\n      sequence\n      content\n    }\n  }\n": types.MobileThreadEntriesDocument,
    "\n  query AgentUsage($filter: AgentUsageFilter, $everything: AgentUsageFilter, $everyone: AgentUsageFilter) {\n    days: agentUsage(filter: $filter, by: [DAY, SOURCE, MODEL]) {\n      firstDay\n      lastDay\n      pricesAsOf\n      rows {\n        ...AgentUsageSums\n        source\n        model\n        day\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    models: agentUsage(filter: $filter, by: [SOURCE, MODEL]) {\n      rows {\n        ...AgentUsageSums\n        source\n        model\n      }\n    }\n    devices: agentUsage(filter: $filter, by: [DEVICE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    repositories: agentUsage(filter: $everything, by: [REPOSITORY]) {\n      rowsLeftOut\n      rows {\n        ...AgentUsageSums\n        repository\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    newest: agentUsage(filter: $everything, by: [REPOSITORY, DAY]) {\n      rows {\n        repository\n        day\n      }\n    }\n    shares: agentUsage(filter: $filter, by: [DEVICE, SOURCE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n        source\n      }\n    }\n    everyone: agentUsage(filter: $everyone, by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    sessions: agentSessions(filter: $filter, first: 50) {\n      sessionsLeftOut\n      sessions {\n        id\n        device {\n          id\n          name\n          os\n          distribution\n        }\n        source\n        model\n        repository\n        startedAt\n        lastUseAt\n        recent\n        prompts\n        toolCalls\n        inputTokens\n        outputTokens\n        cacheReadTokens\n        cacheWriteTokens\n        estimatedCostUsd\n        unpricedTokens\n      }\n    }\n  }\n": types.AgentUsageDocument,
    "\n  fragment AgentUsageSums on AgentUsageRow {\n    sessions\n    prompts\n    toolCalls\n    inputTokens\n    outputTokens\n    cacheReadTokens\n    cacheWriteTokens\n    estimatedCostUsd\n    unpricedTokens\n  }\n": types.AgentUsageSumsFragmentDoc,
    "\n  query ApiKeys {\n    apiKeys {\n      id\n      name\n      scope\n      madeFor\n      prefix\n      expiresAt\n      createdAt\n      lastUsedAt\n    }\n  }\n": types.ApiKeysDocument,
    "\n  mutation CreateApiKey($input: ApiKeyInput!) {\n    createApiKey(input: $input) {\n      key {\n        id\n        name\n        scope\n        madeFor\n        prefix\n        expiresAt\n        createdAt\n        lastUsedAt\n      }\n      secret\n    }\n  }\n": types.CreateApiKeyDocument,
    "\n  mutation RevokeApiKey($id: ID!) {\n    revokeApiKey(id: $id)\n  }\n": types.RevokeApiKeyDocument,
    "\n  query RouteMachines {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          ssh {\n            enabled\n          }\n        }\n      }\n    }\n  }\n": types.RouteMachinesDocument,
    "\n  mutation AddApplicationRoute($input: ApplicationRouteInput!) {\n    addApplicationRoute(input: $input) {\n      route {\n        ...RouteFields\n      }\n      sameSiteAsHub\n    }\n  }\n": types.AddApplicationRouteDocument,
    "\n  fragment RouteFields on ApplicationRoute {\n    id\n    name\n    kind\n    access\n    applicationId\n    deviceId\n    port\n    listenPort\n    protocol\n    redirectTo\n    proof\n    failedReads\n    proofRecordName\n    proofRecordValue\n    machineConsent\n    certificateNotAfter\n    waitsFor\n    checkedAt\n    requests\n    bytesIn\n    bytesOut\n    refused\n    createdAt\n  }\n": types.RouteFieldsFragmentDoc,
    "\n  query ApplicationRoutes {\n    applicationRoutes {\n      ...RouteFields\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n        }\n      }\n    }\n  }\n": types.ApplicationRoutesDocument,
    "\n  mutation CheckApplicationRoute($id: ID!) {\n    checkApplicationRoute(id: $id) {\n      ...RouteFields\n    }\n  }\n": types.CheckApplicationRouteDocument,
    "\n  mutation RemoveApplicationRoute($id: ID!) {\n    removeApplicationRoute(id: $id)\n  }\n": types.RemoveApplicationRouteDocument,
    "\n  fragment DnsAccountFields on DnsAccount {\n    id label fault connectedAt\n    provider { key name }\n  }\n": types.DnsAccountFieldsFragmentDoc,
    "\n  fragment DnsContentFields on DnsRecordContent {\n    kind name value ttl proxied\n  }\n": types.DnsContentFieldsFragmentDoc,
    "\n  fragment DnsChangeFields on DnsChange {\n    id account domain domainName action digest state fault byPerson expiresAt\n    before { ...DnsContentFields }\n    after { ...DnsContentFields }\n  }\n": types.DnsChangeFieldsFragmentDoc,
    "\n  query DnsAccounts {\n    dnsProviders { key name tokenLink }\n    dnsAccounts { ...DnsAccountFields }\n  }\n": types.DnsAccountsDocument,
    "\n  query DnsDomains($account: ID!) {\n    dnsDomains(account: $account) { id name state owner }\n  }\n": types.DnsDomainsDocument,
    "\n  query DnsRecords($account: ID!, $domain: ID!) {\n    dnsRecords(account: $account, domain: $domain) {\n      id madeByAnima\n      content { ...DnsContentFields }\n    }\n  }\n": types.DnsRecordsDocument,
    "\n  query DnsChanges {\n    dnsChanges { ...DnsChangeFields }\n  }\n": types.DnsChangesDocument,
    "\n  query DnsChange($id: ID!) {\n    dnsChange(id: $id) { ...DnsChangeFields }\n  }\n": types.DnsChangeDocument,
    "\n  mutation ConnectDnsAccount($input: ConnectDnsAccountInput!) {\n    connectDnsAccount(input: $input) { ...DnsAccountFields }\n  }\n": types.ConnectDnsAccountDocument,
    "\n  mutation DisconnectDnsAccount($id: ID!) {\n    disconnectDnsAccount(id: $id)\n  }\n": types.DisconnectDnsAccountDocument,
    "\n  mutation PrepareDnsChange($input: DnsChangeInput!) {\n    prepareDnsChange(input: $input) { ...DnsChangeFields }\n  }\n": types.PrepareDnsChangeDocument,
    "\n  mutation ApproveDnsChange($input: ApproveDnsChangeInput!) {\n    approveDnsChange(input: $input) { ...DnsChangeFields }\n  }\n": types.ApproveDnsChangeDocument,
    "fragment HostingRouteCheckReviewFields on HostingRouteCheckRequest {\n  id revision expiresAt state blocker routeId name kind access applicationId deviceId\n  port listenPort protocol rule\n  receipt { routeId checkedAt observation proof failedReads waitsFor }\n}": types.HostingRouteCheckReviewFieldsFragmentDoc,
    "query ReviewHostingRouteCheck($id: ID!) {\n  hostingRouteCheckReview(id: $id) { ...HostingRouteCheckReviewFields }\n}": types.ReviewHostingRouteCheckDocument,
    "query SavedProofForReview($id: ID!) {\n  applicationRoute(id: $id) {\n    id name kind access applicationId deviceId port listenPort protocol proof checkedAt\n  }\n}": types.SavedProofForReviewDocument,
    "mutation ApproveHostingRouteCheck($input: HostingRouteCheckApprovalInput!) {\n  approveHostingRouteCheck(input: $input) { ...HostingRouteCheckReviewFields }\n}": types.ApproveHostingRouteCheckDocument,
    "fragment HostingRouteRemovalRequestFields on HostingRouteRemovalRequest {\n  id revision expiresAt reviewPath state blocker receipt { routeId removedAt }\n}": types.HostingRouteRemovalRequestFieldsFragmentDoc,
    "query ReviewHostingRouteRemoval($id: ID!) {\n  hostingRouteRemovalReview(id: $id) {\n    request { ...HostingRouteRemovalRequestFields }\n    target {\n      routeId name kind access applicationId deviceId port listenPort protocol redirectHost waitsFor localRecords\n    }\n    reviewDigest\n    issue\n  }\n}": types.ReviewHostingRouteRemovalDocument,
    "mutation ApproveExactHostingRouteRemoval($input: HostingRouteRemovalApproval!) {\n  approveHostingRouteRemoval(input: $input) { ...HostingRouteRemovalRequestFields }\n}": types.ApproveExactHostingRouteRemovalDocument,
    "query VerifyRemovedHostingRoute($id: ID!) {\n  applicationRoute(id: $id) { id }\n}": types.VerifyRemovedHostingRouteDocument,
    "fragment HostingRouteRequestReviewFields on HostingRouteRequest {\n  id revision expiresAt state blocker name applicationId deviceId deviceName\n  publishedPort access sameSiteAsHub routeId waitsFor\n}": types.HostingRouteRequestReviewFieldsFragmentDoc,
    "query ReviewPrivateHostingRoute($id: ID!) {\n  hostingRouteReview(id: $id) { ...HostingRouteRequestReviewFields }\n}": types.ReviewPrivateHostingRouteDocument,
    "mutation RegisterPrivateHostingRoute($input: HostingRouteApprovalInput!) {\n  approveHostingRouteRequest(input: $input) { ...HostingRouteRequestReviewFields }\n}": types.RegisterPrivateHostingRouteDocument,
    "\n  query Builders {\n    builders {\n      id\n      name\n      platform {\n        os\n        arch\n      }\n      online\n    }\n  }\n": types.BuildersDocument,
    "\n  mutation EnrolBuilder($name: String!, $platform: BuilderPlatformInput!) {\n    enrolBuilder(name: $name, platform: $platform) {\n      builder {\n        id\n      }\n      token\n    }\n  }\n": types.EnrolBuilderDocument,
    "\n  mutation RevokeBuilder($id: ID!) {\n    revokeBuilder(id: $id)\n  }\n": types.RevokeBuilderDocument,
    "\n  mutation ClaimBuildJob($platform: BuilderPlatformInput!) {\n    claimBuildJob(platform: $platform) {\n      id\n      target\n      version\n      commit\n    }\n  }\n": types.ClaimBuildJobDocument,
    "\n  mutation ReportBuildJob($id: ID!, $state: BuildJobState, $logLines: [String!]!, $failureReason: String) {\n    reportBuildJob(id: $id, state: $state, logLines: $logLines, failureReason: $failureReason) {\n      id\n      state\n    }\n  }\n": types.ReportBuildJobDocument,
    "\n  mutation BuildUploadUrls($id: ID!, $files: [BuildFileInput!]!) {\n    buildUploadUrls(id: $id, files: $files) {\n      name\n      url\n      headers {\n        name\n        value\n      }\n      expiresAt\n    }\n  }\n": types.BuildUploadUrlsDocument,
    "\n  query ReleasePublishing {\n    releasePublishing\n  }\n": types.ReleasePublishingDocument,
    "\n  mutation ReportBuildUploaded($id: ID!, $files: [BuildFileInput!]!, $feed: String!) {\n    reportBuildUploaded(id: $id, files: $files, feed: $feed) {\n      id\n      state\n    }\n  }\n": types.ReportBuildUploadedDocument,
    "\n  query Releases($first: Int) {\n    releases(first: $first) {\n      edges {\n        node {\n          id\n          version\n          commit\n          createdAt\n          createdBy\n          jobs {\n            id\n            releaseId\n            target\n            state\n            failureReason\n            attempts\n            builderName\n            stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n          }\n        }\n      }\n    }\n  }\n": types.ReleasesDocument,
    "\n  query NextReleaseVersion {\n    nextReleaseVersion\n  }\n": types.NextReleaseVersionDocument,
    "\n  mutation CreateRelease($version: String!, $commit: String!, $targets: [BuildTarget!]!) {\n    createRelease(version: $version, commit: $commit, targets: $targets) {\n      id\n    }\n  }\n": types.CreateReleaseDocument,
    "\n  mutation CancelBuildJob($id: ID!) {\n    cancelBuildJob(id: $id) {\n      id\n      state\n    }\n  }\n": types.CancelBuildJobDocument,
    "\n  query BuildJobLog($id: ID!, $after: Int, $first: Int) {\n    buildJobLog(id: $id, after: $after, first: $first) {\n      sequence\n      text\n    }\n  }\n": types.BuildJobLogDocument,
    "\n  subscription BuildJobUpdated($jobId: ID) {\n    buildJobUpdated(jobId: $jobId) {\n      job {\n        id\n        releaseId\n        target\n        state\n        failureReason\n        attempts\n        builderName\n        stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n      }\n      logLines {\n        sequence\n        text\n      }\n    }\n  }\n": types.BuildJobUpdatedDocument,
    "\n  fragment CatalogueRecipe on CatalogueEntry {\n    id\n    name\n    description\n    kind\n    version\n    author\n    tags\n    documentationUrl\n    marks\n    networkPorts {\n      port\n      protocols\n    }\n    class\n    tier\n    origin {\n      publisher\n      read\n    }\n    reviewedBy\n    reviewedOn\n    streams {\n      port\n      protocols\n    }\n    optionalParts {\n      kind\n      path\n      on\n      needsMachineSetting\n    }\n    lastMachineTest\n    pinned\n    install {\n      refusal\n      reason\n      needsOpenToNetwork\n    }\n    environmentVariables\n    composeFile\n    digests\n    needs {\n      memoryMib\n      diskGib\n      gpu\n      gpuMemoryMib\n    }\n    paidHosting {\n      license\n      allowed\n      note\n      read\n    }\n  }\n": types.CatalogueRecipeFragmentDoc,
    "\n  query CatalogueRecipes {\n    catalogueEntries {\n      ...CatalogueRecipe\n    }\n  }\n": types.CatalogueRecipesDocument,
    "\n  query CatalogueEntries {\n    catalogueEntries {\n      ...CatalogueRecipe\n      signIn {\n        kind\n        variable\n        service\n        note\n      }\n    }\n  }\n": types.CatalogueEntriesDocument,
    "\n  query CatalogueHardware {\n    capabilities {\n      device {\n        id\n      }\n      hardware {\n        systemMemoryBytes\n        dedicatedMemoryBytes\n        freeDiskBytes\n        backends {\n          name\n          usable\n        }\n      }\n    }\n  }\n": types.CatalogueHardwareDocument,
    "\n  mutation CatalogueInstallEntry($entryId: String!, $deviceId: ID!, $digest: String) {\n    installCatalogueEntry(entryId: $entryId, deviceId: $deviceId, digest: $digest) {\n      refusal\n      reason\n      apply { id applicationId deviceId state reason health }\n      shownOnce { variable label value }\n    }\n  }\n": types.CatalogueInstallEntryDocument,
    "\n  query CatalogueAddresses($id: ID!) {\n    device(id: $id) { webInterfaces { id label url } }\n  }\n": types.CatalogueAddressesDocument,
    "\n  query CatalogueInstallApply($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n": types.CatalogueInstallApplyDocument,
    "fragment OverrideSlotValue on CatalogueOverrideValue {\n  __typename\n  ... on CatalogueOverridePortValue { service publishedPort containerPort protocol bindScope }\n  ... on CatalogueOverrideBooleanValue { enabled }\n  ... on CatalogueOverrideIntegerValue { number }\n  ... on CatalogueOverrideChoiceValue { choice }\n}": types.OverrideSlotValueFragmentDoc,
    "fragment ExactCatalogueOverridePlan on CatalogueOverridePlan {\n  digest entryId entryName entryVersion recipeRevision deviceId deviceName imageDigests\n  effective { slot label default { ...OverrideSlotValue } effective { ...OverrideSlotValue } }\n}": types.ExactCatalogueOverridePlanFragmentDoc,
    "fragment CatalogueBrowserOverrideRequest on CatalogueOverrideRequest {\n  id revision expiresAt state blocker reviewPath applicationId\n  plan { ...ExactCatalogueOverridePlan }\n  admission { state reason readAt expiresAt }\n  jobId jobState outcome health\n}": types.CatalogueBrowserOverrideRequestFragmentDoc,
    "query CatalogueOverrideDiscovery($id: String!) {\n  catalogueEntry(id: $id) { id overrideSlots { id } }\n}": types.CatalogueOverrideDiscoveryDocument,
    "query CatalogueOverrideRecipe($id: String!) {\n  catalogueEntry(id: $id) {\n    id name version hostingRevision\n    overrideSlots { id label kind minimum maximum choices { id label } default { ...OverrideSlotValue } }\n  }\n}": types.CatalogueOverrideRecipeDocument,
    "query PreviewCatalogueOverride($input: CatalogueOverrideProposalInput!) {\n  catalogueOverridePlan(input: $input) { ...ExactCatalogueOverridePlan }\n}": types.PreviewCatalogueOverrideDocument,
    "mutation PrepareCatalogueOverride($input: CatalogueOverridePreparationInput!) {\n  prepareCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}": types.PrepareCatalogueOverrideDocument,
    "query CatalogueOverrideReview($id: ID!) {\n  catalogueOverrideReview(id: $id) { ...CatalogueBrowserOverrideRequest }\n}": types.CatalogueOverrideReviewDocument,
    "mutation CheckCatalogueOverride($id: ID!, $revision: Int!) {\n  checkCatalogueOverrideAdmission(input: { id: $id, revision: $revision }) { ...CatalogueBrowserOverrideRequest }\n}": types.CheckCatalogueOverrideDocument,
    "mutation ApproveCatalogueOverride($input: CatalogueOverrideApprovalInput!) {\n  approveCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}": types.ApproveCatalogueOverrideDocument,
    "\n  query CataloguePlanRecipe($id: String!) {\n    catalogueEntry(id: $id) {\n      id name hostingRevision digests environmentVariables composeFile\n      install { refusal reason needsOpenToNetwork }\n    }\n  }\n": types.CataloguePlanRecipeDocument,
    "\n  query CataloguePlanMachine($id: ID!) {\n    device(id: $id) { id name os status ssh { enabled credentialStored hostKey { algorithm } } }\n  }\n": types.CataloguePlanMachineDocument,
    "\n  query CataloguePlanWork($id: ID!) {\n    device(id: $id) { id work { onInHub } }\n  }\n": types.CataloguePlanWorkDocument,
    "\n  query CataloguePlanInventory($deviceId: ID!) {\n    containers(deviceId: $deviceId) { name ports }\n  }\n": types.CataloguePlanInventoryDocument,
    "\n  query CataloguePlanTargets { applicationApplyTargets { id } }\n": types.CataloguePlanTargetsDocument,
    "\n  query CataloguePlanForm($id: String!, $deviceId: ID!) {\n    catalogueEntry(id: $id) { installForm(deviceId: $deviceId) { file backend code reason } }\n  }\n": types.CataloguePlanFormDocument,
    "\n  subscription HeartbeatAdded {\n    heartbeatAdded(deviceId: null) {\n      checkId\n      deviceId\n      heartbeat {\n        at\n        status\n        responseTimeMs\n      }\n    }\n  }\n": types.HeartbeatAddedDocument,
    "\n  fragment CheckFields on Check {\n    id\n    parent {\n      id\n    }\n    type\n    name\n    intervalSeconds\n    retries\n    retryIntervalSeconds\n    degradedThresholdMs\n    invert\n    paused\n    status\n    certificateDaysLeft\n    domainDaysLeft\n    lastHeartbeat {\n      at\n      status\n      responseTimeMs\n      message\n    }\n    config {\n      __typename\n      ... on IcmpConfig {\n        timeoutMs\n        ipVersion\n      }\n      ... on TcpConfig {\n        port\n        timeoutMs\n      }\n      ... on TlsConfig {\n        port\n        serverName\n        timeoutMs\n      }\n      ... on HttpConfig {\n        url\n        method\n        headers {\n          name\n          value\n        }\n        body\n        maxRedirects\n        acceptedStatus {\n          from\n          to\n        }\n        keyword\n        jsonQuery\n        jsonExpected\n        authKind\n        verifyTls\n        timeoutMs\n      }\n      ... on DnsConfig {\n        name\n        recordType\n        resolver\n        expected\n      }\n      ... on PushConfig {\n        pushPath\n      }\n      ... on GroupConfig {\n        children {\n          id\n          name\n        }\n      }\n      ... on DomainExpiryConfig {\n        domain\n        warnDays\n        timeoutMs\n      }\n      ...DockerCheckConfig\n      ...SystemdCheckConfig\n      ...SnmpCheckConfig\n      ...TailscalePingCheckConfig\n    }\n  }\n": types.CheckFieldsFragmentDoc,
    "\n  fragment DockerCheckConfig on DockerConfig {\n    __typename\n    container\n    timeoutMs\n  }\n": types.DockerCheckConfigFragmentDoc,
    "\n  fragment SystemdCheckConfig on SystemdConfig {\n    __typename\n    unit\n    timeoutMs\n  }\n": types.SystemdCheckConfigFragmentDoc,
    "\n  fragment SnmpCheckConfig on SnmpConfig {\n    __typename\n    port\n    version\n    oid\n    expected\n    username\n    timeoutMs\n  }\n": types.SnmpCheckConfigFragmentDoc,
    "\n  fragment TailscalePingCheckConfig on TailscalePingConfig {\n    __typename\n    target\n    timeoutMs\n  }\n": types.TailscalePingCheckConfigFragmentDoc,
    "\n  query CheckDefaults {\n    checkDefaults {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n": types.CheckDefaultsDocument,
    "\n  mutation SetCheckDefaults($input: CheckDefaultsInput!) {\n    setCheckDefaults(input: $input) {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n": types.SetCheckDefaultsDocument,
    "\n  query DeviceChecks($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        ...CheckFields\n      }\n    }\n  }\n": types.DeviceChecksDocument,
    "\n  query CheckHeartbeats($id: ID!, $first: Int, $after: String) {\n    check(id: $id) {\n      id\n      heartbeats(first: $first, after: $after) {\n        pageInfo {\n          hasNextPage\n          endCursor\n        }\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n": types.CheckHeartbeatsDocument,
    "\n  mutation CreateCheck($input: CreateCheckInput!) {\n    createCheck(input: $input) {\n      ...CheckFields\n    }\n  }\n": types.CreateCheckDocument,
    "\n  mutation UpdateCheck($id: ID!, $input: UpdateCheckInput!) {\n    updateCheck(id: $id, input: $input) {\n      ...CheckFields\n    }\n  }\n": types.UpdateCheckDocument,
    "\n  mutation DeleteCheck($id: ID!) {\n    deleteCheck(id: $id)\n  }\n": types.DeleteCheckDocument,
    "\n  mutation SetCheckPaused($id: ID!, $paused: Boolean!) {\n    setCheckPaused(id: $id, paused: $paused) {\n      ...CheckFields\n    }\n  }\n": types.SetCheckPausedDocument,
    "\n  query CheckNotifications($id: ID!) {\n    check(id: $id) {\n      notifications {\n        channels {\n          id\n        }\n        resendEveryBeats\n      }\n    }\n  }\n": types.CheckNotificationsDocument,
    "\n  mutation SetCheckNotifications($checkId: ID!, $input: CheckNotificationsInput!) {\n    setCheckNotifications(checkId: $checkId, input: $input) {\n      channels {\n        id\n      }\n      resendEveryBeats\n    }\n  }\n": types.SetCheckNotificationsDocument,
    "\n  fragment CodeFixedBotFields on Bot {\n    id\n    name\n    handle\n    program\n    projectId\n    repositoryId\n    place { deviceId folder }\n    instructions\n    schedule { time days everyHours timeZone }\n    events\n    askers { account login }\n    workers\n    workerCaution\n    state\n    reason\n    reasonUntil\n    nextAt\n    upcoming\n    activeRun\n    activeWorkers\n    skippedWhilePaused\n    terms { confirmedAt revision program place { deviceId folder } }\n    hubLoadWarning\n    revision\n    createdAt\n    changedAt\n  }\n": types.CodeFixedBotFieldsFragmentDoc,
    "\n  fragment CodeBotFields on Bot {\n    ...CodeFixedBotFields\n    localModel\n    pauseCause\n    pauseReason\n    place { anyDevice }\n    terms { place { anyDevice } }\n  }\n": types.CodeBotFieldsFragmentDoc,
    "\n  fragment CodeBotTriggerFields on BotTrigger {\n    id\n    bot\n    kind\n    reference\n    repositoryId\n    author\n    authorLogin\n    at\n    outcome\n    reason\n    thread\n  }\n": types.CodeBotTriggerFieldsFragmentDoc,
    "\n  query CodeBots {\n    bots { ...CodeBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n": types.CodeBotsDocument,
    "\n  query CodeFixedBots {\n    bots { ...CodeFixedBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n": types.CodeFixedBotsDocument,
    "\n  query CodeBotTriggers($bot: ID!) {\n    botTriggers(bot: $bot, first: 100) { nodes { ...CodeBotTriggerFields } }\n  }\n": types.CodeBotTriggersDocument,
    "\n  query CodeHubRunner {\n    hubRunner { state version slots activeRuns programs { program version installed } memoryMib processors seenAt egress }\n  }\n": types.CodeHubRunnerDocument,
    "\n  query CodeHubSignIns {\n    hubAgentSignIns { program deviceId copiedAt }\n  }\n": types.CodeHubSignInsDocument,
    "\n  query CodeSignInSources($program: AgentThreadLaunchProgram) {\n    agentSignInSources(program: $program) { deviceId program state copy reportedAt }\n  }\n": types.CodeSignInSourcesDocument,
    "\n  query CodeBotChoices {\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n": types.CodeBotChoicesDocument,
    "\n  query CodeBotImportPreview($input: BotImportInput!) {\n    botImportPreview(input: $input) {\n      drafts { origin name program instructions schedule { time days everyHours timeZone } events leftOut }\n      skipped { origin reason }\n    }\n  }\n": types.CodeBotImportPreviewDocument,
    "query CodeBotExport($id: ID!) { botExport(id: $id) }": types.CodeBotExportDocument,
    "mutation CodeBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeBotFields } }": types.CodeBotMakeDocument,
    "mutation CodeFixedBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeFixedBotFields } }": types.CodeFixedBotMakeDocument,
    "\n  mutation CodeBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeBotFields } }\n": types.CodeBotChangeDocument,
    "\n  mutation CodeFixedBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeFixedBotFields } }\n": types.CodeFixedBotChangeDocument,
    "\n  mutation CodeBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeBotFields } }\n": types.CodeBotConfirmDocument,
    "\n  mutation CodeFixedBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeFixedBotFields } }\n": types.CodeFixedBotConfirmDocument,
    "mutation CodeBotPause($id: ID!) { pauseBot(id: $id) { ...CodeBotFields } }": types.CodeBotPauseDocument,
    "mutation CodeFixedBotPause($id: ID!) { pauseBot(id: $id) { ...CodeFixedBotFields } }": types.CodeFixedBotPauseDocument,
    "mutation CodeBotResume($id: ID!) { resumeBot(id: $id) { ...CodeBotFields } }": types.CodeBotResumeDocument,
    "mutation CodeFixedBotResume($id: ID!) { resumeBot(id: $id) { ...CodeFixedBotFields } }": types.CodeFixedBotResumeDocument,
    "mutation CodeBotStop($id: ID!) { stopBot(id: $id) { ...CodeBotFields } }": types.CodeBotStopDocument,
    "mutation CodeFixedBotStop($id: ID!) { stopBot(id: $id) { ...CodeFixedBotFields } }": types.CodeFixedBotStopDocument,
    "mutation CodeBotDelete($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }": types.CodeBotDeleteDocument,
    "\n  mutation CodeBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeBotFields } }\n": types.CodeBotAskersDocument,
    "\n  mutation CodeFixedBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeFixedBotFields } }\n": types.CodeFixedBotAskersDocument,
    "\n  mutation CodeHubSignInCopy($program: AgentThreadLaunchProgram!, $device: ID!) { copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }\n": types.CodeHubSignInCopyDocument,
    "mutation CodeHubSignInRemove($program: AgentThreadLaunchProgram!) { removeHubAgentSignIn(program: $program) }": types.CodeHubSignInRemoveDocument,
    "\n  subscription CodeHubSignIn($program: AgentThreadLaunchProgram!) { hubAgentSignIn(program: $program) { session state url code expiresAt } }\n": types.CodeHubSignInDocument,
    "mutation CodeHubSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }": types.CodeHubSignInReplyDocument,
    "\n  query CodeLimits {\n    agentUsage(by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n    }\n  }\n": types.CodeLimitsDocument,
    "\n  query MobileCodeConnection($device: ID!) {\n    agentThreadConnection(device: $device) { lastPollAt fresh files }\n  }\n": types.MobileCodeConnectionDocument,
    "\n  mutation MobileRemotePart($input: AgentThreadPartInput!) {\n    uploadAgentThreadPart(input: $input)\n  }\n": types.MobileRemotePartDocument,
    "\n  fragment MobileLaunchReceipt on AgentThreadLaunchReceipt {\n    launch state cause thread binding firstCommand\n  }\n": types.MobileLaunchReceiptFragmentDoc,
    "\n  fragment MobileCommandReceipt on AgentThreadCommandReceipt {\n    command state cause\n  }\n": types.MobileCommandReceiptFragmentDoc,
    "\n  query MobileRemoteOperator {\n    me { id }\n  }\n": types.MobileRemoteOperatorDocument,
    "\n  query MobileHubWorkspaces {\n    hubRunner { persistentWorkspaces }\n  }\n": types.MobileHubWorkspacesDocument,
    "\n  mutation MobileHubStart($input: AgentSessionStartInput!) {\n    startAgentSession(input: $input) { ...MobileLaunchReceipt }\n  }\n": types.MobileHubStartDocument,
    "\n  query MobileRemoteTargets {\n    agentThreadStartTargets { nativeProfile device project folder program expiresAt }\n  }\n": types.MobileRemoteTargetsDocument,
    "\n  query MobileLegacyTargets {\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n": types.MobileLegacyTargetsDocument,
    "\n  query MobileRemoteModels($device: ID!) {\n    agentThreadLocalModels(device: $device)\n  }\n": types.MobileRemoteModelsDocument,
    "\n  query MobileRemoteLaunch($launch: ID!) {\n    agentThreadLaunch(launch: $launch) { ...MobileLaunchReceipt }\n  }\n": types.MobileRemoteLaunchDocument,
    "\n  query MobileRemoteCommand($command: ID!) {\n    agentThreadCommand(command: $command) { ...MobileCommandReceipt }\n  }\n": types.MobileRemoteCommandDocument,
    "\n  query MobileRemoteControl($thread: ID!) {\n    agentThreadControl(thread: $thread) {\n      thread\n      offer {\n        process revision actions\n        stopTargets { kind process turn }\n        requests {\n          kind id subject details decisions rules { selector label }\n          questions { key text choices { id label } many freeText }\n        }\n      }\n    }\n  }\n": types.MobileRemoteControlDocument,
    "\n  mutation MobileRemoteStart($input: AgentThreadStartInput!) {\n    startAgentThread(input: $input) { ...MobileLaunchReceipt }\n  }\n": types.MobileRemoteStartDocument,
    "\n  mutation MobileRemotePrompt($input: AgentThreadPromptInput!) {\n    sendAgentThreadPrompt(input: $input) { ...MobileCommandReceipt }\n  }\n": types.MobileRemotePromptDocument,
    "\n  mutation MobileRemoteAnswer($input: AgentThreadAnswerInput!) {\n    answerAgentThreadRequest(input: $input) { ...MobileCommandReceipt }\n  }\n": types.MobileRemoteAnswerDocument,
    "\n  mutation MobileRemoteStop($input: AgentThreadStopInput!) {\n    stopAgentThread(input: $input) { ...MobileCommandReceipt }\n  }\n": types.MobileRemoteStopDocument,
    "\n    query PhoneCodeTools($device: ID!) {\n      agentThreadTools(device: $device) { name version source sha256 }\n    }\n  ": types.PhoneCodeToolsDocument,
    "\n    mutation PhoneInstallTool($device: ID!, $sha256: String!) {\n      installAgentThreadTool(device: $device, sha256: $sha256)\n    }\n  ": types.PhoneInstallToolDocument,
    "\n  query ChatCatalog {\n    modelAddressModels { id }\n  }\n": types.ChatCatalogDocument,
    "\n  query CodeNodes {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          os\n          status\n        }\n      }\n    }\n  }\n": types.CodeNodesDocument,
    "\n  query CodeNodeWorkspaces($device: ID!) { managedCodeWorkspaces(device: $device) }\n": types.CodeNodeWorkspacesDocument,
    "\n  mutation CodeNodeEnable($device: ID!, $workspace: ID!, $enabled: Boolean!) {\n    setManagedCodeWorkspaceEnabled(device: $device, input: { workspace: $workspace, enabled: $enabled })\n  }\n": types.CodeNodeEnableDocument,
    "\n  mutation CodeNodeSubmit($device: ID!, $input: ManagedCodeInput!) {\n    queueManagedCodeCommand(device: $device, input: $input)\n  }\n": types.CodeNodeSubmitDocument,
    "\n  query CodeNodeReceipt($request: ID!) { managedCodeCommand(request: $request) }\n": types.CodeNodeReceiptDocument,
    "\n  query CodeNodePreviews($device: ID!, $workspace: ID!) { managedCodePreviews(device: $device, workspace: $workspace) }\n": types.CodeNodePreviewsDocument,
    "\n  mutation CodeNodeOpenPreview($device: ID!, $input: ManagedCodePreviewInput!) { openManagedCodePreview(device: $device, input: $input) }\n": types.CodeNodeOpenPreviewDocument,
    "\n  mutation CodeNodeClosePreview($endpoint: ID!) { closeManagedCodePreview(endpoint: $endpoint) }\n": types.CodeNodeClosePreviewDocument,
    "\n  mutation CodeNodePreviewHandoff($endpoint: ID!) { managedCodePreviewHandoff(endpoint: $endpoint) }\n": types.CodeNodePreviewHandoffDocument,
    "query CodeWorkspaceInventory($device: ID!) { managedNodeWorkspaces(device: $device) }": types.CodeWorkspaceInventoryDocument,
    "query CodeWorkspaceReceipt($request: ID!) { managedWorkspaceRequest(request: $request) }": types.CodeWorkspaceReceiptDocument,
    "mutation CodeWorkspaceSubmit($device: ID!, $input: ManagedWorkspaceInput!) { queueManagedWorkspaceRequest(device: $device, input: $input) }": types.CodeWorkspaceSubmitDocument,
    "\n  query CodeWorkspaceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName private archived leftOut gone access } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.CodeWorkspaceRepositoriesDocument,
    "\n  subscription CodeNodeProviderLogin($device: ID!, $workspace: ID!, $generation: String!, $provider: String) {\n    managedCodeProviderLogin(device: $device, input: { workspace: $workspace, generation: $generation, provider: $provider })\n  }\n": types.CodeNodeProviderLoginDocument,
    "mutation CodeNodeProviderReply($session: ID!, $code: String!) { replyManagedCodeProviderLogin(session: $session, code: $code) }": types.CodeNodeProviderReplyDocument,
    "\n  query CodeMobileInventory {\n    capabilities {\n      device { id }\n      mobileTools {\n        receivedAt\n        apple {\n          simulatorRuntimes { state entries { identifier version available } }\n          deviceTypes { state entries { identifier } }\n        }\n        android {\n          sdkPackages { state entries { path revision } }\n          emulator { state version }\n        }\n      }\n    }\n  }\n": types.CodeMobileInventoryDocument,
    "\n  query CodeInboxNodes($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name os distribution status macAddress metricsSource } }\n    }\n  }\n": types.CodeInboxNodesDocument,
    "\n  fragment CodeSessionFields on AgentSessionReference {\n    id\n    deviceId\n    program\n    sessionId\n    localModel\n    repository\n    title\n    startedAt\n    activityAt\n    importedAt\n    listed\n  }\n": types.CodeSessionFieldsFragmentDoc,
    "\n  query CodeSessionReferences($imported: Boolean, $first: Int!, $after: String) {\n    agentSessionReferences(imported: $imported, first: $first, after: $after) {\n      nodes { ...CodeSessionFields }\n      pageInfo { hasNextPage endCursor }\n    }\n    devices(first: 200) { edges { node { id name } } }\n  }\n": types.CodeSessionReferencesDocument,
    "\n  query CodeSessionContent($id: ID!, $after: String) {\n    agentSessionContent(id: $id, after: $after) {\n      reference { ...CodeSessionFields }\n      state\n      entries { sequence content }\n      more\n    }\n  }\n": types.CodeSessionContentDocument,
    "\n  query CodeSessionStartChoices {\n    agentThreadStartTargets { device project folder program expiresAt }\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n  }\n": types.CodeSessionStartChoicesDocument,
    "mutation CodeSessionImport($reference: ID!) { importAgentSession(reference: $reference) { ...CodeSessionFields } }": types.CodeSessionImportDocument,
    "mutation CodeSessionForget($reference: ID!) { removeAgentSessionImport(reference: $reference) }": types.CodeSessionForgetDocument,
    "\n  mutation CodeSessionStart($input: AgentSessionStartInput!) { startAgentSession(input: $input) { launch state cause thread } }\n": types.CodeSessionStartDocument,
    "\n  fragment AgentTermsFields on AgentTerms { program vendor verdict checkedOn url revision confirmedAt }\n": types.AgentTermsFieldsFragmentDoc,
    "\n  query AgentTermsOn($device: ID) { agentTerms(device: $device) { ...AgentTermsFields } }\n": types.AgentTermsOnDocument,
    "\n  query AgentTermsOnDevice($device: ID!) {\n    agentTerms(device: $device) { ...AgentTermsFields }\n    device(id: $device) { name }\n  }\n": types.AgentTermsOnDeviceDocument,
    "\n  mutation AgentTermsAnswer($input: AgentTermsInput!) { answerAgentTerms(input: $input) { ...AgentTermsFields } }\n": types.AgentTermsAnswerDocument,
    "\n  mutation QueueContainerAction($input: ContainerActionInput!) {\n    queueContainerAction(input: $input) { id state reason }\n  }\n": types.QueueContainerActionDocument,
    "\n  query ContainerActionStatus($id: ID!) {\n    containerAction(id: $id) { id state reason }\n  }\n": types.ContainerActionStatusDocument,
    "\n  query Containers($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n    }\n  }\n\n  fragment ContainerInventory on Container {\n    id\n    actionsAvailable\n    managedApplicationId\n    name\n    image\n    state\n    status\n    health\n    ports\n    createdAt\n    composeProject\n    composeService\n    composeWorkingDir\n    composeFiles\n    composeProjectState\n    composeAdopted\n    composeAdoptedWorkingDir\n    composeAdoptedFiles\n  }\n": types.ContainersDocument,
    "\n  query ContainersWithUsage($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n      usage: use {\n        cpuPercent\n        memoryBytes\n        memoryLimitBytes\n        at\n      }\n    }\n  }\n": types.ContainersWithUsageDocument,
    "\n  query ContainerLog($deviceId: ID!, $containerId: String!, $lines: Int) {\n    containerLog(deviceId: $deviceId, containerId: $containerId, lines: $lines) {\n      lines {\n        at\n        text\n      }\n      cut\n    }\n  }\n": types.ContainerLogDocument,
    "\n  query ContainerDetail($deviceId: ID!, $containerId: String!) {\n    containerDetail(deviceId: $deviceId, containerId: $containerId) {\n      id\n      name\n      image\n      imageId\n      command\n      workingDir\n      user\n      restartPolicy\n      state\n      exitCode\n      startedAt\n      finishedAt\n      restartCount\n      healthCheck {\n        test\n        intervalSeconds\n      }\n      health\n      failingStreak\n      lastHealthRun {\n        endedAt\n        exitCode\n      }\n      mounts {\n        type\n        name\n        source\n        destination\n        readOnly\n      }\n      networks {\n        network\n        ipv4\n        ipv6\n        gateway\n        macAddress\n      }\n      labels {\n        name\n        value\n      }\n      environmentNames\n      processes {\n        pid\n        user\n        command\n      }\n    }\n  }\n": types.ContainerDetailDocument,
    "\n  query ContainerStorage($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      images {\n        id\n        repository\n        tag\n        size\n        sharedSize\n        uniqueSize\n        created\n        containerCount\n        containers\n      }\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n      }\n      usage {\n        type\n        totalCount\n        activeCount\n        size\n        reclaimable\n      }\n    }\n  }\n": types.ContainerStorageDocument,
    "\n  query ContainerNetworks($deviceId: ID!) {\n    containerNetworks(deviceId: $deviceId) {\n      id\n      name\n      driver\n      scope\n      internal\n      containers\n    }\n  }\n": types.ContainerNetworksDocument,
    "\n  query ContainerImageUpdates($deviceId: ID!) {\n    containerImageUpdates(deviceId: $deviceId) {\n      containerId\n      container\n      image\n      state\n      reason\n      localDigest\n      registryDigest\n    }\n  }\n": types.ContainerImageUpdatesDocument,
    "\n  mutation StartContainerFollow($deviceId: ID!, $containerId: ID!, $requestId: ID!, $tail: Int!) {\n    startContainerFollow(deviceId: $deviceId, containerId: $containerId, requestId: $requestId, tail: $tail) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n": types.StartContainerFollowDocument,
    "\n  query ContainerFollowStatus($requestId: ID!) {\n    containerFollowStatus(requestId: $requestId) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n": types.ContainerFollowStatusDocument,
    "\n  mutation ContainerFollowPage($followId: ID!, $after: String) {\n    pageContainerFollow(followId: $followId, after: $after) {\n      receipt {\n        followId\n        deviceId\n        containerId\n        state\n        expiresAt\n        reason\n      }\n      entries {\n        sequence\n        text\n        cut\n      }\n      gap {\n        reason\n        earliestSequence\n      }\n      nextCursor\n    }\n  }\n": types.ContainerFollowPageDocument,
    "\n  mutation StopContainerFollow($followId: ID!) {\n    stopContainerFollow(followId: $followId) { followId state reason }\n  }\n": types.StopContainerFollowDocument,
    "\n  query ContainerInventorySummary($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      containerId: id\n      name\n      image\n      observedState: state\n      observedHealth: health\n      ports\n      createdAt\n      managedApplicationId\n    }\n  }\n": types.ContainerInventorySummaryDocument,
    "\n  query DeviceHosts($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          host\n          metricsSource\n        }\n      }\n    }\n  }\n": types.DeviceHostsDocument,
    "\n  query DeviceKinds($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { host kind } }\n    }\n  }\n": types.DeviceKindsDocument,
    "\n  query DeviceNames($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name } }\n    }\n  }\n": types.DeviceNamesDocument,
    "\n  query Devices($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n          expectedOfflineUntil\n        }\n      }\n    }\n  }\n": types.DevicesDocument,
    "\n  query DevicesOnOlderHub($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n        }\n      }\n    }\n  }\n": types.DevicesOnOlderHubDocument,
    "\n  fragment CardDeviceFields on Device {\n    id\n    site { id name }\n    name\n    host\n    ip\n    kind\n    tags\n    maintenance\n    status\n    uptime(window: DAY)\n    os\n    distribution\n    macAddress\n    metricsSource\n    readings {\n      ...CardReadings\n    }\n    batteries {\n      name\n      state\n    }\n    accessWarnings\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    rdp {\n      enabled\n    }\n    vnc {\n      enabled\n      username\n    }\n    ssh {\n      enabled\n      hostKey {\n        fingerprintSha256\n      }\n    }\n    checks {\n      id\n      name\n      status\n      paused\n      heartbeats(first: 50) {\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n": types.CardDeviceFieldsFragmentDoc,
    "\n  query Tags {\n    tags\n  }\n": types.TagsDocument,
    "\n  subscription DeviceStatusChanged {\n    deviceStatusChanged(deviceId: null) {\n      deviceId\n      status\n      at\n    }\n  }\n": types.DeviceStatusChangedDocument,
    "\n  subscription CardReadingsAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      readings {\n        ...CardReadings\n      }\n    }\n  }\n": types.CardReadingsAddedDocument,
    "\n  fragment CardReadings on Readings {\n    at\n    cpuPercent\n    memoryPercent\n    diskPercent\n    diskMount\n    otherDrives\n    vramPercent\n    vramGpu {\n      index\n      name\n      vendor\n      hasVram\n    }\n  }\n": types.CardReadingsFragmentDoc,
    "\n  query Sites {\n    sites {\n      id\n      name\n      subnet\n    }\n  }\n": types.SitesDocument,
    "\n  mutation CreateSite($name: String!, $subnet: Cidr!) {\n    createSite(name: $name, subnet: $subnet) {\n      id\n      name\n      subnet\n    }\n  }\n": types.CreateSiteDocument,
    "\n  mutation DeleteDevice($id: ID!) {\n    deleteDevice(id: $id)\n  }\n": types.DeleteDeviceDocument,
    "\n  query AtlasPlaces {\n    places { id parentId title latitude longitude siteIds }\n  }\n": types.AtlasPlacesDocument,
    "\n  mutation AssignSite($site: ID!, $place: ID) {\n    setSitePlace(site: $site, place: $place) { id }\n  }\n": types.AssignSiteDocument,
    "\n  mutation CreateAtlasPlace($input: PlaceInput!) {\n    createPlace(input: $input) { id parentId title latitude longitude siteIds }\n  }\n": types.CreateAtlasPlaceDocument,
    "\n  query ReadDeviceMap {\n    deviceMap { deviceId automaticLocation groupName pinName pinLatitude pinLongitude category source observedAt latitude longitude accuracy }\n  }\n": types.ReadDeviceMapDocument,
    "\n  mutation EditDeviceGroup($deviceIds: [ID!]!, $name: String) {\n    setDeviceGroup(deviceIds: $deviceIds, name: $name)\n  }\n": types.EditDeviceGroupDocument,
    "\n  mutation EditDevicePlacement($deviceId: ID!, $input: DevicePlacementInput) {\n    setDevicePlacement(deviceId: $deviceId, input: $input)\n  }\n": types.EditDevicePlacementDocument,
    "\n  mutation SetSshCredential($deviceId: ID!, $credential: SshCredentialInput!) {\n    setSshCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n": types.SetSshCredentialDocument,
    "\n  mutation ClearSshCredential($deviceId: ID!) {\n    clearSshCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n": types.ClearSshCredentialDocument,
    "\n  mutation ClearRdpCredential($deviceId: ID!) {\n    clearRdpCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n": types.ClearRdpCredentialDocument,
    "\n  mutation ClearVncCredential($deviceId: ID!) {\n    clearVncCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n": types.ClearVncCredentialDocument,
    "\n  fragment DeviceDetailFields on Device {\n    id\n    name\n    host\n    ip\n    kind\n    os\n    distribution\n    tags\n    maintenance\n    status\n    site {\n      id\n      name\n    }\n    ssh {\n      enabled\n      port\n      username\n      auth\n      credentialStored\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n    }\n    macAddress\n    metricsSource\n    metricsStale\n    daemonVersion\n    daemonNeed\n    sessionLimit\n    accessWarnings\n    rdp {\n      enabled\n      port\n      username\n      domain\n      security\n      ignoreCertificate\n      resizeMethod\n      audioOut\n      microphone\n      sharedDrive\n      credentialStored\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    vnc {\n      enabled\n      port\n      username\n      credentialStored\n      credentialSource\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    transfer {\n      upload\n      download\n      copy\n      paste\n    }\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    webInterfaceSuggestions {\n      ...WebInterfaceSuggestionFields\n    }\n    day: uptime(window: DAY)\n    week: uptime(window: WEEK)\n    month: uptime(window: MONTH)\n  }\n": types.DeviceDetailFieldsFragmentDoc,
    "\n  fragment NewerDeviceFields on Device {\n    expectedOfflineUntil\n    macAddressSource\n    daemonBuild {\n      versionKnown\n      commit\n      architecture\n      updater\n    }\n    update {\n      state\n    }\n  }\n": types.NewerDeviceFieldsFragmentDoc,
    "\n  query Device($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n": types.DeviceDocument,
    "\n  query DeviceOnOlderHub($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n    }\n  }\n": types.DeviceOnOlderHubDocument,
    "\n  mutation CreateDevice($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n": types.CreateDeviceDocument,
    "\n  mutation CreateDeviceOnOlderHub($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n": types.CreateDeviceOnOlderHubDocument,
    "\n  mutation UpdateDevice($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n": types.UpdateDeviceDocument,
    "\n  mutation UpdateDeviceOnOlderHub($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n": types.UpdateDeviceOnOlderHubDocument,
    "\n  query KeepAwakeSetting($id: ID!) {\n    device(id: $id) {\n      keepAwake {\n        effective\n        state\n      }\n    }\n  }\n": types.KeepAwakeSettingDocument,
    "\n  mutation SetDeviceKeepAwake($deviceId: ID!, $mode: KeepAwakeMode) {\n    setDeviceKeepAwake(deviceId: $deviceId, mode: $mode) {\n      effective\n      state\n    }\n  }\n": types.SetDeviceKeepAwakeDocument,
    "\n  query DeviceMachineCheck($id: ID!) {\n    device(id: $id) {\n      machineCheck {\n        checkedAt\n        outOfDate\n        checks {\n          id\n          title\n          state\n          help\n        }\n      }\n    }\n  }\n": types.DeviceMachineCheckDocument,
    "\n  query CloudProviders {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required pasted help link choices { value label } }\n      setups { choice page steps rights command }\n    }\n  }\n": types.CloudProvidersDocument,
    "\n  query CloudProvidersBefore {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required help link choices { value label } }\n    }\n  }\n": types.CloudProvidersBeforeDocument,
    "\n  query CloudAccounts {\n    cloudAccounts { id label state fault currency monthlyLimit mostServers monthlyCost unpricedServers provider { key name sizedByHand } }\n  }\n": types.CloudAccountsDocument,
    "\n  query CloudAccountOptions($account: ID!) {\n    cloudAccountOptions(account: $account) {\n      currency\n      locations { id name }\n      types { id name cores memoryMb diskGb prices { location hourly monthly } }\n      images { id name location }\n      sshKeys { id name }\n    }\n  }\n": types.CloudAccountOptionsDocument,
    "\n  query CloudServers {\n    cloudServers { id name providerId imported location type state fault takesInstall deleteAt idleMinutes endFault device { id } account { id label provider { name } } }\n  }\n": types.CloudServersDocument,
    "\n  query CloudFoundServers($account: ID!) {\n    cloudFoundServers(account: $account) { id name suggestedName location type state device { id name } }\n  }\n": types.CloudFoundServersDocument,
    "\n  mutation ImportCloudServer($input: ImportCloudServerInput!) {\n    importCloudServer(input: $input) { install { line code expiresAt } }\n  }\n": types.ImportCloudServerDocument,
    "\n  mutation ForgetCloudServer($id: ID!) {\n    forgetCloudServer(id: $id)\n  }\n": types.ForgetCloudServerDocument,
    "\n  mutation ConnectCloudAccount($input: ConnectCloudAccountInput!) {\n    connectCloudAccount(input: $input) { id }\n  }\n": types.ConnectCloudAccountDocument,
    "\n  mutation DisconnectCloudAccount($id: ID!) {\n    disconnectCloudAccount(id: $id)\n  }\n": types.DisconnectCloudAccountDocument,
    "\n  mutation SetCloudAccountLimits($id: ID!, $input: CloudAccountLimitsInput!) {\n    setCloudAccountLimits(id: $id, input: $input) { id }\n  }\n": types.SetCloudAccountLimitsDocument,
    "\n  mutation SetCloudServerEnd($id: ID!, $input: CloudServerEndInput!) {\n    setCloudServerEnd(id: $id, input: $input) { id }\n  }\n": types.SetCloudServerEndDocument,
    "\n  mutation CreateCloudServer($input: CreateCloudServerInput!) {\n    createCloudServer(input: $input) { id }\n  }\n": types.CreateCloudServerDocument,
    "\n  query CloudServersPlan($input: CloudServersPlanInput!) {\n    cloudServersPlan(input: $input) { order names monthlyEach monthly refusal account { currency monthlyLimit } }\n  }\n": types.CloudServersPlanDocument,
    "\n  query CloudServersOrder($id: ID!) {\n    cloudServersOrder(id: $id) { id lines { name state fault server { id state fault takesInstall device { id } } } }\n  }\n": types.CloudServersOrderDocument,
    "\n  mutation CreateCloudServers($input: CreateCloudServersInput!) {\n    createCloudServers(input: $input) { id }\n  }\n": types.CreateCloudServersDocument,
    "\n  mutation RetryCloudServers($order: ID!) {\n    retryCloudServers(order: $order) { id }\n  }\n": types.RetryCloudServersDocument,
    "\n  mutation DeleteCloudServer($id: ID!, $confirm: String!) {\n    deleteCloudServer(id: $id, confirm: $confirm)\n  }\n": types.DeleteCloudServerDocument,
    "\n  query DeviceBeats($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        id\n        heartbeats(first: 50) {\n          edges {\n            node {\n              at\n              status\n              responseTimeMs\n            }\n          }\n        }\n      }\n    }\n  }\n": types.DeviceBeatsDocument,
    "\n  query PhoneRequests($after: String) {\n    agentThreads(state: \"needs_you\", after: $after) {\n      nodes { id deviceId program title activityAt state }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.PhoneRequestsDocument,
    "\n  query PhoneProblems($after: String) {\n    devices(filter: { status: [DOWN, DEGRADED] }, after: $after) {\n      edges { node { id name status expectedOfflineUntil checks { id name status paused lastHeartbeat { at } } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.PhoneProblemsDocument,
    "\n  query PhoneThreadComputer($thread: ID!, $device: ID!) {\n    agentThread(id: $thread) { summary { id deviceId onHub } }\n    device(id: $device) {\n      id name kind os distribution\n      ssh { enabled hostKey { fingerprintSha256 } }\n      rdp { enabled }\n      vnc { enabled }\n    }\n  }\n": types.PhoneThreadComputerDocument,
    "\n  query PhoneMachines($after: String) {\n    devices(after: $after) {\n      edges { node { id name work { heldOffUntil } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.PhoneMachinesDocument,
    "\n  query PhoneFailedJobs($after: String) {\n    jobs(state: FAILED, first: 10, after: $after) {\n      nodes { id deviceId type attempt endedAt changedAt }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.PhoneFailedJobsDocument,
    "\n  query PhoneFailedJob($id: ID!) {\n    job(id: $id) {\n      job { id state deviceId attempt type repository reason endedAt changedAt }\n    }\n  }\n": types.PhoneFailedJobDocument,
    "\n  query DevicePolicy($id: ID!) {\n    device(id: $id) {\n      sessionLimit\n    }\n  }\n": types.DevicePolicyDocument,
    "\n  mutation SetDevicePolicy($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      sessionLimit\n    }\n  }\n": types.SetDevicePolicyDocument,
    "\n  mutation SetUpScreenSharing($deviceId: ID!) {\n    setUpScreenSharing(deviceId: $deviceId) {\n      state\n      message\n    }\n  }\n": types.SetUpScreenSharingDocument,
    "\n  query ScreenSharingSetupOf($id: ID!) {\n    device(id: $id) {\n      screenSharingSetup {\n        state\n        message\n      }\n    }\n  }\n": types.ScreenSharingSetupOfDocument,
    "\n  query ExpectedOfflineOf($id: ID!) {\n    device(id: $id) {\n      expectedOfflineUntil\n    }\n  }\n": types.ExpectedOfflineOfDocument,
    "\n  query MachineWork($id: ID!) {\n    device(id: $id) {\n      work {\n        onAtMachine\n        onInHub\n        heldOffUntil\n        excluded\n      }\n    }\n  }\n": types.MachineWorkDocument,
    "\n  mutation SetMachineWork($id: ID!, $on: Boolean!) {\n    setDeviceWork(deviceId: $id, on: $on)\n  }\n": types.SetMachineWorkDocument,
    "\n  mutation SetMachineWorkExcluded($id: ID!, $excluded: Boolean!) {\n    setDeviceWorkExcluded(deviceId: $id, excluded: $excluded)\n  }\n": types.SetMachineWorkExcludedDocument,
    "\n  query Events($filter: EventFilter, $first: Int, $after: String) {\n    events(filter: $filter, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          at\n          severity\n          source\n          deviceId\n          deviceName\n          message\n        }\n      }\n    }\n  }\n": types.EventsDocument,
    "\n  query IntervalCounts($filter: EventFilter) {\n    events(filter: $filter, first: 1) { timeline { start end info warning error } }\n  }\n": types.IntervalCountsDocument,
    "\n  subscription EventAdded($minSeverity: Severity) {\n    eventAdded(minSeverity: $minSeverity) {\n      id\n      at\n      severity\n      source\n      deviceId\n      deviceName\n      message\n    }\n  }\n": types.EventAddedDocument,
    "\n  query Extensions {\n    extensions {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n": types.ExtensionsDocument,
    "\n  mutation SetExtension($key: String!, $on: Boolean!) {\n    setExtension(key: $key, on: $on) {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n": types.SetExtensionDocument,
    "\n  query HardwareProfiles {\n    hardwareProfiles {\n      name\n      vendor\n      pciVendor\n      firmware\n      graphicsPackages\n      reviewed\n      notice\n    }\n  }\n": types.HardwareProfilesDocument,
    "\n  query HubKeptCounts($after: String) {\n    devices(first: 200, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          checks {\n            id\n          }\n        }\n      }\n    }\n  }\n": types.HubKeptCountsDocument,
    "\n  mutation HostingQueueAdoptedApply($input: AdoptedApplyInput!) {\n    queueAdoptedApply(input: $input) { id deviceId project action pull state reason health }\n  }\n": types.HostingQueueAdoptedApplyDocument,
    "\n  query HostingAdoptedApplyStatus($id: ID!) {\n    adoptedApply(id: $id) { id deviceId project action pull state reason health }\n  }\n": types.HostingAdoptedApplyStatusDocument,
    "\n  query HostingMachines($after: String, $diagnose: Boolean! = false) {\n    devices(first: 100, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          status\n          os\n          host\n          metricsSource\n          metricsStale\n          readings {\n            ...CardReadings\n          }\n          ssh {\n            enabled\n            credentialStored @include(if: $diagnose)\n            hostKey @include(if: $diagnose) { __typename }\n          }\n          work @include(if: $diagnose) {\n            onAtMachine\n            onInHub\n            heldOffUntil\n          }\n        }\n      }\n    }\n  }\n": types.HostingMachinesDocument,
    "\n  mutation HostingQueuePrune($input: DockerPruneInput!) {\n    queueDockerPrune(input: $input) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n": types.HostingQueuePruneDocument,
    "\n  query HostingPruneStatus($id: ID!) {\n    dockerPrune(id: $id) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n": types.HostingPruneStatusDocument,
    "\n  mutation HostingQueueApply($input: ApplicationApplyInput!) {\n    queueApplicationApply(input: $input) { id applicationId deviceId state reason health }\n  }\n": types.HostingQueueApplyDocument,
    "\n  query HostingApplyStatus($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n": types.HostingApplyStatusDocument,
    "\n  query HostingApplies($deviceId: ID!) {\n    applicationApplies(deviceId: $deviceId) { id applicationId deviceId state reason health }\n  }\n": types.HostingAppliesDocument,
    "\n  query HostingApplyLog($id: ID!) {\n    applicationApply(id: $id) { id log }\n  }\n": types.HostingApplyLogDocument,
    "\n  query HostingApplyTargets {\n    applicationApplyTargets { id name }\n  }\n": types.HostingApplyTargetsDocument,
    "\n  mutation HostingQueueApplyFromRepository($input: ApplicationSourceInput!) {\n    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state reason health }\n  }\n": types.HostingQueueApplyFromRepositoryDocument,
    "\n  query HostingSourceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName access gone leftOut } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n": types.HostingSourceRepositoriesDocument,
    "\n  query HostingCheckCompose($file: String!) {\n    composeFileCheck(file: $file) {\n      syntaxValid\n      problems { code severity line column serviceNumber key }\n      cut\n    }\n  }\n": types.HostingCheckComposeDocument,
    "\n  query HostingComposeFromRun($command: String!) {\n    composeFromDockerRun(command: $command) { composeFile refusal refusedAt notes notConverted }\n  }\n": types.HostingComposeFromRunDocument,
    "\n  mutation HostingQueueBack($applicationId: ID!) {\n    queueApplicationBack(applicationId: $applicationId) { id applicationId deviceId state reason health dataNotRestored }\n  }\n": types.HostingQueueBackDocument,
    "\n  query HostingBackStatus($id: ID!) {\n    applicationBack(id: $id) { id applicationId deviceId state reason health dataNotRestored }\n  }\n": types.HostingBackStatusDocument,
    "\n  query HostingApplicationConfiguration($applicationId: ID!, $deviceId: ID!) {\n    managedApplicationConfig(applicationId: $applicationId, deviceId: $deviceId) {\n      applicationId deviceId state\n      recorded {\n        version recordedAt\n        services { service restartPolicy { mode failureLimit } }\n      }\n    }\n  }\n": types.HostingApplicationConfigurationDocument,
    "\n  query HostingIngressInspect($connection: ID!, $request: ID) {\n    hostingDomainIngress(connectionId: $connection, requestId: $request) {\n      connectionId\n      zone\n      modes { mode available reason }\n      current { id state mode revision record { kind value } configurationMatches guidanceState }\n      proposal { id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState }\n      dnsProof\n      originReachability\n      certificate\n      serving\n    }\n  }\n": types.HostingIngressInspectDocument,
    "\n  mutation HostingIngressPrepare($input: HostingDomainIngressInput!) {\n    prepareHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n": types.HostingIngressPrepareDocument,
    "\n  mutation HostingIngressSelect($input: HostingDomainIngressSelection!) {\n    selectHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n": types.HostingIngressSelectDocument,
    "\n  query HostingWildcardPreview($connection: ID!, $revision: Int!) {\n    hostingDomainWildcardPreview(connectionId: $connection, expectedIngressRevision: $revision) {\n      connectionId\n      zone\n      ingressRevision\n      digest\n      state\n      action\n      desired { owner kind value ttlSeconds }\n      evidence { ownership wildcard apex explicitRecords delegation originReachability certificateCoverage serving }\n    }\n  }\n": types.HostingWildcardPreviewDocument,
    "\n  query HostingDomainZones {\n    hostingDomainZones { id zone state }\n  }\n": types.HostingDomainZonesDocument,
    "\n  query HostingDomainStatus($id: ID!) {\n    hostingDomainStatus(id: $id) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n": types.HostingDomainStatusDocument,
    "\n  mutation PrepareHostingDomain($input: HostingDomainInput!) {\n    prepareHostingDomainConnection(input: $input) { id reviewPath }\n  }\n": types.PrepareHostingDomainDocument,
    "\n  mutation SelectHostingDomainZone($id: ID!, $zone: String!) {\n    selectHostingDomainZone(id: $id, zone: $zone) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n": types.SelectHostingDomainZoneDocument,
    "\n  query HostingApplicationWork($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first, includeBack: true) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n": types.HostingApplicationWorkDocument,
    "\n  query HostingApplicationWorkLegacy($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n": types.HostingApplicationWorkLegacyDocument,
    "\n  query HostingComputePolicies {\n    devicePolicies {\n      ...HostingComputePolicy\n    }\n  }\n": types.HostingComputePoliciesDocument,
    "\n  mutation HostingSetComputePolicy($deviceId: ID!, $input: DevicePolicyInput!) {\n    setDevicePolicy(deviceId: $deviceId, input: $input) {\n      ...HostingComputePolicy\n    }\n  }\n": types.HostingSetComputePolicyDocument,
    "\n  fragment HostingComputePolicy on DevicePolicy {\n    device { id }\n    memorySharePercent\n    diskSharePercent\n    quietHours { start end timeZone }\n    mainsOnly\n    idleOnly\n    localOnly\n    isDefault\n    takesModelWork\n    stopReason\n  }\n": types.HostingComputePolicyFragmentDoc,
    "\n  query HostingMachineTools {\n    capabilities {\n      device { id }\n      foundAt\n      os\n      tools { name usable version reason }\n    }\n  }\n": types.HostingMachineToolsDocument,
    "\n  query HostingDaemonVersion($id: ID!) {\n    device(id: $id) { id metricsSource metricsStale daemonVersion daemonNeed }\n  }\n": types.HostingDaemonVersionDocument,
    "query HostingApplyRecoveryPage($input: HostingApplyRecoveryInput!) {\n  hostingApplyRecovery(input: $input) {\n    rows { operationId requestId applicationId deviceId queuedAt source state failure observedHealth }\n    nextCursor\n  }\n}": types.HostingApplyRecoveryPageDocument,
    "\n  mutation AndroidApplications($key: String!, $action: String!) {\n    androidApplications(key: $key, action: $action) {\n      active\n      running\n      alpineEnabled\n      installed\n      bundled\n      paused\n    }\n  }\n": types.AndroidApplicationsDocument,
    "\n  mutation AndroidJobs($key: String!, $action: String!, $job: AlpineJobInput) {\n    androidApplications(key: $key, action: $action, job: $job) {\n      jobs { id steps state completed output }\n    }\n  }\n": types.AndroidJobsDocument,
    "\n  mutation HostingQueueRemoval($input: ApplicationRemoveInput!) {\n    queueApplicationRemove(input: $input) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n": types.HostingQueueRemovalDocument,
    "\n  query HostingRemovalStatus($id: ID!) {\n    applicationRemove(id: $id) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n": types.HostingRemovalStatusDocument,
    "\n  query HostingRemovalMembers($deviceId: ID!) {\n    containers(deviceId: $deviceId) { id name image managedApplicationId }\n  }\n": types.HostingRemovalMembersDocument,
    "\n  query HostingRemovalRoutes($applicationId: ID!) {\n    applicationRoutes(applicationId: $applicationId) { id name applicationId deviceId }\n  }\n": types.HostingRemovalRoutesDocument,
    "query HostingReview($id: ID!) {\n  hostingReview(id: $id) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}": types.HostingReviewDocument,
    "mutation ApproveHostingReview($input: HostingApprovalInput!) {\n  approveHostingRequest(input: $input) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}": types.ApproveHostingReviewDocument,
    "query HostingInstallObservation($id: ID!) {\n  applicationApply(id: $id) { id applicationId deviceId state health }\n}": types.HostingInstallObservationDocument,
    "\n  mutation HostingSkipUpdate($target: UpdateSkipTarget!, $skipped: String!) {\n    skipUpdate(target: $target, skipped: $skipped) { subject skipped }\n  }\n": types.HostingSkipUpdateDocument,
    "\n  mutation HostingUnskipUpdate($target: UpdateSkipTarget!) {\n    unskipUpdate(target: $target)\n  }\n": types.HostingUnskipUpdateDocument,
    "\n  query HostingRecordedApplicationSource($applicationId: ID!) {\n    applicationSource(applicationId: $applicationId) {\n      applicationId repository path branch commit follow pending held checkedAt problem\n    }\n  }\n": types.HostingRecordedApplicationSourceDocument,
    "\n  query HostingAppliedRepositorySource($applicationId: ID!, $deviceId: ID!) {\n    applicationAppliedSource(applicationId: $applicationId, deviceId: $deviceId) {\n      commit settledAt\n    }\n  }\n": types.HostingAppliedRepositorySourceDocument,
    "\n  query HostingVolumeDetail($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n        observedConsumers { containerId name }\n      }\n    }\n  }\n": types.HostingVolumeDetailDocument,
    "query DeviceThresholdMachineAlerts($device: ID!) {\n  deviceThresholdAlerts(deviceId: $device) {\n    id revision metric thresholdBasisPoints muteUntil deliveryMuted\n    incident { id openedWindowEnd }\n    evidence { state windowEnd observedAt expectedSlots observedSlots minuteMeansPercent }\n  }\n}": types.DeviceThresholdMachineAlertsDocument,
    "query DeviceThresholdRequestReview($id: ID!) {\n  deviceThresholdReview(requestId: $id) {\n    request { id deviceId ruleId ruleRevision revision operation state expiresAt }\n    metric previousThresholdBasisPoints proposedThresholdBasisPoints\n    previousMuteUntil proposedMuteUntil destinationIds approvalIntent\n  }\n}": types.DeviceThresholdRequestReviewDocument,
    "mutation DeviceThresholdApprovalForReview($id: ID!, $revision: ID!, $intent: String!) {\n  approveDeviceThresholdChange(requestId: $id, expectedRevision: $revision, approvalIntent: $intent) {\n    id deviceId ruleId ruleRevision revision operation state expiresAt\n  }\n}": types.DeviceThresholdApprovalForReviewDocument,
    "\n  query CodeHubAccounts {\n    hubAgentAccounts { id program label kind deviceId isDefault state failure lastWorkedAt lastFailedAt testing addedAt signedInAt bots }\n  }\n": types.CodeHubAccountsDocument,
    "mutation CodeHubAccountRename($id: ID!, $label: String!) { renameHubAgentAccount(id: $id, label: $label) { id } }": types.CodeHubAccountRenameDocument,
    "mutation CodeHubAccountDefault($id: ID!) { setDefaultHubAgentAccount(id: $id) { id } }": types.CodeHubAccountDefaultDocument,
    "mutation CodeHubAccountRemove($id: ID!) { removeHubAgentAccount(id: $id) }": types.CodeHubAccountRemoveDocument,
    "mutation CodeHubAccountTest($id: ID!) { testHubAgentAccount(id: $id) { id } }": types.CodeHubAccountTestDocument,
    "\n  mutation CodeHubAccountCopy($program: AgentThreadLaunchProgram!, $device: ID!, $account: ID, $label: String) {\n    copyAgentSignInToHub(program: $program, device: $device, account: $account, label: $label) { copiedAt }\n  }\n": types.CodeHubAccountCopyDocument,
    "\n  mutation CodeHubAccountKey($program: String!, $key: String!, $account: ID, $label: String) {\n    addHubAgentAccountKey(program: $program, key: $key, account: $account, label: $label) { id }\n  }\n": types.CodeHubAccountKeyDocument,
    "\n  subscription CodeHubAccountSignIn($program: AgentThreadLaunchProgram!, $account: ID, $label: String) {\n    hubAgentSignIn(program: $program, account: $account, label: $label) { session state url code expiresAt }\n  }\n": types.CodeHubAccountSignInDocument,
    "mutation CodeHubAccountSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }": types.CodeHubAccountSignInReplyDocument,
    "query ModelProviders { modelUpstreams { name kind place models connectedAt } }": types.ModelProvidersDocument,
    "query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }": types.ModelProviderCatalogueDocument,
    "mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }": types.ModelProviderConnectDocument,
    "mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }": types.ModelProviderOfferDocument,
    "mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }": types.ModelProviderDisconnectDocument,
    "\n  query LibraryList($after: String) {\n    libraryBooks(after: $after) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n": types.LibraryListDocument,
    "\n  query LibraryLookup($isbn: String!) {\n    libraryLookup(isbn: $isbn) {\n      isbn\n      title\n      author\n      editionYear\n      pages\n      coverJpeg\n    }\n  }\n": types.LibraryLookupDocument,
    "\n  mutation LibrarySave($input: LibraryBookInput!, $proposalId: String, $tracker: LibraryImportInput) {\n    saveLibraryBook(input: $input, proposalId: $proposalId, tracker: $tracker) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n": types.LibrarySaveDocument,
    "\n  mutation LibraryScan($model: String!, $kind: String!, $image: String!) {\n    scanLibrary(model: $model, kind: $kind, image: $image) {\n      batchId\n      proposalId\n      bounds\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n": types.LibraryScanDocument,
    "\n  query LibraryNotes($copyId: String!) {\n    libraryNotes(copyId: $copyId) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n": types.LibraryNotesDocument,
    "\n  mutation LibraryAnnotate($input: LibraryNoteInput!) {\n    addLibraryNote(input: $input) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n": types.LibraryAnnotateDocument,
    "\n  mutation LibraryDiscard($id: ID!) {\n    rejectExtraction(id: $id) {\n      id\n    }\n  }\n": types.LibraryDiscardDocument,
    "\n  query LibraryPlaces {\n    places {\n      id\n      title\n    }\n  }\n": types.LibraryPlacesDocument,
    "\n  mutation LibraryShelf($input: PlaceInput!) {\n    createPlace(input: $input) {\n      id\n      title\n    }\n  }\n": types.LibraryShelfDocument,
    "\n  query LibraryResume {\n    extractionProposals(state: PROPOSED) {\n      id\n      owner\n      form\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n": types.LibraryResumeDocument,
    "\n  query LibraryImportLinks($provider: String!, $account: String!) {\n    libraryImportLinks(provider: $provider, account: $account) {\n      externalId\n      copyId\n    }\n  }\n": types.LibraryImportLinksDocument,
    "\n  query LibraryCoverFiles($owner: String!) {\n    attachments(owner: $owner) {\n      id\n      name\n      mediaType\n      key\n      size\n    }\n  }\n": types.LibraryCoverFilesDocument,
    "\n  query LibraryConnections {\n    libraryConnections {\n      id\n      label\n      provider\n      state\n      checked\n      nextRun\n    }\n  }\n": types.LibraryConnectionsDocument,
    "\n  query LibraryIncoming($account: String!) {\n    libraryIncoming(account: $account) {\n      externalId\n      title\n      author\n      isbn\n      status\n      rating\n      finished\n      released\n    }\n  }\n": types.LibraryIncomingDocument,
    "\n  query LibraryFilms {\n    libraryFilms {\n      id\n      title\n      released\n      format\n      placeId\n      revision\n      watched\n    }\n  }\n": types.LibraryFilmsDocument,
    "\n  query LibraryRegions($copyId: String!) {\n    libraryRegions(copyId: $copyId) {\n      batchId\n      copyId\n      placeId\n      bounds\n      ordinal\n      captured\n    }\n  }\n": types.LibraryRegionsDocument,
    "\n  query LibrarySearch($model: String!, $query: String!) {\n    librarySearch(model: $model, query: $query) {\n      copyId\n      locator\n      excerpt\n      score\n    }\n  }\n": types.LibrarySearchDocument,
    "\n  mutation LibraryFilm($input: LibraryFilmInput!) {\n    saveLibraryFilm(input: $input)\n  }\n": types.LibraryFilmDocument,
    "\n  mutation LibraryConnection($input: LibraryConnectionInput!) {\n    manageLibraryConnection(input: $input) {\n      id\n      code\n    }\n  }\n": types.LibraryConnectionDocument,
    "\n  mutation LibraryRemind($input: ReminderRuleInput!) {\n    createReminderRule(input: $input) {\n      id\n    }\n  }\n": types.LibraryRemindDocument,
    "\n  mutation LibraryCorrect($input: LibraryRegionInput!) {\n    correctLibraryRegion(input: $input)\n  }\n": types.LibraryCorrectDocument,
    "\n  query LinkDevices {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n      sentBytes\n      receivedBytes\n      lastHandshake\n    }\n  }\n": types.LinkDevicesDocument,
    "\n  query LinkDevicesWithPresence {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n    }\n  }\n": types.LinkDevicesWithPresenceDocument,
    "\n  query LinkDevicesBasic {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      streams\n    }\n  }\n": types.LinkDevicesBasicDocument,
    "\n  mutation OpenInternetExit($target: String!, $caller: String!) {\n    openInternetExit(target: $target, caller: $caller)\n  }\n": types.OpenInternetExitDocument,
    "\n  query LinkRelay {\n    linkRelay {\n      relay {\n        name\n        nodes\n        kind\n      }\n      next {\n        name\n        nodes\n        kind\n      }\n      moveStartedAt\n    }\n  }\n": types.LinkRelayDocument,
    "\n  mutation CreateLinkInvite($name: String!) {\n    createLinkInvite(name: $name) {\n      invite\n      expiresAt\n    }\n  }\n": types.CreateLinkInviteDocument,
    "\n  mutation RevokeLinkDevice($key: String!) {\n    revokeLinkDevice(key: $key)\n  }\n": types.RevokeLinkDeviceDocument,
    "\n  mutation CreateComputerInstall($name: String!) {\n    createComputerInstall(name: $name) {\n      invite\n      claim\n      expiresAt\n    }\n  }\n": types.CreateComputerInstallDocument,
    "\n  query DeviceMetrics($id: ID!, $range: MetricRange!) {\n    device(id: $id) {\n      id\n      metricsSource\n      gpus {\n        index\n        name\n        vendor\n        hasVram\n      }\n      batteries {\n        name\n        state\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n      storage {\n        drives {\n          name\n          kind\n          sizeBytes\n          mounted\n          mounts {\n            path\n            usedBytes\n            sizeBytes\n            percent\n          }\n          readBps\n          writeBps\n          busyPercent\n        }\n      }\n      metrics(range: $range) {\n        kind\n        label\n        gpuIndex\n        points {\n          at\n          value\n          min\n          max\n        }\n      }\n    }\n  }\n": types.DeviceMetricsDocument,
    "\n  subscription MetricsAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      at\n      samples {\n        kind\n        label\n        value\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n    }\n  }\n": types.MetricsAddedDocument,
    "\n  query DaemonStatus($id: ID!) {\n    device(id: $id) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n      readings {\n        at\n      }\n    }\n  }\n": types.DaemonStatusDocument,
    "\n  mutation RecoverExpiredDaemon($deviceId: ID!) {\n    recoverExpiredDaemon(deviceId: $deviceId) { code expiresAt }\n  }\n": types.RecoverExpiredDaemonDocument,
    "\n  mutation EnrolDaemon($deviceId: ID!) {\n    enrolDaemon(deviceId: $deviceId) {\n      code\n      expiresAt\n    }\n  }\n": types.EnrolDaemonDocument,
    "\n  mutation RevokeDaemonToken($deviceId: ID!) {\n    revokeDaemonToken(deviceId: $deviceId) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n    }\n  }\n": types.RevokeDaemonTokenDocument,
    "\n  mutation SetDaemonNeed($deviceId: ID!, $need: DaemonNeed) {\n    setDaemonNeed(deviceId: $deviceId, need: $need) {\n      id\n      daemonNeed\n    }\n  }\n": types.SetDaemonNeedDocument,
    "\n  subscription BatteryChargesAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n": types.BatteryChargesAddedDocument,
    "\n  subscription ContainerSamplesAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n": types.ContainerSamplesAddedDocument,
    "\n  query DeviceStorageReport($id: ID!) {\n    device(id: $id) {\n      storage { folderIds savedFolderIds folderPaths report { sampledAt dockerMount folders { id path mount bytes } } }\n    }\n  }\n": types.DeviceStorageReportDocument,
    "\n  query BrowseStorageFolders($id: ID!, $parent: String, $offset: Int!) {\n    device(id: $id) {\n      storageDirectory(parentId: $parent, offset: $offset) {\n        path more children { id path }\n      }\n    }\n  }\n": types.BrowseStorageFoldersDocument,
    "\n  mutation SaveStorageFolders($deviceId: ID!, $folderIds: [String!]) {\n    setStorageFolders(deviceId: $deviceId, folderIds: $folderIds)\n  }\n": types.SaveStorageFoldersDocument,
    "\n  fragment CopyFields on ModelCopy {\n    id\n    place {\n      kind\n      id\n      name\n    }\n    address\n    origin\n    format\n    quantisation\n    repository\n    speed { low high basis }\n    pool { worker localLayers peerLayers remoteBytes measuredTps }\n    sizeBytes\n    fileCount\n    state\n    progress {\n      bytes\n      totalBytes\n      bytesPerSecond\n      secondsLeft\n    }\n    reason\n    load {\n      state\n      idleSeconds\n      pinned\n      readAt\n    }\n    createdAt\n  }\n": types.CopyFieldsFragmentDoc,
    "\n  query HostingModelCopies {\n    modelCopies {\n      ...CopyFields\n    }\n  }\n": types.HostingModelCopiesDocument,
    "\n  query ModelPullChoices {\n    devicePolicies {\n      device {\n        id\n        name\n      }\n      takesModelWork\n      stopReason\n    }\n    libraryModels {\n      variants {\n        address\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n": types.ModelPullChoicesDocument,
    "\n  mutation HostingPullModel($deviceId: ID!, $model: String!) {\n    pullModel(deviceId: $deviceId, model: $model) {\n      ...CopyFields\n    }\n  }\n": types.HostingPullModelDocument,
    "\n  mutation HostingRemoveModelCopy($id: ID!) {\n    removeModelCopy(id: $id) {\n      ...CopyFields\n    }\n  }\n": types.HostingRemoveModelCopyDocument,
    "\n  query HostingModelKeepJob($id: ID!) {\n    job(id: $id) {\n      job { id kind type deviceId state reason endedAt }\n    }\n  }\n": types.HostingModelKeepJobDocument,
    "\n  mutation HostingKeepModelCopy($id: ID!, $keep: ModelKeepInput!) {\n    keepModelCopy(id: $id, keep: $keep)\n  }\n": types.HostingKeepModelCopyDocument,
    "\n  query HostingFoundModels {\n    foundModels {\n      found\n      place {\n        kind\n        id\n        name\n      }\n      tool\n      name\n      format\n      fileCount\n      sizeBytes\n      speed { low high basis }\n      usable\n      readAt\n    }\n  }\n": types.HostingFoundModelsDocument,
    "\n  mutation HostingFindModels($deviceId: ID!) {\n    findModels(deviceId: $deviceId)\n  }\n": types.HostingFindModelsDocument,
    "\n  query HostingModelScanTargets {\n    devicePolicies {\n      device { id name }\n      stopReason\n    }\n  }\n": types.HostingModelScanTargetsDocument,
    "\n  query HostingModelScan($id: ID!) {\n    job(id: $id) { job { id type state endedAt } }\n  }\n": types.HostingModelScanDocument,
    "\n  mutation HostingUseFoundModel($deviceId: ID!, $found: String!) {\n    useFoundModel(deviceId: $deviceId, found: $found) {\n      ...CopyFields\n    }\n  }\n": types.HostingUseFoundModelDocument,
    "\n  mutation HostingValidateModelCopy($id: ID!) {\n    validateModelCopy(id: $id) { id state reason }\n  }\n": types.HostingValidateModelCopyDocument,
    "\n  query HostingModelCombinations {\n    modelCombinations { copyId deviceId runtime version backend state validatedAt }\n  }\n": types.HostingModelCombinationsDocument,
    "\n  query HostingModelHubSearch($text: String!, $scope: ModelHubScope!, $sort: ModelHubSort!, $first: Int!) {\n    modelHubSearch(text: $text, scope: $scope, sort: $sort, first: $first) {\n      repositories {\n        repository\n        organisation\n        approved\n        featured\n        formats\n        downloads\n        likes\n        task\n        baseModel\n        licence\n        createdAt\n      }\n      readAt\n      organisationsLeftOut\n    }\n  }\n": types.HostingModelHubSearchDocument,
    "\n  query HostingModelHubSettings {\n    featuredModelRepositories\n    modelHubCommunitySearch\n    libraryModels {\n      name\n      sourceRepositories\n    }\n  }\n": types.HostingModelHubSettingsDocument,
    "\n  query HostingModelSourcePolicy {\n    approvedModelSources\n    modelPublisherApproval\n  }\n": types.HostingModelSourcePolicyDocument,
    "\n  mutation HostingSetModelHubCommunity($on: Boolean!) {\n    setModelHubCommunitySearch(on: $on)\n  }\n": types.HostingSetModelHubCommunityDocument,
    "\n  mutation HostingAddLibraryModel($repository: String!, $confirmUntrusted: Boolean!, $name: String) {\n    addLibraryModel(repository: $repository, confirmUntrusted: $confirmUntrusted, name: $name) {\n      name\n    }\n  }\n": types.HostingAddLibraryModelDocument,
    "\n  query HostingLibrary {\n    libraryModels {\n      name\n      family\n      parameterCount\n      contextLength\n      capabilities\n      licence\n      publisher\n      aliases\n      variants {\n        address\n        tag\n        format\n        quantisation\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n": types.HostingLibraryDocument,
    "\n  query HostingLibraryModel($name: String!) {\n    libraryModel(name: $name) {\n      name\n      variants {\n        address\n        sourceRepository\n        revision\n        files { path sizeBytes sha256 }\n      }\n    }\n  }\n": types.HostingLibraryModelDocument,
    "\n  query HostingModelFits($model: String!, $filter: ModelFitFilter) {\n    modelFits(model: $model, filter: $filter) {\n      variant\n      address\n      place {\n        kind\n        id\n        name\n      }\n      state\n      placement\n      backend\n      contextTokens\n      largestContext\n      speed { low high basis }\n      sizeBytes\n      neededBytes\n      usableBytes\n      reason\n    }\n  }\n": types.HostingModelFitsDocument,
    "\n  query HostingModelEndpointMachines {\n    devicePolicies { device { id name } }\n  }\n": types.HostingModelEndpointMachinesDocument,
    "\n  query HostingModelEndpoint($device: ID!, $target: String!) {\n    device(id: $device) { id name os }\n    libraryModel(name: $target) { name aliases variants { tag address } }\n    modelAddressModels {\n      id\n      anima {\n        alias\n        variants { tag copies { node { id } load } }\n      }\n    }\n  }\n": types.HostingModelEndpointDocument,
    "\n    query PhoneCodeAttention {\n      agentThreads(state: \"needs_you\", first: 10) {\n        nodes { id }\n      }\n    }\n  ": types.PhoneCodeAttentionDocument,
    "\n  fragment DeliveryFields on Delivery {\n    id\n    channelId\n    kind\n    at\n    ok\n    reason\n    code\n  }\n": types.DeliveryFieldsFragmentDoc,
    "\n  fragment NotificationChannelFields on NotificationChannel {\n    id\n    name\n    kind\n    onByDefault\n    settings {\n      __typename\n      ... on WebhookSettings {\n        origin\n        method\n        headerNames\n      }\n      ... on NtfySettings {\n        server\n        priority\n        tokenStored\n      }\n      ... on EmailSettings {\n        host\n        port\n        security\n        username\n        from\n        to\n        passwordStored\n      }\n      ... on AppriseSettings {\n        server\n        mode\n        tags\n      }\n    }\n    template {\n      title\n      body\n    }\n    lastDelivery {\n      ...DeliveryFields\n    }\n  }\n": types.NotificationChannelFieldsFragmentDoc,
    "\n  fragment NotificationSettingsFields on NotificationSettings {\n    certificateDays\n    template {\n      title\n      body\n    }\n    placeholders\n  }\n": types.NotificationSettingsFieldsFragmentDoc,
    "\n  query NotificationChannels {\n    notificationChannels {\n      ...NotificationChannelFields\n    }\n  }\n": types.NotificationChannelsDocument,
    "\n  query NotificationSettings {\n    notificationSettings {\n      ...NotificationSettingsFields\n    }\n  }\n": types.NotificationSettingsDocument,
    "\n  mutation CreateNotificationChannel($input: NotificationChannelInput!) {\n    createNotificationChannel(input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n": types.CreateNotificationChannelDocument,
    "\n  mutation UpdateNotificationChannel($id: ID!, $input: NotificationChannelInput!) {\n    updateNotificationChannel(id: $id, input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n": types.UpdateNotificationChannelDocument,
    "\n  mutation DeleteNotificationChannel($id: ID!) {\n    deleteNotificationChannel(id: $id)\n  }\n": types.DeleteNotificationChannelDocument,
    "\n  mutation SendTestNotification($id: ID!) {\n    sendTestNotification(id: $id) {\n      ...DeliveryFields\n    }\n  }\n": types.SendTestNotificationDocument,
    "\n  mutation SetNotificationSettings($input: NotificationSettingsInput!) {\n    setNotificationSettings(input: $input) {\n      ...NotificationSettingsFields\n    }\n  }\n": types.SetNotificationSettingsDocument,
    "\n  query DeviceOsUpdateStatus($deviceId: ID!) {\n    deviceOsUpdate(deviceId: $deviceId)\n  }\n": types.DeviceOsUpdateStatusDocument,
    "\n  mutation DeviceOsUpdateRequest($deviceId: ID!, $action: OsUpdateAction!, $confirmed: Boolean!, $reviewRevision: String) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: { action: $action, confirmed: $confirmed, reviewRevision: $reviewRevision })\n  }\n": types.DeviceOsUpdateRequestDocument,
    "\n  mutation DeviceOsUpdateWindow($deviceId: ID!, $input: OsUpdateRequest!) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: $input)\n  }\n": types.DeviceOsUpdateWindowDocument,
    "\n  fragment ActivityPage on CommitConnection {\n    activity { partial days { date count } }\n    edges { node { sha committedAt } }\n    pageInfo { hasNextPage }\n    read { stale at }\n  }\n": types.ActivityPageFragmentDoc,
    "\n  query LegacyActivity($repository: ID!) {\n    commits(repository: $repository, first: 100) {\n      edges { node { sha committedAt } }\n      pageInfo { hasNextPage }\n      read { stale at }\n    }\n  }\n": types.LegacyActivityDocument,
    "\n  query ProjectActivity($a: ID!, $b: ID!, $c: ID!, $d: ID!, $second: Boolean!, $third: Boolean!, $fourth: Boolean!) {\n    a: commits(repository: $a, first: 1) { ...ActivityPage }\n    b: commits(repository: $b, first: 1) @include(if: $second) { ...ActivityPage }\n    c: commits(repository: $c, first: 1) @include(if: $third) { ...ActivityPage }\n    d: commits(repository: $d, first: 1) @include(if: $fourth) { ...ActivityPage }\n  }\n": types.ProjectActivityDocument,
    "\n  fragment ResourceFields on ProjectResource {\n    id\n    kind\n    state\n    foundAt\n    confirmedAt\n    evidence {\n      sign\n      path\n    }\n  }\n": types.ResourceFieldsFragmentDoc,
    "\n  fragment ProjectFields on Project {\n    id\n    slug\n    name\n    subjectKey\n    syncedAt\n    repositories {\n      id\n      fullName\n      url\n      defaultBranch\n      private\n      archived\n      fork\n      description\n      leftOut\n      gone\n      primaryLanguage\n      stars\n      sizeKib\n      lastCommitAt\n      commitCount\n      createdAt\n    }\n    resources {\n      ...ResourceFields\n    }\n  }\n": types.ProjectFieldsFragmentDoc,
    "\n  fragment PreviewSizes on Project {\n    repositories {\n      id\n      preview {\n        mediaType\n        byteSize\n      }\n    }\n  }\n": types.PreviewSizesFragmentDoc,
    "\n  query Projects($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n          ...PreviewSizes\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n": types.ProjectsDocument,
    "\n  query ProjectsPlain($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n": types.ProjectsPlainDocument,
    "\n  query Project($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n": types.ProjectDocument,
    "\n  query ProjectPlain($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n    }\n  }\n": types.ProjectPlainDocument,
    "\n  query ProjectPreview($slug: String!) {\n    project(slug: $slug) {\n      id\n      repositories {\n        id\n        preview {\n          mediaType\n          data\n        }\n      }\n    }\n  }\n": types.ProjectPreviewDocument,
    "\n  mutation LeaveOutRepository($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n": types.LeaveOutRepositoryDocument,
    "\n  mutation LeaveOutRepositoryPlain($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n": types.LeaveOutRepositoryPlainDocument,
    "\n  mutation RestoreRepository($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n": types.RestoreRepositoryDocument,
    "\n  mutation RestoreRepositoryPlain($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n": types.RestoreRepositoryPlainDocument,
    "\n  mutation ConfirmProjectResource($id: ID!) {\n    confirmProjectResource(id: $id) {\n      ...ResourceFields\n    }\n  }\n": types.ConfirmProjectResourceDocument,
    "\n  mutation QueueProjectSourceBuild($input: SourceBuildInput!) {\n    queueSourceBuild(input: $input) { id state attempt reason }\n  }\n": types.QueueProjectSourceBuildDocument,
    "\n  query ProjectSourceBuildRecovery($input: SourceBuildInput!) {\n    me { id }\n    sourceBuildRecovery(input: $input) { id state attempt }\n  }\n": types.ProjectSourceBuildRecoveryDocument,
    "\n  query ProjectSourceBuildStatus($id: ID!) {\n    me { id }\n    sourceBuild(id: $id) { id state attempt reason }\n  }\n": types.ProjectSourceBuildStatusDocument,
    "\n  query ProjectBuildPlacement($project: ID!) {\n    projectBuildPlacement(project: $project) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n": types.ProjectBuildPlacementDocument,
    "\n  mutation SetProjectBuildPin($project: ID!, $device: ID) {\n    setProjectBuildPin(project: $project, device: $device) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n": types.SetProjectBuildPinDocument,
    "\n  mutation QueueProjectDesktopBuild($input: ProjectRecipeBuildInput!) {\n    queueProjectBuild(input: $input) { id state attempt deviceId placement reason createdAt build { recipe commit target version } }\n  }\n": types.QueueProjectDesktopBuildDocument,
    "\n  query ProjectBuildList($project: ID!, $first: Int!, $after: String) {\n    jobs(projectId: $project, first: $first, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      nodes { id projectId repository type state attempt deviceId placement reason createdAt claimedAt endedAt build { recipe commit target version } }\n    }\n  }\n": types.ProjectBuildListDocument,
    "\n  query ProjectBuildLog($id: ID!) {\n    job(id: $id) { job { id projectId type attempt } log }\n  }\n": types.ProjectBuildLogDocument,
    "\n  query ForgeCodeDirectory($repository: ID!, $ref: String, $path: String, $fresh: Boolean) {\n    codeDirectory(repository: $repository, ref: $ref, path: $path, fresh: $fresh) {\n      ref\n      path\n      entries {\n        name\n        path\n        kind\n        size\n      }\n      partial\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeCodeDirectoryDocument,
    "\n  query ForgeCodeFile($repository: ID!, $ref: String, $path: String!) {\n    codeFile(repository: $repository, ref: $ref, path: $path) {\n      path\n      name\n      size\n      content\n      text\n      url\n    }\n  }\n": types.ForgeCodeFileDocument,
    "\n  fragment ForgeReadFields on ForgeRead {\n    at\n    stale\n    problem\n  }\n": types.ForgeReadFieldsFragmentDoc,
    "\n  fragment ForgePageFields on PageInfo {\n    hasNextPage\n    endCursor\n  }\n": types.ForgePageFieldsFragmentDoc,
    "\n  fragment CommitChecksFields on CommitChecks {\n    state\n    passed\n    failed\n    pending\n    failing\n  }\n": types.CommitChecksFieldsFragmentDoc,
    "\n  query ProjectAccess($slug: String!) {\n    project(slug: $slug) {\n      repositories {\n        id\n        access\n      }\n    }\n  }\n": types.ProjectAccessDocument,
    "\n  query SharedProjectGroups {\n    projectGroups { id name projectIds }\n  }\n": types.SharedProjectGroupsDocument,
    "\n  mutation CreateSharedProjectGroup($name: String!, $projects: [ID!]!) {\n    createProjectGroup(name: $name, projects: $projects) { id }\n  }\n": types.CreateSharedProjectGroupDocument,
    "\n  mutation RenameSharedProjectGroup($id: ID!, $name: String!) {\n    renameProjectGroup(id: $id, name: $name) { id }\n  }\n": types.RenameSharedProjectGroupDocument,
    "\n  mutation MoveSharedProjects($projects: [ID!]!, $group: ID) {\n    setProjectsGroup(projects: $projects, group: $group)\n  }\n": types.MoveSharedProjectsDocument,
    "\n  mutation DeleteSharedProjectGroup($id: ID!) {\n    deleteProjectGroup(id: $id)\n  }\n": types.DeleteSharedProjectGroupDocument,
    "\n  mutation ImportDeviceProjectGroup($input: ProjectGroupImportInput!) {\n    importProjectGroup(input: $input)\n  }\n": types.ImportDeviceProjectGroupDocument,
    "\n  fragment CommitFields on Commit {\n    sha\n    parents\n    title\n    authorName\n    authorLogin\n    committedAt\n    url\n  }\n": types.CommitFieldsFragmentDoc,
    "\n  query ForgeDiff($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha diff { files { path status additions deletions patch truncated } truncated read { at stale } } } }\n    }\n  }\n": types.ForgeDiffDocument,
    "\n  query ForgeCommitDetail($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha message checks { ...CommitChecksFields } } }\n    }\n  }\n": types.ForgeCommitDetailDocument,
    "\n  query ForgeCommits($repository: ID!, $ref: String, $after: String, $fresh: Boolean) {\n    commits(repository: $repository, ref: $ref, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...CommitFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeCommitsDocument,
    "\n  query ForgeBranches($repository: ID!, $after: String, $fresh: Boolean) {\n    branches(repository: $repository, first: 100, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          name\n          sha\n          protected\n          default\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeBranchesDocument,
    "\n  query ForgeReleases($repository: ID!, $after: String, $fresh: Boolean) {\n    repositoryReleases(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          id\n          tag\n          name\n          draft\n          prerelease\n          publishedAt\n          createdAt\n          url\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeReleasesDocument,
    "\n  fragment PullRequestFields on PullRequest {\n    repository\n    number\n    title\n    state\n    draft\n    authorLogin\n    headBranch\n    headSha\n    baseBranch\n    fromFork\n    headRepository\n    labels\n    updatedAt\n    url\n    mergeability {\n      state\n      canMerge\n    }\n    checks {\n      ...CommitChecksFields\n    }\n  }\n": types.PullRequestFieldsFragmentDoc,
    "\n  fragment IssueFields on Issue {\n    repository\n    number\n    title\n    open\n    closeReason\n    authorLogin\n    labels\n    assignees\n    comments\n    updatedAt\n    url\n    body\n    bodyCut\n  }\n": types.IssueFieldsFragmentDoc,
    "\n  fragment IssueCommentFields on IssueComment {\n    id\n    authorLogin\n    body\n    bodyCut\n    createdAt\n    url\n  }\n": types.IssueCommentFieldsFragmentDoc,
    "\n  fragment WorkflowRunFields on WorkflowRun {\n    repository\n    id\n    name\n    runNumber\n    event\n    status\n    conclusion\n    branch\n    headSha\n    commitTitle\n    actorLogin\n    fromFork\n    createdAt\n    url\n    rerunnable\n    failedJobsRerunnable\n    cancellable\n  }\n": types.WorkflowRunFieldsFragmentDoc,
    "\n  query ForgePullRequests($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    pullRequests(repository: $repository, state: $state, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...PullRequestFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n      mergeMethods\n    }\n  }\n": types.ForgePullRequestsDocument,
    "\n  query ForgeIssues($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    issues(repository: $repository, state: $state, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeIssuesDocument,
    "\n  query ForgeIssueComments($repository: ID!, $number: Int!, $after: String, $fresh: Boolean) {\n    issueComments(repository: $repository, number: $number, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueCommentFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeIssueCommentsDocument,
    "\n  query ForgeWorkflows($repository: ID!, $fresh: Boolean) {\n    workflows(repository: $repository, fresh: $fresh) {\n      id\n      name\n      path\n      active\n    }\n  }\n": types.ForgeWorkflowsDocument,
    "\n  query ForgeWorkflowRuns($repository: ID!, $after: String, $fresh: Boolean) {\n    workflowRuns(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...WorkflowRunFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n": types.ForgeWorkflowRunsDocument,
    "\n  mutation ForgeCreateIssue($input: NewIssueInput!) {\n    createIssue(input: $input) {\n      ...IssueFields\n    }\n  }\n": types.ForgeCreateIssueDocument,
    "\n  mutation ForgeAddIssueComment($repository: ID!, $number: Int!, $body: String!) {\n    addIssueComment(repository: $repository, number: $number, body: $body) {\n      ...IssueCommentFields\n    }\n  }\n": types.ForgeAddIssueCommentDocument,
    "\n  mutation ForgeSetIssueOpen($repository: ID!, $number: Int!, $open: Boolean!, $reason: IssueCloseReason) {\n    setIssueOpen(repository: $repository, number: $number, open: $open, reason: $reason) {\n      ...IssueFields\n    }\n  }\n": types.ForgeSetIssueOpenDocument,
    "\n  mutation ForgeMergePullRequest($input: MergePullRequestInput!) {\n    mergePullRequest(input: $input) {\n      ...PullRequestFields\n    }\n  }\n": types.ForgeMergePullRequestDocument,
    "\n  mutation ForgeMergePullRequests($pullRequests: [PullRequestTargetInput!]!, $method: MergeMethod!) {\n    mergePullRequests(pullRequests: $pullRequests, method: $method) {\n      number\n      outcome\n      message\n    }\n  }\n": types.ForgeMergePullRequestsDocument,
    "\n  mutation ForgeRerunWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n": types.ForgeRerunWorkflowRunDocument,
    "\n  mutation ForgeRerunFailedWorkflowJobs($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunFailedWorkflowJobs(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n": types.ForgeRerunFailedWorkflowJobsDocument,
    "\n  mutation ForgeCancelWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    cancelWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n": types.ForgeCancelWorkflowRunDocument,
    "\n  mutation ForgeDispatchWorkflow($input: DispatchWorkflowInput!) {\n    dispatchWorkflow(input: $input) {\n      workflowId\n      branch\n      acceptedAt\n    }\n  }\n": types.ForgeDispatchWorkflowDocument,
    "\n  query Retention {\n    retention {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n": types.RetentionDocument,
    "\n  mutation SetRetention($subject: RetentionSubject!, $days: Int!) {\n    setRetention(subject: $subject, days: $days) {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n": types.SetRetentionDocument,
    "\n  mutation StartSession($input: StartSessionInput!) {\n    startSession(input: $input) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n      wakeSent\n    }\n  }\n": types.StartSessionDocument,
    "\n  mutation EndSession($id: ID!) {\n    endSession(id: $id) {\n      id\n      deviceId\n      deviceName\n      protocol\n      startedAt\n      endedAt\n      endReason\n    }\n  }\n": types.EndSessionDocument,
    "\n  mutation TestConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n    }\n  }\n": types.TestConnectionDocument,
    "\n  mutation AcceptHostKey($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptHostKey(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      algorithm\n      fingerprintSha256\n      firstSeenAt\n    }\n  }\n": types.AcceptHostKeyDocument,
    "\n  mutation TestRemoteConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n      certificateChanged\n      certificateMatched\n    }\n  }\n": types.TestRemoteConnectionDocument,
    "\n  mutation AcceptServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n": types.AcceptServerCertificateDocument,
    "\n  mutation AcceptVncServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptVncServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n": types.AcceptVncServerCertificateDocument,
    "\n  query DeviceTransfer($id: ID!) {\n    device(id: $id) {\n      transfer {\n        copy\n        paste\n      }\n    }\n  }\n": types.DeviceTransferDocument,
    "\n  mutation SetRdpCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setRdpCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n": types.SetRdpCredentialDocument,
    "\n  mutation SetVncCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setVncCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n": types.SetVncCredentialDocument,
    "\n  query DeviceSessions($deviceId: ID!, $first: Int, $after: String) {\n    sessions(deviceId: $deviceId, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          protocol\n          operatorName\n          startedAt\n          endedAt\n          endReason\n        }\n      }\n    }\n  }\n": types.DeviceSessionsDocument,
    "\n  mutation OpenFiles($sessionId: ID!) {\n    openFiles(sessionId: $sessionId) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n    }\n  }\n": types.OpenFilesDocument,
    "\n  query LiveSessions($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          deviceName\n          protocol\n          operatorName\n          startedAt\n          clientAddr\n        }\n      }\n    }\n  }\n": types.LiveSessionsDocument,
    "\n  subscription LiveSessionChanged {\n    sessionChanged {\n      session {\n        id\n        deviceId\n        deviceName\n        protocol\n        operatorName\n        startedAt\n        clientAddr\n        endedAt\n        endReason\n      }\n    }\n  }\n": types.LiveSessionChangedDocument,
    "\n  query LiveSessionRoutes($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          quality {\n            path\n            network\n            relay\n            deviceRoundTripMs\n          }\n        }\n      }\n    }\n  }\n": types.LiveSessionRoutesDocument,
    "\n  query DeviceQualityPreset($id: ID!) {\n    device(id: $id) {\n      qualityPreset\n    }\n  }\n": types.DeviceQualityPresetDocument,
    "\n  mutation WakeDevice($deviceId: ID!) {\n    wakeDevice(deviceId: $deviceId) {\n      sentAt\n      relayName\n      route\n    }\n  }\n": types.WakeDeviceDocument,
    "\n  query AccountMacTestBuilders {\n    macTestBuilders { enabled excluded }\n    capabilities(buildTarget: \"aarch64-apple-darwin\") {\n      os architecture\n      device { id name status maintenance metricsStale work { onAtMachine onInHub heldOffUntil excluded } }\n    }\n  }\n": types.AccountMacTestBuildersDocument,
    "\n  mutation ChangeMacTestBuilders($enabled: Boolean!, $deviceId: ID) {\n    setMacTestBuilders(enabled: $enabled, deviceId: $deviceId)\n  }\n": types.ChangeMacTestBuildersDocument,
    "\n  query Sources {\n    sources {\n      key\n      name\n      accounts {\n        id\n        sourceKey\n        label\n        instanceKey\n        health\n        pausedBy\n        lastSyncAt\n        lastError\n        syncing\n        runs(first: 20) {\n          id\n          trigger\n          startedAt\n          endedAt\n          outcome\n          inserted\n          changed\n          unchanged\n          removed\n          error\n        }\n      }\n    }\n  }\n": types.SourcesDocument,
    "\n  mutation ConnectGithubApp($input: GithubAppInput!) {\n    connectGithubApp(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": types.ConnectGithubAppDocument,
    "\n  mutation ConnectDawarich($input: DawarichInput!) {\n    connectDawarich(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": types.ConnectDawarichDocument,
    "\n  mutation SyncSourceAccount($id: ID!) {\n    syncSourceAccount(id: $id) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": types.SyncSourceAccountDocument,
    "\n  mutation SetSourceAccountPaused($id: ID!, $paused: Boolean!) {\n    setSourceAccountPaused(id: $id, paused: $paused) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": types.SetSourceAccountPausedDocument,
    "\n  mutation RemoveSourceAccount($id: ID!, $deleteRecords: Boolean!) {\n    removeSourceAccount(id: $id, deleteRecords: $deleteRecords)\n  }\n": types.RemoveSourceAccountDocument,
    "\n  subscription SourceAccountChanged {\n    sourceAccountChanged {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n": types.SourceAccountChangedDocument,
    "\n  query GithubBrowserFlow {\n    sources {\n      key\n      connectPageUrl\n    }\n  }\n": types.GithubBrowserFlowDocument,
    "\n  query GithubConnect {\n    githubConnect {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": types.GithubConnectDocument,
    "\n  mutation StartGithubConnect($input: StartGithubConnectInput) {\n    startGithubConnect(input: $input) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": types.StartGithubConnectDocument,
    "\n  mutation OpenGithubConnect($id: ID!) {\n    openGithubConnect(id: $id) {\n      url\n    }\n  }\n": types.OpenGithubConnectDocument,
    "\n  mutation CancelGithubConnect($id: ID!) {\n    cancelGithubConnect(id: $id) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": types.CancelGithubConnectDocument,
    "\n  subscription GithubConnectChanged {\n    githubConnectChanged {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n": types.GithubConnectChangedDocument,
    "\n  query CompatibilityVersion {\n    updates {\n      hubVersion\n    }\n  }\n": types.CompatibilityVersionDocument,
    "\n  fragment RolloutFields on Rollout {\n    id\n    version\n    startedAt\n    automatic\n    state\n    firstDeviceId\n    stoppedFor\n    steps {\n      devices\n      startedAt\n      goodAt\n    }\n  }\n": types.RolloutFieldsFragmentDoc,
    "\n  query MachineUpdates {\n    updates {\n      hubVersion\n      releases {\n        version\n        target\n        restoreNeeded\n      }\n      versionsInUse {\n        version\n        machines\n      }\n      rollout {\n        ...RolloutFields\n      }\n      setting {\n        automatically\n        window {\n          days\n          start\n          hours\n          timeZone\n        }\n      }\n      releaseHost {\n        at\n        fault\n        missing {\n          version\n          target\n        }\n      }\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          kind\n          metricsSource\n          metricsStale\n          daemonVersion\n          daemonBuild {\n            versionKnown\n            updater\n          }\n          update {\n            state\n            cause\n            told\n            available\n            tries\n            held\n          }\n        }\n      }\n    }\n  }\n": types.MachineUpdatesDocument,
    "\n  query RolloutPlan($version: String!, $firstDeviceId: ID) {\n    rolloutPlan(version: $version, firstDeviceId: $firstDeviceId) {\n      version\n      refusal\n      steps {\n        machines {\n          deviceId\n          deviceName\n          connected\n          hubComputer\n        }\n      }\n    }\n  }\n": types.RolloutPlanDocument,
    "\n  mutation StartRollout($version: String!, $firstDeviceId: ID) {\n    startRollout(version: $version, firstDeviceId: $firstDeviceId) {\n      ...RolloutFields\n    }\n  }\n": types.StartRolloutDocument,
    "\n  mutation PauseRollout($id: ID!, $paused: Boolean!) {\n    pauseRollout(id: $id, paused: $paused) {\n      ...RolloutFields\n    }\n  }\n": types.PauseRolloutDocument,
    "\n  mutation StopRollout($id: ID!) {\n    stopRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n": types.StopRolloutDocument,
    "\n  mutation RollBackRollout($id: ID!) {\n    rollBackRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n": types.RollBackRolloutDocument,
    "\n  mutation HoldDeviceUpdate($deviceId: ID!, $held: Boolean!) {\n    holdDeviceUpdate(deviceId: $deviceId, held: $held) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n": types.HoldDeviceUpdateDocument,
    "\n  mutation TryDeviceUpdateAgain($deviceId: ID!) {\n    tryDeviceUpdateAgain(deviceId: $deviceId) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n": types.TryDeviceUpdateAgainDocument,
    "\n  mutation SetUpdateSetting($automatically: UpdateAutomatically!, $window: UpdateWindowInput) {\n    setUpdateSetting(automatically: $automatically, window: $window) {\n      automatically\n      window {\n        days\n        start\n        hours\n        timeZone\n      }\n    }\n  }\n": types.SetUpdateSettingDocument,
    "\n  query VoiceSpeechVariants {\n    libraryModels {\n      variants {\n        address\n        sourceRepository\n      }\n    }\n  }\n": types.VoiceSpeechVariantsDocument,
    "\n  fragment VpnNodeFields on VpnNode {\n    name\n    address\n    os\n    role\n    tags\n    routes\n    waitingRoutes\n    online\n    lastSeen\n    keyExpiry\n    keyState\n    path\n    relayRegion\n    inAnima\n    device {\n      id\n      name\n    }\n  }\n": types.VpnNodeFieldsFragmentDoc,
    "\n  fragment VpnPictureFields on VpnPicture {\n    readAt\n    fresh\n    hub {\n      ...VpnNodeFields\n    }\n    sites {\n      site {\n        id\n        name\n        subnet\n      }\n      router {\n        ...VpnNodeFields\n      }\n      state\n      path\n      relayRegion\n      hasPingCheck\n      waitingRouter {\n        ...VpnNodeFields\n      }\n    }\n    nodes {\n      ...VpnNodeFields\n    }\n    broker\n  }\n": types.VpnPictureFieldsFragmentDoc,
    "\n  query Vpn {\n    vpn {\n      ...VpnPictureFields\n    }\n  }\n": types.VpnDocument,
    "\n  query VpnLoginServer {\n    vpnLoginServer\n  }\n": types.VpnLoginServerDocument,
    "\n  subscription VpnChanged {\n    vpnChanged {\n      ...VpnPictureFields\n    }\n  }\n": types.VpnChangedDocument,
    "\n  mutation CreateVpnInvite {\n    createVpnInvite {\n      key\n      expiresAt\n      steps\n    }\n  }\n": types.CreateVpnInviteDocument,
    "\n  mutation CreateRouterKey($siteId: ID!) {\n    createRouterKey(siteId: $siteId) {\n      key\n      expiresAt\n      steps\n    }\n  }\n": types.CreateRouterKeyDocument,
    "\n  mutation RegisterVpnNode($authId: String!) {\n    registerVpnNode(authId: $authId) {\n      name\n      address\n      keyExpiry\n    }\n  }\n": types.RegisterVpnNodeDocument,
    "\n  mutation RenewVpnKey($name: String!) {\n    renewVpnKey(name: $name) {\n      name\n      address\n      keyExpiry\n    }\n  }\n": types.RenewVpnKeyDocument,
    "\n  mutation ApproveSiteRoute($siteId: ID!) {\n    approveSiteRoute(siteId: $siteId)\n  }\n": types.ApproveSiteRouteDocument,
    "\n  fragment WebInterfaceSuggestionFields on WebInterfaceSuggestion {\n    checkId\n    url\n    label\n  }\n": types.WebInterfaceSuggestionFieldsFragmentDoc,
    "\n  fragment WebInterfaceFields on WebInterface {\n    id\n    deviceId\n    label\n    url\n    openIn\n    pinnedFingerprintSha256\n    pinnedAt\n  }\n": types.WebInterfaceFieldsFragmentDoc,
    "\n  mutation CreateWebInterface($deviceId: ID!, $input: WebInterfaceInput!) {\n    createWebInterface(deviceId: $deviceId, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n": types.CreateWebInterfaceDocument,
    "\n  mutation UpdateWebInterface($id: ID!, $input: WebInterfaceInput!) {\n    updateWebInterface(id: $id, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n": types.UpdateWebInterfaceDocument,
    "\n  mutation DeleteWebInterface($id: ID!) {\n    deleteWebInterface(id: $id)\n  }\n": types.DeleteWebInterfaceDocument,
    "\n  mutation AcceptWebInterfaceSuggestion($checkId: ID!) {\n    acceptWebInterfaceSuggestion(checkId: $checkId) {\n      ...WebInterfaceFields\n    }\n  }\n": types.AcceptWebInterfaceSuggestionDocument,
    "\n  mutation DismissWebInterfaceSuggestion($checkId: ID!) {\n    dismissWebInterfaceSuggestion(checkId: $checkId)\n  }\n": types.DismissWebInterfaceSuggestionDocument,
    "\n  mutation AcceptWebCertificate($id: ID!, $fingerprintSha256: String!) {\n    acceptWebCertificate(id: $id, fingerprintSha256: $fingerprintSha256) {\n      id\n      pinnedFingerprintSha256\n      pinnedAt\n    }\n  }\n": types.AcceptWebCertificateDocument,
    "\n  fragment RunningJob on WorkJob {\n    id\n    type\n    kind\n    projectId\n    repository\n    state\n    deviceId\n    createdAt\n    claimedAt\n    placement\n  }\n": types.RunningJobFragmentDoc,
    "\n  query RunningWork($first: Int) {\n    queued: jobs(state: QUEUED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    claimed: jobs(state: CLAIMED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    preparing: jobs(state: PREPARING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    running: jobs(state: RUNNING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    finishing: jobs(state: FINISHING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n  }\n": types.RunningWorkDocument,
};

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 *
 *
 * @example
 * ```ts
 * const query = graphql(`query GetUser($id: ID!) { user(id: $id) { name } }`);
 * ```
 *
 * The query argument is unknown!
 * Please regenerate the types.
 */
export function graphql(source: string): unknown;

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation Login($input: LoginInput!) {\n    login(input: $input) {\n      token\n    }\n  }\n"): (typeof documents)["\n  mutation Login($input: LoginInput!) {\n    login(input: $input) {\n      token\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SignInBrowser($input: LoginInput!) {\n    signInBrowser(input: $input) {\n      expiresAt\n    }\n  }\n"): (typeof documents)["\n  mutation SignInBrowser($input: LoginInput!) {\n    signInBrowser(input: $input) {\n      expiresAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ClaimDeviceToken($claim: String!) {\n    claimDeviceToken(claim: $claim) {\n      token\n    }\n  }\n"): (typeof documents)["\n  mutation ClaimDeviceToken($claim: String!) {\n    claimDeviceToken(claim: $claim) {\n      token\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation IssueCommandLineToken($computer: String!) {\n    issueCommandLineToken(computer: $computer) {\n      token\n    }\n  }\n"): (typeof documents)["\n  mutation IssueCommandLineToken($computer: String!) {\n    issueCommandLineToken(computer: $computer) {\n      token\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation Logout {\n    logout\n  }\n"): (typeof documents)["\n  mutation Logout {\n    logout\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Me {\n    me {\n      id\n      username\n      totpEnabled\n    }\n  }\n"): (typeof documents)["\n  query Me {\n    me {\n      id\n      username\n      totpEnabled\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CommandLineSignInDetails($userCode: String!) {\n    commandLineSignIn(userCode: $userCode) { computer address createdAt expiresAt }\n  }\n"): (typeof documents)["\n  mutation CommandLineSignInDetails($userCode: String!) {\n    commandLineSignIn(userCode: $userCode) { computer address createdAt expiresAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ApproveCommandLineSignIn($userCode: String!, $approve: Boolean!) {\n    approveCommandLineSignIn(userCode: $userCode, approve: $approve)\n  }\n"): (typeof documents)["\n  mutation ApproveCommandLineSignIn($userCode: String!, $approve: Boolean!) {\n    approveCommandLineSignIn(userCode: $userCode, approve: $approve)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CommandLineSessions($offset: Int!) {\n    commandLineSessions(offset: $offset) { id computer createdAt lastUsedAt expiresAt linked current }\n  }\n"): (typeof documents)["\n  query CommandLineSessions($offset: Int!) {\n    commandLineSessions(offset: $offset) { id computer createdAt lastUsedAt expiresAt linked current }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RevokeCommandLineSession($id: ID!) { revokeCommandLineSession(id: $id) }\n"): (typeof documents)["\n  mutation RevokeCommandLineSession($id: ID!) { revokeCommandLineSession(id: $id) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment MobileThreadSummary on AgentThreadSummary {\n    id\n    deviceId\n    onHub\n    program\n    state\n    title\n    activityAt\n    repository\n    question { request text choices }\n  }\n"): (typeof documents)["\n  fragment MobileThreadSummary on AgentThreadSummary {\n    id\n    deviceId\n    onHub\n    program\n    state\n    title\n    activityAt\n    repository\n    question { request text choices }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment MobileMarkedThread on AgentThreadSummary {\n    ...MobileThreadSummary\n    promptedAt\n    marks { settledAt unsettledAt snoozedAt snoozedUntil wokeAt }\n  }\n"): (typeof documents)["\n  fragment MobileMarkedThread on AgentThreadSummary {\n    ...MobileThreadSummary\n    promptedAt\n    marks { settledAt unsettledAt snoozedAt snoozedUntil wokeAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileMarkedThread }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query MobileThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileMarkedThread }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileLegacyThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileThreadSummary }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query MobileLegacyThreadInbox($after: String) {\n    agentThreads(after: $after) {\n      nodes { ...MobileThreadSummary }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n"): (typeof documents)["\n  query MobileThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileLegacyThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n"): (typeof documents)["\n  query MobileLegacyThreadSnapshot($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      entries { sequence content }\n      lastSequence\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      lastSequence\n    }\n  }\n"): (typeof documents)["\n  query MobileThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileMarkedThread }\n      lastSequence\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileLegacyThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      lastSequence\n    }\n  }\n"): (typeof documents)["\n  query MobileLegacyThreadSummaryRefresh($id: ID!) {\n    agentThread(id: $id) {\n      summary { ...MobileThreadSummary }\n      lastSequence\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileThreadHistory($id: ID!, $beforeSequence: String!) {\n    agentThreadHistory(id: $id, beforeSequence: $beforeSequence) { sequence content }\n  }\n"): (typeof documents)["\n  query MobileThreadHistory($id: ID!, $beforeSequence: String!) {\n    agentThreadHistory(id: $id, beforeSequence: $beforeSequence) { sequence content }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileMarkThread($thread: ID!, $change: AgentThreadMarkInput!) {\n    markAgentThread(thread: $thread, change: $change) { ...MobileMarkedThread }\n  }\n"): (typeof documents)["\n  mutation MobileMarkThread($thread: ID!, $change: AgentThreadMarkInput!) {\n    markAgentThread(thread: $thread, change: $change) { ...MobileMarkedThread }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription MobileThreadEntries($id: ID!, $afterSequence: String!) {\n    agentThreadEntries(id: $id, afterSequence: $afterSequence) {\n      sequence\n      content\n    }\n  }\n"): (typeof documents)["\n  subscription MobileThreadEntries($id: ID!, $afterSequence: String!) {\n    agentThreadEntries(id: $id, afterSequence: $afterSequence) {\n      sequence\n      content\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query AgentUsage($filter: AgentUsageFilter, $everything: AgentUsageFilter, $everyone: AgentUsageFilter) {\n    days: agentUsage(filter: $filter, by: [DAY, SOURCE, MODEL]) {\n      firstDay\n      lastDay\n      pricesAsOf\n      rows {\n        ...AgentUsageSums\n        source\n        model\n        day\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    models: agentUsage(filter: $filter, by: [SOURCE, MODEL]) {\n      rows {\n        ...AgentUsageSums\n        source\n        model\n      }\n    }\n    devices: agentUsage(filter: $filter, by: [DEVICE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    repositories: agentUsage(filter: $everything, by: [REPOSITORY]) {\n      rowsLeftOut\n      rows {\n        ...AgentUsageSums\n        repository\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    newest: agentUsage(filter: $everything, by: [REPOSITORY, DAY]) {\n      rows {\n        repository\n        day\n      }\n    }\n    shares: agentUsage(filter: $filter, by: [DEVICE, SOURCE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n        source\n      }\n    }\n    everyone: agentUsage(filter: $everyone, by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    sessions: agentSessions(filter: $filter, first: 50) {\n      sessionsLeftOut\n      sessions {\n        id\n        device {\n          id\n          name\n          os\n          distribution\n        }\n        source\n        model\n        repository\n        startedAt\n        lastUseAt\n        recent\n        prompts\n        toolCalls\n        inputTokens\n        outputTokens\n        cacheReadTokens\n        cacheWriteTokens\n        estimatedCostUsd\n        unpricedTokens\n      }\n    }\n  }\n"): (typeof documents)["\n  query AgentUsage($filter: AgentUsageFilter, $everything: AgentUsageFilter, $everyone: AgentUsageFilter) {\n    days: agentUsage(filter: $filter, by: [DAY, SOURCE, MODEL]) {\n      firstDay\n      lastDay\n      pricesAsOf\n      rows {\n        ...AgentUsageSums\n        source\n        model\n        day\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    models: agentUsage(filter: $filter, by: [SOURCE, MODEL]) {\n      rows {\n        ...AgentUsageSums\n        source\n        model\n      }\n    }\n    devices: agentUsage(filter: $filter, by: [DEVICE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    repositories: agentUsage(filter: $everything, by: [REPOSITORY]) {\n      rowsLeftOut\n      rows {\n        ...AgentUsageSums\n        repository\n      }\n      total {\n        ...AgentUsageSums\n      }\n    }\n    newest: agentUsage(filter: $everything, by: [REPOSITORY, DAY]) {\n      rows {\n        repository\n        day\n      }\n    }\n    shares: agentUsage(filter: $filter, by: [DEVICE, SOURCE]) {\n      rows {\n        ...AgentUsageSums\n        device {\n          id\n          name\n        }\n        source\n      }\n    }\n    everyone: agentUsage(filter: $everyone, by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n      devices {\n        state\n        device {\n          id\n          name\n          os\n          distribution\n          batteries {\n            name\n            state\n          }\n        }\n      }\n    }\n    sessions: agentSessions(filter: $filter, first: 50) {\n      sessionsLeftOut\n      sessions {\n        id\n        device {\n          id\n          name\n          os\n          distribution\n        }\n        source\n        model\n        repository\n        startedAt\n        lastUseAt\n        recent\n        prompts\n        toolCalls\n        inputTokens\n        outputTokens\n        cacheReadTokens\n        cacheWriteTokens\n        estimatedCostUsd\n        unpricedTokens\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment AgentUsageSums on AgentUsageRow {\n    sessions\n    prompts\n    toolCalls\n    inputTokens\n    outputTokens\n    cacheReadTokens\n    cacheWriteTokens\n    estimatedCostUsd\n    unpricedTokens\n  }\n"): (typeof documents)["\n  fragment AgentUsageSums on AgentUsageRow {\n    sessions\n    prompts\n    toolCalls\n    inputTokens\n    outputTokens\n    cacheReadTokens\n    cacheWriteTokens\n    estimatedCostUsd\n    unpricedTokens\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ApiKeys {\n    apiKeys {\n      id\n      name\n      scope\n      madeFor\n      prefix\n      expiresAt\n      createdAt\n      lastUsedAt\n    }\n  }\n"): (typeof documents)["\n  query ApiKeys {\n    apiKeys {\n      id\n      name\n      scope\n      madeFor\n      prefix\n      expiresAt\n      createdAt\n      lastUsedAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateApiKey($input: ApiKeyInput!) {\n    createApiKey(input: $input) {\n      key {\n        id\n        name\n        scope\n        madeFor\n        prefix\n        expiresAt\n        createdAt\n        lastUsedAt\n      }\n      secret\n    }\n  }\n"): (typeof documents)["\n  mutation CreateApiKey($input: ApiKeyInput!) {\n    createApiKey(input: $input) {\n      key {\n        id\n        name\n        scope\n        madeFor\n        prefix\n        expiresAt\n        createdAt\n        lastUsedAt\n      }\n      secret\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RevokeApiKey($id: ID!) {\n    revokeApiKey(id: $id)\n  }\n"): (typeof documents)["\n  mutation RevokeApiKey($id: ID!) {\n    revokeApiKey(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query RouteMachines {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          ssh {\n            enabled\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query RouteMachines {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          ssh {\n            enabled\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AddApplicationRoute($input: ApplicationRouteInput!) {\n    addApplicationRoute(input: $input) {\n      route {\n        ...RouteFields\n      }\n      sameSiteAsHub\n    }\n  }\n"): (typeof documents)["\n  mutation AddApplicationRoute($input: ApplicationRouteInput!) {\n    addApplicationRoute(input: $input) {\n      route {\n        ...RouteFields\n      }\n      sameSiteAsHub\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment RouteFields on ApplicationRoute {\n    id\n    name\n    kind\n    access\n    applicationId\n    deviceId\n    port\n    listenPort\n    protocol\n    redirectTo\n    proof\n    failedReads\n    proofRecordName\n    proofRecordValue\n    machineConsent\n    certificateNotAfter\n    waitsFor\n    checkedAt\n    requests\n    bytesIn\n    bytesOut\n    refused\n    createdAt\n  }\n"): (typeof documents)["\n  fragment RouteFields on ApplicationRoute {\n    id\n    name\n    kind\n    access\n    applicationId\n    deviceId\n    port\n    listenPort\n    protocol\n    redirectTo\n    proof\n    failedReads\n    proofRecordName\n    proofRecordValue\n    machineConsent\n    certificateNotAfter\n    waitsFor\n    checkedAt\n    requests\n    bytesIn\n    bytesOut\n    refused\n    createdAt\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ApplicationRoutes {\n    applicationRoutes {\n      ...RouteFields\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query ApplicationRoutes {\n    applicationRoutes {\n      ...RouteFields\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CheckApplicationRoute($id: ID!) {\n    checkApplicationRoute(id: $id) {\n      ...RouteFields\n    }\n  }\n"): (typeof documents)["\n  mutation CheckApplicationRoute($id: ID!) {\n    checkApplicationRoute(id: $id) {\n      ...RouteFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RemoveApplicationRoute($id: ID!) {\n    removeApplicationRoute(id: $id)\n  }\n"): (typeof documents)["\n  mutation RemoveApplicationRoute($id: ID!) {\n    removeApplicationRoute(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment DnsAccountFields on DnsAccount {\n    id label fault connectedAt\n    provider { key name }\n  }\n"): (typeof documents)["\n  fragment DnsAccountFields on DnsAccount {\n    id label fault connectedAt\n    provider { key name }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment DnsContentFields on DnsRecordContent {\n    kind name value ttl proxied\n  }\n"): (typeof documents)["\n  fragment DnsContentFields on DnsRecordContent {\n    kind name value ttl proxied\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment DnsChangeFields on DnsChange {\n    id account domain domainName action digest state fault byPerson expiresAt\n    before { ...DnsContentFields }\n    after { ...DnsContentFields }\n  }\n"): (typeof documents)["\n  fragment DnsChangeFields on DnsChange {\n    id account domain domainName action digest state fault byPerson expiresAt\n    before { ...DnsContentFields }\n    after { ...DnsContentFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DnsAccounts {\n    dnsProviders { key name tokenLink }\n    dnsAccounts { ...DnsAccountFields }\n  }\n"): (typeof documents)["\n  query DnsAccounts {\n    dnsProviders { key name tokenLink }\n    dnsAccounts { ...DnsAccountFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DnsDomains($account: ID!) {\n    dnsDomains(account: $account) { id name state owner }\n  }\n"): (typeof documents)["\n  query DnsDomains($account: ID!) {\n    dnsDomains(account: $account) { id name state owner }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DnsRecords($account: ID!, $domain: ID!) {\n    dnsRecords(account: $account, domain: $domain) {\n      id madeByAnima\n      content { ...DnsContentFields }\n    }\n  }\n"): (typeof documents)["\n  query DnsRecords($account: ID!, $domain: ID!) {\n    dnsRecords(account: $account, domain: $domain) {\n      id madeByAnima\n      content { ...DnsContentFields }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DnsChanges {\n    dnsChanges { ...DnsChangeFields }\n  }\n"): (typeof documents)["\n  query DnsChanges {\n    dnsChanges { ...DnsChangeFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DnsChange($id: ID!) {\n    dnsChange(id: $id) { ...DnsChangeFields }\n  }\n"): (typeof documents)["\n  query DnsChange($id: ID!) {\n    dnsChange(id: $id) { ...DnsChangeFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ConnectDnsAccount($input: ConnectDnsAccountInput!) {\n    connectDnsAccount(input: $input) { ...DnsAccountFields }\n  }\n"): (typeof documents)["\n  mutation ConnectDnsAccount($input: ConnectDnsAccountInput!) {\n    connectDnsAccount(input: $input) { ...DnsAccountFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DisconnectDnsAccount($id: ID!) {\n    disconnectDnsAccount(id: $id)\n  }\n"): (typeof documents)["\n  mutation DisconnectDnsAccount($id: ID!) {\n    disconnectDnsAccount(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation PrepareDnsChange($input: DnsChangeInput!) {\n    prepareDnsChange(input: $input) { ...DnsChangeFields }\n  }\n"): (typeof documents)["\n  mutation PrepareDnsChange($input: DnsChangeInput!) {\n    prepareDnsChange(input: $input) { ...DnsChangeFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ApproveDnsChange($input: ApproveDnsChangeInput!) {\n    approveDnsChange(input: $input) { ...DnsChangeFields }\n  }\n"): (typeof documents)["\n  mutation ApproveDnsChange($input: ApproveDnsChangeInput!) {\n    approveDnsChange(input: $input) { ...DnsChangeFields }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "fragment HostingRouteCheckReviewFields on HostingRouteCheckRequest {\n  id revision expiresAt state blocker routeId name kind access applicationId deviceId\n  port listenPort protocol rule\n  receipt { routeId checkedAt observation proof failedReads waitsFor }\n}"): (typeof documents)["fragment HostingRouteCheckReviewFields on HostingRouteCheckRequest {\n  id revision expiresAt state blocker routeId name kind access applicationId deviceId\n  port listenPort protocol rule\n  receipt { routeId checkedAt observation proof failedReads waitsFor }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query ReviewHostingRouteCheck($id: ID!) {\n  hostingRouteCheckReview(id: $id) { ...HostingRouteCheckReviewFields }\n}"): (typeof documents)["query ReviewHostingRouteCheck($id: ID!) {\n  hostingRouteCheckReview(id: $id) { ...HostingRouteCheckReviewFields }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query SavedProofForReview($id: ID!) {\n  applicationRoute(id: $id) {\n    id name kind access applicationId deviceId port listenPort protocol proof checkedAt\n  }\n}"): (typeof documents)["query SavedProofForReview($id: ID!) {\n  applicationRoute(id: $id) {\n    id name kind access applicationId deviceId port listenPort protocol proof checkedAt\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ApproveHostingRouteCheck($input: HostingRouteCheckApprovalInput!) {\n  approveHostingRouteCheck(input: $input) { ...HostingRouteCheckReviewFields }\n}"): (typeof documents)["mutation ApproveHostingRouteCheck($input: HostingRouteCheckApprovalInput!) {\n  approveHostingRouteCheck(input: $input) { ...HostingRouteCheckReviewFields }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "fragment HostingRouteRemovalRequestFields on HostingRouteRemovalRequest {\n  id revision expiresAt reviewPath state blocker receipt { routeId removedAt }\n}"): (typeof documents)["fragment HostingRouteRemovalRequestFields on HostingRouteRemovalRequest {\n  id revision expiresAt reviewPath state blocker receipt { routeId removedAt }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query ReviewHostingRouteRemoval($id: ID!) {\n  hostingRouteRemovalReview(id: $id) {\n    request { ...HostingRouteRemovalRequestFields }\n    target {\n      routeId name kind access applicationId deviceId port listenPort protocol redirectHost waitsFor localRecords\n    }\n    reviewDigest\n    issue\n  }\n}"): (typeof documents)["query ReviewHostingRouteRemoval($id: ID!) {\n  hostingRouteRemovalReview(id: $id) {\n    request { ...HostingRouteRemovalRequestFields }\n    target {\n      routeId name kind access applicationId deviceId port listenPort protocol redirectHost waitsFor localRecords\n    }\n    reviewDigest\n    issue\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ApproveExactHostingRouteRemoval($input: HostingRouteRemovalApproval!) {\n  approveHostingRouteRemoval(input: $input) { ...HostingRouteRemovalRequestFields }\n}"): (typeof documents)["mutation ApproveExactHostingRouteRemoval($input: HostingRouteRemovalApproval!) {\n  approveHostingRouteRemoval(input: $input) { ...HostingRouteRemovalRequestFields }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query VerifyRemovedHostingRoute($id: ID!) {\n  applicationRoute(id: $id) { id }\n}"): (typeof documents)["query VerifyRemovedHostingRoute($id: ID!) {\n  applicationRoute(id: $id) { id }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "fragment HostingRouteRequestReviewFields on HostingRouteRequest {\n  id revision expiresAt state blocker name applicationId deviceId deviceName\n  publishedPort access sameSiteAsHub routeId waitsFor\n}"): (typeof documents)["fragment HostingRouteRequestReviewFields on HostingRouteRequest {\n  id revision expiresAt state blocker name applicationId deviceId deviceName\n  publishedPort access sameSiteAsHub routeId waitsFor\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query ReviewPrivateHostingRoute($id: ID!) {\n  hostingRouteReview(id: $id) { ...HostingRouteRequestReviewFields }\n}"): (typeof documents)["query ReviewPrivateHostingRoute($id: ID!) {\n  hostingRouteReview(id: $id) { ...HostingRouteRequestReviewFields }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation RegisterPrivateHostingRoute($input: HostingRouteApprovalInput!) {\n  approveHostingRouteRequest(input: $input) { ...HostingRouteRequestReviewFields }\n}"): (typeof documents)["mutation RegisterPrivateHostingRoute($input: HostingRouteApprovalInput!) {\n  approveHostingRouteRequest(input: $input) { ...HostingRouteRequestReviewFields }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Builders {\n    builders {\n      id\n      name\n      platform {\n        os\n        arch\n      }\n      online\n    }\n  }\n"): (typeof documents)["\n  query Builders {\n    builders {\n      id\n      name\n      platform {\n        os\n        arch\n      }\n      online\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation EnrolBuilder($name: String!, $platform: BuilderPlatformInput!) {\n    enrolBuilder(name: $name, platform: $platform) {\n      builder {\n        id\n      }\n      token\n    }\n  }\n"): (typeof documents)["\n  mutation EnrolBuilder($name: String!, $platform: BuilderPlatformInput!) {\n    enrolBuilder(name: $name, platform: $platform) {\n      builder {\n        id\n      }\n      token\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RevokeBuilder($id: ID!) {\n    revokeBuilder(id: $id)\n  }\n"): (typeof documents)["\n  mutation RevokeBuilder($id: ID!) {\n    revokeBuilder(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ClaimBuildJob($platform: BuilderPlatformInput!) {\n    claimBuildJob(platform: $platform) {\n      id\n      target\n      version\n      commit\n    }\n  }\n"): (typeof documents)["\n  mutation ClaimBuildJob($platform: BuilderPlatformInput!) {\n    claimBuildJob(platform: $platform) {\n      id\n      target\n      version\n      commit\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ReportBuildJob($id: ID!, $state: BuildJobState, $logLines: [String!]!, $failureReason: String) {\n    reportBuildJob(id: $id, state: $state, logLines: $logLines, failureReason: $failureReason) {\n      id\n      state\n    }\n  }\n"): (typeof documents)["\n  mutation ReportBuildJob($id: ID!, $state: BuildJobState, $logLines: [String!]!, $failureReason: String) {\n    reportBuildJob(id: $id, state: $state, logLines: $logLines, failureReason: $failureReason) {\n      id\n      state\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation BuildUploadUrls($id: ID!, $files: [BuildFileInput!]!) {\n    buildUploadUrls(id: $id, files: $files) {\n      name\n      url\n      headers {\n        name\n        value\n      }\n      expiresAt\n    }\n  }\n"): (typeof documents)["\n  mutation BuildUploadUrls($id: ID!, $files: [BuildFileInput!]!) {\n    buildUploadUrls(id: $id, files: $files) {\n      name\n      url\n      headers {\n        name\n        value\n      }\n      expiresAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ReleasePublishing {\n    releasePublishing\n  }\n"): (typeof documents)["\n  query ReleasePublishing {\n    releasePublishing\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ReportBuildUploaded($id: ID!, $files: [BuildFileInput!]!, $feed: String!) {\n    reportBuildUploaded(id: $id, files: $files, feed: $feed) {\n      id\n      state\n    }\n  }\n"): (typeof documents)["\n  mutation ReportBuildUploaded($id: ID!, $files: [BuildFileInput!]!, $feed: String!) {\n    reportBuildUploaded(id: $id, files: $files, feed: $feed) {\n      id\n      state\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Releases($first: Int) {\n    releases(first: $first) {\n      edges {\n        node {\n          id\n          version\n          commit\n          createdAt\n          createdBy\n          jobs {\n            id\n            releaseId\n            target\n            state\n            failureReason\n            attempts\n            builderName\n            stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query Releases($first: Int) {\n    releases(first: $first) {\n      edges {\n        node {\n          id\n          version\n          commit\n          createdAt\n          createdBy\n          jobs {\n            id\n            releaseId\n            target\n            state\n            failureReason\n            attempts\n            builderName\n            stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query NextReleaseVersion {\n    nextReleaseVersion\n  }\n"): (typeof documents)["\n  query NextReleaseVersion {\n    nextReleaseVersion\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateRelease($version: String!, $commit: String!, $targets: [BuildTarget!]!) {\n    createRelease(version: $version, commit: $commit, targets: $targets) {\n      id\n    }\n  }\n"): (typeof documents)["\n  mutation CreateRelease($version: String!, $commit: String!, $targets: [BuildTarget!]!) {\n    createRelease(version: $version, commit: $commit, targets: $targets) {\n      id\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CancelBuildJob($id: ID!) {\n    cancelBuildJob(id: $id) {\n      id\n      state\n    }\n  }\n"): (typeof documents)["\n  mutation CancelBuildJob($id: ID!) {\n    cancelBuildJob(id: $id) {\n      id\n      state\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query BuildJobLog($id: ID!, $after: Int, $first: Int) {\n    buildJobLog(id: $id, after: $after, first: $first) {\n      sequence\n      text\n    }\n  }\n"): (typeof documents)["\n  query BuildJobLog($id: ID!, $after: Int, $first: Int) {\n    buildJobLog(id: $id, after: $after, first: $first) {\n      sequence\n      text\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription BuildJobUpdated($jobId: ID) {\n    buildJobUpdated(jobId: $jobId) {\n      job {\n        id\n        releaseId\n        target\n        state\n        failureReason\n        attempts\n        builderName\n        stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n      }\n      logLines {\n        sequence\n        text\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription BuildJobUpdated($jobId: ID) {\n    buildJobUpdated(jobId: $jobId) {\n      job {\n        id\n        releaseId\n        target\n        state\n        failureReason\n        attempts\n        builderName\n        stateChangedAt\n            queuedAt claimedAt buildingAt uploadingAt publishedAt failedAt cancelledAt\n      }\n      logLines {\n        sequence\n        text\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CatalogueRecipe on CatalogueEntry {\n    id\n    name\n    description\n    kind\n    version\n    author\n    tags\n    documentationUrl\n    marks\n    networkPorts {\n      port\n      protocols\n    }\n    class\n    tier\n    origin {\n      publisher\n      read\n    }\n    reviewedBy\n    reviewedOn\n    streams {\n      port\n      protocols\n    }\n    optionalParts {\n      kind\n      path\n      on\n      needsMachineSetting\n    }\n    lastMachineTest\n    pinned\n    install {\n      refusal\n      reason\n      needsOpenToNetwork\n    }\n    environmentVariables\n    composeFile\n    digests\n    needs {\n      memoryMib\n      diskGib\n      gpu\n      gpuMemoryMib\n    }\n    paidHosting {\n      license\n      allowed\n      note\n      read\n    }\n  }\n"): (typeof documents)["\n  fragment CatalogueRecipe on CatalogueEntry {\n    id\n    name\n    description\n    kind\n    version\n    author\n    tags\n    documentationUrl\n    marks\n    networkPorts {\n      port\n      protocols\n    }\n    class\n    tier\n    origin {\n      publisher\n      read\n    }\n    reviewedBy\n    reviewedOn\n    streams {\n      port\n      protocols\n    }\n    optionalParts {\n      kind\n      path\n      on\n      needsMachineSetting\n    }\n    lastMachineTest\n    pinned\n    install {\n      refusal\n      reason\n      needsOpenToNetwork\n    }\n    environmentVariables\n    composeFile\n    digests\n    needs {\n      memoryMib\n      diskGib\n      gpu\n      gpuMemoryMib\n    }\n    paidHosting {\n      license\n      allowed\n      note\n      read\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CatalogueRecipes {\n    catalogueEntries {\n      ...CatalogueRecipe\n    }\n  }\n"): (typeof documents)["\n  query CatalogueRecipes {\n    catalogueEntries {\n      ...CatalogueRecipe\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CatalogueEntries {\n    catalogueEntries {\n      ...CatalogueRecipe\n      signIn {\n        kind\n        variable\n        service\n        note\n      }\n    }\n  }\n"): (typeof documents)["\n  query CatalogueEntries {\n    catalogueEntries {\n      ...CatalogueRecipe\n      signIn {\n        kind\n        variable\n        service\n        note\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CatalogueHardware {\n    capabilities {\n      device {\n        id\n      }\n      hardware {\n        systemMemoryBytes\n        dedicatedMemoryBytes\n        freeDiskBytes\n        backends {\n          name\n          usable\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query CatalogueHardware {\n    capabilities {\n      device {\n        id\n      }\n      hardware {\n        systemMemoryBytes\n        dedicatedMemoryBytes\n        freeDiskBytes\n        backends {\n          name\n          usable\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CatalogueInstallEntry($entryId: String!, $deviceId: ID!, $digest: String) {\n    installCatalogueEntry(entryId: $entryId, deviceId: $deviceId, digest: $digest) {\n      refusal\n      reason\n      apply { id applicationId deviceId state reason health }\n      shownOnce { variable label value }\n    }\n  }\n"): (typeof documents)["\n  mutation CatalogueInstallEntry($entryId: String!, $deviceId: ID!, $digest: String) {\n    installCatalogueEntry(entryId: $entryId, deviceId: $deviceId, digest: $digest) {\n      refusal\n      reason\n      apply { id applicationId deviceId state reason health }\n      shownOnce { variable label value }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CatalogueAddresses($id: ID!) {\n    device(id: $id) { webInterfaces { id label url } }\n  }\n"): (typeof documents)["\n  query CatalogueAddresses($id: ID!) {\n    device(id: $id) { webInterfaces { id label url } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CatalogueInstallApply($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n"): (typeof documents)["\n  query CatalogueInstallApply($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "fragment OverrideSlotValue on CatalogueOverrideValue {\n  __typename\n  ... on CatalogueOverridePortValue { service publishedPort containerPort protocol bindScope }\n  ... on CatalogueOverrideBooleanValue { enabled }\n  ... on CatalogueOverrideIntegerValue { number }\n  ... on CatalogueOverrideChoiceValue { choice }\n}"): (typeof documents)["fragment OverrideSlotValue on CatalogueOverrideValue {\n  __typename\n  ... on CatalogueOverridePortValue { service publishedPort containerPort protocol bindScope }\n  ... on CatalogueOverrideBooleanValue { enabled }\n  ... on CatalogueOverrideIntegerValue { number }\n  ... on CatalogueOverrideChoiceValue { choice }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "fragment ExactCatalogueOverridePlan on CatalogueOverridePlan {\n  digest entryId entryName entryVersion recipeRevision deviceId deviceName imageDigests\n  effective { slot label default { ...OverrideSlotValue } effective { ...OverrideSlotValue } }\n}"): (typeof documents)["fragment ExactCatalogueOverridePlan on CatalogueOverridePlan {\n  digest entryId entryName entryVersion recipeRevision deviceId deviceName imageDigests\n  effective { slot label default { ...OverrideSlotValue } effective { ...OverrideSlotValue } }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "fragment CatalogueBrowserOverrideRequest on CatalogueOverrideRequest {\n  id revision expiresAt state blocker reviewPath applicationId\n  plan { ...ExactCatalogueOverridePlan }\n  admission { state reason readAt expiresAt }\n  jobId jobState outcome health\n}"): (typeof documents)["fragment CatalogueBrowserOverrideRequest on CatalogueOverrideRequest {\n  id revision expiresAt state blocker reviewPath applicationId\n  plan { ...ExactCatalogueOverridePlan }\n  admission { state reason readAt expiresAt }\n  jobId jobState outcome health\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query CatalogueOverrideDiscovery($id: String!) {\n  catalogueEntry(id: $id) { id overrideSlots { id } }\n}"): (typeof documents)["query CatalogueOverrideDiscovery($id: String!) {\n  catalogueEntry(id: $id) { id overrideSlots { id } }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query CatalogueOverrideRecipe($id: String!) {\n  catalogueEntry(id: $id) {\n    id name version hostingRevision\n    overrideSlots { id label kind minimum maximum choices { id label } default { ...OverrideSlotValue } }\n  }\n}"): (typeof documents)["query CatalogueOverrideRecipe($id: String!) {\n  catalogueEntry(id: $id) {\n    id name version hostingRevision\n    overrideSlots { id label kind minimum maximum choices { id label } default { ...OverrideSlotValue } }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query PreviewCatalogueOverride($input: CatalogueOverrideProposalInput!) {\n  catalogueOverridePlan(input: $input) { ...ExactCatalogueOverridePlan }\n}"): (typeof documents)["query PreviewCatalogueOverride($input: CatalogueOverrideProposalInput!) {\n  catalogueOverridePlan(input: $input) { ...ExactCatalogueOverridePlan }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation PrepareCatalogueOverride($input: CatalogueOverridePreparationInput!) {\n  prepareCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}"): (typeof documents)["mutation PrepareCatalogueOverride($input: CatalogueOverridePreparationInput!) {\n  prepareCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query CatalogueOverrideReview($id: ID!) {\n  catalogueOverrideReview(id: $id) { ...CatalogueBrowserOverrideRequest }\n}"): (typeof documents)["query CatalogueOverrideReview($id: ID!) {\n  catalogueOverrideReview(id: $id) { ...CatalogueBrowserOverrideRequest }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CheckCatalogueOverride($id: ID!, $revision: Int!) {\n  checkCatalogueOverrideAdmission(input: { id: $id, revision: $revision }) { ...CatalogueBrowserOverrideRequest }\n}"): (typeof documents)["mutation CheckCatalogueOverride($id: ID!, $revision: Int!) {\n  checkCatalogueOverrideAdmission(input: { id: $id, revision: $revision }) { ...CatalogueBrowserOverrideRequest }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ApproveCatalogueOverride($input: CatalogueOverrideApprovalInput!) {\n  approveCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}"): (typeof documents)["mutation ApproveCatalogueOverride($input: CatalogueOverrideApprovalInput!) {\n  approveCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CataloguePlanRecipe($id: String!) {\n    catalogueEntry(id: $id) {\n      id name hostingRevision digests environmentVariables composeFile\n      install { refusal reason needsOpenToNetwork }\n    }\n  }\n"): (typeof documents)["\n  query CataloguePlanRecipe($id: String!) {\n    catalogueEntry(id: $id) {\n      id name hostingRevision digests environmentVariables composeFile\n      install { refusal reason needsOpenToNetwork }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CataloguePlanMachine($id: ID!) {\n    device(id: $id) { id name os status ssh { enabled credentialStored hostKey { algorithm } } }\n  }\n"): (typeof documents)["\n  query CataloguePlanMachine($id: ID!) {\n    device(id: $id) { id name os status ssh { enabled credentialStored hostKey { algorithm } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CataloguePlanWork($id: ID!) {\n    device(id: $id) { id work { onInHub } }\n  }\n"): (typeof documents)["\n  query CataloguePlanWork($id: ID!) {\n    device(id: $id) { id work { onInHub } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CataloguePlanInventory($deviceId: ID!) {\n    containers(deviceId: $deviceId) { name ports }\n  }\n"): (typeof documents)["\n  query CataloguePlanInventory($deviceId: ID!) {\n    containers(deviceId: $deviceId) { name ports }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CataloguePlanTargets { applicationApplyTargets { id } }\n"): (typeof documents)["\n  query CataloguePlanTargets { applicationApplyTargets { id } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CataloguePlanForm($id: String!, $deviceId: ID!) {\n    catalogueEntry(id: $id) { installForm(deviceId: $deviceId) { file backend code reason } }\n  }\n"): (typeof documents)["\n  query CataloguePlanForm($id: String!, $deviceId: ID!) {\n    catalogueEntry(id: $id) { installForm(deviceId: $deviceId) { file backend code reason } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription HeartbeatAdded {\n    heartbeatAdded(deviceId: null) {\n      checkId\n      deviceId\n      heartbeat {\n        at\n        status\n        responseTimeMs\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription HeartbeatAdded {\n    heartbeatAdded(deviceId: null) {\n      checkId\n      deviceId\n      heartbeat {\n        at\n        status\n        responseTimeMs\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CheckFields on Check {\n    id\n    parent {\n      id\n    }\n    type\n    name\n    intervalSeconds\n    retries\n    retryIntervalSeconds\n    degradedThresholdMs\n    invert\n    paused\n    status\n    certificateDaysLeft\n    domainDaysLeft\n    lastHeartbeat {\n      at\n      status\n      responseTimeMs\n      message\n    }\n    config {\n      __typename\n      ... on IcmpConfig {\n        timeoutMs\n        ipVersion\n      }\n      ... on TcpConfig {\n        port\n        timeoutMs\n      }\n      ... on TlsConfig {\n        port\n        serverName\n        timeoutMs\n      }\n      ... on HttpConfig {\n        url\n        method\n        headers {\n          name\n          value\n        }\n        body\n        maxRedirects\n        acceptedStatus {\n          from\n          to\n        }\n        keyword\n        jsonQuery\n        jsonExpected\n        authKind\n        verifyTls\n        timeoutMs\n      }\n      ... on DnsConfig {\n        name\n        recordType\n        resolver\n        expected\n      }\n      ... on PushConfig {\n        pushPath\n      }\n      ... on GroupConfig {\n        children {\n          id\n          name\n        }\n      }\n      ... on DomainExpiryConfig {\n        domain\n        warnDays\n        timeoutMs\n      }\n      ...DockerCheckConfig\n      ...SystemdCheckConfig\n      ...SnmpCheckConfig\n      ...TailscalePingCheckConfig\n    }\n  }\n"): (typeof documents)["\n  fragment CheckFields on Check {\n    id\n    parent {\n      id\n    }\n    type\n    name\n    intervalSeconds\n    retries\n    retryIntervalSeconds\n    degradedThresholdMs\n    invert\n    paused\n    status\n    certificateDaysLeft\n    domainDaysLeft\n    lastHeartbeat {\n      at\n      status\n      responseTimeMs\n      message\n    }\n    config {\n      __typename\n      ... on IcmpConfig {\n        timeoutMs\n        ipVersion\n      }\n      ... on TcpConfig {\n        port\n        timeoutMs\n      }\n      ... on TlsConfig {\n        port\n        serverName\n        timeoutMs\n      }\n      ... on HttpConfig {\n        url\n        method\n        headers {\n          name\n          value\n        }\n        body\n        maxRedirects\n        acceptedStatus {\n          from\n          to\n        }\n        keyword\n        jsonQuery\n        jsonExpected\n        authKind\n        verifyTls\n        timeoutMs\n      }\n      ... on DnsConfig {\n        name\n        recordType\n        resolver\n        expected\n      }\n      ... on PushConfig {\n        pushPath\n      }\n      ... on GroupConfig {\n        children {\n          id\n          name\n        }\n      }\n      ... on DomainExpiryConfig {\n        domain\n        warnDays\n        timeoutMs\n      }\n      ...DockerCheckConfig\n      ...SystemdCheckConfig\n      ...SnmpCheckConfig\n      ...TailscalePingCheckConfig\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment DockerCheckConfig on DockerConfig {\n    __typename\n    container\n    timeoutMs\n  }\n"): (typeof documents)["\n  fragment DockerCheckConfig on DockerConfig {\n    __typename\n    container\n    timeoutMs\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment SystemdCheckConfig on SystemdConfig {\n    __typename\n    unit\n    timeoutMs\n  }\n"): (typeof documents)["\n  fragment SystemdCheckConfig on SystemdConfig {\n    __typename\n    unit\n    timeoutMs\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment SnmpCheckConfig on SnmpConfig {\n    __typename\n    port\n    version\n    oid\n    expected\n    username\n    timeoutMs\n  }\n"): (typeof documents)["\n  fragment SnmpCheckConfig on SnmpConfig {\n    __typename\n    port\n    version\n    oid\n    expected\n    username\n    timeoutMs\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment TailscalePingCheckConfig on TailscalePingConfig {\n    __typename\n    target\n    timeoutMs\n  }\n"): (typeof documents)["\n  fragment TailscalePingCheckConfig on TailscalePingConfig {\n    __typename\n    target\n    timeoutMs\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CheckDefaults {\n    checkDefaults {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n"): (typeof documents)["\n  query CheckDefaults {\n    checkDefaults {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetCheckDefaults($input: CheckDefaultsInput!) {\n    setCheckDefaults(input: $input) {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n"): (typeof documents)["\n  mutation SetCheckDefaults($input: CheckDefaultsInput!) {\n    setCheckDefaults(input: $input) {\n      intervalSeconds\n      retries\n      retryIntervalSeconds\n      degradedThresholdMs\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceChecks($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        ...CheckFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceChecks($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        ...CheckFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CheckHeartbeats($id: ID!, $first: Int, $after: String) {\n    check(id: $id) {\n      id\n      heartbeats(first: $first, after: $after) {\n        pageInfo {\n          hasNextPage\n          endCursor\n        }\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query CheckHeartbeats($id: ID!, $first: Int, $after: String) {\n    check(id: $id) {\n      id\n      heartbeats(first: $first, after: $after) {\n        pageInfo {\n          hasNextPage\n          endCursor\n        }\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateCheck($input: CreateCheckInput!) {\n    createCheck(input: $input) {\n      ...CheckFields\n    }\n  }\n"): (typeof documents)["\n  mutation CreateCheck($input: CreateCheckInput!) {\n    createCheck(input: $input) {\n      ...CheckFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation UpdateCheck($id: ID!, $input: UpdateCheckInput!) {\n    updateCheck(id: $id, input: $input) {\n      ...CheckFields\n    }\n  }\n"): (typeof documents)["\n  mutation UpdateCheck($id: ID!, $input: UpdateCheckInput!) {\n    updateCheck(id: $id, input: $input) {\n      ...CheckFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeleteCheck($id: ID!) {\n    deleteCheck(id: $id)\n  }\n"): (typeof documents)["\n  mutation DeleteCheck($id: ID!) {\n    deleteCheck(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetCheckPaused($id: ID!, $paused: Boolean!) {\n    setCheckPaused(id: $id, paused: $paused) {\n      ...CheckFields\n    }\n  }\n"): (typeof documents)["\n  mutation SetCheckPaused($id: ID!, $paused: Boolean!) {\n    setCheckPaused(id: $id, paused: $paused) {\n      ...CheckFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CheckNotifications($id: ID!) {\n    check(id: $id) {\n      notifications {\n        channels {\n          id\n        }\n        resendEveryBeats\n      }\n    }\n  }\n"): (typeof documents)["\n  query CheckNotifications($id: ID!) {\n    check(id: $id) {\n      notifications {\n        channels {\n          id\n        }\n        resendEveryBeats\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetCheckNotifications($checkId: ID!, $input: CheckNotificationsInput!) {\n    setCheckNotifications(checkId: $checkId, input: $input) {\n      channels {\n        id\n      }\n      resendEveryBeats\n    }\n  }\n"): (typeof documents)["\n  mutation SetCheckNotifications($checkId: ID!, $input: CheckNotificationsInput!) {\n    setCheckNotifications(checkId: $checkId, input: $input) {\n      channels {\n        id\n      }\n      resendEveryBeats\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CodeFixedBotFields on Bot {\n    id\n    name\n    handle\n    program\n    projectId\n    repositoryId\n    place { deviceId folder }\n    instructions\n    schedule { time days everyHours timeZone }\n    events\n    askers { account login }\n    workers\n    workerCaution\n    state\n    reason\n    reasonUntil\n    nextAt\n    upcoming\n    activeRun\n    activeWorkers\n    skippedWhilePaused\n    terms { confirmedAt revision program place { deviceId folder } }\n    hubLoadWarning\n    revision\n    createdAt\n    changedAt\n  }\n"): (typeof documents)["\n  fragment CodeFixedBotFields on Bot {\n    id\n    name\n    handle\n    program\n    projectId\n    repositoryId\n    place { deviceId folder }\n    instructions\n    schedule { time days everyHours timeZone }\n    events\n    askers { account login }\n    workers\n    workerCaution\n    state\n    reason\n    reasonUntil\n    nextAt\n    upcoming\n    activeRun\n    activeWorkers\n    skippedWhilePaused\n    terms { confirmedAt revision program place { deviceId folder } }\n    hubLoadWarning\n    revision\n    createdAt\n    changedAt\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CodeBotFields on Bot {\n    ...CodeFixedBotFields\n    localModel\n    pauseCause\n    pauseReason\n    place { anyDevice }\n    terms { place { anyDevice } }\n  }\n"): (typeof documents)["\n  fragment CodeBotFields on Bot {\n    ...CodeFixedBotFields\n    localModel\n    pauseCause\n    pauseReason\n    place { anyDevice }\n    terms { place { anyDevice } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CodeBotTriggerFields on BotTrigger {\n    id\n    bot\n    kind\n    reference\n    repositoryId\n    author\n    authorLogin\n    at\n    outcome\n    reason\n    thread\n  }\n"): (typeof documents)["\n  fragment CodeBotTriggerFields on BotTrigger {\n    id\n    bot\n    kind\n    reference\n    repositoryId\n    author\n    authorLogin\n    at\n    outcome\n    reason\n    thread\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeBots {\n    bots { ...CodeBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n"): (typeof documents)["\n  query CodeBots {\n    bots { ...CodeBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeFixedBots {\n    bots { ...CodeFixedBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n"): (typeof documents)["\n  query CodeFixedBots {\n    bots { ...CodeFixedBotFields }\n    devices(first: 200) { edges { node { id name } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeBotTriggers($bot: ID!) {\n    botTriggers(bot: $bot, first: 100) { nodes { ...CodeBotTriggerFields } }\n  }\n"): (typeof documents)["\n  query CodeBotTriggers($bot: ID!) {\n    botTriggers(bot: $bot, first: 100) { nodes { ...CodeBotTriggerFields } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeHubRunner {\n    hubRunner { state version slots activeRuns programs { program version installed } memoryMib processors seenAt egress }\n  }\n"): (typeof documents)["\n  query CodeHubRunner {\n    hubRunner { state version slots activeRuns programs { program version installed } memoryMib processors seenAt egress }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeHubSignIns {\n    hubAgentSignIns { program deviceId copiedAt }\n  }\n"): (typeof documents)["\n  query CodeHubSignIns {\n    hubAgentSignIns { program deviceId copiedAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeSignInSources($program: AgentThreadLaunchProgram) {\n    agentSignInSources(program: $program) { deviceId program state copy reportedAt }\n  }\n"): (typeof documents)["\n  query CodeSignInSources($program: AgentThreadLaunchProgram) {\n    agentSignInSources(program: $program) { deviceId program state copy reportedAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeBotChoices {\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n"): (typeof documents)["\n  query CodeBotChoices {\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeBotImportPreview($input: BotImportInput!) {\n    botImportPreview(input: $input) {\n      drafts { origin name program instructions schedule { time days everyHours timeZone } events leftOut }\n      skipped { origin reason }\n    }\n  }\n"): (typeof documents)["\n  query CodeBotImportPreview($input: BotImportInput!) {\n    botImportPreview(input: $input) {\n      drafts { origin name program instructions schedule { time days everyHours timeZone } events leftOut }\n      skipped { origin reason }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query CodeBotExport($id: ID!) { botExport(id: $id) }"): (typeof documents)["query CodeBotExport($id: ID!) { botExport(id: $id) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeBotFields } }"): (typeof documents)["mutation CodeBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeFixedBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeFixedBotFields } }"): (typeof documents)["mutation CodeFixedBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeFixedBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeBotFields } }\n"): (typeof documents)["\n  mutation CodeBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeBotFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeFixedBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeFixedBotFields } }\n"): (typeof documents)["\n  mutation CodeFixedBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeFixedBotFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeBotFields } }\n"): (typeof documents)["\n  mutation CodeBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeBotFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeFixedBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeFixedBotFields } }\n"): (typeof documents)["\n  mutation CodeFixedBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeFixedBotFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeBotPause($id: ID!) { pauseBot(id: $id) { ...CodeBotFields } }"): (typeof documents)["mutation CodeBotPause($id: ID!) { pauseBot(id: $id) { ...CodeBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeFixedBotPause($id: ID!) { pauseBot(id: $id) { ...CodeFixedBotFields } }"): (typeof documents)["mutation CodeFixedBotPause($id: ID!) { pauseBot(id: $id) { ...CodeFixedBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeBotResume($id: ID!) { resumeBot(id: $id) { ...CodeBotFields } }"): (typeof documents)["mutation CodeBotResume($id: ID!) { resumeBot(id: $id) { ...CodeBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeFixedBotResume($id: ID!) { resumeBot(id: $id) { ...CodeFixedBotFields } }"): (typeof documents)["mutation CodeFixedBotResume($id: ID!) { resumeBot(id: $id) { ...CodeFixedBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeBotStop($id: ID!) { stopBot(id: $id) { ...CodeBotFields } }"): (typeof documents)["mutation CodeBotStop($id: ID!) { stopBot(id: $id) { ...CodeBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeFixedBotStop($id: ID!) { stopBot(id: $id) { ...CodeFixedBotFields } }"): (typeof documents)["mutation CodeFixedBotStop($id: ID!) { stopBot(id: $id) { ...CodeFixedBotFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeBotDelete($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }"): (typeof documents)["mutation CodeBotDelete($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeBotFields } }\n"): (typeof documents)["\n  mutation CodeBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeBotFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeFixedBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeFixedBotFields } }\n"): (typeof documents)["\n  mutation CodeFixedBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeFixedBotFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeHubSignInCopy($program: AgentThreadLaunchProgram!, $device: ID!) { copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }\n"): (typeof documents)["\n  mutation CodeHubSignInCopy($program: AgentThreadLaunchProgram!, $device: ID!) { copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubSignInRemove($program: AgentThreadLaunchProgram!) { removeHubAgentSignIn(program: $program) }"): (typeof documents)["mutation CodeHubSignInRemove($program: AgentThreadLaunchProgram!) { removeHubAgentSignIn(program: $program) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription CodeHubSignIn($program: AgentThreadLaunchProgram!) { hubAgentSignIn(program: $program) { session state url code expiresAt } }\n"): (typeof documents)["\n  subscription CodeHubSignIn($program: AgentThreadLaunchProgram!) { hubAgentSignIn(program: $program) { session state url code expiresAt } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }"): (typeof documents)["mutation CodeHubSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeLimits {\n    agentUsage(by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query CodeLimits {\n    agentUsage(by: []) {\n      accounts {\n        key\n        shortKey\n        source\n        profile\n        plan\n        reportedAt\n        devices {\n          id\n          name\n        }\n        limits {\n          window\n          usedPercent\n          resetsAt\n          reached\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileCodeConnection($device: ID!) {\n    agentThreadConnection(device: $device) { lastPollAt fresh files }\n  }\n"): (typeof documents)["\n  query MobileCodeConnection($device: ID!) {\n    agentThreadConnection(device: $device) { lastPollAt fresh files }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileRemotePart($input: AgentThreadPartInput!) {\n    uploadAgentThreadPart(input: $input)\n  }\n"): (typeof documents)["\n  mutation MobileRemotePart($input: AgentThreadPartInput!) {\n    uploadAgentThreadPart(input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment MobileLaunchReceipt on AgentThreadLaunchReceipt {\n    launch state cause thread binding firstCommand\n  }\n"): (typeof documents)["\n  fragment MobileLaunchReceipt on AgentThreadLaunchReceipt {\n    launch state cause thread binding firstCommand\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment MobileCommandReceipt on AgentThreadCommandReceipt {\n    command state cause\n  }\n"): (typeof documents)["\n  fragment MobileCommandReceipt on AgentThreadCommandReceipt {\n    command state cause\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileRemoteOperator {\n    me { id }\n  }\n"): (typeof documents)["\n  query MobileRemoteOperator {\n    me { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileHubWorkspaces {\n    hubRunner { persistentWorkspaces }\n  }\n"): (typeof documents)["\n  query MobileHubWorkspaces {\n    hubRunner { persistentWorkspaces }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileHubStart($input: AgentSessionStartInput!) {\n    startAgentSession(input: $input) { ...MobileLaunchReceipt }\n  }\n"): (typeof documents)["\n  mutation MobileHubStart($input: AgentSessionStartInput!) {\n    startAgentSession(input: $input) { ...MobileLaunchReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileRemoteTargets {\n    agentThreadStartTargets { nativeProfile device project folder program expiresAt }\n  }\n"): (typeof documents)["\n  query MobileRemoteTargets {\n    agentThreadStartTargets { nativeProfile device project folder program expiresAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileLegacyTargets {\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n"): (typeof documents)["\n  query MobileLegacyTargets {\n    agentThreadStartTargets { device project folder program expiresAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileRemoteModels($device: ID!) {\n    agentThreadLocalModels(device: $device)\n  }\n"): (typeof documents)["\n  query MobileRemoteModels($device: ID!) {\n    agentThreadLocalModels(device: $device)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileRemoteLaunch($launch: ID!) {\n    agentThreadLaunch(launch: $launch) { ...MobileLaunchReceipt }\n  }\n"): (typeof documents)["\n  query MobileRemoteLaunch($launch: ID!) {\n    agentThreadLaunch(launch: $launch) { ...MobileLaunchReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileRemoteCommand($command: ID!) {\n    agentThreadCommand(command: $command) { ...MobileCommandReceipt }\n  }\n"): (typeof documents)["\n  query MobileRemoteCommand($command: ID!) {\n    agentThreadCommand(command: $command) { ...MobileCommandReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MobileRemoteControl($thread: ID!) {\n    agentThreadControl(thread: $thread) {\n      thread\n      offer {\n        process revision actions\n        stopTargets { kind process turn }\n        requests {\n          kind id subject details decisions rules { selector label }\n          questions { key text choices { id label } many freeText }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query MobileRemoteControl($thread: ID!) {\n    agentThreadControl(thread: $thread) {\n      thread\n      offer {\n        process revision actions\n        stopTargets { kind process turn }\n        requests {\n          kind id subject details decisions rules { selector label }\n          questions { key text choices { id label } many freeText }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileRemoteStart($input: AgentThreadStartInput!) {\n    startAgentThread(input: $input) { ...MobileLaunchReceipt }\n  }\n"): (typeof documents)["\n  mutation MobileRemoteStart($input: AgentThreadStartInput!) {\n    startAgentThread(input: $input) { ...MobileLaunchReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileRemotePrompt($input: AgentThreadPromptInput!) {\n    sendAgentThreadPrompt(input: $input) { ...MobileCommandReceipt }\n  }\n"): (typeof documents)["\n  mutation MobileRemotePrompt($input: AgentThreadPromptInput!) {\n    sendAgentThreadPrompt(input: $input) { ...MobileCommandReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileRemoteAnswer($input: AgentThreadAnswerInput!) {\n    answerAgentThreadRequest(input: $input) { ...MobileCommandReceipt }\n  }\n"): (typeof documents)["\n  mutation MobileRemoteAnswer($input: AgentThreadAnswerInput!) {\n    answerAgentThreadRequest(input: $input) { ...MobileCommandReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MobileRemoteStop($input: AgentThreadStopInput!) {\n    stopAgentThread(input: $input) { ...MobileCommandReceipt }\n  }\n"): (typeof documents)["\n  mutation MobileRemoteStop($input: AgentThreadStopInput!) {\n    stopAgentThread(input: $input) { ...MobileCommandReceipt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n    query PhoneCodeTools($device: ID!) {\n      agentThreadTools(device: $device) { name version source sha256 }\n    }\n  "): (typeof documents)["\n    query PhoneCodeTools($device: ID!) {\n      agentThreadTools(device: $device) { name version source sha256 }\n    }\n  "];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n    mutation PhoneInstallTool($device: ID!, $sha256: String!) {\n      installAgentThreadTool(device: $device, sha256: $sha256)\n    }\n  "): (typeof documents)["\n    mutation PhoneInstallTool($device: ID!, $sha256: String!) {\n      installAgentThreadTool(device: $device, sha256: $sha256)\n    }\n  "];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ChatCatalog {\n    modelAddressModels { id }\n  }\n"): (typeof documents)["\n  query ChatCatalog {\n    modelAddressModels { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeNodes {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          os\n          status\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query CodeNodes {\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          os\n          status\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeNodeWorkspaces($device: ID!) { managedCodeWorkspaces(device: $device) }\n"): (typeof documents)["\n  query CodeNodeWorkspaces($device: ID!) { managedCodeWorkspaces(device: $device) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeNodeEnable($device: ID!, $workspace: ID!, $enabled: Boolean!) {\n    setManagedCodeWorkspaceEnabled(device: $device, input: { workspace: $workspace, enabled: $enabled })\n  }\n"): (typeof documents)["\n  mutation CodeNodeEnable($device: ID!, $workspace: ID!, $enabled: Boolean!) {\n    setManagedCodeWorkspaceEnabled(device: $device, input: { workspace: $workspace, enabled: $enabled })\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeNodeSubmit($device: ID!, $input: ManagedCodeInput!) {\n    queueManagedCodeCommand(device: $device, input: $input)\n  }\n"): (typeof documents)["\n  mutation CodeNodeSubmit($device: ID!, $input: ManagedCodeInput!) {\n    queueManagedCodeCommand(device: $device, input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeNodeReceipt($request: ID!) { managedCodeCommand(request: $request) }\n"): (typeof documents)["\n  query CodeNodeReceipt($request: ID!) { managedCodeCommand(request: $request) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeNodePreviews($device: ID!, $workspace: ID!) { managedCodePreviews(device: $device, workspace: $workspace) }\n"): (typeof documents)["\n  query CodeNodePreviews($device: ID!, $workspace: ID!) { managedCodePreviews(device: $device, workspace: $workspace) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeNodeOpenPreview($device: ID!, $input: ManagedCodePreviewInput!) { openManagedCodePreview(device: $device, input: $input) }\n"): (typeof documents)["\n  mutation CodeNodeOpenPreview($device: ID!, $input: ManagedCodePreviewInput!) { openManagedCodePreview(device: $device, input: $input) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeNodeClosePreview($endpoint: ID!) { closeManagedCodePreview(endpoint: $endpoint) }\n"): (typeof documents)["\n  mutation CodeNodeClosePreview($endpoint: ID!) { closeManagedCodePreview(endpoint: $endpoint) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeNodePreviewHandoff($endpoint: ID!) { managedCodePreviewHandoff(endpoint: $endpoint) }\n"): (typeof documents)["\n  mutation CodeNodePreviewHandoff($endpoint: ID!) { managedCodePreviewHandoff(endpoint: $endpoint) }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query CodeWorkspaceInventory($device: ID!) { managedNodeWorkspaces(device: $device) }"): (typeof documents)["query CodeWorkspaceInventory($device: ID!) { managedNodeWorkspaces(device: $device) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query CodeWorkspaceReceipt($request: ID!) { managedWorkspaceRequest(request: $request) }"): (typeof documents)["query CodeWorkspaceReceipt($request: ID!) { managedWorkspaceRequest(request: $request) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeWorkspaceSubmit($device: ID!, $input: ManagedWorkspaceInput!) { queueManagedWorkspaceRequest(device: $device, input: $input) }"): (typeof documents)["mutation CodeWorkspaceSubmit($device: ID!, $input: ManagedWorkspaceInput!) { queueManagedWorkspaceRequest(device: $device, input: $input) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeWorkspaceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName private archived leftOut gone access } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query CodeWorkspaceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName private archived leftOut gone access } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription CodeNodeProviderLogin($device: ID!, $workspace: ID!, $generation: String!, $provider: String) {\n    managedCodeProviderLogin(device: $device, input: { workspace: $workspace, generation: $generation, provider: $provider })\n  }\n"): (typeof documents)["\n  subscription CodeNodeProviderLogin($device: ID!, $workspace: ID!, $generation: String!, $provider: String) {\n    managedCodeProviderLogin(device: $device, input: { workspace: $workspace, generation: $generation, provider: $provider })\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeNodeProviderReply($session: ID!, $code: String!) { replyManagedCodeProviderLogin(session: $session, code: $code) }"): (typeof documents)["mutation CodeNodeProviderReply($session: ID!, $code: String!) { replyManagedCodeProviderLogin(session: $session, code: $code) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeMobileInventory {\n    capabilities {\n      device { id }\n      mobileTools {\n        receivedAt\n        apple {\n          simulatorRuntimes { state entries { identifier version available } }\n          deviceTypes { state entries { identifier } }\n        }\n        android {\n          sdkPackages { state entries { path revision } }\n          emulator { state version }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query CodeMobileInventory {\n    capabilities {\n      device { id }\n      mobileTools {\n        receivedAt\n        apple {\n          simulatorRuntimes { state entries { identifier version available } }\n          deviceTypes { state entries { identifier } }\n        }\n        android {\n          sdkPackages { state entries { path revision } }\n          emulator { state version }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeInboxNodes($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name os distribution status macAddress metricsSource } }\n    }\n  }\n"): (typeof documents)["\n  query CodeInboxNodes($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name os distribution status macAddress metricsSource } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CodeSessionFields on AgentSessionReference {\n    id\n    deviceId\n    program\n    sessionId\n    localModel\n    repository\n    title\n    startedAt\n    activityAt\n    importedAt\n    listed\n  }\n"): (typeof documents)["\n  fragment CodeSessionFields on AgentSessionReference {\n    id\n    deviceId\n    program\n    sessionId\n    localModel\n    repository\n    title\n    startedAt\n    activityAt\n    importedAt\n    listed\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeSessionReferences($imported: Boolean, $first: Int!, $after: String) {\n    agentSessionReferences(imported: $imported, first: $first, after: $after) {\n      nodes { ...CodeSessionFields }\n      pageInfo { hasNextPage endCursor }\n    }\n    devices(first: 200) { edges { node { id name } } }\n  }\n"): (typeof documents)["\n  query CodeSessionReferences($imported: Boolean, $first: Int!, $after: String) {\n    agentSessionReferences(imported: $imported, first: $first, after: $after) {\n      nodes { ...CodeSessionFields }\n      pageInfo { hasNextPage endCursor }\n    }\n    devices(first: 200) { edges { node { id name } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeSessionContent($id: ID!, $after: String) {\n    agentSessionContent(id: $id, after: $after) {\n      reference { ...CodeSessionFields }\n      state\n      entries { sequence content }\n      more\n    }\n  }\n"): (typeof documents)["\n  query CodeSessionContent($id: ID!, $after: String) {\n    agentSessionContent(id: $id, after: $after) {\n      reference { ...CodeSessionFields }\n      state\n      entries { sequence content }\n      more\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeSessionStartChoices {\n    agentThreadStartTargets { device project folder program expiresAt }\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n  }\n"): (typeof documents)["\n  query CodeSessionStartChoices {\n    agentThreadStartTargets { device project folder program expiresAt }\n    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }\n    devices(first: 200) { edges { node { id name os status } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeSessionImport($reference: ID!) { importAgentSession(reference: $reference) { ...CodeSessionFields } }"): (typeof documents)["mutation CodeSessionImport($reference: ID!) { importAgentSession(reference: $reference) { ...CodeSessionFields } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeSessionForget($reference: ID!) { removeAgentSessionImport(reference: $reference) }"): (typeof documents)["mutation CodeSessionForget($reference: ID!) { removeAgentSessionImport(reference: $reference) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeSessionStart($input: AgentSessionStartInput!) { startAgentSession(input: $input) { launch state cause thread } }\n"): (typeof documents)["\n  mutation CodeSessionStart($input: AgentSessionStartInput!) { startAgentSession(input: $input) { launch state cause thread } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment AgentTermsFields on AgentTerms { program vendor verdict checkedOn url revision confirmedAt }\n"): (typeof documents)["\n  fragment AgentTermsFields on AgentTerms { program vendor verdict checkedOn url revision confirmedAt }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query AgentTermsOn($device: ID) { agentTerms(device: $device) { ...AgentTermsFields } }\n"): (typeof documents)["\n  query AgentTermsOn($device: ID) { agentTerms(device: $device) { ...AgentTermsFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query AgentTermsOnDevice($device: ID!) {\n    agentTerms(device: $device) { ...AgentTermsFields }\n    device(id: $device) { name }\n  }\n"): (typeof documents)["\n  query AgentTermsOnDevice($device: ID!) {\n    agentTerms(device: $device) { ...AgentTermsFields }\n    device(id: $device) { name }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AgentTermsAnswer($input: AgentTermsInput!) { answerAgentTerms(input: $input) { ...AgentTermsFields } }\n"): (typeof documents)["\n  mutation AgentTermsAnswer($input: AgentTermsInput!) { answerAgentTerms(input: $input) { ...AgentTermsFields } }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation QueueContainerAction($input: ContainerActionInput!) {\n    queueContainerAction(input: $input) { id state reason }\n  }\n"): (typeof documents)["\n  mutation QueueContainerAction($input: ContainerActionInput!) {\n    queueContainerAction(input: $input) { id state reason }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerActionStatus($id: ID!) {\n    containerAction(id: $id) { id state reason }\n  }\n"): (typeof documents)["\n  query ContainerActionStatus($id: ID!) {\n    containerAction(id: $id) { id state reason }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Containers($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n    }\n  }\n\n  fragment ContainerInventory on Container {\n    id\n    actionsAvailable\n    managedApplicationId\n    name\n    image\n    state\n    status\n    health\n    ports\n    createdAt\n    composeProject\n    composeService\n    composeWorkingDir\n    composeFiles\n    composeProjectState\n    composeAdopted\n    composeAdoptedWorkingDir\n    composeAdoptedFiles\n  }\n"): (typeof documents)["\n  query Containers($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n    }\n  }\n\n  fragment ContainerInventory on Container {\n    id\n    actionsAvailable\n    managedApplicationId\n    name\n    image\n    state\n    status\n    health\n    ports\n    createdAt\n    composeProject\n    composeService\n    composeWorkingDir\n    composeFiles\n    composeProjectState\n    composeAdopted\n    composeAdoptedWorkingDir\n    composeAdoptedFiles\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainersWithUsage($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n      usage: use {\n        cpuPercent\n        memoryBytes\n        memoryLimitBytes\n        at\n      }\n    }\n  }\n"): (typeof documents)["\n  query ContainersWithUsage($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      ...ContainerInventory\n      usage: use {\n        cpuPercent\n        memoryBytes\n        memoryLimitBytes\n        at\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerLog($deviceId: ID!, $containerId: String!, $lines: Int) {\n    containerLog(deviceId: $deviceId, containerId: $containerId, lines: $lines) {\n      lines {\n        at\n        text\n      }\n      cut\n    }\n  }\n"): (typeof documents)["\n  query ContainerLog($deviceId: ID!, $containerId: String!, $lines: Int) {\n    containerLog(deviceId: $deviceId, containerId: $containerId, lines: $lines) {\n      lines {\n        at\n        text\n      }\n      cut\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerDetail($deviceId: ID!, $containerId: String!) {\n    containerDetail(deviceId: $deviceId, containerId: $containerId) {\n      id\n      name\n      image\n      imageId\n      command\n      workingDir\n      user\n      restartPolicy\n      state\n      exitCode\n      startedAt\n      finishedAt\n      restartCount\n      healthCheck {\n        test\n        intervalSeconds\n      }\n      health\n      failingStreak\n      lastHealthRun {\n        endedAt\n        exitCode\n      }\n      mounts {\n        type\n        name\n        source\n        destination\n        readOnly\n      }\n      networks {\n        network\n        ipv4\n        ipv6\n        gateway\n        macAddress\n      }\n      labels {\n        name\n        value\n      }\n      environmentNames\n      processes {\n        pid\n        user\n        command\n      }\n    }\n  }\n"): (typeof documents)["\n  query ContainerDetail($deviceId: ID!, $containerId: String!) {\n    containerDetail(deviceId: $deviceId, containerId: $containerId) {\n      id\n      name\n      image\n      imageId\n      command\n      workingDir\n      user\n      restartPolicy\n      state\n      exitCode\n      startedAt\n      finishedAt\n      restartCount\n      healthCheck {\n        test\n        intervalSeconds\n      }\n      health\n      failingStreak\n      lastHealthRun {\n        endedAt\n        exitCode\n      }\n      mounts {\n        type\n        name\n        source\n        destination\n        readOnly\n      }\n      networks {\n        network\n        ipv4\n        ipv6\n        gateway\n        macAddress\n      }\n      labels {\n        name\n        value\n      }\n      environmentNames\n      processes {\n        pid\n        user\n        command\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerStorage($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      images {\n        id\n        repository\n        tag\n        size\n        sharedSize\n        uniqueSize\n        created\n        containerCount\n        containers\n      }\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n      }\n      usage {\n        type\n        totalCount\n        activeCount\n        size\n        reclaimable\n      }\n    }\n  }\n"): (typeof documents)["\n  query ContainerStorage($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      images {\n        id\n        repository\n        tag\n        size\n        sharedSize\n        uniqueSize\n        created\n        containerCount\n        containers\n      }\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n      }\n      usage {\n        type\n        totalCount\n        activeCount\n        size\n        reclaimable\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerNetworks($deviceId: ID!) {\n    containerNetworks(deviceId: $deviceId) {\n      id\n      name\n      driver\n      scope\n      internal\n      containers\n    }\n  }\n"): (typeof documents)["\n  query ContainerNetworks($deviceId: ID!) {\n    containerNetworks(deviceId: $deviceId) {\n      id\n      name\n      driver\n      scope\n      internal\n      containers\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerImageUpdates($deviceId: ID!) {\n    containerImageUpdates(deviceId: $deviceId) {\n      containerId\n      container\n      image\n      state\n      reason\n      localDigest\n      registryDigest\n    }\n  }\n"): (typeof documents)["\n  query ContainerImageUpdates($deviceId: ID!) {\n    containerImageUpdates(deviceId: $deviceId) {\n      containerId\n      container\n      image\n      state\n      reason\n      localDigest\n      registryDigest\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation StartContainerFollow($deviceId: ID!, $containerId: ID!, $requestId: ID!, $tail: Int!) {\n    startContainerFollow(deviceId: $deviceId, containerId: $containerId, requestId: $requestId, tail: $tail) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n"): (typeof documents)["\n  mutation StartContainerFollow($deviceId: ID!, $containerId: ID!, $requestId: ID!, $tail: Int!) {\n    startContainerFollow(deviceId: $deviceId, containerId: $containerId, requestId: $requestId, tail: $tail) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerFollowStatus($requestId: ID!) {\n    containerFollowStatus(requestId: $requestId) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n"): (typeof documents)["\n  query ContainerFollowStatus($requestId: ID!) {\n    containerFollowStatus(requestId: $requestId) {\n      followId deviceId containerId state expiresAt reason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ContainerFollowPage($followId: ID!, $after: String) {\n    pageContainerFollow(followId: $followId, after: $after) {\n      receipt {\n        followId\n        deviceId\n        containerId\n        state\n        expiresAt\n        reason\n      }\n      entries {\n        sequence\n        text\n        cut\n      }\n      gap {\n        reason\n        earliestSequence\n      }\n      nextCursor\n    }\n  }\n"): (typeof documents)["\n  mutation ContainerFollowPage($followId: ID!, $after: String) {\n    pageContainerFollow(followId: $followId, after: $after) {\n      receipt {\n        followId\n        deviceId\n        containerId\n        state\n        expiresAt\n        reason\n      }\n      entries {\n        sequence\n        text\n        cut\n      }\n      gap {\n        reason\n        earliestSequence\n      }\n      nextCursor\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation StopContainerFollow($followId: ID!) {\n    stopContainerFollow(followId: $followId) { followId state reason }\n  }\n"): (typeof documents)["\n  mutation StopContainerFollow($followId: ID!) {\n    stopContainerFollow(followId: $followId) { followId state reason }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ContainerInventorySummary($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      containerId: id\n      name\n      image\n      observedState: state\n      observedHealth: health\n      ports\n      createdAt\n      managedApplicationId\n    }\n  }\n"): (typeof documents)["\n  query ContainerInventorySummary($deviceId: ID!) {\n    containers(deviceId: $deviceId) {\n      containerId: id\n      name\n      image\n      observedState: state\n      observedHealth: health\n      ports\n      createdAt\n      managedApplicationId\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceHosts($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          host\n          metricsSource\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceHosts($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          host\n          metricsSource\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceKinds($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { host kind } }\n    }\n  }\n"): (typeof documents)["\n  query DeviceKinds($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { host kind } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceNames($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name } }\n    }\n  }\n"): (typeof documents)["\n  query DeviceNames($after: String) {\n    devices(first: 200, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      edges { node { id name } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Devices($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n          expectedOfflineUntil\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query Devices($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n          expectedOfflineUntil\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DevicesOnOlderHub($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query DevicesOnOlderHub($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {\n    devices(filter: $filter, sort: $sort, first: $first, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          ...CardDeviceFields\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CardDeviceFields on Device {\n    id\n    site { id name }\n    name\n    host\n    ip\n    kind\n    tags\n    maintenance\n    status\n    uptime(window: DAY)\n    os\n    distribution\n    macAddress\n    metricsSource\n    readings {\n      ...CardReadings\n    }\n    batteries {\n      name\n      state\n    }\n    accessWarnings\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    rdp {\n      enabled\n    }\n    vnc {\n      enabled\n      username\n    }\n    ssh {\n      enabled\n      hostKey {\n        fingerprintSha256\n      }\n    }\n    checks {\n      id\n      name\n      status\n      paused\n      heartbeats(first: 50) {\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  fragment CardDeviceFields on Device {\n    id\n    site { id name }\n    name\n    host\n    ip\n    kind\n    tags\n    maintenance\n    status\n    uptime(window: DAY)\n    os\n    distribution\n    macAddress\n    metricsSource\n    readings {\n      ...CardReadings\n    }\n    batteries {\n      name\n      state\n    }\n    accessWarnings\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    rdp {\n      enabled\n    }\n    vnc {\n      enabled\n      username\n    }\n    ssh {\n      enabled\n      hostKey {\n        fingerprintSha256\n      }\n    }\n    checks {\n      id\n      name\n      status\n      paused\n      heartbeats(first: 50) {\n        edges {\n          node {\n            at\n            status\n            responseTimeMs\n            message\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Tags {\n    tags\n  }\n"): (typeof documents)["\n  query Tags {\n    tags\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription DeviceStatusChanged {\n    deviceStatusChanged(deviceId: null) {\n      deviceId\n      status\n      at\n    }\n  }\n"): (typeof documents)["\n  subscription DeviceStatusChanged {\n    deviceStatusChanged(deviceId: null) {\n      deviceId\n      status\n      at\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription CardReadingsAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      readings {\n        ...CardReadings\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription CardReadingsAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      readings {\n        ...CardReadings\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CardReadings on Readings {\n    at\n    cpuPercent\n    memoryPercent\n    diskPercent\n    diskMount\n    otherDrives\n    vramPercent\n    vramGpu {\n      index\n      name\n      vendor\n      hasVram\n    }\n  }\n"): (typeof documents)["\n  fragment CardReadings on Readings {\n    at\n    cpuPercent\n    memoryPercent\n    diskPercent\n    diskMount\n    otherDrives\n    vramPercent\n    vramGpu {\n      index\n      name\n      vendor\n      hasVram\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Sites {\n    sites {\n      id\n      name\n      subnet\n    }\n  }\n"): (typeof documents)["\n  query Sites {\n    sites {\n      id\n      name\n      subnet\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateSite($name: String!, $subnet: Cidr!) {\n    createSite(name: $name, subnet: $subnet) {\n      id\n      name\n      subnet\n    }\n  }\n"): (typeof documents)["\n  mutation CreateSite($name: String!, $subnet: Cidr!) {\n    createSite(name: $name, subnet: $subnet) {\n      id\n      name\n      subnet\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeleteDevice($id: ID!) {\n    deleteDevice(id: $id)\n  }\n"): (typeof documents)["\n  mutation DeleteDevice($id: ID!) {\n    deleteDevice(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query AtlasPlaces {\n    places { id parentId title latitude longitude siteIds }\n  }\n"): (typeof documents)["\n  query AtlasPlaces {\n    places { id parentId title latitude longitude siteIds }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AssignSite($site: ID!, $place: ID) {\n    setSitePlace(site: $site, place: $place) { id }\n  }\n"): (typeof documents)["\n  mutation AssignSite($site: ID!, $place: ID) {\n    setSitePlace(site: $site, place: $place) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateAtlasPlace($input: PlaceInput!) {\n    createPlace(input: $input) { id parentId title latitude longitude siteIds }\n  }\n"): (typeof documents)["\n  mutation CreateAtlasPlace($input: PlaceInput!) {\n    createPlace(input: $input) { id parentId title latitude longitude siteIds }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ReadDeviceMap {\n    deviceMap { deviceId automaticLocation groupName pinName pinLatitude pinLongitude category source observedAt latitude longitude accuracy }\n  }\n"): (typeof documents)["\n  query ReadDeviceMap {\n    deviceMap { deviceId automaticLocation groupName pinName pinLatitude pinLongitude category source observedAt latitude longitude accuracy }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation EditDeviceGroup($deviceIds: [ID!]!, $name: String) {\n    setDeviceGroup(deviceIds: $deviceIds, name: $name)\n  }\n"): (typeof documents)["\n  mutation EditDeviceGroup($deviceIds: [ID!]!, $name: String) {\n    setDeviceGroup(deviceIds: $deviceIds, name: $name)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation EditDevicePlacement($deviceId: ID!, $input: DevicePlacementInput) {\n    setDevicePlacement(deviceId: $deviceId, input: $input)\n  }\n"): (typeof documents)["\n  mutation EditDevicePlacement($deviceId: ID!, $input: DevicePlacementInput) {\n    setDevicePlacement(deviceId: $deviceId, input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetSshCredential($deviceId: ID!, $credential: SshCredentialInput!) {\n    setSshCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n"): (typeof documents)["\n  mutation SetSshCredential($deviceId: ID!, $credential: SshCredentialInput!) {\n    setSshCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ClearSshCredential($deviceId: ID!) {\n    clearSshCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n"): (typeof documents)["\n  mutation ClearSshCredential($deviceId: ID!) {\n    clearSshCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ClearRdpCredential($deviceId: ID!) {\n    clearRdpCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n"): (typeof documents)["\n  mutation ClearRdpCredential($deviceId: ID!) {\n    clearRdpCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ClearVncCredential($deviceId: ID!) {\n    clearVncCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n"): (typeof documents)["\n  mutation ClearVncCredential($deviceId: ID!) {\n    clearVncCredential(deviceId: $deviceId) {\n      credentialStored\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment DeviceDetailFields on Device {\n    id\n    name\n    host\n    ip\n    kind\n    os\n    distribution\n    tags\n    maintenance\n    status\n    site {\n      id\n      name\n    }\n    ssh {\n      enabled\n      port\n      username\n      auth\n      credentialStored\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n    }\n    macAddress\n    metricsSource\n    metricsStale\n    daemonVersion\n    daemonNeed\n    sessionLimit\n    accessWarnings\n    rdp {\n      enabled\n      port\n      username\n      domain\n      security\n      ignoreCertificate\n      resizeMethod\n      audioOut\n      microphone\n      sharedDrive\n      credentialStored\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    vnc {\n      enabled\n      port\n      username\n      credentialStored\n      credentialSource\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    transfer {\n      upload\n      download\n      copy\n      paste\n    }\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    webInterfaceSuggestions {\n      ...WebInterfaceSuggestionFields\n    }\n    day: uptime(window: DAY)\n    week: uptime(window: WEEK)\n    month: uptime(window: MONTH)\n  }\n"): (typeof documents)["\n  fragment DeviceDetailFields on Device {\n    id\n    name\n    host\n    ip\n    kind\n    os\n    distribution\n    tags\n    maintenance\n    status\n    site {\n      id\n      name\n    }\n    ssh {\n      enabled\n      port\n      username\n      auth\n      credentialStored\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n    }\n    macAddress\n    metricsSource\n    metricsStale\n    daemonVersion\n    daemonNeed\n    sessionLimit\n    accessWarnings\n    rdp {\n      enabled\n      port\n      username\n      domain\n      security\n      ignoreCertificate\n      resizeMethod\n      audioOut\n      microphone\n      sharedDrive\n      credentialStored\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    vnc {\n      enabled\n      port\n      username\n      credentialStored\n      credentialSource\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n    }\n    transfer {\n      upload\n      download\n      copy\n      paste\n    }\n    webInterfaces {\n      ...WebInterfaceFields\n    }\n    webInterfaceSuggestions {\n      ...WebInterfaceSuggestionFields\n    }\n    day: uptime(window: DAY)\n    week: uptime(window: WEEK)\n    month: uptime(window: MONTH)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment NewerDeviceFields on Device {\n    expectedOfflineUntil\n    macAddressSource\n    daemonBuild {\n      versionKnown\n      commit\n      architecture\n      updater\n    }\n    update {\n      state\n    }\n  }\n"): (typeof documents)["\n  fragment NewerDeviceFields on Device {\n    expectedOfflineUntil\n    macAddressSource\n    daemonBuild {\n      versionKnown\n      commit\n      architecture\n      updater\n    }\n    update {\n      state\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Device($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n"): (typeof documents)["\n  query Device($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceOnOlderHub($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n    }\n  }\n"): (typeof documents)["\n  query DeviceOnOlderHub($id: ID!) {\n    device(id: $id) {\n      ...DeviceDetailFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateDevice($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n"): (typeof documents)["\n  mutation CreateDevice($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateDeviceOnOlderHub($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n"): (typeof documents)["\n  mutation CreateDeviceOnOlderHub($input: CreateDeviceInput!) {\n    createDevice(input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation UpdateDevice($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n"): (typeof documents)["\n  mutation UpdateDevice($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n      ...NewerDeviceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation UpdateDeviceOnOlderHub($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n"): (typeof documents)["\n  mutation UpdateDeviceOnOlderHub($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      ...DeviceDetailFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query KeepAwakeSetting($id: ID!) {\n    device(id: $id) {\n      keepAwake {\n        effective\n        state\n      }\n    }\n  }\n"): (typeof documents)["\n  query KeepAwakeSetting($id: ID!) {\n    device(id: $id) {\n      keepAwake {\n        effective\n        state\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetDeviceKeepAwake($deviceId: ID!, $mode: KeepAwakeMode) {\n    setDeviceKeepAwake(deviceId: $deviceId, mode: $mode) {\n      effective\n      state\n    }\n  }\n"): (typeof documents)["\n  mutation SetDeviceKeepAwake($deviceId: ID!, $mode: KeepAwakeMode) {\n    setDeviceKeepAwake(deviceId: $deviceId, mode: $mode) {\n      effective\n      state\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceMachineCheck($id: ID!) {\n    device(id: $id) {\n      machineCheck {\n        checkedAt\n        outOfDate\n        checks {\n          id\n          title\n          state\n          help\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceMachineCheck($id: ID!) {\n    device(id: $id) {\n      machineCheck {\n        checkedAt\n        outOfDate\n        checks {\n          id\n          title\n          state\n          help\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudProviders {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required pasted help link choices { value label } }\n      setups { choice page steps rights command }\n    }\n  }\n"): (typeof documents)["\n  query CloudProviders {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required pasted help link choices { value label } }\n      setups { choice page steps rights command }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudProvidersBefore {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required help link choices { value label } }\n    }\n  }\n"): (typeof documents)["\n  query CloudProvidersBefore {\n    cloudProviders {\n      key\n      name\n      fields { key label secret file required help link choices { value label } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudAccounts {\n    cloudAccounts { id label state fault currency monthlyLimit mostServers monthlyCost unpricedServers provider { key name sizedByHand } }\n  }\n"): (typeof documents)["\n  query CloudAccounts {\n    cloudAccounts { id label state fault currency monthlyLimit mostServers monthlyCost unpricedServers provider { key name sizedByHand } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudAccountOptions($account: ID!) {\n    cloudAccountOptions(account: $account) {\n      currency\n      locations { id name }\n      types { id name cores memoryMb diskGb prices { location hourly monthly } }\n      images { id name location }\n      sshKeys { id name }\n    }\n  }\n"): (typeof documents)["\n  query CloudAccountOptions($account: ID!) {\n    cloudAccountOptions(account: $account) {\n      currency\n      locations { id name }\n      types { id name cores memoryMb diskGb prices { location hourly monthly } }\n      images { id name location }\n      sshKeys { id name }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudServers {\n    cloudServers { id name providerId imported location type state fault takesInstall deleteAt idleMinutes endFault device { id } account { id label provider { name } } }\n  }\n"): (typeof documents)["\n  query CloudServers {\n    cloudServers { id name providerId imported location type state fault takesInstall deleteAt idleMinutes endFault device { id } account { id label provider { name } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudFoundServers($account: ID!) {\n    cloudFoundServers(account: $account) { id name suggestedName location type state device { id name } }\n  }\n"): (typeof documents)["\n  query CloudFoundServers($account: ID!) {\n    cloudFoundServers(account: $account) { id name suggestedName location type state device { id name } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ImportCloudServer($input: ImportCloudServerInput!) {\n    importCloudServer(input: $input) { install { line code expiresAt } }\n  }\n"): (typeof documents)["\n  mutation ImportCloudServer($input: ImportCloudServerInput!) {\n    importCloudServer(input: $input) { install { line code expiresAt } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgetCloudServer($id: ID!) {\n    forgetCloudServer(id: $id)\n  }\n"): (typeof documents)["\n  mutation ForgetCloudServer($id: ID!) {\n    forgetCloudServer(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ConnectCloudAccount($input: ConnectCloudAccountInput!) {\n    connectCloudAccount(input: $input) { id }\n  }\n"): (typeof documents)["\n  mutation ConnectCloudAccount($input: ConnectCloudAccountInput!) {\n    connectCloudAccount(input: $input) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DisconnectCloudAccount($id: ID!) {\n    disconnectCloudAccount(id: $id)\n  }\n"): (typeof documents)["\n  mutation DisconnectCloudAccount($id: ID!) {\n    disconnectCloudAccount(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetCloudAccountLimits($id: ID!, $input: CloudAccountLimitsInput!) {\n    setCloudAccountLimits(id: $id, input: $input) { id }\n  }\n"): (typeof documents)["\n  mutation SetCloudAccountLimits($id: ID!, $input: CloudAccountLimitsInput!) {\n    setCloudAccountLimits(id: $id, input: $input) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetCloudServerEnd($id: ID!, $input: CloudServerEndInput!) {\n    setCloudServerEnd(id: $id, input: $input) { id }\n  }\n"): (typeof documents)["\n  mutation SetCloudServerEnd($id: ID!, $input: CloudServerEndInput!) {\n    setCloudServerEnd(id: $id, input: $input) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateCloudServer($input: CreateCloudServerInput!) {\n    createCloudServer(input: $input) { id }\n  }\n"): (typeof documents)["\n  mutation CreateCloudServer($input: CreateCloudServerInput!) {\n    createCloudServer(input: $input) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudServersPlan($input: CloudServersPlanInput!) {\n    cloudServersPlan(input: $input) { order names monthlyEach monthly refusal account { currency monthlyLimit } }\n  }\n"): (typeof documents)["\n  query CloudServersPlan($input: CloudServersPlanInput!) {\n    cloudServersPlan(input: $input) { order names monthlyEach monthly refusal account { currency monthlyLimit } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CloudServersOrder($id: ID!) {\n    cloudServersOrder(id: $id) { id lines { name state fault server { id state fault takesInstall device { id } } } }\n  }\n"): (typeof documents)["\n  query CloudServersOrder($id: ID!) {\n    cloudServersOrder(id: $id) { id lines { name state fault server { id state fault takesInstall device { id } } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateCloudServers($input: CreateCloudServersInput!) {\n    createCloudServers(input: $input) { id }\n  }\n"): (typeof documents)["\n  mutation CreateCloudServers($input: CreateCloudServersInput!) {\n    createCloudServers(input: $input) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RetryCloudServers($order: ID!) {\n    retryCloudServers(order: $order) { id }\n  }\n"): (typeof documents)["\n  mutation RetryCloudServers($order: ID!) {\n    retryCloudServers(order: $order) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeleteCloudServer($id: ID!, $confirm: String!) {\n    deleteCloudServer(id: $id, confirm: $confirm)\n  }\n"): (typeof documents)["\n  mutation DeleteCloudServer($id: ID!, $confirm: String!) {\n    deleteCloudServer(id: $id, confirm: $confirm)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceBeats($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        id\n        heartbeats(first: 50) {\n          edges {\n            node {\n              at\n              status\n              responseTimeMs\n            }\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceBeats($deviceId: ID!) {\n    device(id: $deviceId) {\n      id\n      checks {\n        id\n        heartbeats(first: 50) {\n          edges {\n            node {\n              at\n              status\n              responseTimeMs\n            }\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query PhoneRequests($after: String) {\n    agentThreads(state: \"needs_you\", after: $after) {\n      nodes { id deviceId program title activityAt state }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query PhoneRequests($after: String) {\n    agentThreads(state: \"needs_you\", after: $after) {\n      nodes { id deviceId program title activityAt state }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query PhoneProblems($after: String) {\n    devices(filter: { status: [DOWN, DEGRADED] }, after: $after) {\n      edges { node { id name status expectedOfflineUntil checks { id name status paused lastHeartbeat { at } } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query PhoneProblems($after: String) {\n    devices(filter: { status: [DOWN, DEGRADED] }, after: $after) {\n      edges { node { id name status expectedOfflineUntil checks { id name status paused lastHeartbeat { at } } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query PhoneThreadComputer($thread: ID!, $device: ID!) {\n    agentThread(id: $thread) { summary { id deviceId onHub } }\n    device(id: $device) {\n      id name kind os distribution\n      ssh { enabled hostKey { fingerprintSha256 } }\n      rdp { enabled }\n      vnc { enabled }\n    }\n  }\n"): (typeof documents)["\n  query PhoneThreadComputer($thread: ID!, $device: ID!) {\n    agentThread(id: $thread) { summary { id deviceId onHub } }\n    device(id: $device) {\n      id name kind os distribution\n      ssh { enabled hostKey { fingerprintSha256 } }\n      rdp { enabled }\n      vnc { enabled }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query PhoneMachines($after: String) {\n    devices(after: $after) {\n      edges { node { id name work { heldOffUntil } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query PhoneMachines($after: String) {\n    devices(after: $after) {\n      edges { node { id name work { heldOffUntil } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query PhoneFailedJobs($after: String) {\n    jobs(state: FAILED, first: 10, after: $after) {\n      nodes { id deviceId type attempt endedAt changedAt }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query PhoneFailedJobs($after: String) {\n    jobs(state: FAILED, first: 10, after: $after) {\n      nodes { id deviceId type attempt endedAt changedAt }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query PhoneFailedJob($id: ID!) {\n    job(id: $id) {\n      job { id state deviceId attempt type repository reason endedAt changedAt }\n    }\n  }\n"): (typeof documents)["\n  query PhoneFailedJob($id: ID!) {\n    job(id: $id) {\n      job { id state deviceId attempt type repository reason endedAt changedAt }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DevicePolicy($id: ID!) {\n    device(id: $id) {\n      sessionLimit\n    }\n  }\n"): (typeof documents)["\n  query DevicePolicy($id: ID!) {\n    device(id: $id) {\n      sessionLimit\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetDevicePolicy($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      sessionLimit\n    }\n  }\n"): (typeof documents)["\n  mutation SetDevicePolicy($id: ID!, $input: UpdateDeviceInput!) {\n    updateDevice(id: $id, input: $input) {\n      sessionLimit\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetUpScreenSharing($deviceId: ID!) {\n    setUpScreenSharing(deviceId: $deviceId) {\n      state\n      message\n    }\n  }\n"): (typeof documents)["\n  mutation SetUpScreenSharing($deviceId: ID!) {\n    setUpScreenSharing(deviceId: $deviceId) {\n      state\n      message\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ScreenSharingSetupOf($id: ID!) {\n    device(id: $id) {\n      screenSharingSetup {\n        state\n        message\n      }\n    }\n  }\n"): (typeof documents)["\n  query ScreenSharingSetupOf($id: ID!) {\n    device(id: $id) {\n      screenSharingSetup {\n        state\n        message\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ExpectedOfflineOf($id: ID!) {\n    device(id: $id) {\n      expectedOfflineUntil\n    }\n  }\n"): (typeof documents)["\n  query ExpectedOfflineOf($id: ID!) {\n    device(id: $id) {\n      expectedOfflineUntil\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MachineWork($id: ID!) {\n    device(id: $id) {\n      work {\n        onAtMachine\n        onInHub\n        heldOffUntil\n        excluded\n      }\n    }\n  }\n"): (typeof documents)["\n  query MachineWork($id: ID!) {\n    device(id: $id) {\n      work {\n        onAtMachine\n        onInHub\n        heldOffUntil\n        excluded\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetMachineWork($id: ID!, $on: Boolean!) {\n    setDeviceWork(deviceId: $id, on: $on)\n  }\n"): (typeof documents)["\n  mutation SetMachineWork($id: ID!, $on: Boolean!) {\n    setDeviceWork(deviceId: $id, on: $on)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetMachineWorkExcluded($id: ID!, $excluded: Boolean!) {\n    setDeviceWorkExcluded(deviceId: $id, excluded: $excluded)\n  }\n"): (typeof documents)["\n  mutation SetMachineWorkExcluded($id: ID!, $excluded: Boolean!) {\n    setDeviceWorkExcluded(deviceId: $id, excluded: $excluded)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Events($filter: EventFilter, $first: Int, $after: String) {\n    events(filter: $filter, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          at\n          severity\n          source\n          deviceId\n          deviceName\n          message\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query Events($filter: EventFilter, $first: Int, $after: String) {\n    events(filter: $filter, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          at\n          severity\n          source\n          deviceId\n          deviceName\n          message\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query IntervalCounts($filter: EventFilter) {\n    events(filter: $filter, first: 1) { timeline { start end info warning error } }\n  }\n"): (typeof documents)["\n  query IntervalCounts($filter: EventFilter) {\n    events(filter: $filter, first: 1) { timeline { start end info warning error } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription EventAdded($minSeverity: Severity) {\n    eventAdded(minSeverity: $minSeverity) {\n      id\n      at\n      severity\n      source\n      deviceId\n      deviceName\n      message\n    }\n  }\n"): (typeof documents)["\n  subscription EventAdded($minSeverity: Severity) {\n    eventAdded(minSeverity: $minSeverity) {\n      id\n      at\n      severity\n      source\n      deviceId\n      deviceName\n      message\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Extensions {\n    extensions {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n"): (typeof documents)["\n  query Extensions {\n    extensions {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetExtension($key: String!, $on: Boolean!) {\n    setExtension(key: $key, on: $on) {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n"): (typeof documents)["\n  mutation SetExtension($key: String!, $on: Boolean!) {\n    setExtension(key: $key, on: $on) {\n      key\n      name\n      built\n      fixed\n      on\n      needs\n      worksWith\n      neededBy\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HardwareProfiles {\n    hardwareProfiles {\n      name\n      vendor\n      pciVendor\n      firmware\n      graphicsPackages\n      reviewed\n      notice\n    }\n  }\n"): (typeof documents)["\n  query HardwareProfiles {\n    hardwareProfiles {\n      name\n      vendor\n      pciVendor\n      firmware\n      graphicsPackages\n      reviewed\n      notice\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HubKeptCounts($after: String) {\n    devices(first: 200, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          checks {\n            id\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query HubKeptCounts($after: String) {\n    devices(first: 200, after: $after) {\n      totalCount\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          checks {\n            id\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingQueueAdoptedApply($input: AdoptedApplyInput!) {\n    queueAdoptedApply(input: $input) { id deviceId project action pull state reason health }\n  }\n"): (typeof documents)["\n  mutation HostingQueueAdoptedApply($input: AdoptedApplyInput!) {\n    queueAdoptedApply(input: $input) { id deviceId project action pull state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingAdoptedApplyStatus($id: ID!) {\n    adoptedApply(id: $id) { id deviceId project action pull state reason health }\n  }\n"): (typeof documents)["\n  query HostingAdoptedApplyStatus($id: ID!) {\n    adoptedApply(id: $id) { id deviceId project action pull state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingMachines($after: String, $diagnose: Boolean! = false) {\n    devices(first: 100, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          status\n          os\n          host\n          metricsSource\n          metricsStale\n          readings {\n            ...CardReadings\n          }\n          ssh {\n            enabled\n            credentialStored @include(if: $diagnose)\n            hostKey @include(if: $diagnose) { __typename }\n          }\n          work @include(if: $diagnose) {\n            onAtMachine\n            onInHub\n            heldOffUntil\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query HostingMachines($after: String, $diagnose: Boolean! = false) {\n    devices(first: 100, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          name\n          status\n          os\n          host\n          metricsSource\n          metricsStale\n          readings {\n            ...CardReadings\n          }\n          ssh {\n            enabled\n            credentialStored @include(if: $diagnose)\n            hostKey @include(if: $diagnose) { __typename }\n          }\n          work @include(if: $diagnose) {\n            onAtMachine\n            onInHub\n            heldOffUntil\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingQueuePrune($input: DockerPruneInput!) {\n    queueDockerPrune(input: $input) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n"): (typeof documents)["\n  mutation HostingQueuePrune($input: DockerPruneInput!) {\n    queueDockerPrune(input: $input) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingPruneStatus($id: ID!) {\n    dockerPrune(id: $id) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n"): (typeof documents)["\n  query HostingPruneStatus($id: ID!) {\n    dockerPrune(id: $id) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingQueueApply($input: ApplicationApplyInput!) {\n    queueApplicationApply(input: $input) { id applicationId deviceId state reason health }\n  }\n"): (typeof documents)["\n  mutation HostingQueueApply($input: ApplicationApplyInput!) {\n    queueApplicationApply(input: $input) { id applicationId deviceId state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplyStatus($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n"): (typeof documents)["\n  query HostingApplyStatus($id: ID!) {\n    applicationApply(id: $id) { id applicationId deviceId state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplies($deviceId: ID!) {\n    applicationApplies(deviceId: $deviceId) { id applicationId deviceId state reason health }\n  }\n"): (typeof documents)["\n  query HostingApplies($deviceId: ID!) {\n    applicationApplies(deviceId: $deviceId) { id applicationId deviceId state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplyLog($id: ID!) {\n    applicationApply(id: $id) { id log }\n  }\n"): (typeof documents)["\n  query HostingApplyLog($id: ID!) {\n    applicationApply(id: $id) { id log }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplyTargets {\n    applicationApplyTargets { id name }\n  }\n"): (typeof documents)["\n  query HostingApplyTargets {\n    applicationApplyTargets { id name }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingQueueApplyFromRepository($input: ApplicationSourceInput!) {\n    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state reason health }\n  }\n"): (typeof documents)["\n  mutation HostingQueueApplyFromRepository($input: ApplicationSourceInput!) {\n    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state reason health }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingSourceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName access gone leftOut } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"): (typeof documents)["\n  query HostingSourceRepositories($after: String) {\n    projects(first: 100, after: $after) {\n      edges { node { repositories { id fullName access gone leftOut } } }\n      pageInfo { hasNextPage endCursor }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingCheckCompose($file: String!) {\n    composeFileCheck(file: $file) {\n      syntaxValid\n      problems { code severity line column serviceNumber key }\n      cut\n    }\n  }\n"): (typeof documents)["\n  query HostingCheckCompose($file: String!) {\n    composeFileCheck(file: $file) {\n      syntaxValid\n      problems { code severity line column serviceNumber key }\n      cut\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingComposeFromRun($command: String!) {\n    composeFromDockerRun(command: $command) { composeFile refusal refusedAt notes notConverted }\n  }\n"): (typeof documents)["\n  query HostingComposeFromRun($command: String!) {\n    composeFromDockerRun(command: $command) { composeFile refusal refusedAt notes notConverted }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingQueueBack($applicationId: ID!) {\n    queueApplicationBack(applicationId: $applicationId) { id applicationId deviceId state reason health dataNotRestored }\n  }\n"): (typeof documents)["\n  mutation HostingQueueBack($applicationId: ID!) {\n    queueApplicationBack(applicationId: $applicationId) { id applicationId deviceId state reason health dataNotRestored }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingBackStatus($id: ID!) {\n    applicationBack(id: $id) { id applicationId deviceId state reason health dataNotRestored }\n  }\n"): (typeof documents)["\n  query HostingBackStatus($id: ID!) {\n    applicationBack(id: $id) { id applicationId deviceId state reason health dataNotRestored }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplicationConfiguration($applicationId: ID!, $deviceId: ID!) {\n    managedApplicationConfig(applicationId: $applicationId, deviceId: $deviceId) {\n      applicationId deviceId state\n      recorded {\n        version recordedAt\n        services { service restartPolicy { mode failureLimit } }\n      }\n    }\n  }\n"): (typeof documents)["\n  query HostingApplicationConfiguration($applicationId: ID!, $deviceId: ID!) {\n    managedApplicationConfig(applicationId: $applicationId, deviceId: $deviceId) {\n      applicationId deviceId state\n      recorded {\n        version recordedAt\n        services { service restartPolicy { mode failureLimit } }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingIngressInspect($connection: ID!, $request: ID) {\n    hostingDomainIngress(connectionId: $connection, requestId: $request) {\n      connectionId\n      zone\n      modes { mode available reason }\n      current { id state mode revision record { kind value } configurationMatches guidanceState }\n      proposal { id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState }\n      dnsProof\n      originReachability\n      certificate\n      serving\n    }\n  }\n"): (typeof documents)["\n  query HostingIngressInspect($connection: ID!, $request: ID) {\n    hostingDomainIngress(connectionId: $connection, requestId: $request) {\n      connectionId\n      zone\n      modes { mode available reason }\n      current { id state mode revision record { kind value } configurationMatches guidanceState }\n      proposal { id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState }\n      dnsProof\n      originReachability\n      certificate\n      serving\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingIngressPrepare($input: HostingDomainIngressInput!) {\n    prepareHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n"): (typeof documents)["\n  mutation HostingIngressPrepare($input: HostingDomainIngressInput!) {\n    prepareHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingIngressSelect($input: HostingDomainIngressSelection!) {\n    selectHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n"): (typeof documents)["\n  mutation HostingIngressSelect($input: HostingDomainIngressSelection!) {\n    selectHostingDomainIngress(input: $input) {\n      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingWildcardPreview($connection: ID!, $revision: Int!) {\n    hostingDomainWildcardPreview(connectionId: $connection, expectedIngressRevision: $revision) {\n      connectionId\n      zone\n      ingressRevision\n      digest\n      state\n      action\n      desired { owner kind value ttlSeconds }\n      evidence { ownership wildcard apex explicitRecords delegation originReachability certificateCoverage serving }\n    }\n  }\n"): (typeof documents)["\n  query HostingWildcardPreview($connection: ID!, $revision: Int!) {\n    hostingDomainWildcardPreview(connectionId: $connection, expectedIngressRevision: $revision) {\n      connectionId\n      zone\n      ingressRevision\n      digest\n      state\n      action\n      desired { owner kind value ttlSeconds }\n      evidence { ownership wildcard apex explicitRecords delegation originReachability certificateCoverage serving }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingDomainZones {\n    hostingDomainZones { id zone state }\n  }\n"): (typeof documents)["\n  query HostingDomainZones {\n    hostingDomainZones { id zone state }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingDomainStatus($id: ID!) {\n    hostingDomainStatus(id: $id) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n"): (typeof documents)["\n  query HostingDomainStatus($id: ID!) {\n    hostingDomainStatus(id: $id) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation PrepareHostingDomain($input: HostingDomainInput!) {\n    prepareHostingDomainConnection(input: $input) { id reviewPath }\n  }\n"): (typeof documents)["\n  mutation PrepareHostingDomain($input: HostingDomainInput!) {\n    prepareHostingDomainConnection(input: $input) { id reviewPath }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SelectHostingDomainZone($id: ID!, $zone: String!) {\n    selectHostingDomainZone(id: $id, zone: $zone) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n"): (typeof documents)["\n  mutation SelectHostingDomainZone($id: ID!, $zone: String!) {\n    selectHostingDomainZone(id: $id, zone: $zone) {\n      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplicationWork($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first, includeBack: true) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n"): (typeof documents)["\n  query HostingApplicationWork($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first, includeBack: true) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingApplicationWorkLegacy($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n"): (typeof documents)["\n  query HostingApplicationWorkLegacy($applicationId: ID!, $first: Int) {\n    applicationWork(applicationId: $applicationId, first: $first) {\n      nodes { id kind state reason queuedAt endedAt actorName }\n      pageInfo { hasNextPage }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingComputePolicies {\n    devicePolicies {\n      ...HostingComputePolicy\n    }\n  }\n"): (typeof documents)["\n  query HostingComputePolicies {\n    devicePolicies {\n      ...HostingComputePolicy\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingSetComputePolicy($deviceId: ID!, $input: DevicePolicyInput!) {\n    setDevicePolicy(deviceId: $deviceId, input: $input) {\n      ...HostingComputePolicy\n    }\n  }\n"): (typeof documents)["\n  mutation HostingSetComputePolicy($deviceId: ID!, $input: DevicePolicyInput!) {\n    setDevicePolicy(deviceId: $deviceId, input: $input) {\n      ...HostingComputePolicy\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment HostingComputePolicy on DevicePolicy {\n    device { id }\n    memorySharePercent\n    diskSharePercent\n    quietHours { start end timeZone }\n    mainsOnly\n    idleOnly\n    localOnly\n    isDefault\n    takesModelWork\n    stopReason\n  }\n"): (typeof documents)["\n  fragment HostingComputePolicy on DevicePolicy {\n    device { id }\n    memorySharePercent\n    diskSharePercent\n    quietHours { start end timeZone }\n    mainsOnly\n    idleOnly\n    localOnly\n    isDefault\n    takesModelWork\n    stopReason\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingMachineTools {\n    capabilities {\n      device { id }\n      foundAt\n      os\n      tools { name usable version reason }\n    }\n  }\n"): (typeof documents)["\n  query HostingMachineTools {\n    capabilities {\n      device { id }\n      foundAt\n      os\n      tools { name usable version reason }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingDaemonVersion($id: ID!) {\n    device(id: $id) { id metricsSource metricsStale daemonVersion daemonNeed }\n  }\n"): (typeof documents)["\n  query HostingDaemonVersion($id: ID!) {\n    device(id: $id) { id metricsSource metricsStale daemonVersion daemonNeed }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query HostingApplyRecoveryPage($input: HostingApplyRecoveryInput!) {\n  hostingApplyRecovery(input: $input) {\n    rows { operationId requestId applicationId deviceId queuedAt source state failure observedHealth }\n    nextCursor\n  }\n}"): (typeof documents)["query HostingApplyRecoveryPage($input: HostingApplyRecoveryInput!) {\n  hostingApplyRecovery(input: $input) {\n    rows { operationId requestId applicationId deviceId queuedAt source state failure observedHealth }\n    nextCursor\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AndroidApplications($key: String!, $action: String!) {\n    androidApplications(key: $key, action: $action) {\n      active\n      running\n      alpineEnabled\n      installed\n      bundled\n      paused\n    }\n  }\n"): (typeof documents)["\n  mutation AndroidApplications($key: String!, $action: String!) {\n    androidApplications(key: $key, action: $action) {\n      active\n      running\n      alpineEnabled\n      installed\n      bundled\n      paused\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AndroidJobs($key: String!, $action: String!, $job: AlpineJobInput) {\n    androidApplications(key: $key, action: $action, job: $job) {\n      jobs { id steps state completed output }\n    }\n  }\n"): (typeof documents)["\n  mutation AndroidJobs($key: String!, $action: String!, $job: AlpineJobInput) {\n    androidApplications(key: $key, action: $action, job: $job) {\n      jobs { id steps state completed output }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingQueueRemoval($input: ApplicationRemoveInput!) {\n    queueApplicationRemove(input: $input) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n"): (typeof documents)["\n  mutation HostingQueueRemoval($input: ApplicationRemoveInput!) {\n    queueApplicationRemove(input: $input) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingRemovalStatus($id: ID!) {\n    applicationRemove(id: $id) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n"): (typeof documents)["\n  query HostingRemovalStatus($id: ID!) {\n    applicationRemove(id: $id) {\n      id applicationId deviceId state reason volumes images\n      removed { containers { count } networks { count } volumes { count } images { count } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingRemovalMembers($deviceId: ID!) {\n    containers(deviceId: $deviceId) { id name image managedApplicationId }\n  }\n"): (typeof documents)["\n  query HostingRemovalMembers($deviceId: ID!) {\n    containers(deviceId: $deviceId) { id name image managedApplicationId }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingRemovalRoutes($applicationId: ID!) {\n    applicationRoutes(applicationId: $applicationId) { id name applicationId deviceId }\n  }\n"): (typeof documents)["\n  query HostingRemovalRoutes($applicationId: ID!) {\n    applicationRoutes(applicationId: $applicationId) { id name applicationId deviceId }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query HostingReview($id: ID!) {\n  hostingReview(id: $id) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}"): (typeof documents)["query HostingReview($id: ID!) {\n  hostingReview(id: $id) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ApproveHostingReview($input: HostingApprovalInput!) {\n  approveHostingRequest(input: $input) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}"): (typeof documents)["mutation ApproveHostingReview($input: HostingApprovalInput!) {\n  approveHostingRequest(input: $input) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query HostingInstallObservation($id: ID!) {\n  applicationApply(id: $id) { id applicationId deviceId state health }\n}"): (typeof documents)["query HostingInstallObservation($id: ID!) {\n  applicationApply(id: $id) { id applicationId deviceId state health }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingSkipUpdate($target: UpdateSkipTarget!, $skipped: String!) {\n    skipUpdate(target: $target, skipped: $skipped) { subject skipped }\n  }\n"): (typeof documents)["\n  mutation HostingSkipUpdate($target: UpdateSkipTarget!, $skipped: String!) {\n    skipUpdate(target: $target, skipped: $skipped) { subject skipped }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingUnskipUpdate($target: UpdateSkipTarget!) {\n    unskipUpdate(target: $target)\n  }\n"): (typeof documents)["\n  mutation HostingUnskipUpdate($target: UpdateSkipTarget!) {\n    unskipUpdate(target: $target)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingRecordedApplicationSource($applicationId: ID!) {\n    applicationSource(applicationId: $applicationId) {\n      applicationId repository path branch commit follow pending held checkedAt problem\n    }\n  }\n"): (typeof documents)["\n  query HostingRecordedApplicationSource($applicationId: ID!) {\n    applicationSource(applicationId: $applicationId) {\n      applicationId repository path branch commit follow pending held checkedAt problem\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingAppliedRepositorySource($applicationId: ID!, $deviceId: ID!) {\n    applicationAppliedSource(applicationId: $applicationId, deviceId: $deviceId) {\n      commit settledAt\n    }\n  }\n"): (typeof documents)["\n  query HostingAppliedRepositorySource($applicationId: ID!, $deviceId: ID!) {\n    applicationAppliedSource(applicationId: $applicationId, deviceId: $deviceId) {\n      commit settledAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingVolumeDetail($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n        observedConsumers { containerId name }\n      }\n    }\n  }\n"): (typeof documents)["\n  query HostingVolumeDetail($deviceId: ID!) {\n    containerStorage(deviceId: $deviceId) {\n      volumes {\n        name\n        driver\n        size\n        containerCount\n        containers\n        observedConsumers { containerId name }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query DeviceThresholdMachineAlerts($device: ID!) {\n  deviceThresholdAlerts(deviceId: $device) {\n    id revision metric thresholdBasisPoints muteUntil deliveryMuted\n    incident { id openedWindowEnd }\n    evidence { state windowEnd observedAt expectedSlots observedSlots minuteMeansPercent }\n  }\n}"): (typeof documents)["query DeviceThresholdMachineAlerts($device: ID!) {\n  deviceThresholdAlerts(deviceId: $device) {\n    id revision metric thresholdBasisPoints muteUntil deliveryMuted\n    incident { id openedWindowEnd }\n    evidence { state windowEnd observedAt expectedSlots observedSlots minuteMeansPercent }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query DeviceThresholdRequestReview($id: ID!) {\n  deviceThresholdReview(requestId: $id) {\n    request { id deviceId ruleId ruleRevision revision operation state expiresAt }\n    metric previousThresholdBasisPoints proposedThresholdBasisPoints\n    previousMuteUntil proposedMuteUntil destinationIds approvalIntent\n  }\n}"): (typeof documents)["query DeviceThresholdRequestReview($id: ID!) {\n  deviceThresholdReview(requestId: $id) {\n    request { id deviceId ruleId ruleRevision revision operation state expiresAt }\n    metric previousThresholdBasisPoints proposedThresholdBasisPoints\n    previousMuteUntil proposedMuteUntil destinationIds approvalIntent\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation DeviceThresholdApprovalForReview($id: ID!, $revision: ID!, $intent: String!) {\n  approveDeviceThresholdChange(requestId: $id, expectedRevision: $revision, approvalIntent: $intent) {\n    id deviceId ruleId ruleRevision revision operation state expiresAt\n  }\n}"): (typeof documents)["mutation DeviceThresholdApprovalForReview($id: ID!, $revision: ID!, $intent: String!) {\n  approveDeviceThresholdChange(requestId: $id, expectedRevision: $revision, approvalIntent: $intent) {\n    id deviceId ruleId ruleRevision revision operation state expiresAt\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CodeHubAccounts {\n    hubAgentAccounts { id program label kind deviceId isDefault state failure lastWorkedAt lastFailedAt testing addedAt signedInAt bots }\n  }\n"): (typeof documents)["\n  query CodeHubAccounts {\n    hubAgentAccounts { id program label kind deviceId isDefault state failure lastWorkedAt lastFailedAt testing addedAt signedInAt bots }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubAccountRename($id: ID!, $label: String!) { renameHubAgentAccount(id: $id, label: $label) { id } }"): (typeof documents)["mutation CodeHubAccountRename($id: ID!, $label: String!) { renameHubAgentAccount(id: $id, label: $label) { id } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubAccountDefault($id: ID!) { setDefaultHubAgentAccount(id: $id) { id } }"): (typeof documents)["mutation CodeHubAccountDefault($id: ID!) { setDefaultHubAgentAccount(id: $id) { id } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubAccountRemove($id: ID!) { removeHubAgentAccount(id: $id) }"): (typeof documents)["mutation CodeHubAccountRemove($id: ID!) { removeHubAgentAccount(id: $id) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubAccountTest($id: ID!) { testHubAgentAccount(id: $id) { id } }"): (typeof documents)["mutation CodeHubAccountTest($id: ID!) { testHubAgentAccount(id: $id) { id } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeHubAccountCopy($program: AgentThreadLaunchProgram!, $device: ID!, $account: ID, $label: String) {\n    copyAgentSignInToHub(program: $program, device: $device, account: $account, label: $label) { copiedAt }\n  }\n"): (typeof documents)["\n  mutation CodeHubAccountCopy($program: AgentThreadLaunchProgram!, $device: ID!, $account: ID, $label: String) {\n    copyAgentSignInToHub(program: $program, device: $device, account: $account, label: $label) { copiedAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CodeHubAccountKey($program: String!, $key: String!, $account: ID, $label: String) {\n    addHubAgentAccountKey(program: $program, key: $key, account: $account, label: $label) { id }\n  }\n"): (typeof documents)["\n  mutation CodeHubAccountKey($program: String!, $key: String!, $account: ID, $label: String) {\n    addHubAgentAccountKey(program: $program, key: $key, account: $account, label: $label) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription CodeHubAccountSignIn($program: AgentThreadLaunchProgram!, $account: ID, $label: String) {\n    hubAgentSignIn(program: $program, account: $account, label: $label) { session state url code expiresAt }\n  }\n"): (typeof documents)["\n  subscription CodeHubAccountSignIn($program: AgentThreadLaunchProgram!, $account: ID, $label: String) {\n    hubAgentSignIn(program: $program, account: $account, label: $label) { session state url code expiresAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CodeHubAccountSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }"): (typeof documents)["mutation CodeHubAccountSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query ModelProviders { modelUpstreams { name kind place models connectedAt } }"): (typeof documents)["query ModelProviders { modelUpstreams { name kind place models connectedAt } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }"): (typeof documents)["query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }"): (typeof documents)["mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }"): (typeof documents)["mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }"): (typeof documents)["mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryList($after: String) {\n    libraryBooks(after: $after) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n"): (typeof documents)["\n  query LibraryList($after: String) {\n    libraryBooks(after: $after) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryLookup($isbn: String!) {\n    libraryLookup(isbn: $isbn) {\n      isbn\n      title\n      author\n      editionYear\n      pages\n      coverJpeg\n    }\n  }\n"): (typeof documents)["\n  query LibraryLookup($isbn: String!) {\n    libraryLookup(isbn: $isbn) {\n      isbn\n      title\n      author\n      editionYear\n      pages\n      coverJpeg\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibrarySave($input: LibraryBookInput!, $proposalId: String, $tracker: LibraryImportInput) {\n    saveLibraryBook(input: $input, proposalId: $proposalId, tracker: $tracker) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n"): (typeof documents)["\n  mutation LibrarySave($input: LibraryBookInput!, $proposalId: String, $tracker: LibraryImportInput) {\n    saveLibraryBook(input: $input, proposalId: $proposalId, tracker: $tracker) {\n      id\n      revision\n      workId\n      translationId\n      editionId\n      title\n      author\n      written\n      writtenUntil\n      approximate\n      firstPublished\n      origin\n      synopsis\n      translator\n      language\n      translationYear\n      editionYear\n      isbn\n      format\n      placeId\n      spot\n      ownership\n      personId\n      lentOn\n      status\n      finished\n      rating\n      page\n      pages\n      notes\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryScan($model: String!, $kind: String!, $image: String!) {\n    scanLibrary(model: $model, kind: $kind, image: $image) {\n      batchId\n      proposalId\n      bounds\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation LibraryScan($model: String!, $kind: String!, $image: String!) {\n    scanLibrary(model: $model, kind: $kind, image: $image) {\n      batchId\n      proposalId\n      bounds\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryNotes($copyId: String!) {\n    libraryNotes(copyId: $copyId) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n"): (typeof documents)["\n  query LibraryNotes($copyId: String!) {\n    libraryNotes(copyId: $copyId) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryAnnotate($input: LibraryNoteInput!) {\n    addLibraryNote(input: $input) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n"): (typeof documents)["\n  mutation LibraryAnnotate($input: LibraryNoteInput!) {\n    addLibraryNote(input: $input) {\n      id\n      copyId\n      locator\n      passage\n      handwriting\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryDiscard($id: ID!) {\n    rejectExtraction(id: $id) {\n      id\n    }\n  }\n"): (typeof documents)["\n  mutation LibraryDiscard($id: ID!) {\n    rejectExtraction(id: $id) {\n      id\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryPlaces {\n    places {\n      id\n      title\n    }\n  }\n"): (typeof documents)["\n  query LibraryPlaces {\n    places {\n      id\n      title\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryShelf($input: PlaceInput!) {\n    createPlace(input: $input) {\n      id\n      title\n    }\n  }\n"): (typeof documents)["\n  mutation LibraryShelf($input: PlaceInput!) {\n    createPlace(input: $input) {\n      id\n      title\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryResume {\n    extractionProposals(state: PROPOSED) {\n      id\n      owner\n      form\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n"): (typeof documents)["\n  query LibraryResume {\n    extractionProposals(state: PROPOSED) {\n      id\n      owner\n      form\n      fields {\n        name\n        value\n        confidence\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryImportLinks($provider: String!, $account: String!) {\n    libraryImportLinks(provider: $provider, account: $account) {\n      externalId\n      copyId\n    }\n  }\n"): (typeof documents)["\n  query LibraryImportLinks($provider: String!, $account: String!) {\n    libraryImportLinks(provider: $provider, account: $account) {\n      externalId\n      copyId\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryCoverFiles($owner: String!) {\n    attachments(owner: $owner) {\n      id\n      name\n      mediaType\n      key\n      size\n    }\n  }\n"): (typeof documents)["\n  query LibraryCoverFiles($owner: String!) {\n    attachments(owner: $owner) {\n      id\n      name\n      mediaType\n      key\n      size\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryConnections {\n    libraryConnections {\n      id\n      label\n      provider\n      state\n      checked\n      nextRun\n    }\n  }\n"): (typeof documents)["\n  query LibraryConnections {\n    libraryConnections {\n      id\n      label\n      provider\n      state\n      checked\n      nextRun\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryIncoming($account: String!) {\n    libraryIncoming(account: $account) {\n      externalId\n      title\n      author\n      isbn\n      status\n      rating\n      finished\n      released\n    }\n  }\n"): (typeof documents)["\n  query LibraryIncoming($account: String!) {\n    libraryIncoming(account: $account) {\n      externalId\n      title\n      author\n      isbn\n      status\n      rating\n      finished\n      released\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryFilms {\n    libraryFilms {\n      id\n      title\n      released\n      format\n      placeId\n      revision\n      watched\n    }\n  }\n"): (typeof documents)["\n  query LibraryFilms {\n    libraryFilms {\n      id\n      title\n      released\n      format\n      placeId\n      revision\n      watched\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibraryRegions($copyId: String!) {\n    libraryRegions(copyId: $copyId) {\n      batchId\n      copyId\n      placeId\n      bounds\n      ordinal\n      captured\n    }\n  }\n"): (typeof documents)["\n  query LibraryRegions($copyId: String!) {\n    libraryRegions(copyId: $copyId) {\n      batchId\n      copyId\n      placeId\n      bounds\n      ordinal\n      captured\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LibrarySearch($model: String!, $query: String!) {\n    librarySearch(model: $model, query: $query) {\n      copyId\n      locator\n      excerpt\n      score\n    }\n  }\n"): (typeof documents)["\n  query LibrarySearch($model: String!, $query: String!) {\n    librarySearch(model: $model, query: $query) {\n      copyId\n      locator\n      excerpt\n      score\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryFilm($input: LibraryFilmInput!) {\n    saveLibraryFilm(input: $input)\n  }\n"): (typeof documents)["\n  mutation LibraryFilm($input: LibraryFilmInput!) {\n    saveLibraryFilm(input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryConnection($input: LibraryConnectionInput!) {\n    manageLibraryConnection(input: $input) {\n      id\n      code\n    }\n  }\n"): (typeof documents)["\n  mutation LibraryConnection($input: LibraryConnectionInput!) {\n    manageLibraryConnection(input: $input) {\n      id\n      code\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryRemind($input: ReminderRuleInput!) {\n    createReminderRule(input: $input) {\n      id\n    }\n  }\n"): (typeof documents)["\n  mutation LibraryRemind($input: ReminderRuleInput!) {\n    createReminderRule(input: $input) {\n      id\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LibraryCorrect($input: LibraryRegionInput!) {\n    correctLibraryRegion(input: $input)\n  }\n"): (typeof documents)["\n  mutation LibraryCorrect($input: LibraryRegionInput!) {\n    correctLibraryRegion(input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LinkDevices {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n      sentBytes\n      receivedBytes\n      lastHandshake\n    }\n  }\n"): (typeof documents)["\n  query LinkDevices {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n      sentBytes\n      receivedBytes\n      lastHandshake\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LinkDevicesWithPresence {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n    }\n  }\n"): (typeof documents)["\n  query LinkDevicesWithPresence {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      lastPresent\n      streams\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LinkDevicesBasic {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      streams\n    }\n  }\n"): (typeof documents)["\n  query LinkDevicesBasic {\n    linkDevices {\n      key\n      fingerprint\n      name\n      address\n      path\n      relay\n      expiresAt\n      streams\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation OpenInternetExit($target: String!, $caller: String!) {\n    openInternetExit(target: $target, caller: $caller)\n  }\n"): (typeof documents)["\n  mutation OpenInternetExit($target: String!, $caller: String!) {\n    openInternetExit(target: $target, caller: $caller)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LinkRelay {\n    linkRelay {\n      relay {\n        name\n        nodes\n        kind\n      }\n      next {\n        name\n        nodes\n        kind\n      }\n      moveStartedAt\n    }\n  }\n"): (typeof documents)["\n  query LinkRelay {\n    linkRelay {\n      relay {\n        name\n        nodes\n        kind\n      }\n      next {\n        name\n        nodes\n        kind\n      }\n      moveStartedAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateLinkInvite($name: String!) {\n    createLinkInvite(name: $name) {\n      invite\n      expiresAt\n    }\n  }\n"): (typeof documents)["\n  mutation CreateLinkInvite($name: String!) {\n    createLinkInvite(name: $name) {\n      invite\n      expiresAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RevokeLinkDevice($key: String!) {\n    revokeLinkDevice(key: $key)\n  }\n"): (typeof documents)["\n  mutation RevokeLinkDevice($key: String!) {\n    revokeLinkDevice(key: $key)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateComputerInstall($name: String!) {\n    createComputerInstall(name: $name) {\n      invite\n      claim\n      expiresAt\n    }\n  }\n"): (typeof documents)["\n  mutation CreateComputerInstall($name: String!) {\n    createComputerInstall(name: $name) {\n      invite\n      claim\n      expiresAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceMetrics($id: ID!, $range: MetricRange!) {\n    device(id: $id) {\n      id\n      metricsSource\n      gpus {\n        index\n        name\n        vendor\n        hasVram\n      }\n      batteries {\n        name\n        state\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n      storage {\n        drives {\n          name\n          kind\n          sizeBytes\n          mounted\n          mounts {\n            path\n            usedBytes\n            sizeBytes\n            percent\n          }\n          readBps\n          writeBps\n          busyPercent\n        }\n      }\n      metrics(range: $range) {\n        kind\n        label\n        gpuIndex\n        points {\n          at\n          value\n          min\n          max\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceMetrics($id: ID!, $range: MetricRange!) {\n    device(id: $id) {\n      id\n      metricsSource\n      gpus {\n        index\n        name\n        vendor\n        hasVram\n      }\n      batteries {\n        name\n        state\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n      storage {\n        drives {\n          name\n          kind\n          sizeBytes\n          mounted\n          mounts {\n            path\n            usedBytes\n            sizeBytes\n            percent\n          }\n          readBps\n          writeBps\n          busyPercent\n        }\n      }\n      metrics(range: $range) {\n        kind\n        label\n        gpuIndex\n        points {\n          at\n          value\n          min\n          max\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription MetricsAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      at\n      samples {\n        kind\n        label\n        value\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription MetricsAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      at\n      samples {\n        kind\n        label\n        value\n      }\n      readings {\n        at\n        cpuPercent\n        memoryPercent\n        diskPercent\n        diskMount\n        otherDrives\n        vramPercent\n        vramGpu {\n          index\n          name\n          vendor\n          hasVram\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DaemonStatus($id: ID!) {\n    device(id: $id) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n      readings {\n        at\n      }\n    }\n  }\n"): (typeof documents)["\n  query DaemonStatus($id: ID!) {\n    device(id: $id) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n      readings {\n        at\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RecoverExpiredDaemon($deviceId: ID!) {\n    recoverExpiredDaemon(deviceId: $deviceId) { code expiresAt }\n  }\n"): (typeof documents)["\n  mutation RecoverExpiredDaemon($deviceId: ID!) {\n    recoverExpiredDaemon(deviceId: $deviceId) { code expiresAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation EnrolDaemon($deviceId: ID!) {\n    enrolDaemon(deviceId: $deviceId) {\n      code\n      expiresAt\n    }\n  }\n"): (typeof documents)["\n  mutation EnrolDaemon($deviceId: ID!) {\n    enrolDaemon(deviceId: $deviceId) {\n      code\n      expiresAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RevokeDaemonToken($deviceId: ID!) {\n    revokeDaemonToken(deviceId: $deviceId) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n    }\n  }\n"): (typeof documents)["\n  mutation RevokeDaemonToken($deviceId: ID!) {\n    revokeDaemonToken(deviceId: $deviceId) {\n      id\n      metricsSource\n      metricsStale\n      daemonVersion\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetDaemonNeed($deviceId: ID!, $need: DaemonNeed) {\n    setDaemonNeed(deviceId: $deviceId, need: $need) {\n      id\n      daemonNeed\n    }\n  }\n"): (typeof documents)["\n  mutation SetDaemonNeed($deviceId: ID!, $need: DaemonNeed) {\n    setDaemonNeed(deviceId: $deviceId, need: $need) {\n      id\n      daemonNeed\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription BatteryChargesAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription BatteryChargesAdded {\n    metricsAdded(deviceId: null) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription ContainerSamplesAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription ContainerSamplesAdded($deviceId: ID!) {\n    metricsAdded(deviceId: $deviceId) {\n      deviceId\n      samples {\n        kind\n        label\n        value\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceStorageReport($id: ID!) {\n    device(id: $id) {\n      storage { folderIds savedFolderIds folderPaths report { sampledAt dockerMount folders { id path mount bytes } } }\n    }\n  }\n"): (typeof documents)["\n  query DeviceStorageReport($id: ID!) {\n    device(id: $id) {\n      storage { folderIds savedFolderIds folderPaths report { sampledAt dockerMount folders { id path mount bytes } } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query BrowseStorageFolders($id: ID!, $parent: String, $offset: Int!) {\n    device(id: $id) {\n      storageDirectory(parentId: $parent, offset: $offset) {\n        path more children { id path }\n      }\n    }\n  }\n"): (typeof documents)["\n  query BrowseStorageFolders($id: ID!, $parent: String, $offset: Int!) {\n    device(id: $id) {\n      storageDirectory(parentId: $parent, offset: $offset) {\n        path more children { id path }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SaveStorageFolders($deviceId: ID!, $folderIds: [String!]) {\n    setStorageFolders(deviceId: $deviceId, folderIds: $folderIds)\n  }\n"): (typeof documents)["\n  mutation SaveStorageFolders($deviceId: ID!, $folderIds: [String!]) {\n    setStorageFolders(deviceId: $deviceId, folderIds: $folderIds)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CopyFields on ModelCopy {\n    id\n    place {\n      kind\n      id\n      name\n    }\n    address\n    origin\n    format\n    quantisation\n    repository\n    speed { low high basis }\n    pool { worker localLayers peerLayers remoteBytes measuredTps }\n    sizeBytes\n    fileCount\n    state\n    progress {\n      bytes\n      totalBytes\n      bytesPerSecond\n      secondsLeft\n    }\n    reason\n    load {\n      state\n      idleSeconds\n      pinned\n      readAt\n    }\n    createdAt\n  }\n"): (typeof documents)["\n  fragment CopyFields on ModelCopy {\n    id\n    place {\n      kind\n      id\n      name\n    }\n    address\n    origin\n    format\n    quantisation\n    repository\n    speed { low high basis }\n    pool { worker localLayers peerLayers remoteBytes measuredTps }\n    sizeBytes\n    fileCount\n    state\n    progress {\n      bytes\n      totalBytes\n      bytesPerSecond\n      secondsLeft\n    }\n    reason\n    load {\n      state\n      idleSeconds\n      pinned\n      readAt\n    }\n    createdAt\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelCopies {\n    modelCopies {\n      ...CopyFields\n    }\n  }\n"): (typeof documents)["\n  query HostingModelCopies {\n    modelCopies {\n      ...CopyFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ModelPullChoices {\n    devicePolicies {\n      device {\n        id\n        name\n      }\n      takesModelWork\n      stopReason\n    }\n    libraryModels {\n      variants {\n        address\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n"): (typeof documents)["\n  query ModelPullChoices {\n    devicePolicies {\n      device {\n        id\n        name\n      }\n      takesModelWork\n      stopReason\n    }\n    libraryModels {\n      variants {\n        address\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingPullModel($deviceId: ID!, $model: String!) {\n    pullModel(deviceId: $deviceId, model: $model) {\n      ...CopyFields\n    }\n  }\n"): (typeof documents)["\n  mutation HostingPullModel($deviceId: ID!, $model: String!) {\n    pullModel(deviceId: $deviceId, model: $model) {\n      ...CopyFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingRemoveModelCopy($id: ID!) {\n    removeModelCopy(id: $id) {\n      ...CopyFields\n    }\n  }\n"): (typeof documents)["\n  mutation HostingRemoveModelCopy($id: ID!) {\n    removeModelCopy(id: $id) {\n      ...CopyFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelKeepJob($id: ID!) {\n    job(id: $id) {\n      job { id kind type deviceId state reason endedAt }\n    }\n  }\n"): (typeof documents)["\n  query HostingModelKeepJob($id: ID!) {\n    job(id: $id) {\n      job { id kind type deviceId state reason endedAt }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingKeepModelCopy($id: ID!, $keep: ModelKeepInput!) {\n    keepModelCopy(id: $id, keep: $keep)\n  }\n"): (typeof documents)["\n  mutation HostingKeepModelCopy($id: ID!, $keep: ModelKeepInput!) {\n    keepModelCopy(id: $id, keep: $keep)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingFoundModels {\n    foundModels {\n      found\n      place {\n        kind\n        id\n        name\n      }\n      tool\n      name\n      format\n      fileCount\n      sizeBytes\n      speed { low high basis }\n      usable\n      readAt\n    }\n  }\n"): (typeof documents)["\n  query HostingFoundModels {\n    foundModels {\n      found\n      place {\n        kind\n        id\n        name\n      }\n      tool\n      name\n      format\n      fileCount\n      sizeBytes\n      speed { low high basis }\n      usable\n      readAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingFindModels($deviceId: ID!) {\n    findModels(deviceId: $deviceId)\n  }\n"): (typeof documents)["\n  mutation HostingFindModels($deviceId: ID!) {\n    findModels(deviceId: $deviceId)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelScanTargets {\n    devicePolicies {\n      device { id name }\n      stopReason\n    }\n  }\n"): (typeof documents)["\n  query HostingModelScanTargets {\n    devicePolicies {\n      device { id name }\n      stopReason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelScan($id: ID!) {\n    job(id: $id) { job { id type state endedAt } }\n  }\n"): (typeof documents)["\n  query HostingModelScan($id: ID!) {\n    job(id: $id) { job { id type state endedAt } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingUseFoundModel($deviceId: ID!, $found: String!) {\n    useFoundModel(deviceId: $deviceId, found: $found) {\n      ...CopyFields\n    }\n  }\n"): (typeof documents)["\n  mutation HostingUseFoundModel($deviceId: ID!, $found: String!) {\n    useFoundModel(deviceId: $deviceId, found: $found) {\n      ...CopyFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingValidateModelCopy($id: ID!) {\n    validateModelCopy(id: $id) { id state reason }\n  }\n"): (typeof documents)["\n  mutation HostingValidateModelCopy($id: ID!) {\n    validateModelCopy(id: $id) { id state reason }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelCombinations {\n    modelCombinations { copyId deviceId runtime version backend state validatedAt }\n  }\n"): (typeof documents)["\n  query HostingModelCombinations {\n    modelCombinations { copyId deviceId runtime version backend state validatedAt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelHubSearch($text: String!, $scope: ModelHubScope!, $sort: ModelHubSort!, $first: Int!) {\n    modelHubSearch(text: $text, scope: $scope, sort: $sort, first: $first) {\n      repositories {\n        repository\n        organisation\n        approved\n        featured\n        formats\n        downloads\n        likes\n        task\n        baseModel\n        licence\n        createdAt\n      }\n      readAt\n      organisationsLeftOut\n    }\n  }\n"): (typeof documents)["\n  query HostingModelHubSearch($text: String!, $scope: ModelHubScope!, $sort: ModelHubSort!, $first: Int!) {\n    modelHubSearch(text: $text, scope: $scope, sort: $sort, first: $first) {\n      repositories {\n        repository\n        organisation\n        approved\n        featured\n        formats\n        downloads\n        likes\n        task\n        baseModel\n        licence\n        createdAt\n      }\n      readAt\n      organisationsLeftOut\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelHubSettings {\n    featuredModelRepositories\n    modelHubCommunitySearch\n    libraryModels {\n      name\n      sourceRepositories\n    }\n  }\n"): (typeof documents)["\n  query HostingModelHubSettings {\n    featuredModelRepositories\n    modelHubCommunitySearch\n    libraryModels {\n      name\n      sourceRepositories\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelSourcePolicy {\n    approvedModelSources\n    modelPublisherApproval\n  }\n"): (typeof documents)["\n  query HostingModelSourcePolicy {\n    approvedModelSources\n    modelPublisherApproval\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingSetModelHubCommunity($on: Boolean!) {\n    setModelHubCommunitySearch(on: $on)\n  }\n"): (typeof documents)["\n  mutation HostingSetModelHubCommunity($on: Boolean!) {\n    setModelHubCommunitySearch(on: $on)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HostingAddLibraryModel($repository: String!, $confirmUntrusted: Boolean!, $name: String) {\n    addLibraryModel(repository: $repository, confirmUntrusted: $confirmUntrusted, name: $name) {\n      name\n    }\n  }\n"): (typeof documents)["\n  mutation HostingAddLibraryModel($repository: String!, $confirmUntrusted: Boolean!, $name: String) {\n    addLibraryModel(repository: $repository, confirmUntrusted: $confirmUntrusted, name: $name) {\n      name\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingLibrary {\n    libraryModels {\n      name\n      family\n      parameterCount\n      contextLength\n      capabilities\n      licence\n      publisher\n      aliases\n      variants {\n        address\n        tag\n        format\n        quantisation\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n"): (typeof documents)["\n  query HostingLibrary {\n    libraryModels {\n      name\n      family\n      parameterCount\n      contextLength\n      capabilities\n      licence\n      publisher\n      aliases\n      variants {\n        address\n        tag\n        format\n        quantisation\n        referenceSpeed { low high basis }\n        sizeBytes\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingLibraryModel($name: String!) {\n    libraryModel(name: $name) {\n      name\n      variants {\n        address\n        sourceRepository\n        revision\n        files { path sizeBytes sha256 }\n      }\n    }\n  }\n"): (typeof documents)["\n  query HostingLibraryModel($name: String!) {\n    libraryModel(name: $name) {\n      name\n      variants {\n        address\n        sourceRepository\n        revision\n        files { path sizeBytes sha256 }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelFits($model: String!, $filter: ModelFitFilter) {\n    modelFits(model: $model, filter: $filter) {\n      variant\n      address\n      place {\n        kind\n        id\n        name\n      }\n      state\n      placement\n      backend\n      contextTokens\n      largestContext\n      speed { low high basis }\n      sizeBytes\n      neededBytes\n      usableBytes\n      reason\n    }\n  }\n"): (typeof documents)["\n  query HostingModelFits($model: String!, $filter: ModelFitFilter) {\n    modelFits(model: $model, filter: $filter) {\n      variant\n      address\n      place {\n        kind\n        id\n        name\n      }\n      state\n      placement\n      backend\n      contextTokens\n      largestContext\n      speed { low high basis }\n      sizeBytes\n      neededBytes\n      usableBytes\n      reason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelEndpointMachines {\n    devicePolicies { device { id name } }\n  }\n"): (typeof documents)["\n  query HostingModelEndpointMachines {\n    devicePolicies { device { id name } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query HostingModelEndpoint($device: ID!, $target: String!) {\n    device(id: $device) { id name os }\n    libraryModel(name: $target) { name aliases variants { tag address } }\n    modelAddressModels {\n      id\n      anima {\n        alias\n        variants { tag copies { node { id } load } }\n      }\n    }\n  }\n"): (typeof documents)["\n  query HostingModelEndpoint($device: ID!, $target: String!) {\n    device(id: $device) { id name os }\n    libraryModel(name: $target) { name aliases variants { tag address } }\n    modelAddressModels {\n      id\n      anima {\n        alias\n        variants { tag copies { node { id } load } }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n    query PhoneCodeAttention {\n      agentThreads(state: \"needs_you\", first: 10) {\n        nodes { id }\n      }\n    }\n  "): (typeof documents)["\n    query PhoneCodeAttention {\n      agentThreads(state: \"needs_you\", first: 10) {\n        nodes { id }\n      }\n    }\n  "];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment DeliveryFields on Delivery {\n    id\n    channelId\n    kind\n    at\n    ok\n    reason\n    code\n  }\n"): (typeof documents)["\n  fragment DeliveryFields on Delivery {\n    id\n    channelId\n    kind\n    at\n    ok\n    reason\n    code\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment NotificationChannelFields on NotificationChannel {\n    id\n    name\n    kind\n    onByDefault\n    settings {\n      __typename\n      ... on WebhookSettings {\n        origin\n        method\n        headerNames\n      }\n      ... on NtfySettings {\n        server\n        priority\n        tokenStored\n      }\n      ... on EmailSettings {\n        host\n        port\n        security\n        username\n        from\n        to\n        passwordStored\n      }\n      ... on AppriseSettings {\n        server\n        mode\n        tags\n      }\n    }\n    template {\n      title\n      body\n    }\n    lastDelivery {\n      ...DeliveryFields\n    }\n  }\n"): (typeof documents)["\n  fragment NotificationChannelFields on NotificationChannel {\n    id\n    name\n    kind\n    onByDefault\n    settings {\n      __typename\n      ... on WebhookSettings {\n        origin\n        method\n        headerNames\n      }\n      ... on NtfySettings {\n        server\n        priority\n        tokenStored\n      }\n      ... on EmailSettings {\n        host\n        port\n        security\n        username\n        from\n        to\n        passwordStored\n      }\n      ... on AppriseSettings {\n        server\n        mode\n        tags\n      }\n    }\n    template {\n      title\n      body\n    }\n    lastDelivery {\n      ...DeliveryFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment NotificationSettingsFields on NotificationSettings {\n    certificateDays\n    template {\n      title\n      body\n    }\n    placeholders\n  }\n"): (typeof documents)["\n  fragment NotificationSettingsFields on NotificationSettings {\n    certificateDays\n    template {\n      title\n      body\n    }\n    placeholders\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query NotificationChannels {\n    notificationChannels {\n      ...NotificationChannelFields\n    }\n  }\n"): (typeof documents)["\n  query NotificationChannels {\n    notificationChannels {\n      ...NotificationChannelFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query NotificationSettings {\n    notificationSettings {\n      ...NotificationSettingsFields\n    }\n  }\n"): (typeof documents)["\n  query NotificationSettings {\n    notificationSettings {\n      ...NotificationSettingsFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateNotificationChannel($input: NotificationChannelInput!) {\n    createNotificationChannel(input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n"): (typeof documents)["\n  mutation CreateNotificationChannel($input: NotificationChannelInput!) {\n    createNotificationChannel(input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation UpdateNotificationChannel($id: ID!, $input: NotificationChannelInput!) {\n    updateNotificationChannel(id: $id, input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n"): (typeof documents)["\n  mutation UpdateNotificationChannel($id: ID!, $input: NotificationChannelInput!) {\n    updateNotificationChannel(id: $id, input: $input) {\n      ...NotificationChannelFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeleteNotificationChannel($id: ID!) {\n    deleteNotificationChannel(id: $id)\n  }\n"): (typeof documents)["\n  mutation DeleteNotificationChannel($id: ID!) {\n    deleteNotificationChannel(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SendTestNotification($id: ID!) {\n    sendTestNotification(id: $id) {\n      ...DeliveryFields\n    }\n  }\n"): (typeof documents)["\n  mutation SendTestNotification($id: ID!) {\n    sendTestNotification(id: $id) {\n      ...DeliveryFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetNotificationSettings($input: NotificationSettingsInput!) {\n    setNotificationSettings(input: $input) {\n      ...NotificationSettingsFields\n    }\n  }\n"): (typeof documents)["\n  mutation SetNotificationSettings($input: NotificationSettingsInput!) {\n    setNotificationSettings(input: $input) {\n      ...NotificationSettingsFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceOsUpdateStatus($deviceId: ID!) {\n    deviceOsUpdate(deviceId: $deviceId)\n  }\n"): (typeof documents)["\n  query DeviceOsUpdateStatus($deviceId: ID!) {\n    deviceOsUpdate(deviceId: $deviceId)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeviceOsUpdateRequest($deviceId: ID!, $action: OsUpdateAction!, $confirmed: Boolean!, $reviewRevision: String) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: { action: $action, confirmed: $confirmed, reviewRevision: $reviewRevision })\n  }\n"): (typeof documents)["\n  mutation DeviceOsUpdateRequest($deviceId: ID!, $action: OsUpdateAction!, $confirmed: Boolean!, $reviewRevision: String) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: { action: $action, confirmed: $confirmed, reviewRevision: $reviewRevision })\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeviceOsUpdateWindow($deviceId: ID!, $input: OsUpdateRequest!) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: $input)\n  }\n"): (typeof documents)["\n  mutation DeviceOsUpdateWindow($deviceId: ID!, $input: OsUpdateRequest!) {\n    requestDeviceOsUpdate(deviceId: $deviceId, input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment ActivityPage on CommitConnection {\n    activity { partial days { date count } }\n    edges { node { sha committedAt } }\n    pageInfo { hasNextPage }\n    read { stale at }\n  }\n"): (typeof documents)["\n  fragment ActivityPage on CommitConnection {\n    activity { partial days { date count } }\n    edges { node { sha committedAt } }\n    pageInfo { hasNextPage }\n    read { stale at }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LegacyActivity($repository: ID!) {\n    commits(repository: $repository, first: 100) {\n      edges { node { sha committedAt } }\n      pageInfo { hasNextPage }\n      read { stale at }\n    }\n  }\n"): (typeof documents)["\n  query LegacyActivity($repository: ID!) {\n    commits(repository: $repository, first: 100) {\n      edges { node { sha committedAt } }\n      pageInfo { hasNextPage }\n      read { stale at }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectActivity($a: ID!, $b: ID!, $c: ID!, $d: ID!, $second: Boolean!, $third: Boolean!, $fourth: Boolean!) {\n    a: commits(repository: $a, first: 1) { ...ActivityPage }\n    b: commits(repository: $b, first: 1) @include(if: $second) { ...ActivityPage }\n    c: commits(repository: $c, first: 1) @include(if: $third) { ...ActivityPage }\n    d: commits(repository: $d, first: 1) @include(if: $fourth) { ...ActivityPage }\n  }\n"): (typeof documents)["\n  query ProjectActivity($a: ID!, $b: ID!, $c: ID!, $d: ID!, $second: Boolean!, $third: Boolean!, $fourth: Boolean!) {\n    a: commits(repository: $a, first: 1) { ...ActivityPage }\n    b: commits(repository: $b, first: 1) @include(if: $second) { ...ActivityPage }\n    c: commits(repository: $c, first: 1) @include(if: $third) { ...ActivityPage }\n    d: commits(repository: $d, first: 1) @include(if: $fourth) { ...ActivityPage }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment ResourceFields on ProjectResource {\n    id\n    kind\n    state\n    foundAt\n    confirmedAt\n    evidence {\n      sign\n      path\n    }\n  }\n"): (typeof documents)["\n  fragment ResourceFields on ProjectResource {\n    id\n    kind\n    state\n    foundAt\n    confirmedAt\n    evidence {\n      sign\n      path\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment ProjectFields on Project {\n    id\n    slug\n    name\n    subjectKey\n    syncedAt\n    repositories {\n      id\n      fullName\n      url\n      defaultBranch\n      private\n      archived\n      fork\n      description\n      leftOut\n      gone\n      primaryLanguage\n      stars\n      sizeKib\n      lastCommitAt\n      commitCount\n      createdAt\n    }\n    resources {\n      ...ResourceFields\n    }\n  }\n"): (typeof documents)["\n  fragment ProjectFields on Project {\n    id\n    slug\n    name\n    subjectKey\n    syncedAt\n    repositories {\n      id\n      fullName\n      url\n      defaultBranch\n      private\n      archived\n      fork\n      description\n      leftOut\n      gone\n      primaryLanguage\n      stars\n      sizeKib\n      lastCommitAt\n      commitCount\n      createdAt\n    }\n    resources {\n      ...ResourceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment PreviewSizes on Project {\n    repositories {\n      id\n      preview {\n        mediaType\n        byteSize\n      }\n    }\n  }\n"): (typeof documents)["\n  fragment PreviewSizes on Project {\n    repositories {\n      id\n      preview {\n        mediaType\n        byteSize\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Projects($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n          ...PreviewSizes\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n"): (typeof documents)["\n  query Projects($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n          ...PreviewSizes\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectsPlain($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n"): (typeof documents)["\n  query ProjectsPlain($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {\n    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {\n      languages\n      edges {\n        node {\n          ...ProjectFields\n        }\n      }\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Project($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n"): (typeof documents)["\n  query Project($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectPlain($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n    }\n  }\n"): (typeof documents)["\n  query ProjectPlain($slug: String!) {\n    project(slug: $slug) {\n      ...ProjectFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectPreview($slug: String!) {\n    project(slug: $slug) {\n      id\n      repositories {\n        id\n        preview {\n          mediaType\n          data\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query ProjectPreview($slug: String!) {\n    project(slug: $slug) {\n      id\n      repositories {\n        id\n        preview {\n          mediaType\n          data\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LeaveOutRepository($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n"): (typeof documents)["\n  mutation LeaveOutRepository($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation LeaveOutRepositoryPlain($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n"): (typeof documents)["\n  mutation LeaveOutRepositoryPlain($id: ID!) {\n    leaveOutRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RestoreRepository($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n"): (typeof documents)["\n  mutation RestoreRepository($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n      ...PreviewSizes\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RestoreRepositoryPlain($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n"): (typeof documents)["\n  mutation RestoreRepositoryPlain($id: ID!) {\n    restoreRepository(id: $id) {\n      ...ProjectFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ConfirmProjectResource($id: ID!) {\n    confirmProjectResource(id: $id) {\n      ...ResourceFields\n    }\n  }\n"): (typeof documents)["\n  mutation ConfirmProjectResource($id: ID!) {\n    confirmProjectResource(id: $id) {\n      ...ResourceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation QueueProjectSourceBuild($input: SourceBuildInput!) {\n    queueSourceBuild(input: $input) { id state attempt reason }\n  }\n"): (typeof documents)["\n  mutation QueueProjectSourceBuild($input: SourceBuildInput!) {\n    queueSourceBuild(input: $input) { id state attempt reason }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectSourceBuildRecovery($input: SourceBuildInput!) {\n    me { id }\n    sourceBuildRecovery(input: $input) { id state attempt }\n  }\n"): (typeof documents)["\n  query ProjectSourceBuildRecovery($input: SourceBuildInput!) {\n    me { id }\n    sourceBuildRecovery(input: $input) { id state attempt }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectSourceBuildStatus($id: ID!) {\n    me { id }\n    sourceBuild(id: $id) { id state attempt reason }\n  }\n"): (typeof documents)["\n  query ProjectSourceBuildStatus($id: ID!) {\n    me { id }\n    sourceBuild(id: $id) { id state attempt reason }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectBuildPlacement($project: ID!) {\n    projectBuildPlacement(project: $project) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n"): (typeof documents)["\n  query ProjectBuildPlacement($project: ID!) {\n    projectBuildPlacement(project: $project) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetProjectBuildPin($project: ID!, $device: ID) {\n    setProjectBuildPin(project: $project, device: $device) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n"): (typeof documents)["\n  mutation SetProjectBuildPin($project: ID!, $device: ID) {\n    setProjectBuildPin(project: $project, device: $device) {\n      pinned { id name target privateCheckout }\n      candidates { id name target privateCheckout }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation QueueProjectDesktopBuild($input: ProjectRecipeBuildInput!) {\n    queueProjectBuild(input: $input) { id state attempt deviceId placement reason createdAt build { recipe commit target version } }\n  }\n"): (typeof documents)["\n  mutation QueueProjectDesktopBuild($input: ProjectRecipeBuildInput!) {\n    queueProjectBuild(input: $input) { id state attempt deviceId placement reason createdAt build { recipe commit target version } }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectBuildList($project: ID!, $first: Int!, $after: String) {\n    jobs(projectId: $project, first: $first, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      nodes { id projectId repository type state attempt deviceId placement reason createdAt claimedAt endedAt build { recipe commit target version } }\n    }\n  }\n"): (typeof documents)["\n  query ProjectBuildList($project: ID!, $first: Int!, $after: String) {\n    jobs(projectId: $project, first: $first, after: $after) {\n      pageInfo { hasNextPage endCursor }\n      nodes { id projectId repository type state attempt deviceId placement reason createdAt claimedAt endedAt build { recipe commit target version } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectBuildLog($id: ID!) {\n    job(id: $id) { job { id projectId type attempt } log }\n  }\n"): (typeof documents)["\n  query ProjectBuildLog($id: ID!) {\n    job(id: $id) { job { id projectId type attempt } log }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeCodeDirectory($repository: ID!, $ref: String, $path: String, $fresh: Boolean) {\n    codeDirectory(repository: $repository, ref: $ref, path: $path, fresh: $fresh) {\n      ref\n      path\n      entries {\n        name\n        path\n        kind\n        size\n      }\n      partial\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeCodeDirectory($repository: ID!, $ref: String, $path: String, $fresh: Boolean) {\n    codeDirectory(repository: $repository, ref: $ref, path: $path, fresh: $fresh) {\n      ref\n      path\n      entries {\n        name\n        path\n        kind\n        size\n      }\n      partial\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeCodeFile($repository: ID!, $ref: String, $path: String!) {\n    codeFile(repository: $repository, ref: $ref, path: $path) {\n      path\n      name\n      size\n      content\n      text\n      url\n    }\n  }\n"): (typeof documents)["\n  query ForgeCodeFile($repository: ID!, $ref: String, $path: String!) {\n    codeFile(repository: $repository, ref: $ref, path: $path) {\n      path\n      name\n      size\n      content\n      text\n      url\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment ForgeReadFields on ForgeRead {\n    at\n    stale\n    problem\n  }\n"): (typeof documents)["\n  fragment ForgeReadFields on ForgeRead {\n    at\n    stale\n    problem\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment ForgePageFields on PageInfo {\n    hasNextPage\n    endCursor\n  }\n"): (typeof documents)["\n  fragment ForgePageFields on PageInfo {\n    hasNextPage\n    endCursor\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CommitChecksFields on CommitChecks {\n    state\n    passed\n    failed\n    pending\n    failing\n  }\n"): (typeof documents)["\n  fragment CommitChecksFields on CommitChecks {\n    state\n    passed\n    failed\n    pending\n    failing\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ProjectAccess($slug: String!) {\n    project(slug: $slug) {\n      repositories {\n        id\n        access\n      }\n    }\n  }\n"): (typeof documents)["\n  query ProjectAccess($slug: String!) {\n    project(slug: $slug) {\n      repositories {\n        id\n        access\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query SharedProjectGroups {\n    projectGroups { id name projectIds }\n  }\n"): (typeof documents)["\n  query SharedProjectGroups {\n    projectGroups { id name projectIds }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateSharedProjectGroup($name: String!, $projects: [ID!]!) {\n    createProjectGroup(name: $name, projects: $projects) { id }\n  }\n"): (typeof documents)["\n  mutation CreateSharedProjectGroup($name: String!, $projects: [ID!]!) {\n    createProjectGroup(name: $name, projects: $projects) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RenameSharedProjectGroup($id: ID!, $name: String!) {\n    renameProjectGroup(id: $id, name: $name) { id }\n  }\n"): (typeof documents)["\n  mutation RenameSharedProjectGroup($id: ID!, $name: String!) {\n    renameProjectGroup(id: $id, name: $name) { id }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation MoveSharedProjects($projects: [ID!]!, $group: ID) {\n    setProjectsGroup(projects: $projects, group: $group)\n  }\n"): (typeof documents)["\n  mutation MoveSharedProjects($projects: [ID!]!, $group: ID) {\n    setProjectsGroup(projects: $projects, group: $group)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeleteSharedProjectGroup($id: ID!) {\n    deleteProjectGroup(id: $id)\n  }\n"): (typeof documents)["\n  mutation DeleteSharedProjectGroup($id: ID!) {\n    deleteProjectGroup(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ImportDeviceProjectGroup($input: ProjectGroupImportInput!) {\n    importProjectGroup(input: $input)\n  }\n"): (typeof documents)["\n  mutation ImportDeviceProjectGroup($input: ProjectGroupImportInput!) {\n    importProjectGroup(input: $input)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment CommitFields on Commit {\n    sha\n    parents\n    title\n    authorName\n    authorLogin\n    committedAt\n    url\n  }\n"): (typeof documents)["\n  fragment CommitFields on Commit {\n    sha\n    parents\n    title\n    authorName\n    authorLogin\n    committedAt\n    url\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeDiff($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha diff { files { path status additions deletions patch truncated } truncated read { at stale } } } }\n    }\n  }\n"): (typeof documents)["\n  query ForgeDiff($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha diff { files { path status additions deletions patch truncated } truncated read { at stale } } } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeCommitDetail($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha message checks { ...CommitChecksFields } } }\n    }\n  }\n"): (typeof documents)["\n  query ForgeCommitDetail($repository: ID!, $sha: String!) {\n    commits(repository: $repository, ref: $sha, first: 1) {\n      edges { node { sha message checks { ...CommitChecksFields } } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeCommits($repository: ID!, $ref: String, $after: String, $fresh: Boolean) {\n    commits(repository: $repository, ref: $ref, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...CommitFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeCommits($repository: ID!, $ref: String, $after: String, $fresh: Boolean) {\n    commits(repository: $repository, ref: $ref, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...CommitFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeBranches($repository: ID!, $after: String, $fresh: Boolean) {\n    branches(repository: $repository, first: 100, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          name\n          sha\n          protected\n          default\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeBranches($repository: ID!, $after: String, $fresh: Boolean) {\n    branches(repository: $repository, first: 100, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          name\n          sha\n          protected\n          default\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeReleases($repository: ID!, $after: String, $fresh: Boolean) {\n    repositoryReleases(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          id\n          tag\n          name\n          draft\n          prerelease\n          publishedAt\n          createdAt\n          url\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeReleases($repository: ID!, $after: String, $fresh: Boolean) {\n    repositoryReleases(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          id\n          tag\n          name\n          draft\n          prerelease\n          publishedAt\n          createdAt\n          url\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment PullRequestFields on PullRequest {\n    repository\n    number\n    title\n    state\n    draft\n    authorLogin\n    headBranch\n    headSha\n    baseBranch\n    fromFork\n    headRepository\n    labels\n    updatedAt\n    url\n    mergeability {\n      state\n      canMerge\n    }\n    checks {\n      ...CommitChecksFields\n    }\n  }\n"): (typeof documents)["\n  fragment PullRequestFields on PullRequest {\n    repository\n    number\n    title\n    state\n    draft\n    authorLogin\n    headBranch\n    headSha\n    baseBranch\n    fromFork\n    headRepository\n    labels\n    updatedAt\n    url\n    mergeability {\n      state\n      canMerge\n    }\n    checks {\n      ...CommitChecksFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment IssueFields on Issue {\n    repository\n    number\n    title\n    open\n    closeReason\n    authorLogin\n    labels\n    assignees\n    comments\n    updatedAt\n    url\n    body\n    bodyCut\n  }\n"): (typeof documents)["\n  fragment IssueFields on Issue {\n    repository\n    number\n    title\n    open\n    closeReason\n    authorLogin\n    labels\n    assignees\n    comments\n    updatedAt\n    url\n    body\n    bodyCut\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment IssueCommentFields on IssueComment {\n    id\n    authorLogin\n    body\n    bodyCut\n    createdAt\n    url\n  }\n"): (typeof documents)["\n  fragment IssueCommentFields on IssueComment {\n    id\n    authorLogin\n    body\n    bodyCut\n    createdAt\n    url\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment WorkflowRunFields on WorkflowRun {\n    repository\n    id\n    name\n    runNumber\n    event\n    status\n    conclusion\n    branch\n    headSha\n    commitTitle\n    actorLogin\n    fromFork\n    createdAt\n    url\n    rerunnable\n    failedJobsRerunnable\n    cancellable\n  }\n"): (typeof documents)["\n  fragment WorkflowRunFields on WorkflowRun {\n    repository\n    id\n    name\n    runNumber\n    event\n    status\n    conclusion\n    branch\n    headSha\n    commitTitle\n    actorLogin\n    fromFork\n    createdAt\n    url\n    rerunnable\n    failedJobsRerunnable\n    cancellable\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgePullRequests($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    pullRequests(repository: $repository, state: $state, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...PullRequestFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n      mergeMethods\n    }\n  }\n"): (typeof documents)["\n  query ForgePullRequests($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    pullRequests(repository: $repository, state: $state, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...PullRequestFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n      mergeMethods\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeIssues($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    issues(repository: $repository, state: $state, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeIssues($repository: ID!, $state: OpenOrClosed, $after: String, $fresh: Boolean) {\n    issues(repository: $repository, state: $state, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeIssueComments($repository: ID!, $number: Int!, $after: String, $fresh: Boolean) {\n    issueComments(repository: $repository, number: $number, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueCommentFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeIssueComments($repository: ID!, $number: Int!, $after: String, $fresh: Boolean) {\n    issueComments(repository: $repository, number: $number, first: 30, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...IssueCommentFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeWorkflows($repository: ID!, $fresh: Boolean) {\n    workflows(repository: $repository, fresh: $fresh) {\n      id\n      name\n      path\n      active\n    }\n  }\n"): (typeof documents)["\n  query ForgeWorkflows($repository: ID!, $fresh: Boolean) {\n    workflows(repository: $repository, fresh: $fresh) {\n      id\n      name\n      path\n      active\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query ForgeWorkflowRuns($repository: ID!, $after: String, $fresh: Boolean) {\n    workflowRuns(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...WorkflowRunFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"): (typeof documents)["\n  query ForgeWorkflowRuns($repository: ID!, $after: String, $fresh: Boolean) {\n    workflowRuns(repository: $repository, first: 20, after: $after, fresh: $fresh) {\n      edges {\n        node {\n          ...WorkflowRunFields\n        }\n      }\n      pageInfo {\n        ...ForgePageFields\n      }\n      read {\n        ...ForgeReadFields\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeCreateIssue($input: NewIssueInput!) {\n    createIssue(input: $input) {\n      ...IssueFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeCreateIssue($input: NewIssueInput!) {\n    createIssue(input: $input) {\n      ...IssueFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeAddIssueComment($repository: ID!, $number: Int!, $body: String!) {\n    addIssueComment(repository: $repository, number: $number, body: $body) {\n      ...IssueCommentFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeAddIssueComment($repository: ID!, $number: Int!, $body: String!) {\n    addIssueComment(repository: $repository, number: $number, body: $body) {\n      ...IssueCommentFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeSetIssueOpen($repository: ID!, $number: Int!, $open: Boolean!, $reason: IssueCloseReason) {\n    setIssueOpen(repository: $repository, number: $number, open: $open, reason: $reason) {\n      ...IssueFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeSetIssueOpen($repository: ID!, $number: Int!, $open: Boolean!, $reason: IssueCloseReason) {\n    setIssueOpen(repository: $repository, number: $number, open: $open, reason: $reason) {\n      ...IssueFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeMergePullRequest($input: MergePullRequestInput!) {\n    mergePullRequest(input: $input) {\n      ...PullRequestFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeMergePullRequest($input: MergePullRequestInput!) {\n    mergePullRequest(input: $input) {\n      ...PullRequestFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeMergePullRequests($pullRequests: [PullRequestTargetInput!]!, $method: MergeMethod!) {\n    mergePullRequests(pullRequests: $pullRequests, method: $method) {\n      number\n      outcome\n      message\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeMergePullRequests($pullRequests: [PullRequestTargetInput!]!, $method: MergeMethod!) {\n    mergePullRequests(pullRequests: $pullRequests, method: $method) {\n      number\n      outcome\n      message\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeRerunWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeRerunWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeRerunFailedWorkflowJobs($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunFailedWorkflowJobs(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeRerunFailedWorkflowJobs($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    rerunFailedWorkflowJobs(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeCancelWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    cancelWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeCancelWorkflowRun($repository: ID!, $runId: ID!, $expectedHeadSha: String!) {\n    cancelWorkflowRun(repository: $repository, runId: $runId, expectedHeadSha: $expectedHeadSha) {\n      ...WorkflowRunFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ForgeDispatchWorkflow($input: DispatchWorkflowInput!) {\n    dispatchWorkflow(input: $input) {\n      workflowId\n      branch\n      acceptedAt\n    }\n  }\n"): (typeof documents)["\n  mutation ForgeDispatchWorkflow($input: DispatchWorkflowInput!) {\n    dispatchWorkflow(input: $input) {\n      workflowId\n      branch\n      acceptedAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Retention {\n    retention {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n"): (typeof documents)["\n  query Retention {\n    retention {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetRetention($subject: RetentionSubject!, $days: Int!) {\n    setRetention(subject: $subject, days: $days) {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n"): (typeof documents)["\n  mutation SetRetention($subject: RetentionSubject!, $days: Int!) {\n    setRetention(subject: $subject, days: $days) {\n      subject\n      days\n      minDays\n      maxDays\n      defaultDays\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation StartSession($input: StartSessionInput!) {\n    startSession(input: $input) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n      wakeSent\n    }\n  }\n"): (typeof documents)["\n  mutation StartSession($input: StartSessionInput!) {\n    startSession(input: $input) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n      wakeSent\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation EndSession($id: ID!) {\n    endSession(id: $id) {\n      id\n      deviceId\n      deviceName\n      protocol\n      startedAt\n      endedAt\n      endReason\n    }\n  }\n"): (typeof documents)["\n  mutation EndSession($id: ID!) {\n    endSession(id: $id) {\n      id\n      deviceId\n      deviceName\n      protocol\n      startedAt\n      endedAt\n      endReason\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation TestConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n    }\n  }\n"): (typeof documents)["\n  mutation TestConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AcceptHostKey($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptHostKey(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      algorithm\n      fingerprintSha256\n      firstSeenAt\n    }\n  }\n"): (typeof documents)["\n  mutation AcceptHostKey($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptHostKey(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      algorithm\n      fingerprintSha256\n      firstSeenAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation TestRemoteConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n      certificateChanged\n      certificateMatched\n    }\n  }\n"): (typeof documents)["\n  mutation TestRemoteConnection($input: ConnectionTestInput!) {\n    testConnection(input: $input) {\n      reachable\n      authenticated\n      hostKey {\n        algorithm\n        fingerprintSha256\n        firstSeenAt\n      }\n      hostKeyChanged\n      message\n      serverCertificate {\n        fingerprintSha256\n        subject\n        notAfter\n        firstSeenAt\n      }\n      certificateChanged\n      certificateMatched\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AcceptServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n"): (typeof documents)["\n  mutation AcceptServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AcceptVncServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptVncServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n"): (typeof documents)["\n  mutation AcceptVncServerCertificate($deviceId: ID!, $fingerprintSha256: String!) {\n    acceptVncServerCertificate(deviceId: $deviceId, fingerprintSha256: $fingerprintSha256) {\n      fingerprintSha256\n      subject\n      notAfter\n      firstSeenAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceTransfer($id: ID!) {\n    device(id: $id) {\n      transfer {\n        copy\n        paste\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceTransfer($id: ID!) {\n    device(id: $id) {\n      transfer {\n        copy\n        paste\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetRdpCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setRdpCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n"): (typeof documents)["\n  mutation SetRdpCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setRdpCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetVncCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setVncCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n"): (typeof documents)["\n  mutation SetVncCredential($deviceId: ID!, $credential: PasswordCredentialInput!) {\n    setVncCredential(deviceId: $deviceId, credential: $credential) {\n      credentialStored\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceSessions($deviceId: ID!, $first: Int, $after: String) {\n    sessions(deviceId: $deviceId, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          protocol\n          operatorName\n          startedAt\n          endedAt\n          endReason\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query DeviceSessions($deviceId: ID!, $first: Int, $after: String) {\n    sessions(deviceId: $deviceId, first: $first, after: $after) {\n      pageInfo {\n        hasNextPage\n        endCursor\n      }\n      edges {\n        node {\n          id\n          protocol\n          operatorName\n          startedAt\n          endedAt\n          endReason\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation OpenFiles($sessionId: ID!) {\n    openFiles(sessionId: $sessionId) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n    }\n  }\n"): (typeof documents)["\n  mutation OpenFiles($sessionId: ID!) {\n    openFiles(sessionId: $sessionId) {\n      sessionId\n      token\n      tunnelPath\n      expiresAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LiveSessions($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          deviceName\n          protocol\n          operatorName\n          startedAt\n          clientAddr\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query LiveSessions($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          deviceName\n          protocol\n          operatorName\n          startedAt\n          clientAddr\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription LiveSessionChanged {\n    sessionChanged {\n      session {\n        id\n        deviceId\n        deviceName\n        protocol\n        operatorName\n        startedAt\n        clientAddr\n        endedAt\n        endReason\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription LiveSessionChanged {\n    sessionChanged {\n      session {\n        id\n        deviceId\n        deviceName\n        protocol\n        operatorName\n        startedAt\n        clientAddr\n        endedAt\n        endReason\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query LiveSessionRoutes($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          quality {\n            path\n            network\n            relay\n            deviceRoundTripMs\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query LiveSessionRoutes($first: Int) {\n    sessions(live: true, first: $first) {\n      edges {\n        node {\n          id\n          deviceId\n          quality {\n            path\n            network\n            relay\n            deviceRoundTripMs\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query DeviceQualityPreset($id: ID!) {\n    device(id: $id) {\n      qualityPreset\n    }\n  }\n"): (typeof documents)["\n  query DeviceQualityPreset($id: ID!) {\n    device(id: $id) {\n      qualityPreset\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation WakeDevice($deviceId: ID!) {\n    wakeDevice(deviceId: $deviceId) {\n      sentAt\n      relayName\n      route\n    }\n  }\n"): (typeof documents)["\n  mutation WakeDevice($deviceId: ID!) {\n    wakeDevice(deviceId: $deviceId) {\n      sentAt\n      relayName\n      route\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query AccountMacTestBuilders {\n    macTestBuilders { enabled excluded }\n    capabilities(buildTarget: \"aarch64-apple-darwin\") {\n      os architecture\n      device { id name status maintenance metricsStale work { onAtMachine onInHub heldOffUntil excluded } }\n    }\n  }\n"): (typeof documents)["\n  query AccountMacTestBuilders {\n    macTestBuilders { enabled excluded }\n    capabilities(buildTarget: \"aarch64-apple-darwin\") {\n      os architecture\n      device { id name status maintenance metricsStale work { onAtMachine onInHub heldOffUntil excluded } }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ChangeMacTestBuilders($enabled: Boolean!, $deviceId: ID) {\n    setMacTestBuilders(enabled: $enabled, deviceId: $deviceId)\n  }\n"): (typeof documents)["\n  mutation ChangeMacTestBuilders($enabled: Boolean!, $deviceId: ID) {\n    setMacTestBuilders(enabled: $enabled, deviceId: $deviceId)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Sources {\n    sources {\n      key\n      name\n      accounts {\n        id\n        sourceKey\n        label\n        instanceKey\n        health\n        pausedBy\n        lastSyncAt\n        lastError\n        syncing\n        runs(first: 20) {\n          id\n          trigger\n          startedAt\n          endedAt\n          outcome\n          inserted\n          changed\n          unchanged\n          removed\n          error\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query Sources {\n    sources {\n      key\n      name\n      accounts {\n        id\n        sourceKey\n        label\n        instanceKey\n        health\n        pausedBy\n        lastSyncAt\n        lastError\n        syncing\n        runs(first: 20) {\n          id\n          trigger\n          startedAt\n          endedAt\n          outcome\n          inserted\n          changed\n          unchanged\n          removed\n          error\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ConnectGithubApp($input: GithubAppInput!) {\n    connectGithubApp(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation ConnectGithubApp($input: GithubAppInput!) {\n    connectGithubApp(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ConnectDawarich($input: DawarichInput!) {\n    connectDawarich(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation ConnectDawarich($input: DawarichInput!) {\n    connectDawarich(input: $input) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SyncSourceAccount($id: ID!) {\n    syncSourceAccount(id: $id) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation SyncSourceAccount($id: ID!) {\n    syncSourceAccount(id: $id) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetSourceAccountPaused($id: ID!, $paused: Boolean!) {\n    setSourceAccountPaused(id: $id, paused: $paused) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation SetSourceAccountPaused($id: ID!, $paused: Boolean!) {\n    setSourceAccountPaused(id: $id, paused: $paused) {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RemoveSourceAccount($id: ID!, $deleteRecords: Boolean!) {\n    removeSourceAccount(id: $id, deleteRecords: $deleteRecords)\n  }\n"): (typeof documents)["\n  mutation RemoveSourceAccount($id: ID!, $deleteRecords: Boolean!) {\n    removeSourceAccount(id: $id, deleteRecords: $deleteRecords)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription SourceAccountChanged {\n    sourceAccountChanged {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription SourceAccountChanged {\n    sourceAccountChanged {\n      id\n      sourceKey\n      label\n      instanceKey\n      health\n      pausedBy\n      lastSyncAt\n      lastError\n      syncing\n      runs(first: 20) {\n        id\n        trigger\n        startedAt\n        endedAt\n        outcome\n        inserted\n        changed\n        unchanged\n        removed\n        error\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query GithubBrowserFlow {\n    sources {\n      key\n      connectPageUrl\n    }\n  }\n"): (typeof documents)["\n  query GithubBrowserFlow {\n    sources {\n      key\n      connectPageUrl\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query GithubConnect {\n    githubConnect {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"): (typeof documents)["\n  query GithubConnect {\n    githubConnect {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation StartGithubConnect($input: StartGithubConnectInput) {\n    startGithubConnect(input: $input) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation StartGithubConnect($input: StartGithubConnectInput) {\n    startGithubConnect(input: $input) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation OpenGithubConnect($id: ID!) {\n    openGithubConnect(id: $id) {\n      url\n    }\n  }\n"): (typeof documents)["\n  mutation OpenGithubConnect($id: ID!) {\n    openGithubConnect(id: $id) {\n      url\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CancelGithubConnect($id: ID!) {\n    cancelGithubConnect(id: $id) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation CancelGithubConnect($id: ID!) {\n    cancelGithubConnect(id: $id) {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription GithubConnectChanged {\n    githubConnectChanged {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"): (typeof documents)["\n  subscription GithubConnectChanged {\n    githubConnectChanged {\n      id\n      phase\n      startedBy\n      expiresAt\n      pageUrl\n      appSlug\n      ownerLogin\n      installUrl\n      appSettingsUrl\n      failure\n      message\n      account {\n        health\n        pausedBy\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query CompatibilityVersion {\n    updates {\n      hubVersion\n    }\n  }\n"): (typeof documents)["\n  query CompatibilityVersion {\n    updates {\n      hubVersion\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment RolloutFields on Rollout {\n    id\n    version\n    startedAt\n    automatic\n    state\n    firstDeviceId\n    stoppedFor\n    steps {\n      devices\n      startedAt\n      goodAt\n    }\n  }\n"): (typeof documents)["\n  fragment RolloutFields on Rollout {\n    id\n    version\n    startedAt\n    automatic\n    state\n    firstDeviceId\n    stoppedFor\n    steps {\n      devices\n      startedAt\n      goodAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query MachineUpdates {\n    updates {\n      hubVersion\n      releases {\n        version\n        target\n        restoreNeeded\n      }\n      versionsInUse {\n        version\n        machines\n      }\n      rollout {\n        ...RolloutFields\n      }\n      setting {\n        automatically\n        window {\n          days\n          start\n          hours\n          timeZone\n        }\n      }\n      releaseHost {\n        at\n        fault\n        missing {\n          version\n          target\n        }\n      }\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          kind\n          metricsSource\n          metricsStale\n          daemonVersion\n          daemonBuild {\n            versionKnown\n            updater\n          }\n          update {\n            state\n            cause\n            told\n            available\n            tries\n            held\n          }\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query MachineUpdates {\n    updates {\n      hubVersion\n      releases {\n        version\n        target\n        restoreNeeded\n      }\n      versionsInUse {\n        version\n        machines\n      }\n      rollout {\n        ...RolloutFields\n      }\n      setting {\n        automatically\n        window {\n          days\n          start\n          hours\n          timeZone\n        }\n      }\n      releaseHost {\n        at\n        fault\n        missing {\n          version\n          target\n        }\n      }\n    }\n    devices(first: 200) {\n      edges {\n        node {\n          id\n          name\n          kind\n          metricsSource\n          metricsStale\n          daemonVersion\n          daemonBuild {\n            versionKnown\n            updater\n          }\n          update {\n            state\n            cause\n            told\n            available\n            tries\n            held\n          }\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query RolloutPlan($version: String!, $firstDeviceId: ID) {\n    rolloutPlan(version: $version, firstDeviceId: $firstDeviceId) {\n      version\n      refusal\n      steps {\n        machines {\n          deviceId\n          deviceName\n          connected\n          hubComputer\n        }\n      }\n    }\n  }\n"): (typeof documents)["\n  query RolloutPlan($version: String!, $firstDeviceId: ID) {\n    rolloutPlan(version: $version, firstDeviceId: $firstDeviceId) {\n      version\n      refusal\n      steps {\n        machines {\n          deviceId\n          deviceName\n          connected\n          hubComputer\n        }\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation StartRollout($version: String!, $firstDeviceId: ID) {\n    startRollout(version: $version, firstDeviceId: $firstDeviceId) {\n      ...RolloutFields\n    }\n  }\n"): (typeof documents)["\n  mutation StartRollout($version: String!, $firstDeviceId: ID) {\n    startRollout(version: $version, firstDeviceId: $firstDeviceId) {\n      ...RolloutFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation PauseRollout($id: ID!, $paused: Boolean!) {\n    pauseRollout(id: $id, paused: $paused) {\n      ...RolloutFields\n    }\n  }\n"): (typeof documents)["\n  mutation PauseRollout($id: ID!, $paused: Boolean!) {\n    pauseRollout(id: $id, paused: $paused) {\n      ...RolloutFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation StopRollout($id: ID!) {\n    stopRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n"): (typeof documents)["\n  mutation StopRollout($id: ID!) {\n    stopRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RollBackRollout($id: ID!) {\n    rollBackRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n"): (typeof documents)["\n  mutation RollBackRollout($id: ID!) {\n    rollBackRollout(id: $id) {\n      ...RolloutFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation HoldDeviceUpdate($deviceId: ID!, $held: Boolean!) {\n    holdDeviceUpdate(deviceId: $deviceId, held: $held) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n"): (typeof documents)["\n  mutation HoldDeviceUpdate($deviceId: ID!, $held: Boolean!) {\n    holdDeviceUpdate(deviceId: $deviceId, held: $held) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation TryDeviceUpdateAgain($deviceId: ID!) {\n    tryDeviceUpdateAgain(deviceId: $deviceId) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n"): (typeof documents)["\n  mutation TryDeviceUpdateAgain($deviceId: ID!) {\n    tryDeviceUpdateAgain(deviceId: $deviceId) {\n      state\n      cause\n      told\n      available\n      tries\n      held\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation SetUpdateSetting($automatically: UpdateAutomatically!, $window: UpdateWindowInput) {\n    setUpdateSetting(automatically: $automatically, window: $window) {\n      automatically\n      window {\n        days\n        start\n        hours\n        timeZone\n      }\n    }\n  }\n"): (typeof documents)["\n  mutation SetUpdateSetting($automatically: UpdateAutomatically!, $window: UpdateWindowInput) {\n    setUpdateSetting(automatically: $automatically, window: $window) {\n      automatically\n      window {\n        days\n        start\n        hours\n        timeZone\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query VoiceSpeechVariants {\n    libraryModels {\n      variants {\n        address\n        sourceRepository\n      }\n    }\n  }\n"): (typeof documents)["\n  query VoiceSpeechVariants {\n    libraryModels {\n      variants {\n        address\n        sourceRepository\n      }\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment VpnNodeFields on VpnNode {\n    name\n    address\n    os\n    role\n    tags\n    routes\n    waitingRoutes\n    online\n    lastSeen\n    keyExpiry\n    keyState\n    path\n    relayRegion\n    inAnima\n    device {\n      id\n      name\n    }\n  }\n"): (typeof documents)["\n  fragment VpnNodeFields on VpnNode {\n    name\n    address\n    os\n    role\n    tags\n    routes\n    waitingRoutes\n    online\n    lastSeen\n    keyExpiry\n    keyState\n    path\n    relayRegion\n    inAnima\n    device {\n      id\n      name\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment VpnPictureFields on VpnPicture {\n    readAt\n    fresh\n    hub {\n      ...VpnNodeFields\n    }\n    sites {\n      site {\n        id\n        name\n        subnet\n      }\n      router {\n        ...VpnNodeFields\n      }\n      state\n      path\n      relayRegion\n      hasPingCheck\n      waitingRouter {\n        ...VpnNodeFields\n      }\n    }\n    nodes {\n      ...VpnNodeFields\n    }\n    broker\n  }\n"): (typeof documents)["\n  fragment VpnPictureFields on VpnPicture {\n    readAt\n    fresh\n    hub {\n      ...VpnNodeFields\n    }\n    sites {\n      site {\n        id\n        name\n        subnet\n      }\n      router {\n        ...VpnNodeFields\n      }\n      state\n      path\n      relayRegion\n      hasPingCheck\n      waitingRouter {\n        ...VpnNodeFields\n      }\n    }\n    nodes {\n      ...VpnNodeFields\n    }\n    broker\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query Vpn {\n    vpn {\n      ...VpnPictureFields\n    }\n  }\n"): (typeof documents)["\n  query Vpn {\n    vpn {\n      ...VpnPictureFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query VpnLoginServer {\n    vpnLoginServer\n  }\n"): (typeof documents)["\n  query VpnLoginServer {\n    vpnLoginServer\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  subscription VpnChanged {\n    vpnChanged {\n      ...VpnPictureFields\n    }\n  }\n"): (typeof documents)["\n  subscription VpnChanged {\n    vpnChanged {\n      ...VpnPictureFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateVpnInvite {\n    createVpnInvite {\n      key\n      expiresAt\n      steps\n    }\n  }\n"): (typeof documents)["\n  mutation CreateVpnInvite {\n    createVpnInvite {\n      key\n      expiresAt\n      steps\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateRouterKey($siteId: ID!) {\n    createRouterKey(siteId: $siteId) {\n      key\n      expiresAt\n      steps\n    }\n  }\n"): (typeof documents)["\n  mutation CreateRouterKey($siteId: ID!) {\n    createRouterKey(siteId: $siteId) {\n      key\n      expiresAt\n      steps\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RegisterVpnNode($authId: String!) {\n    registerVpnNode(authId: $authId) {\n      name\n      address\n      keyExpiry\n    }\n  }\n"): (typeof documents)["\n  mutation RegisterVpnNode($authId: String!) {\n    registerVpnNode(authId: $authId) {\n      name\n      address\n      keyExpiry\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation RenewVpnKey($name: String!) {\n    renewVpnKey(name: $name) {\n      name\n      address\n      keyExpiry\n    }\n  }\n"): (typeof documents)["\n  mutation RenewVpnKey($name: String!) {\n    renewVpnKey(name: $name) {\n      name\n      address\n      keyExpiry\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation ApproveSiteRoute($siteId: ID!) {\n    approveSiteRoute(siteId: $siteId)\n  }\n"): (typeof documents)["\n  mutation ApproveSiteRoute($siteId: ID!) {\n    approveSiteRoute(siteId: $siteId)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment WebInterfaceSuggestionFields on WebInterfaceSuggestion {\n    checkId\n    url\n    label\n  }\n"): (typeof documents)["\n  fragment WebInterfaceSuggestionFields on WebInterfaceSuggestion {\n    checkId\n    url\n    label\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment WebInterfaceFields on WebInterface {\n    id\n    deviceId\n    label\n    url\n    openIn\n    pinnedFingerprintSha256\n    pinnedAt\n  }\n"): (typeof documents)["\n  fragment WebInterfaceFields on WebInterface {\n    id\n    deviceId\n    label\n    url\n    openIn\n    pinnedFingerprintSha256\n    pinnedAt\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation CreateWebInterface($deviceId: ID!, $input: WebInterfaceInput!) {\n    createWebInterface(deviceId: $deviceId, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n"): (typeof documents)["\n  mutation CreateWebInterface($deviceId: ID!, $input: WebInterfaceInput!) {\n    createWebInterface(deviceId: $deviceId, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation UpdateWebInterface($id: ID!, $input: WebInterfaceInput!) {\n    updateWebInterface(id: $id, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n"): (typeof documents)["\n  mutation UpdateWebInterface($id: ID!, $input: WebInterfaceInput!) {\n    updateWebInterface(id: $id, input: $input) {\n      ...WebInterfaceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DeleteWebInterface($id: ID!) {\n    deleteWebInterface(id: $id)\n  }\n"): (typeof documents)["\n  mutation DeleteWebInterface($id: ID!) {\n    deleteWebInterface(id: $id)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AcceptWebInterfaceSuggestion($checkId: ID!) {\n    acceptWebInterfaceSuggestion(checkId: $checkId) {\n      ...WebInterfaceFields\n    }\n  }\n"): (typeof documents)["\n  mutation AcceptWebInterfaceSuggestion($checkId: ID!) {\n    acceptWebInterfaceSuggestion(checkId: $checkId) {\n      ...WebInterfaceFields\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation DismissWebInterfaceSuggestion($checkId: ID!) {\n    dismissWebInterfaceSuggestion(checkId: $checkId)\n  }\n"): (typeof documents)["\n  mutation DismissWebInterfaceSuggestion($checkId: ID!) {\n    dismissWebInterfaceSuggestion(checkId: $checkId)\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  mutation AcceptWebCertificate($id: ID!, $fingerprintSha256: String!) {\n    acceptWebCertificate(id: $id, fingerprintSha256: $fingerprintSha256) {\n      id\n      pinnedFingerprintSha256\n      pinnedAt\n    }\n  }\n"): (typeof documents)["\n  mutation AcceptWebCertificate($id: ID!, $fingerprintSha256: String!) {\n    acceptWebCertificate(id: $id, fingerprintSha256: $fingerprintSha256) {\n      id\n      pinnedFingerprintSha256\n      pinnedAt\n    }\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  fragment RunningJob on WorkJob {\n    id\n    type\n    kind\n    projectId\n    repository\n    state\n    deviceId\n    createdAt\n    claimedAt\n    placement\n  }\n"): (typeof documents)["\n  fragment RunningJob on WorkJob {\n    id\n    type\n    kind\n    projectId\n    repository\n    state\n    deviceId\n    createdAt\n    claimedAt\n    placement\n  }\n"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "\n  query RunningWork($first: Int) {\n    queued: jobs(state: QUEUED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    claimed: jobs(state: CLAIMED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    preparing: jobs(state: PREPARING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    running: jobs(state: RUNNING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    finishing: jobs(state: FINISHING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n  }\n"): (typeof documents)["\n  query RunningWork($first: Int) {\n    queued: jobs(state: QUEUED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    claimed: jobs(state: CLAIMED, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    preparing: jobs(state: PREPARING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    running: jobs(state: RUNNING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n    finishing: jobs(state: FINISHING, first: $first) {\n      nodes {\n        ...RunningJob\n      }\n    }\n  }\n"];

export function graphql(source: string) {
  return (documents as any)[source] ?? {};
}

export type DocumentType<TDocumentNode extends DocumentNode<any, any>> = TDocumentNode extends DocumentNode<  infer TType,  any>  ? TType  : never;