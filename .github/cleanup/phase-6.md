# Cleanup phase 6

Phase 5 validation 47673636064 passed. Baseline d5e0ac3e3f28e496a31640012a3876cd509bc5e0. Backup: backup/pre-cleanup-2026-12-06 at c304d19430cb000cee7ac5246210e67e2552048a.

PowerSlideSuper is excluded from Pages; powerslidesuper-web.html redirects to Tahoe84. Its desktop stage reads the local compiled renderer, fonts, presenter assets, Scripture books, desktop shell and BibleApp web reader. None of the six creative app trees or five old web-app subtrees is staged. All files in these subtrees match Tahoe84 byte-for-byte; see phase-6-duplicates.json. Archive the retired Super web shell, manifest and service worker as well; the web redirect and Tahoe84 are unchanged. The old shell's differing bytes remain in backup. All desktop input paths and runtime virtual payload/tahoe80 remain intact.

The unnumbered Tahoe root was already excluded from Pages; the phase 5 literal path audit found no cross-root path-shaped references, although there were 131 broad textual references to Tahoe and dynamic paths are not proven absent. Archive this historical root, including 39 files without identical copies outside the root, in the recoverable backup. This is not a claim of equivalent historical functionality; restore it if validation discovers a needed feature or external route. The current application roots are not modified.

- powerslidesuper/effect: 20 files; 64254022 bytes
- powerslidesuper/grid: 13 files; 20307535 bytes
- powerslidesuper/pdf: 12 files; 42809047 bytes
- powerslidesuper/photo: 15 files; 12303045 bytes
- powerslidesuper/vector: 36 files; 76866723 bytes
- powerslidesuper/word: 13 files; 45886949 bytes
- powerslidesuper/apps/allsong-next: 2 files; 25712 bytes
- powerslidesuper/apps/bible-next: 3 files; 83767 bytes
- powerslidesuper/apps/bible: 5 files; 135159 bytes
- powerslidesuper/apps/powerslide-next: 2 files; 127569 bytes
- powerslidesuper/apps/powerslide: 6 files; 285226 bytes
- tahoe: 262 files; 46639725 bytes
- Retired Super shell files: 3; 554766 bytes.
- Total removed: 392 files; 310279245 bytes.

Expand validation to run the existing full PowerSlideSuper npm check, including pinned build-only Inter preparation, generated icons, offline stage, Bible integration and Scripture UI tests. The workflow is read-only and does not publish, deploy or contact original Firebase. Build dependency downloads are required for these tests; installed desktop runtime remains offline-capable. Actual Windows/macOS builds and manual tests, independent releases and cloud configuration remain outstanding. Do not merge or publish yet.
