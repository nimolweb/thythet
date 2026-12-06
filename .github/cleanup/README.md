# Independent fork cleanup: isolation and audit

Target: nimolweb/thythet only.
Baseline: c304d19430cb000cee7ac5246210e67e2552048a
Recovery: backup/pre-cleanup-2026-12-06 (do not delete or rewrite).
Work branch: cleanup/independent-project. Do not merge or publish until validation.

## Phase 1
- Remove the inherited CNAME (thythet.com) from this branch; it remains in the backup.
- Remove all 35 inherited Actions workflow files from this branch. They are recoverable on the backup branch. They are not all obsolete: restore and reconfigure needed build workflows after review.
- Add a branch-restricted, read-only, non-deploying dependency audit and selected existing PowerSlideSuper tests. No Firebase requests, release uploads or production deployments are part of this audit.
- Preserve all application source, historical folders and media until dependency evidence is available.

## Known migration blockers
- _config.yml already excludes the 17 historical Tahoe directories from Pages publication.
- PowerSlidePro builds depend on tahoe79 and tahoe83, and packaged payload names such as tahoe80. Audit relative and generated paths before migrating.
- PowerSlideSuper build source is powerslidesuper; Tahoe84 is the active web app.
- Tahoe84 download JavaScript references releases in thythet/thythet and thythet/powerslidesuper. New releases must exist before links are changed.
- The root site uses thythet-podcast Firebase; Bible App and PowerSlideSuper Bible App use bibleapp-software. Provision independent Firebase projects, auth, rules, storage and APIs before opening or deploying the fork.
- Original custom domain and asset URLs occur in source. A project Pages URL requires base-path checks. Never reuse the original custom domain.
- Review old chat/kid/posts/prayer folders, drafts and shared binary assets using the audit report and runtime tests. Exact duplicate Git blobs do not establish that a path is unused.
- No source or configuration in the original repository may be written. No actual old app folder deletion, production data transfer, release publishing or live test has been authorized by passing this audit alone.

A backup branch retains historical objects; reducing the working tree is not equivalent to reducing Git storage. Do not rewrite history without separate authorization.

## Current milestone
Phase 11 complete: audit 47690794801 and installer workflow 47690794833 (final verifier 146215512001) passed. See [verified checksums](phase-11-verification.json) and [Phase 12 hosting plan](phase-12-hosting-plan.md). No production deployment is authorized.
