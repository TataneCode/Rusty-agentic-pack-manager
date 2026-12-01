---
name: archify-setup
description: "Install the archify CLI (npm package `archify`) globally and verify its Node.js prerequisite, so the `archify` and `archify-pr` skills can run. Use when archify commands are missing, when the user asks to set up archify, or when a diagram request fails because the CLI is not installed."
license: Apache-2.0
---

# Archify setup — install the CLI via npm

The `archify` and `archify-pr` skills are prompt wrappers: every diagram,
explainer, story or PR visual is produced by the `archify` CLI
(`bin/archify.mjs` inside the npm package). This skill installs that binary.

## 1. Check the prerequisite: Node.js

```bash
node --version   # must be >= 18 (package `engines` field)
npm --version
```

If Node.js is missing or older than 18, stop and tell the user to install
Node.js 18+ first (https://nodejs.org or their package manager). Do not
proceed without it.

## 2. Install archify globally

```bash
npm install -g archify
```

## 3. Verify the installation

```bash
command -v archify     # binary on PATH, e.g. /usr/local/bin/archify
archify --version      # expect 3.3.4 or newer
archify doctor         # self-check reported by the installed package
```

Report the resolved binary path and the version. If `doctor` reports
problems, relay them verbatim and stop — do not try to fix the package.

## 4. Using the skills afterwards

With a global install, run CLI commands as `archify <command>` (the binary
on PATH) instead of `node bin/archify.mjs <command>`. Schemas, examples and
references resolve inside the installed package (`$(npm root -g)/archify/`).
Artifacts go to `.archify/<type>-<slug>-<timestamp>/` in the working
directory, as described by the `archify` skill.
