# scripts/

User-facing helpers that ship alongside the app or the docs.

| Script        | Purpose                                                                     |
|---------------|-----------------------------------------------------------------------------|
| `install.sh`  | The `curl | sh` one-liner the homepage advertises. Pulls the latest        |
|               | universal .dmg from GitHub Releases and drops the .app in /Applications.   |

The site workflow (`.github/workflows/site.yml`) copies `install.sh` into the
published site so the homepage's `curl` URL resolves.
