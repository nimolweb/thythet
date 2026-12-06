# Cleanup phase 5 — dedicated PowerSlidePro source

Phase 4 run 47673303161 passed every configured step. Baseline f7f2486b6ed7d51689e4c0a12b92c2d5359a7410. Backup branch backup/pre-cleanup-2026-12-06 remains at c304d19430cb000cee7ac5246210e67e2552048a.

The Tahoe83 root is already excluded from Pages. Its desktop stage script reads apps/deckcraft-web, assets/fonts, PowerSlidePro presentation JS/HTML/logo, data/books and its own shell. Its tests also use deckcraft-src. Preserve these paths and the unique Tahoe83 presenter bridge. Retain the Rust workspace, installer metadata, fonts, data, and compiled renderer so this desktop release is independent of a moving Tahoe84 or Super renderer. No source code or configuration of the active Tahoe84, PowerSlideSuper or Bible App was altered in this phase.

Archive only exact duplicates of the six unrelated creative-app trees, five old web app subtrees and the old Tahoe83 web shell, manifest and service worker. Each removed file has a byte-identical counterpart (Git blob hash) in Tahoe84 or PowerSlideSuper; the machine-readable map is in phase-5-duplicates.json. The retired Tahoe83 website is not intended to run independently. The PowerSlidePro desktop shell remains intact and stages into its original virtual payload/tahoe80 path.

- tahoe83/effect: 20 files; 64254022 bytes
- tahoe83/grid: 13 files; 20307535 bytes
- tahoe83/pdf: 12 files; 42809047 bytes
- tahoe83/photo: 15 files; 12303045 bytes
- tahoe83/vector: 36 files; 76866723 bytes
- tahoe83/word: 13 files; 45886949 bytes
- tahoe83/apps/allsong-next: 2 files; 25712 bytes
- tahoe83/apps/bible-next: 3 files; 83767 bytes
- tahoe83/apps/bible: 5 files; 135159 bytes
- tahoe83/apps/powerslide-next: 2 files; 127569 bytes
- tahoe83/apps/powerslide: 6 files; 285226 bytes
- Old web shell files: 3; 554766 bytes.
- Total: 130 files; 263639520 bytes.

Expand the offline Pro tests to all desktop unit tests plus generator paste tests. This is not a complete Windows/macOS installer build or a live browser/cloud test. Preserve the unnumbered Tahoe and other standalone sites pending separate review; retained fonts and compiled runtime copies intentionally remain self-contained for rebuild and offline behavior. Do not merge or publish until original service connections are replaced and final validation is complete.
