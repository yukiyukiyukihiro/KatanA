# ============================================================
# Release / Packaging
# ============================================================

# Build macOS .app bundle (release)
package-mac:
    scripts/build/package-mac.sh {{VERSION}}

# Build Linux zip artifact
package-linux:
    scripts/build/package-linux.sh

# Build Windows MSI and ZIP artifacts
package-windows:
    scripts/build/package-windows.sh

# Build macOS .dmg installer from .app bundle
dmg: package-mac
    @FORCE={{FORCE}} scripts/build/dmg.sh {{VERSION}}

# Prepare a local release on a release branch (usage: KATANA_RELEASE_ISSUE=123 just VERSION=x.y.z release)
release: version-required
    @scripts/release/bump-version.sh {{VERSION}}
    @echo ""
    @echo "✅ Version bump completed!"
    @echo "   Next steps:"
    @echo "   1. Review changes (git diff)"
    @echo "   2. Create a PR to master"

# Run preflight release checks without publishing (usage: just VERSION=x.y.z release-preflight)
release-preflight: version-required
    @scripts/release/preflight.sh {{VERSION}}
