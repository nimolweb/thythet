# Archived in cleanup phase 2

Baseline audit: https://github.com/thythetopen-nimol/thythet/actions/runs/47670591403 (passed).
Backup: backup/pre-cleanup-2026-12-06, commit c304d19430cb000cee7ac5246210e67e2552048a.

The text audit found no references outside each candidate to tahoe1 through tahoe6 and tahoe76, and only _config.yml exclusion references to tahoe7 and tahoe8. All nine were already excluded from publication. Fourteen root drafts had no text references. These paths were archived by removing them from this branch while retaining them in the backup. The audit skipped binaries and some unreadable files; dynamic paths and external links have not been fully tested. This is a reversible candidate cleanup, not proof of runtime equivalence.

- tahoe1: 691 files; 100252195 bytes
- tahoe2: 85 files; 14963068 bytes
- tahoe3: 86 files; 15430451 bytes
- tahoe4: 86 files; 15460500 bytes
- tahoe5: 87 files; 15173045 bytes
- tahoe6: 96 files; 23100668 bytes
- tahoe7: 94 files; 16819407 bytes
- tahoe8: 94 files; 16831941 bytes
- tahoe76: 691 files; 100252189 bytes
- Root drafts: 14 files.
- Total removed: 2024 files; 321043311 bytes.

Retained: tahoe (unversioned), tahoe77–84, PowerSlideSuper, Bible App, all other apps, existing assets and build sources. No external service was contacted or reconfigured. The new audit continues scanning references to removed paths. Do not merge until runtime validation and service separation are complete.
