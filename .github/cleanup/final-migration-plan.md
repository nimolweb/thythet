# Final independent service migration plan

Scope: thythetopen-nimol/thythet only, branch cleanup/independent-project.
Baseline: 9cb44d082e158342f261a0b3ce49089eed661445. Recovery branch backup/pre-cleanup-2026-12-06 and fork main remain at c304d19430cb000cee7ac5246210e67e2552048a. Do not modify the original repository, original Firebase projects, original Cloudinary accounts, original domain or production data.

## Verified milestone
- Installer workflow 47675331298: all seven packaging jobs and staging passed; ten installer files.
- Eight installer files were independently checksum-verified in phase 9; the final two were verified in the read-only GitHub Actions job 146166903757, run 47676326374. The 608522884-byte ZIP matched the recorded SHA-256.
- BibleApp-0.1.1-win-x64.exe (305615216 bytes): 079bca6f069a2b38c127610eb448549f670f3c2924023847dd7123bf6ee00f09
- BibleApp-0.1.1-win-x64.msi (303120384 bytes): 997c6856cd57a7fa306c2eac50c349b6000265ffde8dc47fbad175f395b57bb5
- Final audit 47676326206: all configured tests passed. Complete service inventory artifact 15998689411: 2693 text files scanned, 45 additional skipped; Firebase 214, Auth 209, RTDB 215, Storage 207, Cloudinary 150, other cloud 2, original domain 188. Static references overlap; no Firestore matches. Audit success is not proof of production isolation.
- Installers are temporary test artifacts, unsigned or ad-hoc signed, using checked-in Electron renderers. Real-device tests, production signing, dependency lock review and release publication remain pending.

## Step 1 — decide service ownership and scope (owner action)
Use a new service owner account. Default recommendation: empty independent databases, no copying original users or content. Confirm whether each legacy app is required before creating projects. Proposed project names below are suggestions only, subject to availability. Do not merge unrelated databases merely to reduce project count.

| Existing project ID (do not reuse) | Proposed replacement | Known roots from final audit |
| --- | --- | --- |
| macos-tahoe | nimol-tahoe | tahoe84 |
| bible1954 | nimol-bible1954 | bible, tahoe84 |
| bibleapp-software | nimol-bible | bibleapp, embedded Bible App (already disconnected) |
| thechat-a79b9 | nimol-chat | chat, chat22, thechat, multiple Kids roots |
| sunday-school-system-7f1f8 | nimol-kids | kid, kid2, kid2pro, kid3, kid3pro, kid4, kid4pro, student, sundaykidpro |
| thythet-podcast | nimol-worship | root, ListentotheWord, analytic, app, debug, faster, listentotheword, live, me, post, posts, postsermon, qt, test |
| prayinfo-pro | nimol-prayer | prayinfo2, root |
| thythet-prayinfo | nimol-prayer-legacy | prayinfo |
| qt-app-ddabb | nimol-qt | prayinfo2, qt |
| campcree-a5c70 | nimol-campcree | campcree |

Start with Tahoe84, legacy Bible and standalone Bible if those are the primary launch scope; Chat22 and Kid3Pro are Tahoe84 integrations, so provision their independent projects before enabling them. Root worship/Posts, Prayer/Quiet Time and Campcree follow. A root may use more than one project, especially Tahoe84, Kids and Quiet Time; preserve intended cross-app relationships only within the fork.

## Step 2 — provision independent services (owner action)
For each selected Firebase group: create project and Web App in Firebase Console; enable necessary sign-in providers, Realtime Database and Storage where used; record public web app config and actual authorized hostname. Start with deny-by-default rules. Keep service-account JSON, private keys and backend secrets outside Git and chat. Do not run bootstrap/admin scripts until the target project ID, RTDB URL and new account UID are verified.

Create separate Cloudinary product environment(s), restricted per-app presets or authenticated signed-upload backend. Supply only public cloud name and restricted preset names or backend URL; server signing secret stays in secret manager. Audit legacy upload/delete and local storage fallback code. Review other cloud endpoints and callback settings from the report. No original data, media, account or secret migration is authorized in this plan.

## Step 3 — implement configuration and route isolation (cleanup branch)
1. Map all exact source locations from the service-audit JSON to selected new projects, including nested apps, worker scripts, duplicate configs and dynamic/local-storage fallbacks. Replace config objects atomically per group, not by global string replacement. Fail closed when required config missing; retain offline functions and expose clear unavailable states.
2. Inventory and replace original-domain absolute URLs, root-relative paths and callbacks using the confirmed new hosting base. For GitHub project Pages, expected origin is https://thythetopen-nimol.github.io and base /thythet/; actual Pages configuration not yet confirmed. Update manifests, SW scopes/cache versions, service-worker precache lists and install links; avoid sharing local-storage origin with unrelated apps where applicable.
3. Implement new backend security rules based on actual data paths and roles. Test in emulator with synthetic data, including pending/blocked, cross-user attempts, role escalation, anonymous writes, uploads and deletion. Validate storage quotas and media signing.
4. Add automated browser network tests that reject requests to inherited service destinations, including custom domain, original storage and release endpoints. Scan generated files and service workers as well as source. Separate intentionally historical documentation from runnable references. Do not claim isolation based only on passing the current audit.

## Step 4 — verify software and independent releases
Install all ten verified test packages on matching Windows/macOS devices. Exercise offline start, Bible search, Quick Bible Search, PowerSlidePro and Super saving/export, presenter/audience windows, local fonts, embedded reader, account offline behavior, uninstall and coexistence with original apps. No auto-updater networking while channels are unprovisioned. Verify installation/signing and privacy behavior. Rebuild after any runtime changes; old artifact hashes apply only to the original build. Use distinct product tags (powerslidepro-desktop-v0.1.21, powerslidesuper-v1.0.18, bibleapp-v0.1.1 or increment if code changes require it). Verify release files and checksums, then enable product-specific update channels only after metadata and upgrade tests pass. Publish exclusively in the fork with explicit approval.

## Step 5 — release gate and rollback
Before publication require: independent credentials configured; emulator security tests passed; no inherited production traffic in browser tests; all required apps work; verified installers and download links; hosting base, auth callbacks and cache scopes tested; owner approval. Keep main and backup unchanged until review. Deploy only from approved fork source to approved new hostname. Rollback using the prior verified independent revision; the pre-cleanup branch is source recovery only and must never be deployed as an independent site because it retains inherited production settings. No original infrastructure changes. Do not rewrite Git history to reduce storage without separate authorization.

## Required owner inputs
- Confirm desired launch scope and new hostname (default proposal: GitHub project Pages).
- Public Firebase web configuration objects for selected groups and confirmation Auth/RTDB/Storage were independently provisioned. Never send service-account JSON or private keys.
- New Cloudinary public cloud name and restricted preset(s), or independent signed-upload backend URL.
- Confirm empty databases (recommended) versus a separately authorized, privacy-reviewed migration; no original data will be copied by default.

Current status: repository cleanup and configured offline tests complete; all installer integrity checks complete; independent cloud provisioning, actual runtime isolation, real-device testing, signing, public release and deployment outstanding.
