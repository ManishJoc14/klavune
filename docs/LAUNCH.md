# Private launch review

The local preview is unpublished. Keep the repository private. The web archive is for review until the owner approves distribution.

## Owner decisions

- Free edition published by Dharmananda Joshi, Kathmandu, Nepal. Contact manishjoc14@gmail.com. Confirm intended markets. Clear the product name and domain.
- Review docs/EULA.txt, docs/TERMS.txt and docs/PRIVACY.md with local counsel. Confirm dates, free internal workplace deployment, restrictions on external distribution and the 30-day cure period. Verify the license screen on a clean Windows install.
- Confirm hosting and CDN access logs, retention, cookies and any payment providers. Update the public privacy notice with actual practices and contact details. The current notice covers the app and local demo.
- Decide how to sign the Windows binaries. No signing key belongs in the repository. Confirm the intended publisher on both signatures before distributing signed builds.

## Release verification

Run scripts/check.ps1, scripts/package.ps1 and node tools/site-test.cjs. Inspect dist/site-preview.zip locally. It excludes development files and duplicate WAVs. Keep the full repository and raw site directory off the web. Review notices for the actual target and toolchain. Record the approved version, commit and hashes privately.

On a clean Windows machine test a browser download, install, first launch, pause, app exclusions, startup, upgrade, shutdown and uninstall. Check Windows 10 before claiming support. Test the production host's HTTPS, links, MIME types, cache invalidation and downloaded SHA-256 hashes. Retain the prior approved archive for rollback. No deployment is automated.
