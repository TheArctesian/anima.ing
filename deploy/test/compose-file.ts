// The parsed deploy/compose.yaml and the readers that the compose-*.test.ts files share.
import { readFileSync } from "node:fs";
import { join } from "node:path";

export const ROOT = join(import.meta.dir, "..", "..");

type Secret = string | { source: string; target?: string };

type Volume = string | { type?: string; source?: string; target?: string; read_only?: boolean; bind?: { selinux?: string } };

export interface Container {
  image?: string;
  build?: string | { additional_contexts?: Record<string, string> };
  command?: string[];
  logging?: { driver: string; options: Record<string, string> };
  profiles?: string[];
  user?: string;
  read_only?: boolean;
  cap_drop?: string[];
  cap_add?: string[];
  security_opt?: string[];
  ports?: unknown[];
  expose?: unknown[];
  volumes?: Volume[];
  tmpfs?: string[];
  secrets?: Secret[];
  environment?: Record<string, string>;
  networks?: Record<string, { ipv4_address?: string; gw_priority?: number } | null> | string[];
  init?: boolean;
  ulimits?: Record<string, unknown>;
  pids_limit?: string;
  cpus?: string;
  mem_limit?: string;
  memswap_limit?: string;
  depends_on?: Record<string, { condition: string }>;
  restart?: string;
  stop_grace_period?: string;
  healthcheck?: { test: string[]; interval?: string; retries?: number };
}

interface Compose {
  services: Record<string, Container>;
  networks: Record<string, { internal?: boolean; enable_ipv6?: boolean; driver_opts?: Record<string, string>; ipam?: { config?: { subnet?: string; ip_range?: string; gateway?: string }[] } } | null>;
  volumes: Record<string, unknown>;
  secrets: Record<string, { file: string }>;
}

export const compose = Bun.YAML.parse(readFileSync(join(ROOT, "deploy", "compose.yaml"), "utf8")) as Compose;

export function service(name: string): Container {
  const found = compose.services[name];
  if (found === undefined) throw new Error(`deploy/compose.yaml has no service ${name}`);
  return found;
}

export function networksOf(container: Container): string[] {
  return Array.isArray(container.networks) ? container.networks : Object.keys(container.networks ?? {});
}

export function secretSources(container: Container): string[] {
  return (container.secrets ?? []).map((secret) => (typeof secret === "string" ? secret : secret.source));
}

export interface Block { first: number; size: number; contains: (address: number) => boolean }

export function ipv4(text: string): number {
  const parts = text.split(".").map(Number);
  if (parts.length !== 4 || parts.some((part) => !Number.isInteger(part) || part < 0 || part > 255)) throw new Error(`not an IPv4 address: ${text}`);
  return parts.reduce((sum, part) => sum * 256 + part, 0);
}

export function cidr(text: string): Block {
  const [address, prefixText] = text.split("/");
  const prefix = Number(prefixText);
  if (address === undefined || !Number.isInteger(prefix) || prefix < 0 || prefix > 32) throw new Error(`not a CIDR: ${text}`);
  const size = 2 ** (32 - prefix);
  const first = ipv4(address);
  if (first % size !== 0) throw new Error(`${text} has host bits set`);
  return { first, size, contains: (value) => value >= first && value < first + size };
}

export function resolveDefault(text: string): string {
  return text.replace(/\$\{[A-Z_]+:-([^}]*)\}/g, "$1");
}
