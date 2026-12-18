-- The build of each device's daemon (K2 0710-0729; R-897, ROL-051, K8 Section 4).
--
-- `daemons.build_version_known` is null while the newest accepted batch had no `daemonBuild`: a
-- daemon older than R-897, or one that has not pushed since its token was made. True: the daemon
-- was built with a release version (`daemon_version` holds it). False: it was built with none, so
-- its version is unknown. `build_commit` is the source commit when the build knew it,
-- `build_architecture` the architecture, `build_updater` how the program is replaced: `unit` (the
-- second unit of ROL-015), `none` (only a person, ROL-044) or `anima_os` (the image, AOS-030). The
-- hub writes them with the time of the last batch, as `daemon_version`, and forgets them at a new
-- token. The checks are the K8 forms; the batch check holds the same rules (`daemon-core`).
--
-- Nullable columns with no default only: no table rewrite, and the hub before this migration
-- still reads and writes the table (ROL-034, DB-010).

alter table metrics.daemons
    add column build_version_known boolean null,
    add column build_commit text null check (build_commit ~ '^[0-9a-f]{40}$'),
    add column build_architecture text null check (build_architecture ~ '^[a-z0-9_]{1,32}$'),
    add column build_updater text null check (build_updater in ('unit', 'none', 'anima_os')),
    add constraint daemons_build_whole check (
        (build_version_known is null and build_commit is null and build_architecture is null
            and build_updater is null)
        or (build_version_known is not null and build_architecture is not null
            and build_updater is not null)
    );
