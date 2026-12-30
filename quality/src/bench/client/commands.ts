// The sub-commands of the harness for the client, in Chromium or WebKit headless (`--browser`).
import type { Command } from "../command.ts";
import { s73BuildsLog } from "./builds/log.ts";
import { s86BuilderLoop } from "./builds/loop.ts";
import { s8Screen } from "./delay.ts";
import { s50ComposerType, s51Mentions } from "./code/composer.ts";
import { s59AttachPdf } from "./code/attach.ts";
import { s61CodeBots } from "./code/hub/bots.ts";
import { s60CodeNodes } from "./code/hub/nodes.ts";
import { s56InboxScroll } from "./code/inbox.ts";
import { s54Diff, s55Files } from "./code/panel.ts";
import { s52Palette, s53ThreadFind } from "./code/search.ts";
import { s49ReplyStream } from "./code/stream.ts";
import { s47CodeOpen, s48ThreadOpen } from "./code/threads.ts";
import { s5Frames } from "./frames.ts";
import { s27ChecksTab } from "./detail/checks.ts";
import { s29ContainersTab } from "./detail/containers.ts";
import { s30SettingsTab } from "./detail/settings.ts";
import { s28StorageTab } from "./detail/storage.ts";
import { s23DeviceMap } from "./devices/atlas/show.ts";
import { s24MapGestures } from "./devices/atlas/gestures.ts";
import { s25AddDevice } from "./devices/add.ts";
import { s26ChartRange } from "./devices/range.ts";
import { s21DevicesFace } from "./devices/face.ts";
import { s108LiveReconnect } from "./devices/reconnect.ts";
import { s18DevicesFilter } from "./devices/filter.ts";
import { s20LoadMore } from "./devices/more.ts";
import { s39HostingCatalogue } from "./hosting/catalogue.ts";
import { s43ComposeEdit } from "./hosting/compose.ts";
import { s42HostingDevelopment } from "./hosting/development.ts";
import { s38ContainerLog } from "./hosting/log.ts";
import { s37HostingMachine } from "./hosting/machine.ts";
import { s46ModelCopies } from "./hosting/library/copies.ts";
import { s44ModelLibrary } from "./hosting/library/fits.ts";
import { s45ModelSearch } from "./hosting/library/search.ts";
import { s41HostingRoutes } from "./hosting/routes.ts";
import { s40HostingStorage } from "./hosting/storage.ts";
import { s35HostingOpen, s36HostingFilter } from "./hosting/fleet.ts";
import { s85IdleCode } from "./idle/code.ts";
import { s84IdleDevices } from "./idle/devices.ts";
import { s76LibraryImport } from "./library/import.ts";
import { s75LibraryOpen } from "./library/open.ts";
import { s81LibraryScan } from "./library/scan.ts";
import { s90MemoryCode } from "./memory/code.ts";
import { s89MemoryDevices } from "./memory/devices.ts";
import { s34LogsExport } from "./logs/export.ts";
import { s32LogsFilter } from "./logs/filter.ts";
import { s33LogsScroll } from "./logs/scroll.ts";
import { s1LaunchAgain } from "./launch/again.ts";
import { s1Launch } from "./launch/first.ts";
import { s82SignIn } from "./launch/sign-in.ts";
import { s83NavShell } from "./nav/toggle.ts";
import { s2DevicesOpen, s22DevicesPhone, s31LogsOpen, s3DetailOpen, s4HeavyOpen, s4Survey, s79ExtensionsOpen } from "./open.ts";
import { s69ProjectsArrange } from "./projects/arrange.ts";
import { s70ProjectDetail } from "./projects/detail.ts";
import { s72ProjectFile } from "./projects/file.ts";
import { s71ProjectHistory } from "./projects/history.ts";
import { s68ProjectsOpen } from "./projects/open.ts";
import { s64DesktopOpen } from "./sessions/desktop/open.ts";
import { s65DesktopFrames } from "./sessions/desktop/video.ts";
import { s66Files } from "./sessions/files.ts";
import { s58CodeTerminal } from "./sessions/local.ts";
import { s63TerminalOutput } from "./sessions/shell/output.ts";
import { s62TerminalTyping } from "./sessions/shell/typing.ts";
import { s57SshOpen } from "./sessions/ssh.ts";
import { s67SessionTabs } from "./sessions/tabs.ts";
import { s78Appearance } from "./settings/appearance.ts";
import { s77SettingsOpen } from "./settings/open.ts";
import { s19RecentCopy } from "./launch/recent-copy.ts";
import { s74AgentUsage } from "./usage/open.ts";
import { s80VpnOpen } from "./vpn/open.ts";
import { s87FirstLoad } from "./weight/first-load.ts";
import { s88RouteScripts } from "./weight/routes.ts";

export const commands: Record<string, Command> = {
  "s1-launch": s1Launch,
  "s1-launch-again": s1LaunchAgain,
  "s2-devices-open": s2DevicesOpen,
  "s3-detail-open": s3DetailOpen,
  "s4-heavy-open": s4HeavyOpen,
  "s4-survey": s4Survey,
  "s5-frames": s5Frames,
  "s8-screen": s8Screen,
  "s18-devices-filter": s18DevicesFilter,
  "s19-recent-copy": s19RecentCopy,
  "s20-load-more": s20LoadMore,
  "s21-devices-face": s21DevicesFace,
  "s22-devices-phone": s22DevicesPhone,
  "s23-device-map": s23DeviceMap,
  "s24-map-gestures": s24MapGestures,
  "s25-add-device": s25AddDevice,
  "s26-chart-range": s26ChartRange,
  "s27-checks-tab": s27ChecksTab,
  "s28-storage-tab": s28StorageTab,
  "s29-containers-tab": s29ContainersTab,
  "s30-settings-tab": s30SettingsTab,
  "s31-logs-open": s31LogsOpen,
  "s32-logs-filter": s32LogsFilter,
  "s33-logs-scroll": s33LogsScroll,
  "s34-logs-export": s34LogsExport,
  "s35-hosting-open": s35HostingOpen,
  "s36-hosting-filter": s36HostingFilter,
  "s37-hosting-machine": s37HostingMachine,
  "s38-container-log": s38ContainerLog,
  "s39-hosting-catalogue": s39HostingCatalogue,
  "s40-hosting-storage": s40HostingStorage,
  "s41-hosting-routes": s41HostingRoutes,
  "s42-hosting-development": s42HostingDevelopment,
  "s43-compose-edit": s43ComposeEdit,
  "s44-model-library": s44ModelLibrary,
  "s45-model-search": s45ModelSearch,
  "s46-model-copies": s46ModelCopies,
  "s47-code-open": s47CodeOpen,
  "s48-thread-open": s48ThreadOpen,
  "s49-reply-stream": s49ReplyStream,
  "s50-composer-type": s50ComposerType,
  "s51-mentions": s51Mentions,
  "s52-palette": s52Palette,
  "s53-thread-find": s53ThreadFind,
  "s54-diff": s54Diff,
  "s55-files": s55Files,
  "s56-inbox-scroll": s56InboxScroll,
  "s57-ssh-open": s57SshOpen,
  "s58-code-terminal": s58CodeTerminal,
  "s59-attach-pdf": s59AttachPdf,
  "s60-code-nodes": s60CodeNodes,
  "s61-code-bots": s61CodeBots,
  "s62-terminal-typing": s62TerminalTyping,
  "s63-terminal-output": s63TerminalOutput,
  "s64-desktop-open": s64DesktopOpen,
  "s65-desktop-frames": s65DesktopFrames,
  "s66-files": s66Files,
  "s67-session-tabs": s67SessionTabs,
  "s68-projects-open": s68ProjectsOpen,
  "s69-projects-arrange": s69ProjectsArrange,
  "s70-project-detail": s70ProjectDetail,
  "s71-project-history": s71ProjectHistory,
  "s72-project-file": s72ProjectFile,
  "s73-builds-log": s73BuildsLog,
  "s74-agent-usage": s74AgentUsage,
  "s75-library-open": s75LibraryOpen,
  "s76-library-import": s76LibraryImport,
  "s77-settings-open": s77SettingsOpen,
  "s78-appearance": s78Appearance,
  "s79-extensions-open": s79ExtensionsOpen,
  "s80-vpn-open": s80VpnOpen,
  "s81-library-scan": s81LibraryScan,
  "s82-sign-in": s82SignIn,
  "s83-nav-shell": s83NavShell,
  "s84-idle-devices": s84IdleDevices,
  "s85-idle-code": s85IdleCode,
  "s86-builder-loop": s86BuilderLoop,
  "s87-first-load": s87FirstLoad,
  "s88-route-scripts": s88RouteScripts,
  "s89-memory-devices": s89MemoryDevices,
  "s90-memory-code": s90MemoryCode,
  "s108-live-reconnect": s108LiveReconnect,
};
