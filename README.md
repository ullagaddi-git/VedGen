# LoupeX

A floating screen magnifier for Windows. Hotkey-activated, switchable
circle/rectangle shape, freeze mode. Built with Tauri v2 + Rust + React.

> Phase 0 (foundation) — see [docs/product-roadmap.md](docs/product-roadmap.md).

## Prerequisites

- **Node 20+** (tested on Node 25)
- **Rust stable** (`rustup default stable`, MSVC toolchain)
- **Visual Studio 2022 Build Tools** with the *Desktop development with C++*
  workload (provides `link.exe` and the Windows SDK that the MSVC linker needs).
  Install via:
  ```
  winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```
- **Windows 10 / 11**

## Dev workflow

```
npm install
npm run tauri dev
```

`npm run tauri dev` starts the Vite dev server on `http://localhost:1420`,
builds the Rust binary, and launches `loupex.exe`. The settings window starts
hidden — right-click the system tray icon and choose *Open Settings* to show it.

On first launch the app writes default settings to
`%APPDATA%\LoupeX\config.json` and runs the screen-capture benchmark, logging
DXGI and GDI frame times to stderr.

## Production build

```
npm run tauri build
```

Produces an `.msi` and an NSIS `.exe` installer in
`src-tauri/target/release/bundle/`. On this checkout (path contains `&`, see
*Known issues*) MSI bundling fails inside WIX — use:

```
node node_modules/@tauri-apps/cli/tauri.js build --bundles nsis
```

to produce only the NSIS `.exe` (~2.7 MB).

## Project layout

```
.
├── src/                 React/TypeScript settings UI (Vite)
│   ├── App.tsx
│   ├── main.tsx
│   ├── styles/globals.css   CSS design tokens (dark + light)
│   └── ...
├── src-tauri/
│   ├── src/
│   │   ├── main.rs           Entry — defers to lib::run()
│   │   ├── lib.rs            Tauri builder, plugin/state setup
│   │   ├── loupe/capture.rs  DXGI + GDI screen-capture benchmark
│   │   ├── config/{mod,schema}.rs   Config schema + atomic persistence
│   │   ├── commands.rs       IPC: get_config, set_config
│   │   └── tray.rs           System-tray icon + Open Settings / Toggle Loupe / Exit
│   ├── Cargo.toml
│   └── tauri.conf.json
├── docs/                Product vision, PRD, roadmap (PLAID outputs)
├── tailwind.config.ts   Maps Tailwind tokens → CSS variables
└── package.json
```

## Phase 0 benchmark result

300×300 capture region at the cursor, 60 iterations, dev profile:

| Method                    | Avg ms/frame | Notes                              |
|---------------------------|--------------|------------------------------------|
| GDI BitBlt                | 16.8 ms      | At the 60fps ceiling, no headroom  |
| DXGI Desktop Duplication  | **1.4 ms**   | ~12× faster, target met            |

DXGI is the primary capture path; GDI is the fallback for hardware/drivers
that don't support DXGI Desktop Duplication.

## Known issues

- **Project paths containing `&` break npm run-script resolution and WIX
  MSI bundling.** npm's Windows wrappers mishandle the `&` character in the
  working-directory path (`npm run dev` fails with `Cannot find module
  '...vite.js'` from the wrong base) and WIX's `candle.exe` rejects the
  unescaped path during MSI bundling. Two workarounds (already applied):
  - `tauri.conf.json` calls Vite via `node node_modules/vite/bin/vite.js`
    instead of `npm run dev`.
  - For installers, use `--bundles nsis` to skip the WIX step.

  If you fork this project into a path without `&`, you can revert
  `beforeDevCommand` / `beforeBuildCommand` to `npm run dev` / `npm run build`
  and use plain `npm run tauri build` (which produces both MSI and NSIS).
