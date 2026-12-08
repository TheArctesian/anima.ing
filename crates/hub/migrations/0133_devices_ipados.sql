-- M3-9 of mobile-plan.md: an iPad that enrolls itself names iPadOS (MOB-044).
alter table devices.devices drop constraint devices_os_check;
alter table devices.devices add constraint devices_os_check
    check (os in ('linux', 'macos', 'windows', 'ipados', 'other'));
