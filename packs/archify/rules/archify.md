# archify — prerequisites

Source: [tt-a1i/archify](https://github.com/tt-a1i/archify) (Apache-2.0).

The `archify` and `archify-pr` skills are prompt wrappers around the `archify`
CLI; without the binary they cannot produce anything.

- **Node.js >= 18** and **npm** must be installed.
- The CLI is installed globally with `npm install -g archify` (run the
  `archify-setup` skill to do it and verify with `archify doctor`).
- Run CLI commands as `archify <command>` (binary on PATH), not
  `node bin/archify.mjs`.
- Generated artifacts live in `.archify/<type>-<slug>-<timestamp>/` under
  the working directory.
