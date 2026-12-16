-- M6-2. Keep the phone or tablet kind independent of its operating system.
alter table devices.devices drop constraint devices_os_check;
alter table devices.devices add constraint devices_os_check
    check (os in ('linux', 'macos', 'windows', 'ipados', 'android', 'other'));
