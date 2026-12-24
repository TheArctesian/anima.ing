-- The quality preset of the remote display sessions of a device (R-911; RA-069; K2 0140-0149).
alter table devices.devices
    add column quality_preset text not null default 'balanced'
        check (quality_preset in ('low', 'balanced', 'sharp', 'lossless'));
