import type { NodeCodeApi } from '../../api';
import { object, workspaces, type Intent } from '../../receipts';
import { inventory } from '../records';
import type { Destination } from '../phone';
import { validModel } from './model';

export function modelIds(value: unknown, intent: Intent, program: Destination['program']): string[] {
  const row = object(value);
  if (!row || row.request !== intent.request || row.device !== intent.device || row.workspace !== intent.workspace
    || row.generation !== intent.generation || row.state !== 'completed') return [];
  const result = object(row.result);
  if (result?.outcome !== 'models' || !Array.isArray(result.models)) return [];
  const choices = result.models.map(object).find((item) => item?.program === program)?.models;
  if (!Array.isArray(choices) || choices.length > 48) return [];
  return [...new Set(choices.map((entry) => object(entry)?.value)
    .filter((id): id is string => typeof id === 'string' && !!id && validModel(id)))];
}

export async function discoverModels(api: NodeCodeApi, target: Destination, signal: AbortSignal): Promise<string[]> {
  const { device, program, project, source } = target;
  const [projects, live] = await Promise.all([api.workspaceInventory(device), api.workspaces(device)]);
  signal.throwIfAborted();
  if (!projects.ok || !live.ok) throw new Error('Could not check this computer.');
  const owned = inventory(projects.value.managedNodeWorkspaces, device)?.rows.find((row) =>
    row.phase === 'running' && row.phoneProject?.name === project && row.phoneProject?.program === program
    && (row.phoneProject.source ?? '') === (source ?? ''));
  const ready = workspaces(live.value.managedCodeWorkspaces)?.find((item) =>
    item.workspace === owned?.workspace && item.generation === owned.generation && item.enabled && item.ready);
  if (!ready) throw new Error('Start this project first to check its installed models.');
  const request = crypto.randomUUID();
  const intent = { device, workspace: ready.workspace, generation: ready.generation, request, kind: 'models' };
  const sent = await api.submit(device, request, ready, { call: 'models' });
  if (!sent.ok) throw new Error('Model discovery is unavailable on this computer.');
  for (let poll = 0; poll < 15; poll++) {
    signal.throwIfAborted();
    const reply = await api.receipt(request);
    signal.throwIfAborted();
    if (!reply.ok) break;
    const value = reply.value.managedCodeCommand;
    const state = object(value)?.state;
    if (state === 'completed') return modelIds(value, intent, program);
    if (state !== 'queued' && state !== 'offered') break;
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  throw new Error('Could not confirm this workspace’s model list.');
}
