# Independent service setup — thythetopen-nimol/thythet

**Do not deploy the website yet.** The cleanup branch is not a production-ready independent service. All original services and repositories must remain unchanged. No cloud project has been provisioned or accessed by this cleanup.

## Confirmed inherited Firebase groups

| Application entry points inspected | Existing project ID (do not reuse) | Proposed new project name (availability unverified) |
| --- | --- | --- |
| Root worship/audio site, Posts | thythet-podcast | nimol-worship |
| Tahoe84 | macos-tahoe | nimol-tahoe |
| Chat22 | thechat-a79b9 | nimol-chat |
| Kid3Pro, SundayKidPro and related Kids versions | sunday-school-system-7f1f8 | nimol-kids |
| Prayer Info 2 | prayinfo-pro | nimol-prayer |
| Bible App and embedded Bible reader | bibleapp-software (already disconnected) | nimol-bible |

The complete Phase 9 static report (workflow 47675478996, artifact 15998243078) additionally identifies these four inherited projects:
 
| Application roots | Existing project ID (do not reuse) | Suggested new project name (unverified) |
| --- | --- | --- |
| bible, tahoe84 | bible1954 | nimol-bible1954 |
| campcree | campcree-a5c70 | nimol-campcree |
| prayinfo | thythet-prayinfo | nimol-prayer-legacy |
| prayinfo2, qt | qt-app-ddabb | nimol-qt |

Nine original project IDs still occur in source; Bible App's separate tenth historical project is already disconnected. Decide whether each identified group is still required before provisioning. Do not consolidate groups without reviewing their data boundaries. The report examined 2693 text files; 45 additional binary fixtures were skipped, besides known binary extensions. 214 files match Firebase, 209 Auth, 215 RTDB, 207 Storage, 150 Cloudinary, 188 original domains, 2 other cloud endpoints. Counts overlap and include inactive code/documentation. Cloudinary locations span 29 roots; no cloud account or preset ownership was verified. The two other-cloud matches are tahoe84/index.html and tahoe84/effect/ATTRIBUTION.md. The full report contains 289 matching file records and exact line locations. The report ZIP SHA-256 was independently verified against GitHub metadata. No Firestore match was detected; dynamic configuration and compiled code remain unverified. Run the cleanup audit and read service-audit.json for all matching files, project IDs and source line locations. It deliberately does not print API keys, tokens, upload presets or secret values. A match is not proof of runtime use. Preserve sharing only between intended applications inside the new fork.

## 1. Firebase (new account/project access required)

Use https://console.firebase.google.com/ with the intended new service owner. Create separate projects for the groups above; choose available IDs and register a Web App for each. Enable Authentication providers actually needed by each app (including Google where already supported); create Realtime Database in the chosen region, and Storage only where required. Do not start from public/test-mode rules. Add the actual future trusted deployment hostname to Authentication authorized domains; for project Pages this is normally thythetopen-nimol.github.io, not the original thythet.com. Configure any OAuth redirect origin and callback as required by the new project. Copy only the public web app configuration into the fork, including matching apiKey, authDomain, databaseURL, projectId, storageBucket, messagingSenderId and appId. Keep private credentials out of Git and chat.

For each group, review actual database paths, ownership, role/approval logic, storage operations and queries before writing deny-by-default rules. Test unauthorized users, pending/blocked accounts, cross-user reads and writes, owner/admin access, uploads, and deletion in the Firebase Emulator Suite. Never infer safe production rules from the client source alone. Keep separate backups. Do not export or migrate original users, messages, school records, or other production data without separate authorization and privacy review.

Bible App: see bibleapp/firebase/SETUP.md for existing owner bootstrap and manual backup behavior. Its two client configurations remain blank until the new project is ready. Use a trusted local Admin SDK environment, confirm the target project ID and RTDB URL before any admin command, and use the new project's own user UID. Desktop Google sign-in is not supported by the current standalone Tauri flow; do not claim otherwise. Existing guide references to thythet.com describe the old deployment, not the fork.

## 2. Cloudinary and other APIs

Open https://console.cloudinary.com/ under the new owner and create a separate product environment (or independent account). Configure its own cloud name and dedicated upload presets for each group that needs media. Prefer signed uploads through a new authenticated backend; if unsigned upload presets are necessary, tightly restrict accepted formats, sizes, folders, moderation and rate limits. Never expose API secrets or unrestricted upload signing keys in client code. Do not reuse original cloud names, presets, URLs or secret values. Audit local-storage configuration fallbacks and admin-managed storage routes as well as inline settings. Existing Kids multi-storage setup is described in kid4pro/CLOUDINARY-MULTI-STORAGE-SETUP.md. Verify uploads and deletion with new test media only. No original media transfer is included.

Review other endpoints, analytics, cloud functions and webhooks from the generated audit. Replace old callback URLs, credentials and service destinations with independent equivalents. Store backend secrets in the new provider's secret manager, not in client assets or Actions logs. Use separate billing and quotas.

## 3. Hosting and release gate

The fork has no independent releases yet. Build artifacts only: .github/workflows/independent-installers.yml. It stages on Linux, then builds PowerSlidePro 0.1.21 and PowerSlideSuper 1.0.18 on Windows x64/macOS both architectures, and Bible App 0.1.1 on Windows x64/macOS arm64/x64. The workflow uses checked-in compiled Electron renderers, not a fresh Rust/WASM rebuild. Installers are unsigned or ad-hoc signed; no Developer ID notarization or Windows code-signing is configured. Dependency locks are not present for all projects; lock and review resolved dependencies before production. Test real installation, offline launch, saving, export, Bible search, presentation windows and uninstall on each platform. Preserve existing app IDs/data formats but test co-installation with original builds before distributing. Publish only after approval, with distinct product version tags and per-product update manifests; auto-update remains disabled until the update channels are verified.

Review absolute URLs, root-relative URLs and service-worker scope/cache names for project Pages base path /thythet/. Set deployment source only in the fork; never reuse original CNAME. Before public hosting, run browser tests with isolated staging credentials and verify no original network requests. Do not merge or enable Pages until this gate passes. The backup branch is retained.

## 4. Information required to continue

- New public Firebase Web App configs for each required project, plus confirmation that independent Auth/RTDB/Storage are created. No service-account JSON or private credentials in chat.
- New Cloudinary cloud names and restricted preset names (or the independent signed upload backend endpoint).
- Preferred new hosting hostname and whether existing production data should remain entirely separate (default: empty new databases).
- Successful installer workflow and real-device tests. Publishing and enabling updates are separate steps.

## Final verification milestone (Phase 10)
All ten installers built and passed checksum verification. Build run 47675331298 succeeded; the large Bible Windows artifact was verified in read-only run 47676326374. Final audit 47676326206 passed every step, including both offline Electron bundles, standalone Bible and independent release isolation checks. See final-migration-plan.md for the implementation sequence and deployment gates. No new cloud projects or public releases exist as a result of this phase.
