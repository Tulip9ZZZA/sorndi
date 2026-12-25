# Push & Release Checklist

1. Run local verification:
   ```bash
   ./scripts/verify.sh
   ```
2. Confirm clean git status and review commits:
   ```bash
   git status
   git log --oneline
   ```
3. Add your remote and push `main` plus the `v0.3.0` tag:
   ```bash
   git remote add origin <your-repo-url>
   git push -u origin main
   git tag -a v0.3.0 -m "SORNDI v0.3.0"
   git push origin v0.3.0
   ```
4. GitHub Actions `.github/workflows/ci.yml` runs fmt, clippy, and tests on Linux and Windows; `.github/workflows/release.yml` builds the Windows (`x86_64-pc-windows-msvc`) and Linux (`x86_64-unknown-linux-gnu`) release binaries on `v*` tags.
