# DEF-NEW-maprow: in the list beside the map, the row of a device with metrics becomes lower when the device goes down

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-maprow |
| Kind | Defect |
| Owner | [design-spec.md](../../spec/design-spec.md) MOT-007 |
| Serves | Row 0 of the work plan (finish the device manager) |
| Version | 1.0 |
| Date | 2026-12-24 |
| Origin | The repair of the browser tests of `apps/client/browser` in WebKit, on the branch `fix/webkit-acceptance`. Not a GitHub issue (PLN-012). |

## What is wrong

MOT-007 says that content must not move. The list Devices beside the map has two row heights: 69 px
for a device with no metrics and 82 px for a device with meters (measured in WebKit at 1280 px and
1800 px). When a device with meters goes down, its meters go, and the row becomes 13 px lower. The
rows below it move.

The row of a device with no metrics keeps its height. That part is corrected on the branch
`fix/webkit-acceptance`, with a test. The list with the full width has one height for all rows.

## Cause, from the code

In `apps/client/src/lib/devices/atlas/workspace.css` the second line of a row has the height of its
content. `DeviceTable.svelte` shows no meters for a device that is down or unknown.

## Correction (proposed; not built)

- [ ] Choose: each row of this list has room for the meters (13 px more for each device with no metrics), or
      a device that went down keeps the room of its meters.
- [ ] Extend the MOT-007 test of `device-badges.spec.ts` to a device with meters.
