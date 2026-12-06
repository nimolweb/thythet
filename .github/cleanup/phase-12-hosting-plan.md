# Phase 12 — Hosting isolation preparation

Status: prepared, not implemented or deployed. Phase 11 source and installer validation passed at 322c69d39c13a1da07478778a1dae88d25996074. See phase-11-verification.json for the exact ten installer digests.

## Scope and safety
- Work exclusively in nimolweb/thythet, cleanup/independent-project. Main and backup remain at c304d19430cb000cee7ac5246210e67e2552048a. Do not merge, alter Pages settings, DNS, original repositories or cloud services, or publish releases during preparation.
- Proposed staging/production origin: https://nimolweb.github.io, project base /thythet/. This is the environment URL from the prior Pages workflow 47686417021, not proof of isolated live hosting or approval of public deployment.
- Cleanup branch tree has no CNAME. Main retains the original-domain configuration. Do not reintroduce it or change original DNS. Owner approval and independent runtime services are required before enabling a new deployment.

## Confirmed starting inventory
- Root index.html retains original canonical, social preview, favicon and preconnect URLs. Tahoe84 index.html references the original Krasar font URL and original authentication guidance.
- Tahoe84 manifest uses relative scope and start URL but identifies itself as Tahoe83. Its service worker uses tahoe83 cache prefixes and same-origin caching. Review worker scope, fetch path boundaries and cache deletion before changes.
- The PowerSlideSuper web redirect already uses ../tahoe84/ and the new independent releases URL; keep these correct.
- Multiple standalone Bible, Chat, Kids, Tahoe84 and embedded application manifests and service workers remain. Audit their scopes, paths, generated resources and offline entry points.
- The current service audit still inventories inherited Firebase/Cloudinary dependencies. Hosting changes alone cannot make them safe.

## Implementation order (separate Phase 12 approval)
1. Inventory tracked source and generated assets: old domain literals (including protocol-relative URLs), root-relative URLs, CSS url(), JS fetch/new URL/navigation, iframe and callback destinations, canonical/social metadata, manifests, service worker registration and precache targets. Record exact paths/lines; distinguish documentation and external third-party dependencies.
2. Define a consistent project-relative base resolver and use existing relative paths where possible; preserve independent desktop file:// and localhost staging flows. Do not globally rewrite original account names, app IDs or embedded package paths. Copy/use local assets only if present and permitted; report missing assets rather than silently pointing at original host.
3. Check root, Tahoe84, PowerSlideSuper redirect, Bible, retained Chat/Kids/Posts/Prayer and nested app routes under /thythet/. Fix manifest identity and worker scope/cache namespace safely; avoid deleting unrelated caches. Add cache revision changes where needed.
4. Run isolated local static/Jekyll staging at /thythet/ with network blocked or mocked for original services. Test deep links, iframe routes, local assets, manifest icons, precache responses, offline reload, and desktop staging. Do not send test writes or authentication requests to original Firebase or Cloudinary. Report unresolved runtime endpoints; require fail-closed behavior or explicit isolation before public use.
5. Record results and blockers; rerun Phase 11 tests and rebuild any affected desktop packages before distribution. No Pages deploy workflow, production release or DNS action in Phase 12 without separate approval.

## Completion criteria
- No unintended original-domain requests in approved local/staging browser tests; no missing required local routes or precache resources; independent base-path and service-worker behavior tested.
- No new CNAME or original-domain redirect; no change to main, backup or original services.
- Cloud migration, security rules, real-device tests and independent release publication remain separate gates. Production deployment is blocked until they pass.
