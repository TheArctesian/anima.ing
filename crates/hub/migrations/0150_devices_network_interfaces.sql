-- R-911; RA-075, TRL-004 (task TRL-T3). The network interfaces that the daemon of a device last
-- reported (K8 Section 4, `networkInterfaces`), and whether the hub filled the MAC address of
-- RA-031 from them.
create table devices.network_interfaces (
    device_id uuid not null references devices.devices (id) on delete cascade,
    position smallint not null check (position between 0 and 31),
    kind text not null check (kind in ('wired', 'wireless', 'virtual')),
    mac_address macaddr null,
    ipv4 inet[] not null default '{}' check (cardinality(ipv4) <= 8),
    default_route boolean not null,
    reported_at timestamptz not null,
    primary key (device_id, position)
);

-- True only while the stored address is the one that the hub took from a report; a typed
-- address of the operator sets it to false.
alter table devices.devices
    add column mac_address_reported boolean not null default false;
alter table devices.devices
    add constraint devices_mac_address_reported_check
    check (not mac_address_reported or mac_address is not null);
