<div align="center">

<img src="app-icon.svg" alt="" width="112" height="112" />

# Navbar Printer

**A receipt printer that lives in your menu bar.**

Navbar Printer acts like an Epson ePOS-Print printer, so you can test receipts
from the Odoo Point of Sale without any real printer. Every ticket shows up on
screen, ready to check, zoom in on and save as an image.

![macOS](https://img.shields.io/badge/macOS-supported-8c2340?logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-supported-8c2340?logo=linux&logoColor=white)
![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-8c2340?logo=tauri&logoColor=white)

<img src="docs/images/main-window.png" alt="The main window: printer address and ticket list on the left, the selected ticket on the right" width="820" />

</div>

## Why you'll like it

- 🧾 **No printer needed.** Demo the Point of Sale, check receipt layouts or
  train a team from a laptop.
- ⚡ **Instant preview.** Each ticket appears the moment it is printed and fits
  the window. Zoom in to check the details.
- 🖱️ **One click away.** Click the menu bar icon to see the last ticket, even
  over a full-screen app.
- 💾 **Easy to share.** Save any ticket as a PNG and attach it to an email, a
  spec or a bug report.
- 🔌 **Always ready.** Closing the window (⌘Q, ⌘W, Alt+F4) keeps the printer
  running in the menu bar. Quit it from the tray menu. Turn on **Open at
  login** in the settings (⚙️) to start it quietly in the menu bar every
  morning.

<table>
  <tr>
    <td width="52%">
      <img src="docs/images/tray-popover.png" alt="The last ticket shown under the menu bar icon" />
    </td>
    <td>
      <h3>The last ticket, right in the menu bar</h3>
      <p>
        Left click the icon to see the last ticket. The footer shows the
        printer address and gives a shortcut to the full app.
      </p>
      <p>Right click for the menu: last ticket, open the app, quit.</p>
    </td>
  </tr>
</table>

## Install

Download the latest version from the
[Releases page](https://github.com/davidmonnom/navbar-printer/releases/latest).

### macOS

1. Download the `.dmg` file ending in `_universal.dmg` (works on Apple Silicon and
   Intel Macs).
2. Open it and drag **Navbar Printer** into **Applications**.
3. Open **Terminal** and run this command once:

   ```bash
   xattr -cr "/Applications/Navbar Printer.app"
   ```

4. Open Navbar Printer from Applications or Spotlight.

> [!NOTE]
> Step 3 is needed because the app is not notarized by Apple. Without it,
> macOS says the app "is damaged" or "can't be opened". The command only
> removes the "downloaded from the internet" flag from this app.

### Linux

- **Any distribution:** download the `.AppImage`, make it executable
  (`chmod +x ./*.AppImage`) and run it.
- **Ubuntu / Debian:** `sudo apt install ./Navbar.Printer_*_amd64.deb`
- **Fedora:** `sudo dnf install ./Navbar.Printer-*.rpm`

## Get started in 3 steps

1. **Open Navbar Printer.** The printer address appears at the top left, for
   example `192.168.1.60:8008`. Click it to copy it.
2. **Connect your Point of Sale.** In Odoo, go to _Point of Sale › Configuration
   › Printers and paste the address as the printer's
   IP address.
3. **Print a ticket.** It shows up right away.

> [!TIP]
> If the Point of Sale can't reach the printer, open _Not working? Try another
> address_ under the address and try the other addresses listed there. In the
> settings (⚙️) you can also change the port and the paper width (80 or 58 mm),
> or turn the printer off.

## Simulate printer problems

Want to see what the cashier sees when the printer runs out of paper? Click
**Simulate** at the top of the window (or _Simulate a Problem_ in the menu bar
icon's menu) and pick a problem. Until you stop it, the printer answers every
request like a real Epson printer in that state:

| Problem             | What the Point of Sale receives                       |
| ------------------- | ----------------------------------------------------- |
| Out of paper        | Error `EPTR_REC_EMPTY` (status: offline, paper end)   |
| Cover open          | Error `EPTR_COVER_OPEN` (status: offline, cover open) |
| Paper cutter jammed | Error `EPTR_CUTTER` (status: offline, cutter error)   |
| Printer offline     | Error `EX_TIMEOUT` once the request times out         |
| Wrong device ID     | Error `DeviceNotFound`                                |
| Slow printing       | Success, after 5 seconds                              |

Refused tickets still appear in the list, marked with the error that was sent.
The simulation stops when you quit the app. To make the printer unreachable,
turn it off with the switch at the top.

Error codes and status bits are those of the Epson ePOS SDK. The `timeout`
request parameter is honored (in milliseconds, up to 30 seconds).

---

## For developers

<details>
<summary><strong>Build and run</strong></summary>

Requirements: Rust (stable), Node.js (LTS) and, on Linux, the
[Tauri system dependencies](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev       # run the app with hot reload
npm run tauri build     # .app/.dmg on macOS, .deb/.rpm/.AppImage on Linux
```

`tauri build` also signs the update bundles, so it needs the updater private
key (see _Publish a release_). Without it, skip the update bundles:

```bash
npm run tauri build -- --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

Send a test ticket:

```bash
curl -X POST http://127.0.0.1:8008/cgi-bin/epos/service.cgi \
  -H 'Content-Type: text/xml' \
  --data '<epos-print xmlns="http://www.epson-pos.com/schemas/2011/03/epos-print"><text>Hello&#10;</text><cut/></epos-print>'
```

The printer answers on `http://<address>:<port>/cgi-bin/epos/service.cgi`
(prefixed paths like `/printer/x/cgi-bin/epos/service.cgi` work too).

</details>

<details>
<summary><strong>Publish a release</strong></summary>

1. Bump the version in `package.json`, `src-tauri/Cargo.toml` and
   `src-tauri/tauri.conf.json`.
2. Push a matching tag:

   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. The **Release** workflow builds the macOS `.dmg` (universal) and the Linux
   `.AppImage`, `.deb` and `.rpm`, and attaches them to a draft release.
4. Review the draft on GitHub and publish it. Installed apps see the new
   version within a day (or right away with _Check for Updates…_): drafts and
   pre-releases are not offered.

#### Automatic updates

The app reads `latest.json` from the latest published release
(`plugins.updater` in `src-tauri/tauri.conf.json`) and only installs bundles
signed with the updater key. The workflow signs them with two repository
secrets:

| Secret                               | Value                                        |
| ------------------------------------ | -------------------------------------------- |
| `TAURI_SIGNING_PRIVATE_KEY`          | Content of `~/.ssh/tauri-navbar-printer.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | The key's password                           |

The key pair was made with
`npx tauri signer generate -w ~/.ssh/tauri-navbar-printer.key`. Keep the
private key and its password safe: if they are lost, installed apps can no
longer update and users must reinstall by hand.

The macOS app is ad-hoc signed but not notarized. Notarizing it needs an Apple
Developer account and its certificates as repository secrets (see the
[Tauri guide](https://v2.tauri.app/distribute/sign/macos/)).

</details>

<details>
<summary><strong>Quality checks</strong> (all run in CI)</summary>

```bash
npm run lint            # ESLint + Prettier
npm run check           # TypeScript
npm test                # Vitest (frontend logic)
npm run format          # fix formatting

cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test              # Rust tests; also regenerates the TS bindings
```

</details>

<details>
<summary><strong>Architecture</strong></summary>

```
src-tauri/src/            Rust backend (Tauri 2)
├── lib.rs                App wiring: plugins, commands, window/exit behavior
├── epos/                 ePOS-Print protocol, no Tauri dependency
│   ├── document.rs       XML → segments (text, image, cut, …)
│   ├── raster.rs         <image> raster → PNG
│   └── response.rs       SOAP reply sent back to the PoS
├── printer/              The simulated printer
│   ├── mod.rs            Listener lifecycle, job intake, status
│   ├── http.rs           axum router + CORS / Private Network Access
│   └── network.rs        Local IP discovery
├── jobs.rs               In-memory ticket history
├── config.rs             Settings (persisted with tauri-plugin-store)
├── state.rs              Shared application state
├── commands.rs           Commands called by the frontend
├── events.rs             Event names sent to the frontend
├── error.rs              User-facing errors
└── ui/                   Main window, tray, popover, macOS menu

src/                      React 19 frontend (one page per window)
├── MainWindow.tsx        Main window (entry: main.tsx)
├── PopoverWindow.tsx     Tray popover (entry: popover.tsx)
├── lib/api.ts            Typed commands and events
├── lib/bindings/         Types generated from Rust by ts-rs (do not edit)
├── lib/usePrinter.ts     Hook mirroring the backend state (tested)
├── lib/receipt/          Ticket layout and viewer geometry (tested)
├── lib/components/       UI components, each with a CSS module
└── styles/theme.css      Design tokens and base controls
```

Data flow: the PoS POSTs XML → `printer::http` → `epos::parse` → `JobStore` →
`job` event → `usePrinter()` in each window → React components.

Rust types shared with the frontend derive `ts_rs::TS`; after changing one, run
`npm run bindings` (or `cargo test`) and commit the updated `src/lib/bindings/`.

The app icon is drawn in `app-icon.svg`; regenerate the platform icons with
`npx tauri icon app-icon.svg` and copy it to `public/`. The menu bar icon is
`src-tauri/icons/tray.svg`, rendered to `tray.png` (44×44, template image).

</details>

<details>
<summary><strong>Main libraries</strong></summary>

| Purpose            | Library                                                                                                    |
| ------------------ | ---------------------------------------------------------------------------------------------------------- |
| Desktop shell      | Tauri 2 + official plugins (store, single-instance, log, opener, autostart), tauri-nspanel (macOS popover) |
| HTTP server / CORS | axum, tower-http                                                                                           |
| XML / images       | quick-xml, image, base64                                                                                   |
| Rust → TS types    | ts-rs                                                                                                      |
| UI                 | React 19, lucide-react (icons), sonner (toasts)                                                            |
| Zoom & pan         | @panzoom/panzoom                                                                                           |
| Tooling            | Vite, Vitest + Testing Library, ESLint, Prettier, TypeScript                                               |

Dependabot opens weekly update PRs for npm, Cargo and GitHub Actions.

</details>
