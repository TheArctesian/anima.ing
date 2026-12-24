# DEF-NEW-phoneweb: the phone layout has no way to open a web interface of a device

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-phoneweb |
| Kind | Defect |
| Owner | [design-spec.md](../../spec/design-spec.md) WEB-011 |
| Serves | Row 0 of the work plan (finish the device manager) |
| Version | 1.0 |
| Date | 2026-12-24 |
| Origin | The repair of the browser tests of `apps/client/browser` in WebKit, on the branch `fix/webkit-acceptance`. Not a GitHub issue (PLN-012). |

## What is wrong

WEB-011 says that the web client must open a web interface in a new browser tab. In the phone layout
(a window narrower than 768 px) no control does this. Seen in WebKit at 390 px with the synthetic
device `nas`, which has two web interfaces:

- The row of the device in the list Devices has no Web button.
- The page of the device has "Set up SSH" and "Ways in". The menu "Ways in" has only "Set up RDP".

In a wider window the row and the page have the button "Web interfaces of nas".

## Cause, from the code

- `apps/client/src/routes/devices/[id]/phone/PhoneConnect.svelte` makes its choices from
  `connectActions`, which gives only SSH, VNC and RDP.
- `DeviceScreen.svelte` gives `onOpenWeb` to `DeviceTable` and `DeviceGrid`, and not to `PhoneRows`.

No plan or ruling was found that says that the phone layout leaves this out.

## Correction (proposed; not built)

- [ ] The operator says if the phone layout must have web interfaces, and where (for example in "Ways in").
- [ ] Build it, with the pin of each interface as in the Web menu (WEB-011, R-087).
- [ ] Put the width of the test "WEB-011: a height-only resize that cuts the panel" back to 390 px. Until
      then it uses 768 px, the narrowest window that has the menu.
