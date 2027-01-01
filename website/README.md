# localinbox.top website

Static site for [localinbox.top](https://localinbox.top). Plain HTML, CSS and JavaScript, so there's no build step and no dependencies.

```
website/
├── index.html          landing page (features, setup, download, FAQ)
├── changelog/index.html   what changed in each release
├── 404.html
├── favicon.ico  robots.txt  sitemap.xml  site.webmanifest
└── assets/
    ├── css/site.css    light and dark theme from the same variables
    ├── js/site.js      theme toggle, framework tabs, copy buttons, OS detection, live release links
    ├── fonts/          Oxygen and PT Mono, the same fonts the app uses
    ├── icons/          favicon.svg (the paper-plane mark) and PNG app icons
    └── og-image.png    1200×630 social share card, rendered from scripts/og-image.html
```

## Preview locally

```sh
cd website && python3 -m http.server 8765
```

Then open http://localhost:8765. Paths are root-relative (`/assets/...`), so serve the folder as the site root rather than opening the file directly.

## Deploy

The `website` workflow (`.github/workflows/website.yml`) deploys this folder to **GitHub Pages** on every push to `main` that changes `website/`, or when run by hand (Actions → website → Run workflow). `README.md` is left out of the deployed site.

One-time setup:

1. Settings → Pages → Source: **GitHub Actions**.
2. Set the custom domain to `localinbox.top` in the same screen, add the DNS records GitHub shows you, then tick **Enforce HTTPS**.

Paths are root-relative, so the site has to be served from a domain root. It won't work at `<user>.github.io/<repo>/` without the custom domain.

## Changelog

`changelog/index.html` is written by hand. When you publish a release, rename the "Coming next" entry to the version, set its `id` to the tag (for example `v0.1.26`, which the home page links to), add the date and the GitHub link, and remove the "Not released yet" tag.

## Downloads

The download section calls `https://api.github.com/repos/MianSaleem/LocalInbox/releases/latest` and links straight to the `.dmg`, `.exe`, `.msi`, `.AppImage`, `.deb` and `.rpm` files of the latest published release. If that request fails (no public release yet, rate limit, offline), the buttons fall back to the GitHub releases page.

If the repository moves, update `REPO` in `assets/js/site.js` and the `github.com/MianSaleem/LocalInbox` links in the HTML files.
