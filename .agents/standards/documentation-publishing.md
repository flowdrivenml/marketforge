# Documentation Publishing Standard

## 1. Purpose

This standard defines the mandatory validation, publishing, and deployment
requirements for MarketForge documentation.

Documentation publishing is part of the software development lifecycle.

Every completed implementation that modifies documentation must result
in validated documentation being published automatically.

The objectives are:

- Keep documentation synchronized with implementation.
- Prevent publishing invalid documentation.
- Automate website generation and deployment.
- Maintain the generated website in the `gh-pages` branch.
- Publish documentation immediately after verified changes reach `main`.
- Eliminate manual publishing operations.
- Detect and report publishing failures.
- Prevent concurrent agents from interfering with deployment.

This standard applies to all public Zensical documentation.

---

## 2. Documentation Infrastructure

MarketForge uses Zensical for documentation generation.

### Source Locations

| Location | Responsibility |
| --- | --- |
| `docs/content/` | Public Markdown documentation |
| `docs/zensical.toml` | Zensical configuration and navigation |
| `docs/requirements.txt` | Pinned documentation dependencies |
| `docs/check_links.py` | Link, fragment, and example validation |
| `docs/README.md` | Documentation development instructions |
| `docs/site/` | Generated website output |
| `.github/workflows/docs.yml` | Automated validation and publishing |

The generated website directory is not an authoritative source.

Agents must modify the Markdown documentation and configuration files
rather than generated website output.

### Git Branches

| Branch | Responsibility |
| --- | --- |
| `main` | Application source code, documentation sources, and configuration |
| `gh-pages` | Generated static documentation website |

The `main` branch is authoritative.

The `gh-pages` branch contains generated artifacts.

Do not manually edit generated documentation in `gh-pages`.

---

## 3. Mandatory Publishing Lifecycle

Documentation publishing follows this sequence:

1. Implement the requested functionality.
2. Update the relevant documentation.
3. Complete implementation verification.
4. Validate the documentation build.
5. Validate documentation links and examples.
6. Review the complete source changes.
7. Commit implementation and documentation together.
8. Push verified changes to `main`.
9. Automatically trigger the documentation workflow.
10. Build the documentation from the pushed commit.
11. Publish generated website files to `gh-pages`.
12. Deploy the validated website through GitHub Pages.
13. Verify the publishing results.

Documentation must not be published independently from an unverified
implementation change.

Agents must not postpone documentation publishing to a future task.

Publishing is asynchronous relative to the source push, so agents must
distinguish a triggered deployment from a completed deployment.

---

## 4. Local Documentation Validation

Documentation validation is mandatory before committing changes.

### 4.1 Environment

The project maintains a dedicated documentation environment.

Use the existing environment when available.

Otherwise, initialize it from the repository root:

```bash
python3 -m venv docs/.venv
docs/.venv/bin/python -m pip install -r docs/requirements.txt
```

Use the dependencies pinned in `docs/requirements.txt`.

Do not upgrade Zensical or its dependencies as a side effect of an
unrelated implementation task.

Dependency upgrades require explicit verification.

### 4.2 Strict Build

Run the Zensical build from the documentation directory:

```bash
(cd docs && .venv/bin/zensical build --strict)
```

Requirements:

- The build must complete successfully.
- Build errors must be resolved.
- Strict-mode warnings that cause failure must be resolved.
- Navigation and configuration must remain valid.
- Generated output must be written to the configured site directory.

Do not disable strict validation to bypass documentation problems.

### 4.3 Clean Builds

When diagnosing caching issues or unexpected output, use:

```bash
(cd docs && .venv/bin/zensical build --clean --strict)
```

A clean build is particularly useful after:

- Changing Zensical configuration.
- Modifying navigation.
- Adding or removing Markdown extensions.
- Changing documentation dependencies.
- Encountering inconsistent generated output.

Do not delete unrelated project files during cleanup.

### 4.4 Link Validation

After a successful build, run:

```bash
python3 docs/check_links.py
```

The existing checker validates:

- Internal links.
- Generated HTML targets.
- Fragment identifiers.
- Local assets.
- Synchronization of maintained documentation examples.

All reported errors must be resolved.

Do not bypass the link checker merely to complete publishing.

### 4.5 Example Verification

Documentation examples must remain consistent with implementation.

Verify relevant:

- CLI commands.
- Configuration fields.
- TOML recipes.
- Data structures.
- Supported parameter values.
- API examples.
- Referenced source files.

The existing link checker includes validation for the maintained
Bybit Quick Start recipe.

Other examples may require focused verification.

Documentation validation does not replace implementation testing.

---

## 5. Visual Verification

Some documentation changes require checking the rendered website.

Examples include:

- Navigation changes.
- Mermaid diagrams.
- Large tables.
- Complex Markdown formatting.
- New visual components.
- Changes to site configuration or styling.

### Local Preview

Use the existing Zensical preview:

```bash
(cd docs && .venv/bin/zensical serve)
```

Inspect the affected pages.

Where relevant, verify:

- Navigation behavior.
- Heading hierarchy.
- Diagram readability.
- Table rendering.
- Code block formatting.
- Internal links.
- Desktop and narrow-screen layouts.

Do not claim visual verification unless the rendered output was
actually inspected.

If browser inspection is unavailable, report the limitation.

---

## 6. Git Integration

Documentation changes must be committed with the implementation
that requires them.

### 6.1 Atomic Development Changes

For implementation tasks:

- Complete the implementation.
- Update the affected documentation.
- Run relevant tests.
- Validate documentation.
- Review the combined changes.
- Commit code and documentation together.

Avoid unrelated documentation modifications.

Do not create separate documentation commits merely because the
documentation was written after the implementation.

### 6.2 Source Branch

The authoritative development branch is `main`.

Agents must follow the project's Git workflow for integrating
verified changes into `main`.

Do not:

- Force-push `main`.
- Overwrite concurrent agent changes.
- Commit unrelated modifications.
- Bypass required verification.
- Push generated website output to `main`.

### 6.3 Generated Website Branch

Only the designated documentation publishing workflow may update
`gh-pages`.

Agents must not:

- Manually commit generated documentation to `gh-pages`.
- Independently deploy generated website files.
- Modify the generated branch during ordinary implementation.
- Force-push the publishing branch.
- Use the publishing branch as documentation source.

This prevents conflicts between concurrent Codex agents.

---

## 7. Automated Publishing

Documentation publishing must be managed through GitHub Actions.

### 7.1 Workflow Location

The designated workflow is:

`.github/workflows/docs.yml`

If this workflow does not exist, the publishing infrastructure is
incomplete and must be established before automatic publishing can
be considered operational.

The repository must not ignore the workflow file.

### 7.2 Workflow Triggers

The documentation publishing workflow must support:

- Pushes to `main`.
- Explicit manual execution for recovery or maintenance.

Publishing must be triggered automatically when verified changes
reach `main`.

Agents must not require manual deployment commands after every
implementation task.

### 7.3 Workflow Responsibilities

The workflow must:

1. Check out the source commit.
2. Install pinned documentation dependencies.
3. Build the Zensical website in strict mode.
4. Execute the documentation link checker.
5. Stop publishing if validation fails.
6. Prepare the generated website artifacts.
7. Synchronize generated files with `gh-pages`.
8. Deploy the validated website through GitHub Pages.
9. Expose deployment status and diagnostic logs.

The workflow must publish the exact source revision it builds.

Do not deploy previously generated files when the current build fails.

### 7.4 Publishing Source

The recommended GitHub Pages configuration is:

- Source: GitHub Actions.
- Deployment environment: `github-pages`.
- Generated artifact: `docs/site/`.
- Generated branch mirror: `gh-pages`.

The publishing workflow must deploy the validated site artifact
through GitHub Pages Actions.

The `gh-pages` branch must contain the corresponding generated output.

Do not rely on a push performed using the default `GITHUB_TOKEN` to
trigger an additional branch-based GitHub Pages build.

GitHub Pages must be configured consistently with the workflow.

### 7.5 Generated Output

The generated website must contain the complete build output.

Publishing must preserve:

- HTML pages.
- Stylesheets.
- JavaScript.
- Images.
- Fonts and other required assets.
- Redirect pages.
- Other generated static resources.

The publishing process must not include:

- Source code unrelated to the website.
- Development environments.
- Credentials.
- Local caches.
- Tests.
- Temporary files.
- Unrelated repository artifacts.

The generated website must be published from the configured
Zensical output directory.

### 7.6 GitHub Pages Compatibility

The deployment must preserve the correct site base path.

The existing Zensical configuration defines the canonical site URL.

Generated links and assets must work when MarketForge is hosted under
its GitHub Pages project path.

The publishing workflow must preserve the generated site's required
assets and routing behavior.

Where applicable, include `.nojekyll` to prevent unwanted Jekyll
processing of prebuilt static files.

---

## 8. Concurrent Development and Deployment

Multiple Codex agents may work on MarketForge concurrently.

Publishing must not depend on which agent completed a task.

### Requirements

- Agents modify documentation sources in their development branches.
- Verified changes are integrated into `main`.
- The publishing workflow owns generated website updates.
- Publishing operations must be serialized.
- Concurrent publishing runs must not overwrite newer deployments.
- Failed publishing operations must remain observable.

Use GitHub Actions concurrency controls to prevent overlapping
documentation publication operations.

The workflow must avoid deploying an older source revision over
a newer successfully published revision.

Prefer publishing the latest verified state of `main`.

### Branch Safety

If the `gh-pages` branch has diverged unexpectedly:

1. Stop the conflicting publishing operation.
2. Inspect the branch state.
3. Identify the source of the conflict.
4. Preserve unrelated work.
5. Restore the expected publishing state safely.

Do not automatically force-push over unexpected branch changes.

---

## 9. Publishing Permissions

The publishing workflow must use the minimum permissions required.

### GitHub Pages

For Actions-based deployment, the deployment job requires:

- `pages: write`
- `id-token: write`

### Generated Branch

Synchronizing generated files to `gh-pages` requires repository
contents write permission.

Grant these permissions only to the workflow steps or jobs
that need them.

Do not expose deployment credentials to arbitrary scripts.

### Credentials

Requirements:

- Never commit deployment credentials.
- Do not embed personal access tokens in workflow files.
- Use GitHub-provided credentials or securely configured secrets.
- Do not print credentials in workflow logs.
- Do not grant unnecessary repository permissions.

If repository protection rules prevent deployment, report the
required configuration change.

Do not bypass branch protection.

---

## 10. Deployment Verification

A successful source push does not guarantee successful documentation
publication.

Agents must verify the publishing outcome.

### 10.1 GitHub Actions

When available, inspect the documentation workflow run associated
with the pushed commit.

Verify:

- The workflow was triggered.
- The intended source commit was checked out.
- Dependencies were installed.
- The documentation build passed.
- Link validation passed.
- Generated artifacts were published.
- The Pages deployment completed successfully.

Do not interpret a queued or running workflow as a successful deployment.

### 10.2 Generated Branch

When accessible, verify:

- `gh-pages` contains the generated site.
- The publishing operation completed.
- The output corresponds to the intended source revision.
- Required files are present.

If practical, record the source revision associated with the generated
website through workflow metadata or a generated revision manifest.

The manifest must not expose sensitive information.

### 10.3 Published Website

The canonical documentation URL is:

https://flowdrivenml.github.io/marketforge/

When deployment verification is available, check:

- The website is reachable.
- Updated pages are available.
- Important navigation paths work.
- Required assets load.
- The deployed content reflects the intended changes.

Do not assume that a completed workflow guarantees immediate
visibility of updated content through every cache.

Distinguish workflow completion from observed website availability.

---

## 11. Publishing Failures

Publishing failures must be treated as incomplete documentation work.

### Validation Failure

If Zensical or link validation fails:

1. Inspect the reported errors.
2. Identify the affected documentation.
3. Correct the problem.
4. Repeat validation.
5. Publish only after successful validation.

Do not disable verification to bypass failures.

### Workflow Failure

If the GitHub Actions workflow fails:

1. Inspect the failed job.
2. Identify the failure stage.
3. Determine whether the problem is documentation or infrastructure.
4. Apply an appropriate correction.
5. Rerun the affected workflow when safe.
6. Verify the resulting deployment.

Do not repeatedly rerun failing workflows without investigating
the underlying problem.

### Deployment Failure

If the website deployment fails:

- Preserve the validated source changes.
- Inspect deployment logs.
- Verify repository permissions.
- Verify GitHub Pages configuration.
- Check the generated artifact.
- Check branch synchronization.
- Report unresolved infrastructure problems.

Do not manually replace the generated website as a workaround.

### Unavailable Verification

If the agent cannot inspect GitHub Actions or the published website,
it must explicitly report the limitation.

Do not claim successful publication without evidence.

---

## 12. Recovery and Manual Publishing

Routine documentation publishing must remain automatic.

Manual workflow execution is permitted for:

- Recovery after infrastructure failures.
- Deployment verification.
- Rebuilding after configuration changes.
- Explicit maintenance operations.

Manual publishing must still execute the required validation.

Do not create an alternate publishing path that bypasses
the designated workflow.

If publishing infrastructure is missing, establish or repair it
as a separate infrastructure change.

Do not silently substitute manual branch modifications.

---

## 13. Documentation-Only Changes

Documentation-only changes must follow the same publishing requirements.

For documentation-only tasks:

1. Modify the relevant Markdown sources.
2. Validate the Zensical build.
3. Validate documentation links.
4. Review the changes.
5. Commit and push according to the Git workflow.
6. Verify automated publishing.

Implementation tests are required only when the documentation change
affects or depends on implementation behavior that needs verification.

Documentation-only changes must not require unnecessary application
rebuilds or unrelated integration tests.

---

## 14. Publishing Performance

Publishing should be automatic and efficient.

Requirements:

- Use pinned dependencies.
- Avoid unnecessary application builds.
- Avoid unrelated integration tests.
- Reuse supported dependency caching where beneficial.
- Keep publishing independent from production market-data services.
- Avoid unnecessary network-dependent application operations.
- Publish only validated documentation artifacts.

Do not weaken verification to reduce publishing time.

Documentation publishing must not require access to production
databases, exchange credentials, or live market-data services.

---

## 15. Completion Reporting

Agents must report documentation publishing status accurately.

A completion report should include:

### Documentation

- Updated documentation pages.
- New documentation pages.
- Navigation changes.
- Relevant examples updated.

### Validation

- Zensical build result.
- Link validation result.
- Example verification performed.
- Visual verification where applicable.

### Git

- Source branch.
- Commit identifier.
- Push status.

### Publishing

- Workflow execution status.
- Generated branch synchronization status.
- GitHub Pages deployment status.
- Published website verification, if available.

If any requirement remains incomplete, identify the blocker.

Never claim that documentation was published merely because
the source changes were pushed.

---

## 16. Required Completion Checklist

### Source Documentation

- [ ] Documentation reflects implemented behavior.
- [ ] Affected pages are updated.
- [ ] Navigation is updated where necessary.
- [ ] Examples are consistent with implementation.
- [ ] No generated website files are included in source changes.

### Local Validation

- [ ] Strict Zensical build passes.
- [ ] Link and example validation passes.
- [ ] Relevant diagrams and layout changes are reviewed.
- [ ] No sensitive information is exposed.

### Git

- [ ] Implementation and documentation changes are reviewed together.
- [ ] Changes are committed.
- [ ] Changes are pushed according to the Git workflow.
- [ ] No unrelated changes are included.

### Automated Publishing

- [ ] Documentation workflow is triggered.
- [ ] The workflow builds the intended source revision.
- [ ] Documentation validation succeeds in CI.
- [ ] Generated website files are synchronized with `gh-pages`.
- [ ] GitHub Pages deployment succeeds.
- [ ] Published content is verified when accessible.

A task must not be reported as fully published while deployment
verification remains incomplete.

If a checklist item is not applicable, explain why.

If verification is unavailable, report the limitation.

---

## 17. Related Standards

This standard operates alongside:

- `.agents/standards/documentation.md`
- `.agents/standards/documentation-style.md`
- `.agents/standards/documentation-structure.md`

Git commit and branch behavior may additionally be governed by
a separate project Git standard.

The documentation standard defines the requirements.

The publishing workflow implements the automated deployment.

Both must remain consistent.
