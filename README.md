# LocalInbox

---

[Test every email before it leaves your computer](https://localinbox.top)

### Painless local email testing for web developers

LocalInbox exposes an SMTP server and catches the outgoing emails from your application instead of sending them to their actual recipient.

Point your app at `127.0.0.1:2525` (no username, password or encryption) and every message shows up in LocalInbox: rendered HTML, plain text, source, raw MIME, headers, a link checker and an optional spam score. Nothing is delivered to a real inbox.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/screenshot-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/screenshot-light.webp">
  <img alt="LocalInbox showing a captured email in the HTML preview" src=".github/assets/screenshot-light.webp">
</picture>

## Download

Installers for macOS, Windows and Linux are on [GitHub Releases](https://github.com/MianSaleem/LocalInbox/releases/latest) and [localinbox.top](https://localinbox.top). Installed copies update themselves.

## Development

Requires Node 24, pnpm and a stable Rust toolchain (plus the [Tauri prerequisites](https://tauri.app/start/prerequisites/) on Linux).

```sh
pnpm install
pnpm tauri dev      # run the app
pnpm check          # svelte-check
pnpm build          # build the frontend only
```

Want to help? See [CONTRIBUTING.md](CONTRIBUTING.md).

## Releasing

Releases are built by GitHub Actions (`.github/workflows/build.yml`):

1. Bump the version with `pnpm set-version 1.2.3` (or `patch`, `minor`, `major`) in a PR and merge it into `main`.
2. Actions → **release** → Run workflow on `main`. It builds macOS, Windows and Linux installers, creates the `v1.2.3` release with `latest.json` for the updater, and publishes it.

The workflow needs the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets; the Apple signing secrets are optional. See the comments at the top of the workflow.

## Website

The site at [localinbox.top](https://localinbox.top) lives in [`website/`](website/) and is deployed to GitHub Pages by `.github/workflows/website.yml`.

## License

[MIT](LICENSE) © Tecdiary
