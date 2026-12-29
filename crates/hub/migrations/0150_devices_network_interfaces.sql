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
-- No check ties the mark to mac_address: the hub of the release before this one clears and types
-- addresses and knows no mark, so a check would refuse its writes (ROL-034). The hub gives no
-- source when mac_address is null (`MacAddressSource::of`).
alter table devices.devices
    add column mac_address_reported boolean not null default false;
