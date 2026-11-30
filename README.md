# YHL Launcher (yhl_launcher)

A Minecraft launcher built in Rust with GPUI 2, designed and published by
the [YHLMC](https://github.com/superaaron234) project.


## Licensing

This project uses two custom licenses. Please **read both before using the
software** — they are significantly more restrictive than standard open-source
licenses.

| Scope | License | File |
|-------|---------|------|
| Source code, build files, scripts | **JACL v1.0** | [LICENSE.JACL](./LICENSE.JACL) |
| Images, textures, fonts, audio, and all other non-code assets | **JAPL v1.0** | [LICENSE.JAPL](./LICENSE.JAPL) |
| Archival / historical | MIT (does NOT apply to current code) | [LICENSE](./LICENSE) |

**Key restrictions (highlights, read the full licenses):**

- ❌ **No commercial use** — you may not sell, monetize, or embed this
  software (or its derivatives) in a paid product, service, or Minecraft
  server-hosting business.
- ❌ **No unauthorized network connections** — the launcher AND any child
  process it spawns (including the Minecraft client) may only connect to
  the Authorized Endpoints listed below, or endpoints that Licensor
  personally authorized you to use.
- ✅ Personal, open-source, and non-commercial use is permitted.
- ✅ Forks and derivative works are permitted, but must themselves be
  licensed under JACL v1.0 and JAPL v1.0, with full source published.

If you would like to use any part of this project commercially or require
an additional network endpoint, please contact `superaaron234` on GitHub
privately to negotiate a custom license.


## Authorized Endpoints

This is the definitive list of remote hosts that yhl_launcher (and any
derivative) is explicitly permitted to connect to, per JACL v1.0 Section 6(a).
Anyone may use any endpoint on this list. The list may be updated at any time
by the Licensor; only the version in the main branch of this repository is
authoritative.

| Endpoint | Purpose |
|----------|---------|
| `github.com`, `api.github.com` | Source repository, releases, workflows |
| `githubusercontent.com` | Raw file downloads, Pages |
| `superaaron234.github.io` | Future project pages |
| YHLMC private server API (set with `YHL_SERVER_ADDR`) | Signed pack manifests, pack downloads, update checks, account sessions |
| `login.microsoftonline.com` | Microsoft account sign-in (OAuth device code) |
| `user.auth.xboxlive.com`, `xsts.auth.xboxlive.com` | Xbox Live / XSTS token exchange during sign-in |
| `api.minecraftservices.com` | Minecraft profile lookup after sign-in |

> ⚠️ Any endpoint not listed above is **unauthorized**. If you maintain a
> fork and need additional endpoints, contact `superaaron234` on GitHub for
> private authorization (JACL v1.0 Section 6(b)). Do not ship your fork with
> hardcoded calls to Modrinth, CurseForge, Microsoft services, Mojang auth,
> or any other domain not listed above.


## Project Structure

```
yhl_launcher/
├── launcher/          # Main application (horizon-launcher binary)
├── crates/            # Rust library crates (22 path dependencies + yhll_ui)
├── crates/yhl_server/ # Backend service: signed packs, updates, account sessions
├── packaging/         # OS-specific packaging scripts (macOS DMG, Linux AppImage, Windows zip)
├── docs/              # Design documents and security notes
├── LICENSE            # MIT (archival — NOT active)
├── LICENSE.JACL       # Active: code license
├── LICENSE.JAPL       # Active: non-code asset license
└── README.md          # This file
```

Build / CI: GitHub Actions (`.github/workflows/build.yml`) produces a
`horizon-launcher-macos-arm64` artifact. Build instructions for local
development are in `launcher/README.md`.


## Contributions

By contributing to this repository, you agree to license your contributions
under JACL v1.0 (for code) and JAPL v1.0 (for assets). Please include a
copyright line in the header of each new file you add.


## Acknowledgements

Built on top of the open-source Horizon Launcher upstream project and the
Zed editor's GPUI 2 UI framework. Graphics assets are original YHLMC work
covered under JAPL v1.0.
