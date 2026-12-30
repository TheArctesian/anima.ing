<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import './geometry.css';
  import '../list/rows.css';
  import { resolve } from '$app/paths';
  import HeartbeatBar from '$lib/checks/HeartbeatBar.svelte';
  import { uptimeText, type Beat } from '$lib/checks/heartbeats';
  import type { CardDevice } from '$lib/devices/api';
  import DeviceActions from '$lib/devices/actions/DeviceActions.svelte';
  import { isHubDevice } from '$lib/devices/actions/actions';
  import WarningBadge from '$lib/devices/actions/WarningBadge.svelte';
  import { press } from '$lib/motion/roles/press';
  import { sharedItem } from '$lib/motion/shared/shared';
  import { listRow } from '$lib/motion/roles/transitions';
  import type { SessionProtocol } from '$lib/sessions/tabs';
  import type { CardScreenSharing } from '$lib/devices/screen-sharing/setup';
  import type { WakeApi } from '$lib/sessions/wake/api';
  import type { WebInterface } from '$lib/web-interfaces/api';
  import CurrentComputer from '../atlas/CurrentComputer.svelte';
  import OsIcon from '$lib/devices/os/OsIcon.svelte';
  import { reorderMotion } from '$lib/motion/roles/reorder.svelte';
  import { hostLine, shortHost } from './card';
  import Meters from '../list/Meters.svelte';
  import { batteryBar } from '$lib/metrics/battery/battery';
  import type { LiveCharges } from '$lib/metrics/battery/charges.svelte';
  import type { LiveMemory } from '$lib/metrics/container/memory.svelte';
  import { hasLiveUsage, listItems, reasonOf, UNGROUPED, usageSlots } from '../list/look';
  import type { ListQuery } from '../query';
  import { HeldOrder } from '../list/held.svelte';
  import StatusBadge from '../status/StatusBadge.svelte';
  import { statusNow } from '../status/clock.svelte';
  import { edgeOf, shownStatus } from '../status/precedence';

  interface Props {
    devices: readonly CardDevice[];
    beats: ReadonlyMap<string, readonly Beat[]>;
    /** The order and the status filter, which decide whether the rows are grouped (D18). */
    query?: Pick<ListQuery, 'sort' | 'statuses'>;
    onConnect: (device: CardDevice, protocol: SessionProtocol, button: HTMLElement) => void;
    onOpenWeb?: (device: CardDevice, webInterface: WebInterface, button: HTMLElement) => void;
    wake?: WakeApi;
    screenSharing?: CardScreenSharing;
    /** The latest charge of each battery of each device (MET-032). */
    currentId?: string | null;
    charges?: Pick<LiveCharges, 'of'>;
    /** The bytes of memory in use of the hub's own device (HMD-073). */
    memory?: Pick<LiveMemory, 'of'>;
  }

  const { devices, beats, query = UNGROUPED, onConnect, onOpenWeb, wake, screenSharing, charges, memory, currentId }: Props = $props();
  /** The usage column has a slot for the memory of a GPU and for the battery only when a device of the list has one (MET-008, MET-032). */
  const slots = $derived(usageSlots(devices));
  const held = new HeldOrder<CardDevice>(
    () => listItems(devices, query),
    () => `${query.sort} ${query.statuses.join(',')}`,
  );
  const items = $derived(held.items);
  const track = reorderMotion(() => items.map((item) => item.key).join('\n'));
</script>

<!-- The list view (UR-7, D18; R-224; row H of the site language plan): hairline rows of one height with the name first, problems first
     under their own group title. A problem has its reason and how long under its status; the usage has one form in each
     row. Below 1100 px each device takes two lines. -->
<div class="device-list" {@attach held.hold}>
  <table class="device-rows" style:--usage-slots={slots.length}>
    <caption class="caption">Devices</caption>
    <thead>
      <tr>
        <th scope="col" class="c-name">Name</th>
        <th scope="col" class="c-status">Status</th>
        <th scope="col" class="c-uptime">24 h</th>
        <th scope="col" class="c-beats" title="Last 50 checks">Checks</th>
        <th scope="col" class="c-detail">Usage</th>
        <th scope="col" class="c-connect">Connect</th>
      </tr>
    </thead>
    <tbody>
      <!-- Each row is the direct child of the loop, so it fades in and out where it stands when the list changes (Reorder). -->
      {#each items as item, index (item.key)}
        <tr
          class={item.kind}
          data-edge={item.kind === 'device' ? edgeOf(shownStatus(item.device, statusNow())) : undefined}
          transition:listRow={{ index }}
          {@attach track(item.key)}
        >
          {#if item.kind === 'group'}
            <th colspan="6" scope="colgroup">{item.title}<span class="count"><Odometer value={item.count} /></span></th>
          {:else}
            {@const device = item.device}
            {@const line = hostLine(device)}
            {@const deviceBeats = beats.get(device.id)}
            {@const reason = reasonOf(device, deviceBeats, statusNow())}
            <th scope="row" class="c-name">
              <div class="device-label">
                <OsIcon {device} os={device.os} distribution={device.distribution} />
                <div class="identity">
                  <a href="{resolve('/devices')}/{encodeURIComponent(device.id)}" title={device.name} tabindex="0" data-device-id={device.id} {@attach press()} {@attach sharedItem(`device-name:${device.id}`)}>{device.name}</a>
                  <div class="addresses">
                    <span class="host" title={line.host}>{shortHost(line.host)}</span>
                    {#if line.ip !== null}<span class="host ip" title={line.ip}>{line.ip}</span>{/if}
                    {#if currentId === device.id}<CurrentComputer mac={device.os === 'MACOS'} />{/if}
                    <span class="narrow-uptime"><Odometer value={uptimeText(device.uptime)} /></span>
                  </div>
                </div>
              </div>
            </th>
            <td class="c-status">
              <span class="marks">
                <StatusBadge status={shownStatus(device, statusNow())} deviceId={device.id} plain />
                <WarningBadge warnings={device.accessWarnings} />
              </span>
              {#if reason !== null}
                <span class="why">
                  <a class="reason" href="{resolve('/devices')}/{encodeURIComponent(device.id)}?tab=checks" title="{reason.text}. Open the checks.">{reason.text}</a>
                  {#if reason.since !== null}<span class="since">{reason.since}</span>{/if}
                </span>
              {/if}
            </td>
            <td class="c-uptime"><Odometer value={uptimeText(device.uptime)} /></td>
            <td class="c-beats">{#if deviceBeats !== undefined}<HeartbeatBar beats={deviceBeats} />{/if}</td>
            <td class="c-detail">
              {#if hasLiveUsage(device.status)}
                <Meters appCpu={device.os === 'ANDROID' && device.metricsSource === 'DAEMON'} readings={device.readings ?? null} source={device.metricsSource} compact {slots}
                  battery={batteryBar(device.batteries, charges?.of(device.id))}
                  container={isHubDevice(device)}
                  memoryBytes={memory?.of(device.id) ?? null}
                />
              {:else}
                {#if reason !== null}<span class="narrow-reason" title={reason.text}>{reason.text}</span>{/if}
                <span class="no-usage" title="No reading while the device is {device.status === 'DOWN' ? 'down' : 'unknown'}">—</span>
              {/if}
            </td>
            <td class="c-connect"><DeviceActions {device} {onConnect} {onOpenWeb} {wake} {screenSharing} compact row /></td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
