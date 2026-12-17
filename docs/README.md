# Documentation development

MarketForge uses Zensical for its public documentation. User-facing sources live in `content/`. The site navigation is defined in `zensical.toml`. Build and serve from the documentation directory. If a preview process already shares that output directory, use an isolated copy for verification to avoid mixing assets written by different Zensical versions.

Run these commands from the repository root with Python 3.12, as used in CI. Create the documentation environment only if it is missing.

```bash
python3 -m venv docs/.venv
docs/.venv/bin/python -m pip install -r docs/requirements.txt

# Preview locally (default: http://127.0.0.1:8000)
(cd docs && .venv/bin/zensical serve)

# Stop the preview with Ctrl-C before validating in the same directory.
(cd docs && .venv/bin/zensical build --clean --strict)
python3 docs/check_links.py
```

Keep Forge in its own environment. Git ignores the generated site in `docs/site/`, the documentation environment in `docs/.venv/` and the Zensical cache in `docs/.cache/`.

Zensical is pinned in `requirements.txt`. Mermaid and source footnotes are enabled in the site configuration. Check both in a browser after changing a diagram or citation. Configuration follows the official [basics](https://zensical.org/docs/setup/basics/) and [navigation](https://zensical.org/docs/setup/navigation/) documentation and is checked by a strict build. System fonts and local branding keep the core site independent of remote assets after dependencies are installed.

When updating a workflow, also execute its focused verification in the guarded testing environment. Keep provider-dependent checks separate from the site build and link checker.

## GitHub Pages

The [Documentation workflow](../.github/workflows/docs.yml) can publish automatically when a push to `main` changes the documentation, managed Bybit recipe, listed repository metadata or workflow itself. Manual dispatch also requires `main`. Both paths deploy the site, so obtain publication authorization first. Confirm **Settings → Pages → Source** is **GitHub Actions** before publishing.

The build installs the pinned dependencies and runs the clean strict build above. The link checker verifies local links, fragments and assets and compares the downloadable Bybit example with the managed recipe. Only a successful build passes `docs/site/` to the deploy job through the Pages artifact. Check the Actions run, the `github-pages` deployment and the published pages against the intended commit. Keep generated files out of Git and leave `gh-pages` untouched.
