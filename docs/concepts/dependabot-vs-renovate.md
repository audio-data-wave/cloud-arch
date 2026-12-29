# Dependabot vs self-hosted Renovate

> Concept note on updating versions pinned in Dockerfiles. Not a decision record.


## Short answer

Both tools produce the same kind of output: a branch and a pull request (PR) that edits the Dockerfile. They differ
in which pins they update and in what comes with the PR.

The main difference is tool versions stored in `ARG`. Dependabot leaves them stale without any warning. Renovate
updates them if they are annotated.


## Example

The version numbers and digests below are invented. Starting Dockerfile:

```dockerfile
FROM rust:1.90.0-alpine
# renovate: datasource=crate depName=cargo-chef
ARG CARGO_CHEF_VERSION=0.1.70
```

Dependabot PR:

```diff
-FROM rust:1.90.0-alpine
+FROM rust:1.91.0-alpine
```

Renovate PR:

```diff
-FROM rust:1.90.0-alpine
+FROM rust:1.91.0-alpine@sha256:abc...
 # renovate: datasource=crate depName=cargo-chef
-ARG CARGO_CHEF_VERSION=0.1.70
+ARG CARGO_CHEF_VERSION=0.1.71
```

This Renovate output needs the following in `renovate.json`:

- `docker:pinDigests`: adds the digest. A tag can be moved to another image, so only a digest is immutable.
- `customManagers:dockerfileVersions`: updates `ARG` and `ENV` lines whose name ends in `_VERSION` and that have a
  `# renovate:` comment directly above.
- A `packageRules` entry with a `groupName`: puts both changes in one PR.


## Comparison

| | Dependabot | Self-hosted Renovate |
|---|---|---|
| `FROM` tag | Updates | Updates |
| Digest already present | Updates | Updates |
| Digest missing | Leaves it missing | Adds it |
| Same tag, new digest | Not confirmed | Opens a PR |
| Tool version in `ARG` | Ignores | Updates if annotated |
| PR author | `dependabot[bot]` | Owner of the token: a user (PAT) or a GitHub App |
| PR body | Release notes, changelog and commits when available | Version table, release notes when available, rebase checkbox |
| Overview | Dependabot page under the repository's Insights | "Dependency Dashboard" issue listing pending and open updates |
| Logs | GitHub UI | Workflow or container logs |
| First run | Opens update PRs | Opens a "Configure Renovate" PR if no config is committed, otherwise update PRs |


## PR author and reviews

With a personal access token (PAT), Renovate's PRs are authored by the token's owner, who cannot approve their own
PRs. If branch protection requires a review, use a GitHub App token.


## What was verified

- **Checked in the Renovate repository (2026-12-29)**: digest pinning, digest updates for an unchanged tag, and the
  `ARG`/`ENV` annotation format.
- **Not checked against documentation**: the Dependabot column and the remaining rows. Confirm them before basing a
  decision on them.


## Sources

- [Renovate: Docker](https://docs.renovatebot.com/docker/)
- [Renovate: Dockerfile manager](https://docs.renovatebot.com/modules/manager/dockerfile/)
