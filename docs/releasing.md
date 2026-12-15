# Releasing

Releases are built by GitHub Actions ([release.yml](../.github/workflows/release.yml)).

1. Set the same version in three files:
   - `linux/package.json` → `"version"`
   - `windows/src-tauri/tauri.conf.json` → `"version"`
   - `windows/src-tauri/Cargo.toml` → `version`
2. Commit and push.
3. Tag and push the tag:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```
4. Actions creates the release and uploads:
   - `151W-<version>-linux-amd64.deb`
   - `151W_<version>_x64-setup.exe`

Users get the new version by running the install command from the README again.
