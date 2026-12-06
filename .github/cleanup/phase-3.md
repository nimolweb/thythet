# Cleanup phase 3

Validation 47671243377 passed on c10d580. Backup remains backup/pre-cleanup-2026-12-06.
- Archive tahoe78 (seven references, all PowerSlidePro desktop README history; already excluded from Pages).
- Archive kid-draft and kid2pro-draft (zero cross-path text matches; draft folders retained in backup). Their external URLs are not guaranteed unused.
- Clean stale Jekyll exclusions for the now-archived Tahoe roots.
- Validate PowerSlidePro from tahoe83 (latest historical independent Pro desktop package, v0.1.21), not the older tahoe79/80 workflows. The existing stage script resolves inputs within its source root and generates a virtual payload/tahoe80 directory. Keep that internal route, the Tahoe77 presenter identifier and saved settings keys intact.
- Add offline Bible App checks and literal legacy path references with line numbers to the audit. These checks are not actual installer builds or live service tests.

- tahoe78: 696 files, 101613498 bytes
- kid-draft: 17 files, 5880362 bytes
- kid2pro-draft: 34 files, 6771237 bytes

The old Tahoe83 release workflow remains in the backup; the new validation is read-only and does not publish installers. Retain tahoe77, tahoe79–83 and unnumbered tahoe pending literal dependency review and migration. Do not remove chat22 or existing standalone app routes. Original Firebase configurations and release links still require independent services and are not accessed by these checks. Do not merge until service separation and runtime testing.
