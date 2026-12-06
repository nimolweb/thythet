# Phase 9 verification
Installer workflow 47675331298 completed successfully: all seven packaging jobs and staging passed. Cloud audit 47675478996 completed successfully. Independently downloaded and verified six installer ZIPs (8 installers), ZIP SHA-256 against GitHub metadata and each enclosed file against SHA256SUMS.txt. Both Electron Windows EXEs also matched SHA-512 in latest.yml. macOS Electron ad-hoc signature checks passed in original packaging CI; not Developer ID notarization. No real-device installation or runtime test was performed.

| Artifact ID | Files verified independently |
| --- | --- |
| 15998471974 | PowerSlidePro Windows EXE, blockmap, latest.yml |
| 15997509470 | PowerSlidePro Intel and ARM DMGs |
| 15998299059 | PowerSlideSuper Windows EXE, blockmap, latest.yml |
| 15998776243 | PowerSlideSuper Intel and ARM DMGs |
| 15998961531 | Bible App Intel DMG |
| 15997529676 | Bible App ARM DMG |

Bible App Windows artifact 15998053761 contains expected EXE/MSI according to successful build. Its 608522884-byte ZIP exceeds connector download limit of 536870912 bytes. The separate read-only verification workflow checks the exact archived ZIP digest and both enclosed SHA-256 entries; verification pending until that run succeeds. No public releases or production cloud changes.

The complete service audit was independently downloaded and ZIP checksum verified. See updated independent-service-setup.md. The original repository and fork main/backup remain untouched. No changes to runtime application files in this phase.
