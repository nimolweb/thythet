# Cleanup phase 4

Phase 3 run 47672858296 failed at Bible App's stale assertion expecting a direct selectedData().map call. The actual handler selects items, offers them to the combined editor, falls back to standalone presentation only if needed, and handles empty selection. Replace the brittle assertion with a behavioral VM check of the actual handler. No application runtime code changed.

PowerSlidePro offline stage and 14 selected tests passed; PowerSlideSuper 13 selected tests passed. Literal path scan outside historical Tahoe folders showed no path references for tahoe77/82; tahoe79 only historical README build commands; tahoe80 virtual desktop payload paths, which must stay; tahoe81 documentation about previous deployment locations. Tahoe83 source contents are identical by Git hash to Tahoe84 or PowerSlideSuper except its own presentation bridge, which was inspected and contains no literal paths to the retired folders. The unnumbered Tahoe's main entry files were also reviewed, but retain that root pending broader review.

Archive the following previously Pages-excluded roots on the cleanup branch only:
- tahoe77: 695 files, 100630179 bytes
- tahoe79: 725 files, 103680762 bytes
- tahoe80: 736 files, 103874996 bytes
- tahoe81: 846 files, 366321096 bytes
- tahoe82: 847 files, 366340643 bytes

Backup remains backup/pre-cleanup-2026-12-06 at c304d19430cb000cee7ac5246210e67e2552048a. Retain tahoe, tahoe83, tahoe84, powerslidesuper, Bible App and other application roots. Update README build paths, preserve virtual payload/tahoe80 identifiers, and extend literal reporting to include retained historical roots. Some binary/dynamic paths, docs with historical links and external consumers remain unverified; restore from backup if tests uncover a dependency. Do not merge or publish until independent cloud, release configuration and full runtime testing are complete.
