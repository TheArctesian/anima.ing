<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { resolve } from '$app/paths';
  import { uptimeText, type Beat } from '$lib/checks/heartbeats';
  import type { CardDevice } from '$lib/devices/api';
  import DeviceActions from '../actions/DeviceActions.svelte';
  import { press } from '$lib/motion/roles/press';
  import { sharedItem } from '$lib/motion/shared/shared';
  import { reorderMotion } from '$lib/motion/roles/reorder.svelte';
  import { listRow } from '$lib/motion/roles/transitions';
  import type { SessionProtocol } from '$lib/sessions/tabs';
  import { isHubDevice } from '../actions/actions';
  import OsIcon from '../os/OsIcon.svelte';
  import Meters from '../list/Meters.svelte';
  import { batteryBar } from '$lib/metrics/battery/battery';
  import type { LiveCharges } from '$lib/metrics/battery/charges.svelte';
  import type { LiveMemory } from '$lib/metrics/container/memory.svelte';
  import { listItems, reasonOf, UNGROUPED, type ListEntry } from '../list/look';
  import { statusNow } from '../status/clock.svelte';
  import { edgeOf, shownLabel, shownStatus } from '../status/precedence';
  import type { ListQuery } from '../query';
  import './layout/list.css';

  interface Props {
    counts?: ReadonlyMap<string, number> | undefined;
    devices: readonly CardDevice[];
    beats: ReadonlyMap<string, readonly Beat[]>;
    charges?: Pick<LiveCharges, 'of'>;
    memory?: Pick<LiveMemory, 'of'>;
    /** The order and the status filter, which decide whether the rows are grouped (D18). */
    query?: Pick<ListQuery, 'sort' | 'statuses'>;
    /** The button is passed so the session tab can grow from it (MOT-005). */
    onConnect: (device: CardDevice, protocol: SessionProtocol, button: HTMLElement) => void;
  }

  const { devices, counts, beats, query = UNGROUPED, onConnect, charges, memory }: Props = $props();
  const items: readonly ListEntry<CardDevice>[] = $derived(listItems(devices, query));
  const track = reorderMotion(() => items.map((item) => item.key).join('\n'));

  // Firefox can leave a partially visible connection button behind the fixed phone bar.
  function revealAction(event: FocusEvent): void {
    const button = event.target;
    if (!(button instanceof HTMLButtonElement)) return;
    requestAnimationFrame(() => {
      if (!button.matches(':focus-visible')) return;
      button.scrollIntoView({ block: 'nearest', behavior: 'instant' });
      // The wrapped phone bar can extend above the scroll padding in WebKit.
      const bar = document.getElementById('main-nav')?.getBoundingClientRect();
      if (!bar?.height) return;
      const style = getComputedStyle(button);
      const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
      const overlap = button.getBoundingClientRect().bottom + ring - bar.top;
      if (overlap > 0) window.scrollBy({ top: Math.ceil(overlap), behavior: 'instant' });
    });
  }
</script>

<!-- The device list in the phone layout (mockup 4): problems first under their own title. The row opens the device;
     the same icon buttons as the desktop list open sessions. A long name ends with an ellipsis (MOB-015). -->
<div class="phone-devices" role="list" aria-label="Devices" onfocusin={revealAction}>
  {#each items as item, index (item.key)}
    <!-- One wrapper per entry, the loop's direct child: it moves to a new place and fades in and out (Reorder, 5.7.3). -->
    <div class="entry" role="none" transition:listRow={{ index }} {@attach track(item.key)}>
      {#if item.kind === 'group'}
        <h2 class="group">{item.title}<span class="count"><Odometer value={item.count} /></span></h2>
      {:else}
        {@const device = item.device}
        {@const count = counts?.get(device.id)}
        {@const shown = shownStatus(device, statusNow())}
        {@const reason = shown === 'UP' ? null : reasonOf(device, beats.get(device.id), statusNow())}
        <div class="dev" role="listitem" data-edge={edgeOf(shown)}>
          <a class="what" href="{resolve('/devices')}/{encodeURIComponent(device.id)}" tabindex="0" data-device-id={device.id} {@attach press()}>
            <OsIcon {device} os={device.os} distribution={device.distribution} />
            <div class="identity">
              <span class="name" {@attach sharedItem(`device-name:${device.id}`)}>{device.name}</span>
              <div class="condition">
                <span class="line">
                  {#if shown === 'UP'}
                    <span class="dot up" role="img" aria-label={shownLabel(shown)}></span>
                  {:else}
                    <span class="badge {shown.toLowerCase()}">{shownLabel(shown)}</span>
                  {/if}
                  {#if device.uptime !== null}<span class="uptime"><span class="period">24 h uptime</span> <Odometer value={uptimeText(device.uptime)} /></span>{/if}
                </span>
                {#if count}<span class="why">{count} {count === 1 ? 'request' : 'requests'}</span>{/if}
                {#if reason !== null}<span class="why">{reason.text}</span>{/if}
              </div>
              {#if (device.metricsSource !== 'NONE' && device.metricsSource != null) || device.batteries?.length}
                <Meters appCpu={device.os === 'ANDROID' && device.metricsSource === 'DAEMON'} phone readings={device.readings ?? null} source={device.metricsSource} battery={batteryBar(device.batteries, charges?.of(device.id))} container={isHubDevice(device)} memoryBytes={memory?.of(device.id) ?? null} />
              {/if}
            </div>
          </a>
          <DeviceActions {device} {onConnect} compact row />
        </div>
      {/if}
    </div>
  {/each}
</div>
