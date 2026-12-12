-- M6-2. Android reports inventory without becoming a Linux build host.
alter table metrics.inventories drop constraint inventories_os_check;
alter table metrics.inventories add constraint inventories_os_check
    check (os in ('macos', 'linux', 'windows', 'android'));
