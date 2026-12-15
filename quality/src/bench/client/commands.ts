// The sub-commands of the harness for the client, in Chromium or WebKit headless (`--browser`).
import type { Command } from "../command.ts";
import { s8Screen } from "./delay.ts";
import { s5Frames } from "./frames.ts";
import { s1Launch } from "./launch.ts";
import { s2DevicesOpen, s3DetailOpen, s4HeavyOpen, s4Survey } from "./open.ts";

export const commands: Record<string, Command> = {
  "s1-launch": s1Launch,
  "s2-devices-open": s2DevicesOpen,
  "s3-detail-open": s3DetailOpen,
  "s4-heavy-open": s4HeavyOpen,
  "s4-survey": s4Survey,
  "s5-frames": s5Frames,
  "s8-screen": s8Screen,
};
