# Contributing to LocalInbox

Thanks for helping improve LocalInbox. Bug reports, fixes and new features are all welcome.

## Reporting bugs and asking for features

Open an [issue](https://github.com/MianSaleem/LocalInbox/issues). For a bug, include:

- your OS and LocalInbox version (shown at the bottom of the app menu),
- what you did, what you expected, and what happened,
- if the bug is about a particular email, the raw message (or a trimmed copy with private data removed).

For a large feature, open an issue first so we can agree on the approach before you write the code.

## Setting up

You need Node 24, [pnpm](https://pnpm.io), a stable Rust toolchain, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your platform.

```sh
git clone https://github.com/MianSaleem/LocalInbox.git
cd LocalInbox
pnpm install
pnpm tauri dev
```

The app listens for SMTP on `127.0.0.1:2525`. Point any app or script at it (no username, password or encryption) to send test emails.

## Project layout

| Path                 | What it holds                                                                                |
| -------------------- | -------------------------------------------------------------------------------------------- |
| `src/`               | Svelte 5 frontend (views in `Views/`, shared components in `Shared/`)                        |
| `src-tauri/src/`     | Rust backend: SMTP server (`smtp.rs`, `server.rs`), commands (`cmd.rs`), forwarding, windows |
| `website/`           | The [localinbox.top](https://localinbox.top) site, deployed to GitHub Pages                  |
| `scripts/`           | Maintenance scripts, such as `set-version.mjs`                                               |
| `.github/workflows/` | CI checks, release builds and website deployment                                             |

## Making a change

1. Fork the repository and create a branch from `main`.
2. Make your change. Keep each pull request to one fix or feature.
3. Run the same checks CI runs:

   ```sh
   pnpm check                 # svelte-check
   pnpm build                 # frontend build (the Rust build embeds dist/)
   cd src-tauri
   cargo fmt
   cargo clippy --all-targets
   cargo test
   ```

4. Try the change in the running app (`pnpm tauri dev`), on more than one OS if it touches platform-specific code.
5. Open a pull request against `main` that says what changed and why, and links the issue it fixes. Add a screenshot for UI changes.

The **Checks** workflow runs on every pull request. It needs no secrets, so it runs on pull requests from forks too.

### Code style

- **Frontend:** format with Prettier using the repo's `.prettierrc` (2 spaces, single quotes, 140-column lines). Use Svelte 5 runes (`$state`, `$derived`, `$props`, `$effect`) in components.
- **Rust:** format with `cargo fmt` and fix clippy warnings in code you touch.
- Don't bump the version or edit release workflows in a feature pull request; releases are cut separately.

### Commit messages

Write a short summary line in the imperative mood ("Fix preview width", "Add attachment search"), with more detail in the body when it helps.

## Website

The site in `website/` is static HTML, CSS and JavaScript with no build step. Open `website/index.html` in a browser to preview it. Changes are deployed when they are merged into `main`.

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
