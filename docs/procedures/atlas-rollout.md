# Automatic device placement release check

This procedure covers D18-ATLAS-RESOLVE. Keep the production overrides until
the operator independently verifies the underlying observations and approves removal.
A shared IP or an assigned site alone cannot verify a physical position.

## Integration checklist

- [x] Claim the plan, reconcile updater branches and isolate work.
- [x] Separate the shared pin, direct report, inherited result, assigned Place and last known result.
- [x] Connect the hub, CLI and map. Keep private reads and placement changes outside MCP.
- [x] Integrate native reporters, confined image packaging and provider region lookup.
- [ ] Pass the changed-path and full gates, independent review and the
  [acceptance matrix](atlas-acceptance.md). Record installed checks in HT-435.
- [ ] Obtain merge and release approvals. Use the merge train, staging qualification
  and [release procedure](releases.md). Do not push directly to main.

## Before production

1. Test the upgrade on a disposable copy with synthetic devices and existing pins.
   Back up the database using the approved encrypted backup process. Test restoring
   it into a separate installation. Never put coordinates or tokens in CI logs.
2. Upgrade the hub first. Apply forward migrations 2236 and 2237 through the normal
   migrator. Verify personal session access and refusal of API keys and MCP.
   Check that an old daemon continues to send metrics without a location command.
3. Update the CLI and clients. Update reporters through their existing signed channels.
   Keep the device ID, installation directory and credential store. Confirm that a
   reconnect updates the existing row. Use normal expired enrollment recovery.
   Verify the capability from the authenticated push, independently of its version.
4. After separate hosting approval, set the Incus pool region only from provider
   inventory using the hosted image procedure. Do not trust a tenant-supplied region.
   The hub's own enrolled reporter must read the record. Check that remote machines
   never use the hub's region. For Hetzner hil-dc1 expect an approximate cloud
   observation in Hillsboro, Oregon.
5. Use a signed AnimaOS candidate and a rollback generation. Check the version and
   revision, reboot both, and verify the daemon still has IPAddressDeny=any and the
   original allow list. Confirm monitoring and physical evidence with public egress
   blocked. Do not grant new equipment or location permissions during installation.
6. On consenting machines, test OS approximate and precise modes separately. Verify
   foreground, authorized background, sleep, wake, restart and queued withdrawal.
   Allow donation only on explicitly selected devices. Two independent, agreeing
   signed measurements must match a receiver's current physical network, unless
   its assigned Place independently corroborates a single donor. A VPN, missing
   gateway or conflicting evidence can leave the receiver unmapped.

## Compare without removing any pin

1. Use a private operator login. Inspect Devices, Locations, Review manual pins,
   and compare with `anima device map`. Record each original ID, pin name, latitude,
   longitude and category in an access-controlled encrypted recovery record.
   Include local overrides separately. Never attach the output to a ticket.
2. For every pinned device compare the automatic source, observation time, expiry,
   radius and location to independently known ground truth. Observe two independent
   refreshes, then restart or reconnect and repeat. Confirm both physical networks,
   both confined nodes, roaming phones and the hosting region. Treat IP results as
   regional only. Reject stale, missing, conflicting or unexpectedly coarse previews.
3. Stop on any identity change, privacy failure, missing device or unexplained move.
   Leave all affected pins in place. A current preview alone does not verify accuracy.

## Approved transition and rollback

1. After explicit pin-removal approval, refresh the private view and select one
   verified canary. Use Remove pin and use automatic location, or run
   `anima device clear-pins "$id"`. This preserves the device category. Recheck
   after two reports, a restart and a complete five-minute freshness window.
2. For the remaining verified devices select the pins together and use Remove
   selected pins, or run `anima device clear-pins "$id1" "$id2"` with all approved
   IDs. A missing or expired fallback rejects the transaction for the whole selection.
   Do not use a blank placement mutation. Verify every row and the absence of
   duplicate devices. Keep recovery records until validation closes.
3. On a mismatch restore the saved pin with
   `anima device placement "$id" --name "$name" --latitude "$lat" --longitude "$lon" --category "$category"`.
   Omit the final option if no category was saved. Verify the restored override
   separately from its automatic preview. Revoke donation with
   `anima device placement "$id" --share-location false`. Disable automatic
   placement only when deletion is intended. It purges observations.
4. Roll back a failing reporter with the previous signed artifact or image generation.
   Do not roll a hub back to code that ignores consent watermarks while reporters
   are active. Keep the new schema, pause reporting and restore compatible code
   before resuming. Never restore old observations over a withdrawal.
