# PRD — LoupeX

## 1. Overview

### Product Summary

LoupeX is a lightweight Windows desktop screen magnifier built with Tauri v2 and Rust. It provides a floating zoom lens — circular or rectangular — that follows the user's cursor and can be activated globally via hotkey from any application. The free tier delivers a complete magnification experience; Pro adds OCR, named presets, and multi-loupe pinning.

### Objective

This PRD covers the MVP: a fully functional Windows desktop application delivering the core loupe experience — shape-switching, freeze mode, appearance customization, hotkey activation, and a settings panel — without any Pro-tier features. The MVP as defined in product-vision.md § Product Strategy must be buildable in 4–6 weeks by a solo developer using Cursor as the coding agent.

### Market Differentiation

No existing free tool combines a floating follow-cursor loupe, switchable circular/rectangular shape, and freeze mode on Windows. ZoomIt zooms the entire screen; OneLoupe is circular-only and abandoned; Windows Magnifier has no floating loupe mode. LoupeX fills this gap with a modern, actively maintained implementation. The technical implementation must deliver sub-100ms activation latency and smooth 60fps rendering to be meaningfully better than the alternatives — not just differently featured.

### Magic Moment

The magic moment is: hotkey press → loupe appears at cursor → scroll to zoom → Tab to switch shape → Space to freeze. The implementation must make this flow achievable in under 60 seconds from first install. This means: no mandatory onboarding, sensible defaults (circular, 4x zoom, Ctrl+Alt+M hotkey), and a discoverable shape-toggle tooltip on first activation.

### Success Criteria

- Loupe activation latency: < 100ms from hotkey press to visible loupe (measured on Intel i5 with integrated graphics)
- Loupe rendering: ≥ 60fps during cursor movement on the same hardware target
- Shape toggle: < 50ms transition from circle to rectangle with visible clip-path morph
- Freeze mode: loupe freezes at current cursor position within one frame of Space keypress
- Settings persistence: config survives app restart 100% of the time
- Installer size: < 20MB
- All P0 functional requirements implemented and manually verified before release
- Zero known crashes in a 30-minute usage session on Windows 10 and Windows 11

---

## 2. Technical Architecture

### Architecture Overview

```mermaid
graph TD
    A[User — keyboard / mouse] -->|Global hotkey / scroll| B[Tauri Core — Rust]
    B -->|Screen capture frames| C[Windows Magnification API / GDI]
    C -->|Bitmap frames| B
    B -->|Render loupe overlay| D[Transparent overlay window — Win32]
    B -->|IPC commands| E[Settings webview — React/TS]
    E -->|User config changes| B
    B -->|Read / write| F[config.json — AppData]
    B -->|License validation ping| G[Polar API — HTTPS]
    style G stroke-dasharray: 5 5
```

The Rust backend owns all OS-level concerns: screen capture, window management, global hotkeys, system tray. The React/TypeScript webview handles only the settings panel UI. The loupe overlay is a transparent, click-through Win32 window rendered entirely by Rust — not a webview — for maximum rendering performance.

### Chosen Stack

| Layer | Choice | Rationale |
|---|---|---|
| Desktop shell | Tauri v2 | Cross-platform desktop runtime, lightweight vs Electron, Rust backend for OS APIs |
| Loupe rendering | Rust + Win32 / Windows Magnification API | Direct OS-level screen capture, required for sub-100ms latency and 60fps rendering |
| Settings UI | React 18 + TypeScript | Component reuse, TypeScript correctness, familiar ecosystem for Cursor |
| Build tooling | Vite | Fast HMR for settings UI development, native Tauri integration |
| Styling | Tailwind CSS v3 | Design token implementation, consistent spacing, no runtime overhead |
| Config persistence | JSON file via Tauri `fs` plugin | Local-first, no cloud dependency, human-readable for debugging |
| Payments / licensing | Polar | License key generation for desktop apps, one-time and subscription support |

### Stack Integration Guide

**Setup order:**
1. Initialize Tauri v2 project with `create-tauri-app` (React + TypeScript template)
2. Configure Vite for the settings webview
3. Add Tailwind CSS to the webview
4. Implement the Rust loupe rendering module (screen capture + overlay window) — this is the highest-risk component and must be spiked first
5. Wire Tauri IPC between Rust backend and React settings panel
6. Implement `tauri-plugin-global-shortcut` for hotkey registration
7. Implement `tauri-plugin-system-tray` for tray icon and menu
8. Implement config persistence with `tauri-plugin-fs`

**Key integration patterns:**
- Tauri IPC: use `invoke()` from the React side and `#[tauri::command]` on the Rust side for all settings read/write operations
- Global shortcuts: use `tauri-plugin-global-shortcut` — register the activation hotkey in `src-tauri/src/main.rs` on app startup
- Loupe window: create a second Tauri window with `decorations: false`, `transparent: true`, `always_on_top: true`, `skip_taskbar: true`, and `click_through: true`. This is the loupe overlay.
- Screen capture: use the `windows` crate with `IDXGIOutputDuplication` (DXGI Desktop Duplication API) for high-performance frame capture. This is faster and more reliable than GDI for 60fps rendering. Fall back to GDI `BitBlt` if DXGI fails (older hardware).

**Required environment variables (`.env` in project root, not committed):**
```
POLAR_WEBHOOK_SECRET=<from Polar dashboard>
POLAR_API_KEY=<from Polar dashboard — only needed for license validation>
```

**Known gotchas:**
- The Windows Magnification API (`magnification.dll`) requires the application to run with `UIAccess=true` for some capture scenarios. Alternatively, DXGI Desktop Duplication works without elevated privileges for most use cases. Test both approaches early.
- Transparent click-through windows on Windows require `WS_EX_LAYERED | WS_EX_TRANSPARENT` window styles set via the Win32 API. Tauri's `click_through` window option may not set these correctly in all versions — verify and apply manually via the `windows` crate if needed.
- Global hotkey registration fails silently if another application has already claimed the same hotkey. Detect this and notify the user in the settings panel.

### Repository Structure

```
loupex/
├── src/                          # React/TypeScript settings UI
│   ├── App.tsx                   # Root component, tab routing
│   ├── main.tsx                  # Vite entry point
│   ├── components/
│   │   ├── ui/                   # Design system primitives
│   │   │   ├── Button.tsx
│   │   │   ├── Toggle.tsx
│   │   │   ├── Slider.tsx
│   │   │   ├── KeyBadge.tsx      # Keyboard shortcut display
│   │   │   └── ColorSwatch.tsx
│   │   └── settings/             # Settings tab panels
│   │       ├── HotkeysPanel.tsx
│   │       ├── AppearancePanel.tsx
│   │       ├── BehaviorPanel.tsx
│   │       └── AboutPanel.tsx
│   ├── hooks/
│   │   └── useConfig.ts          # Config read/write via Tauri IPC
│   ├── types/
│   │   └── config.ts             # Config type definitions
│   └── styles/
│       └── globals.css           # Tailwind base + CSS variables
├── src-tauri/
│   ├── src/
│   │   ├── main.rs               # App entry, window setup, tray, hotkeys
│   │   ├── loupe/
│   │   │   ├── mod.rs            # Loupe module exports
│   │   │   ├── capture.rs        # Screen capture (DXGI + GDI fallback)
│   │   │   ├── overlay.rs        # Loupe overlay window management
│   │   │   ├── render.rs         # Frame rendering, shape masking
│   │   │   └── freeze.rs         # Freeze mode state
│   │   ├── config/
│   │   │   ├── mod.rs
│   │   │   └── schema.rs         # Config struct definitions
│   │   ├── hotkeys.rs            # Global shortcut registration
│   │   ├── tray.rs               # System tray setup
│   │   └── commands.rs           # Tauri IPC command handlers
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── icons/                    # App icons at multiple sizes
│       ├── icon.ico
│       ├── icon.png
│       └── ...
├── docs/
│   ├── product-vision.md
│   ├── prd.md
│   └── product-roadmap.md
├── vision.json
├── package.json
├── vite.config.ts
├── tailwind.config.ts
└── tsconfig.json
```

### Infrastructure & Deployment

LoupeX is a local desktop application. There is no server infrastructure for the free tier.

**Distribution:** Build a Windows installer (`.msi` or NSIS `.exe`) using Tauri's built-in bundler (`tauri build`). Distribute via:
1. GitHub Releases (primary — free, versioned, trusted by developers)
2. Direct download from the landing page (secondary)
3. Eventually: Windows Package Manager (winget) submission

**Code signing:** Sign the binary with an EV code signing certificate before public release. Without signing, Windows SmartScreen will block first-run for most users. Recommended provider: DigiCert or Sectigo. Cost: ~$300/year. Start the verification process early — it takes 1–2 weeks.

**Auto-update:** Implement `tauri-plugin-updater` pointing to GitHub Releases. Check for updates on app startup (once per day max). Show a non-intrusive tray notification ("LoupeX X.Y.Z is available — right-click tray to update"), never interrupt an active loupe session.

**Polar integration:** The only outbound network call from the Pro tier is a license key validation request to Polar's API. Validate the key on first activation and cache the result locally. Re-validate once per week. No continuous network dependency.

### Security Considerations

- LoupeX captures screen content. This is a sensitive capability. On Windows, screen capture via DXGI does not require elevated privileges for the user's own session, but it can capture protected content (DRM video). Document this clearly in the privacy policy.
- The local config file at `%APPDATA%\LoupeX\config.json` is written with standard user permissions. Do not store secrets (like the Polar API key) in this file. Store the Pro license key here (it is not a secret — it only unlocks local features).
- Polar webhook secret must never be bundled in the desktop app binary. Webhook handling is only relevant if a web backend is added later. For v1, license validation is via Polar's public license check API using the key the user enters.
- Input validation: sanitize all config values read from disk before use. An attacker with file system access could inject malformed values — validate all fields against expected types and ranges on read.

### Cost Estimate

| Service | Monthly Cost | Free Tier Limit | Notes |
|---|---|---|---|
| GitHub Releases | $0 | Unlimited for public repos | Primary distribution |
| Polar | $0 | 0% fee on first $10k revenue, then 5% | Payments, license keys |
| EV Code Signing | ~$25/month | N/A | Annualized from ~$300/year |
| Landing page hosting | $0 | Vercel hobby tier | Static site |
| **Total** | **~$25/month** | — | Until significant revenue |

---

## 3. Data Model

### Entity Definitions

All data is stored locally in `%APPDATA%\LoupeX\config.json`. No database. The config schema is defined as a Rust struct and serialized/deserialized with `serde_json`.

```rust
// src-tauri/src/config/schema.rs

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LoupeXConfig {
    pub version: String,             // Config schema version, e.g. "1.0"

    pub hotkeys: HotkeysConfig,
    pub appearance: AppearanceConfig,
    pub behavior: BehaviorConfig,
    pub license: LicenseConfig,
    pub meta: MetaConfig,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HotkeysConfig {
    pub activate: String,            // e.g. "ctrl+alt+m" — Tauri shortcut string format
    pub toggle_shape: String,        // e.g. "tab"
    pub freeze: String,              // e.g. "space"
    pub zoom_in: String,             // e.g. "ctrl+="
    pub zoom_out: String,            // e.g. "ctrl+-"
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppearanceConfig {
    pub loupe_shape: LoupeShape,     // "circle" | "rectangle"
    pub loupe_size: u32,             // Diameter/width in pixels: 200..600
    pub zoom_level: f32,             // 2.0..16.0
    pub border_color: String,        // CSS hex string, e.g. "#0078D4"
    pub border_width: u32,           // Pixels: 1..6
    pub dim_surroundings: bool,      // Whether to dim areas outside loupe
    pub dim_opacity: f32,            // 0.0..0.8 — opacity of dim overlay
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum LoupeShape {
    Circle,
    Rectangle,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BehaviorConfig {
    pub cursor_relative_position: CursorPosition, // "cursor_center" | "top_right" | "top_left" | "bottom_right" | "bottom_left"
    pub zoom_step: f32,              // How much to zoom per scroll tick: 0.5..2.0
    pub activate_on_startup: bool,   // Start minimized to tray on Windows login
    pub show_tooltip_on_first_use: bool, // Show shape-toggle hint on first activation
    pub telemetry_opt_in: bool,      // Explicit opt-in for anonymous usage stats (default: false)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum CursorPosition {
    CursorCenter,      // Loupe centered on cursor
    TopRight,          // Loupe appears top-right of cursor
    TopLeft,
    BottomRight,
    BottomLeft,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LicenseConfig {
    pub key: Option<String>,         // Pro license key, None for free tier
    pub validated_at: Option<u64>,   // Unix timestamp of last successful validation
    pub tier: LicenseTier,           // "free" | "pro"
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum LicenseTier {
    Free,
    Pro,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetaConfig {
    pub created_at: u64,             // Unix timestamp of first run
    pub updated_at: u64,             // Unix timestamp of last config write
    pub first_activation_shown: bool, // Whether the first-use tooltip has been shown
}
```

### Default Config Values

```rust
impl Default for LoupeXConfig {
    fn default() -> Self {
        LoupeXConfig {
            version: "1.0".to_string(),
            hotkeys: HotkeysConfig {
                activate: "ctrl+alt+m".to_string(),
                toggle_shape: "tab".to_string(),
                freeze: "space".to_string(),
                zoom_in: "ctrl+=".to_string(),
                zoom_out: "ctrl+-".to_string(),
            },
            appearance: AppearanceConfig {
                loupe_shape: LoupeShape::Circle,
                loupe_size: 300,
                zoom_level: 4.0,
                border_color: "#0078D4".to_string(),
                border_width: 2,
                dim_surroundings: false,
                dim_opacity: 0.4,
            },
            behavior: BehaviorConfig {
                cursor_relative_position: CursorPosition::CursorCenter,
                zoom_step: 1.0,
                activate_on_startup: false,
                show_tooltip_on_first_use: true,
                telemetry_opt_in: false,
            },
            license: LicenseConfig {
                key: None,
                validated_at: None,
                tier: LicenseTier::Free,
            },
            meta: MetaConfig {
                created_at: current_timestamp(),
                updated_at: current_timestamp(),
                first_activation_shown: false,
            },
        }
    }
}
```

### Config File Location

`%APPDATA%\LoupeX\config.json` — resolved at runtime using `tauri::api::path::app_data_dir()`.

On first run, if the file does not exist, write the default config. On read, validate all fields against expected types and ranges; use defaults for any invalid field values.

---

## 4. API Specification

### API Design Philosophy

LoupeX uses Tauri's IPC mechanism (not REST) for communication between the React settings webview and the Rust backend. All settings read/write goes through `invoke()` calls from the frontend and `#[tauri::command]` handlers in the Rust backend. There is no HTTP server in the desktop app.

The only external HTTP call is the Polar license validation, made from Rust — not from the frontend.

### Tauri IPC Commands

```rust
// Read the current config — called on settings panel open
#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<LoupeXConfig, String>

// Write updated config — called on any settings change
#[tauri::command]
async fn set_config(state: State<'_, AppState>, config: LoupeXConfig) -> Result<(), String>

// Get current loupe state (active, frozen, shape, zoom)
#[tauri::command]
async fn get_loupe_state(state: State<'_, AppState>) -> Result<LoupeState, String>

// Activate or deactivate the loupe programmatically (from settings panel)
#[tauri::command]
async fn toggle_loupe(state: State<'_, AppState>) -> Result<(), String>

// Validate a Pro license key against Polar
#[tauri::command]
async fn validate_license(state: State<'_, AppState>, key: String) -> Result<LicenseValidationResult, String>

// Get app version and build info
#[tauri::command]
async fn get_app_info() -> Result<AppInfo, String>
```

```rust
// Supporting types for IPC
#[derive(Serialize, Deserialize)]
pub struct LoupeState {
    pub active: bool,
    pub frozen: bool,
    pub shape: LoupeShape,
    pub zoom_level: f32,
    pub position: Option<(i32, i32)>,  // Screen coordinates when frozen
}

#[derive(Serialize, Deserialize)]
pub struct LicenseValidationResult {
    pub valid: bool,
    pub tier: LicenseTier,
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct AppInfo {
    pub version: String,
    pub build_date: String,
    pub target_os: String,
}
```

### Tauri Events (Backend → Frontend)

```rust
// Emitted when loupe state changes (active/inactive, frozen/unfrozen, shape change)
// Frontend listens with: listen('loupe-state-changed', handler)
"loupe-state-changed" -> LoupeState

// Emitted when a hotkey conflict is detected at registration time
// Frontend listens to show a warning in HotkeysPanel
"hotkey-conflict" -> { hotkey: String, conflict_app: Option<String> }

// Emitted when an update is available
"update-available" -> { version: String, release_notes: String }
```

---

## 5. User Stories

### Epic: Core Magnification

**US-001: Activate loupe with hotkey**
As Alex (presenter), I want to press a keyboard shortcut from any application and have the loupe appear immediately so I can magnify screen content without switching focus.

Acceptance Criteria:
- [ ] Given any application is in focus, when I press Ctrl+Alt+M, the loupe appears at the current cursor position within 100ms
- [ ] Given the loupe is active, when I press Ctrl+Alt+M again, the loupe disappears
- [ ] Given the hotkey is already claimed by another app, when LoupeX starts, then a warning appears in the Hotkeys settings panel

**US-002: Zoom with scroll wheel**
As Alex, I want to scroll the mouse wheel to zoom in and out so I can find the right magnification level without opening settings.

Acceptance Criteria:
- [ ] Given the loupe is active, when I scroll up, the zoom level increases by the configured zoom step
- [ ] Given the loupe is active, when I scroll down, the zoom level decreases, minimum 2x
- [ ] Given the loupe is active, the current zoom level is visible in a small badge on the loupe border (e.g., "4×")
- [ ] Edge case: zoom level cannot exceed 16x; at 16x, scrolling up has no effect

**US-003: Switch loupe shape**
As Alex (presenter), I want to press Tab while the loupe is active to switch between circular and rectangular shapes so I can match the shape to the content I'm highlighting.

Acceptance Criteria:
- [ ] Given the loupe is active in circle mode, when I press Tab, the shape transitions to rectangle with a visible morph animation
- [ ] Given the loupe is active in rectangle mode, when I press Tab, the shape transitions back to circle
- [ ] Given the first activation, a tooltip "Tab = switch shape, Space = freeze" is shown for 3 seconds then fades

**US-004: Freeze loupe in place**
As Morgan (low vision user), I want to freeze the loupe at a specific position so I can read the magnified content while typing or clicking elsewhere.

Acceptance Criteria:
- [ ] Given the loupe is active and following my cursor, when I press Space, the loupe freezes at the current cursor position
- [ ] Given the loupe is frozen, I can click on screen content below/around the loupe normally
- [ ] Given the loupe is frozen, when I press Space again, the loupe resumes following my cursor
- [ ] Given the loupe is frozen, the border pulses once to confirm the freeze state
- [ ] Edge case: freezing near a screen edge keeps the entire loupe visible (clamp to screen bounds)

### Epic: Appearance & Configuration

**US-005: Configure hotkeys**
As a power user, I want to reassign the activation and shape-toggle hotkeys so LoupeX doesn't conflict with my other applications.

Acceptance Criteria:
- [ ] Given the settings panel is open, when I click a hotkey field and press a key combination, the new hotkey is captured and saved
- [ ] Given a new hotkey conflicts with a system-level shortcut, a warning is shown inline
- [ ] Given valid new hotkeys are saved, they take effect immediately without restarting

**US-006: Customize loupe appearance**
As Priya (trainer), I want to change the loupe size and border color to make it more visible on my projected screen.

Acceptance Criteria:
- [ ] Given the Appearance tab is open, when I move the Size slider, the loupe size updates in real time if the loupe is active
- [ ] Given I click the border color swatch, the native Windows color picker opens
- [ ] Given I select a new color, the loupe border updates immediately
- [ ] Given I close and reopen the app, my appearance settings are preserved

### Epic: System Integration

**US-007: System tray operation**
As Alex, I want LoupeX to live in my system tray so it doesn't take up taskbar space when I'm not actively using it.

Acceptance Criteria:
- [ ] Given LoupeX is running, it appears as an icon in the system tray
- [ ] Given I right-click the tray icon, a menu shows: "Open Settings", "Toggle Loupe", "Exit"
- [ ] Given I double-click the tray icon, the loupe toggles on/off
- [ ] Given I click "Exit", the application closes and the tray icon disappears

### Epic: Pro Licensing

**US-008: Enter and validate a Pro license key**
As a Pro purchaser, I want to enter my license key in settings so I can unlock Pro features.

Acceptance Criteria:
- [ ] Given the About tab is open, I can see a "Pro License" input field
- [ ] Given I enter a valid Polar license key and click "Activate", the app validates the key against Polar's API
- [ ] Given validation succeeds, the tier indicator changes to "Pro" and Pro feature flags are enabled
- [ ] Given validation fails, a clear error message explains why ("Invalid key", "Key already used on another device", etc.)
- [ ] Edge case: if the network is unavailable during validation, show an error and allow offline retry

---

## 6. Functional Requirements

**FR-001: Global hotkey activation**
Priority: P0
Description: LoupeX registers a global hotkey that activates/deactivates the loupe overlay from any foreground application. Default: Ctrl+Alt+M. Registration happens at app startup. If the hotkey is already registered by another app, emit `hotkey-conflict` event and show a warning in the settings panel.
Acceptance Criteria:
- Hotkey activates loupe in under 100ms
- Hotkey works regardless of which application is in focus
- Hotkey is configurable and changes take effect without app restart
Related Stories: US-001, US-005

**FR-002: Loupe overlay window**
Priority: P0
Description: A transparent, always-on-top, click-through window that renders the magnified region. Must be borderless, transparent outside the loupe shape, and click-through (user can interact with underlying apps while loupe is active). Implemented as a Win32 overlay window managed by Rust, not a Tauri webview.
Acceptance Criteria:
- Overlay does not appear in Alt+Tab application switcher
- Overlay does not appear in taskbar
- Clicks on the loupe area pass through to the underlying application (except when freeze is active and loupe is non-clickable area)
- Overlay renders at 60fps during cursor movement
Related Stories: US-001

**FR-003: Screen capture pipeline**
Priority: P0
Description: Capture the screen region under the loupe position at 60fps using DXGI Desktop Duplication API. Fall back to GDI `BitBlt` if DXGI is unavailable. Apply zoom scaling and shape masking before rendering the frame to the overlay window. The capture region is centered on the cursor position.
Acceptance Criteria:
- Frame capture rate ≥ 60fps on Intel i5 with integrated graphics
- No visible tearing or frame drops during normal cursor movement
- Graceful fallback to GDI on hardware that doesn't support DXGI
- If screen capture permission is denied (Secure Desktop, UAC prompts), show a tray notification with explanation
Related Stories: US-001, US-002

**FR-004: Shape rendering — circle and rectangle**
Priority: P0
Description: The loupe renders in two shapes: circle (clipped by a circular mask) and rectangle (rounded rectangle with 8px corner radius). Shape is applied as a clip mask to the rendered frame. Border is drawn at the clip boundary using the user's configured color and thickness.
Acceptance Criteria:
- Circle clip is pixel-perfect with no aliasing artifacts at the boundary
- Rectangle has consistent 8px corner radius
- Shape toggle (Tab) triggers a 120ms clip-path morph animation
- Border renders at the user-configured color and thickness
Related Stories: US-003

**FR-005: Scroll-to-zoom**
Priority: P0
Description: While the loupe is active, scroll wheel events are intercepted and used to change the zoom level. Scroll up: increase zoom by `zoom_step`. Scroll down: decrease zoom, minimum 2x, maximum 16x. The current zoom level is shown as a text badge ("4×") at the bottom of the loupe border.
Acceptance Criteria:
- Scroll events are intercepted and do not scroll the underlying application while loupe is active
- Zoom changes are applied within one frame
- Zoom badge updates immediately with each scroll event
- Zoom cannot go below 2x or above 16x
Related Stories: US-002

**FR-006: Freeze mode**
Priority: P0
Description: Space key toggles the loupe between "follow cursor" and "frozen at position" modes. When frozen, the loupe remains at its last cursor position and renders the same screen region regardless of cursor movement. The user can click on screen content around and below the frozen loupe. A single border pulse animation confirms the state change.
Acceptance Criteria:
- Space key responds within one frame (< 16ms)
- Frozen loupe remains at exact pixel position (no drift)
- Underlying screen content is clickable while loupe is frozen
- Border pulse animation plays exactly once on freeze and on unfreeze
Related Stories: US-004

**FR-007: Config persistence**
Priority: P0
Description: All user settings are persisted to `%APPDATA%\LoupeX\config.json` after each change. Config is loaded on app startup. If the config file is missing or corrupt, use defaults and write a fresh config file. Config changes from the settings panel take effect immediately (no save button — auto-save on change).
Acceptance Criteria:
- Config file is written within 500ms of any setting change
- Config survives app restart
- Corrupt or missing config results in defaults being applied and a fresh file written (no crash)
- All config fields are validated on read; invalid values are replaced with defaults
Related Stories: US-006, US-007

**FR-008: System tray integration**
Priority: P0
Description: LoupeX places an icon in the Windows system tray on startup. Right-click menu: "Open Settings" (opens settings panel), "Toggle Loupe" (activates/deactivates loupe), "Exit" (closes app). Double-click: toggle loupe. Tray icon shows a different state when the loupe is active (e.g., accent-colored icon vs. default icon).
Acceptance Criteria:
- Tray icon is visible immediately after app launch
- Right-click menu is accessible within 100ms
- "Exit" closes all windows and removes the tray icon
- Tray icon state reflects loupe active/inactive status
Related Stories: US-007

**FR-009: Settings panel**
Priority: P0
Description: A 480×560 fixed-size settings panel opened from the tray menu. Four tabs: Hotkeys, Appearance, Behavior, About. All settings use the auto-save pattern. The panel is fully keyboard-navigable. Closing the panel with the window close button hides it (does not exit the app).
Acceptance Criteria:
- All four tabs are present and functional
- Settings changes are auto-saved (no explicit save button)
- Panel is fully navigable by keyboard (Tab, arrow keys, Enter/Space)
- Closing the panel does not exit the application
Related Stories: US-005, US-006, US-008

**FR-010: First-use tooltip**
Priority: P1
Description: On the first activation of the loupe (tracked via `meta.first_activation_shown` in config), show a non-intrusive tooltip overlaid on the loupe for 3 seconds: "Tab = switch shape  ·  Space = freeze". After 3 seconds, fade out. Never show again after the first time.
Acceptance Criteria:
- Tooltip appears on the first loupe activation only
- Tooltip disappears after 3 seconds without user interaction
- Tooltip does not block the magnified content (position at bottom or top of loupe)
- `meta.first_activation_shown` is set to `true` after the tooltip is shown
Related Stories: US-003

**FR-011: Hotkey conflict detection**
Priority: P1
Description: When registering global shortcuts at startup, detect if any hotkey fails to register (already claimed by another app). Emit a `hotkey-conflict` Tauri event with the conflicting hotkey string. The settings panel's Hotkeys tab displays an inline warning next to the conflicting hotkey.
Acceptance Criteria:
- Conflict detection happens within 1 second of app startup
- The settings panel shows a warning badge next to the conflicting hotkey
- The warning includes guidance: "This hotkey is in use by another application. Choose a different one."
Related Stories: US-001, US-005

**FR-012: License key validation**
Priority: P1 (required for Pro tier infrastructure, even if Pro features aren't built yet)
Description: The About tab includes a "Pro License" text input and "Activate" button. On activation, the Rust backend calls Polar's license check endpoint with the provided key. On success, update `license.tier` to `Pro` and save the key and validation timestamp to config. On failure, show an inline error message.
Acceptance Criteria:
- License validation call is made from Rust (not from the webview) to avoid exposing API patterns
- Network timeout is 10 seconds; show an appropriate error if the request times out
- Validated license persists across app restarts
- The About tab shows "Free" or "Pro" tier indicator based on `license.tier`
Related Stories: US-008

---

## 7. Non-Functional Requirements

### Performance

- Loupe activation latency: < 100ms from hotkey press to first rendered loupe frame (measured on Intel i5 8th gen with Intel UHD 620 integrated graphics)
- Loupe rendering frame rate: ≥ 60fps during continuous cursor movement on the same reference hardware
- Shape toggle animation: completes within 120ms
- Settings panel open time: < 300ms from menu click to visible panel
- Config write time: < 500ms from setting change to file write
- Memory footprint: < 80MB total process memory during active loupe use
- CPU usage: < 5% average on reference hardware during active loupe rendering; < 0.5% when idle in tray

### Security

- No data is transmitted off-device without explicit user action (license key validation is user-initiated)
- The config file is written with standard user-level file permissions — no elevated privileges required
- All config values read from disk are validated before use to prevent injection via malformed config
- Code-signed binary to prevent SmartScreen blocking; EV certificate required before public release
- The Polar API key is not bundled in the binary — only the license key entered by the user is stored locally
- No telemetry unless `behavior.telemetry_opt_in` is `true` (default: `false`)

### Accessibility

- WCAG 2.1 AA compliance for the settings panel
- Minimum color contrast ratio: 4.5:1 for all text/background combinations
- All interactive controls reachable by Tab key navigation
- All interactive controls operable by Enter/Space key
- Focus indicator always visible: 2px `--color-border-focus` ring
- All form inputs have associated `<label>` elements (not placeholder-only)
- Screen reader compatible — tested with NVDA before each release
- Minimum click/touch target size: 32×32px
- All loupe animations respect `prefers-reduced-motion` — disable all animations when enabled
- Loupe overlay never blocks taskbar or system tray access

### Scalability

LoupeX is a local desktop application. "Scalability" in this context means:
- The DXGI capture pipeline must handle 4K displays (3840×2160) at 60fps without performance regression
- The config system must handle future schema migrations via version field
- The app must handle multiple monitors and correctly capture the monitor containing the cursor

### Reliability

- Zero known crashes in a 30-minute active usage session before release
- Graceful degradation if DXGI is unavailable: fall back to GDI, notify user of reduced performance
- Graceful degradation if the config file is corrupt: use defaults, log error, continue
- Graceful degradation if the Polar API is unavailable during license validation: show error, allow retry
- Auto-update mechanism must not interrupt an active loupe session
- The app must not leave orphaned overlay windows if it crashes — use Windows job objects to ensure cleanup

---

## 8. UI/UX Requirements

### Screen: System Tray (persistent)

Purpose: Background presence — LoupeX runs here when not in use.

States:
- **Inactive:** Standard icon (dark/neutral)
- **Active (loupe on):** Accent-colored icon (blue tint to indicate loupe is running)
- **Frozen:** Same as active — no additional state needed in tray

Key Interactions:
- Right-click → context menu (Open Settings / Toggle Loupe / Exit)
- Double-click → Toggle Loupe (same as hotkey)
- Single-click → no action (avoid accidental triggers)

---

### Screen: Settings Panel — Hotkeys Tab

Route: N/A (native window)
Purpose: Configure global shortcuts for all loupe actions.
Layout: Panel header (LoupeX logo + "Settings"), four tabs, content area with form rows.

States:
- **Normal:** Each hotkey shown as a key badge, editable on click
- **Recording:** Field shows "Press keys..." with a blinking cursor, captures the next key combination
- **Conflict:** Inline warning below the conflicting field: amber warning icon + "In use by another app"
- **Saved:** Auto-save; no explicit saved state indicator needed

Key Interactions:
- Click a hotkey field → enters recording mode, captures the next key combination pressed
- Press Escape during recording → cancel, restore previous value
- Press Backspace during recording → clear the hotkey (disable it)
- A warning badge appears next to any field with a detected conflict

Components Used: KeyBadge, Toggle (enable/disable individual hotkeys)

Form rows:
- Activate / Deactivate Loupe: `ctrl+alt+m`
- Toggle Shape: `tab`
- Freeze / Unfreeze: `space`
- Zoom In: `ctrl+=`
- Zoom Out: `ctrl+-`

---

### Screen: Settings Panel — Appearance Tab

Purpose: Configure visual properties of the loupe.
Layout: Vertical form with labeled rows, sliders, color swatch, and toggles.

States:
- **Normal:** Shows current values with live preview if loupe is active
- **Loading:** N/A — settings load from local config, instant

Key Interactions:
- Size slider (200–600px): drag → loupe resizes in real time if active; value shown to right of slider
- Zoom level preset slider (2x–16x, step 0.5): drag → sets default zoom level; current value shown
- Border color swatch: click → opens native Windows color picker dialog; on close, applies new color
- Border width slider (1–6px): drag → applies immediately
- Shape selector: segmented control with "Circle" and "Rectangle" options
- Dim surroundings toggle: enables the background dim; shows Dim Opacity slider when enabled
- Dim Opacity slider (0–80%): visible only when Dim surroundings is enabled

Components Used: Slider, ColorSwatch, Toggle, SegmentedControl

---

### Screen: Settings Panel — Behavior Tab

Purpose: Configure how the loupe behaves during use.
Layout: Vertical form with labeled rows and toggles.

States:
- **Normal:** All toggles and selectors in their current state

Key Interactions:
- Cursor-relative position: dropdown (Center / Top-right / Top-left / Bottom-right / Bottom-left)
- Zoom step selector: slider (0.5 / 1.0 / 1.5 / 2.0 — labeled, not continuous)
- Start on Windows login: toggle (uses Tauri's `tauri-plugin-autostart`)
- Show shape toggle hint on first use: toggle (re-enables the first-use tooltip)
- Telemetry opt-in: toggle with label "Share anonymous usage stats to help improve LoupeX" (default off)

Components Used: Toggle, Dropdown, Slider

---

### Screen: Settings Panel — About Tab

Purpose: Display app info and manage Pro license.
Layout: Vertical stack — app icon + name + version, license section, links.

States:
- **Free tier:** Shows "Free" tier badge, Pro license input visible with "Activate" button
- **Pro tier:** Shows "Pro" tier badge (accent colored), license key displayed partially masked, "Deactivate" button
- **Validating:** "Activate" button shows a spinner, input is disabled
- **Error:** Inline error message below the input field (e.g., "Invalid license key")

Key Interactions:
- License key input: plain text input, 36-character format (UUID style)
- "Activate" button: triggers `validate_license` IPC call; shows spinner during validation
- "Check for updates" link: triggers update check via `tauri-plugin-updater`
- GitHub link: opens repo in default browser
- Privacy Policy link: opens privacy policy URL in default browser

Content:
- App icon (64×64)
- "LoupeX" in `--text-lg`, `--font-weight-semibold`
- Version string (e.g., "Version 1.0.0")
- Tier badge: "Free" (gray) or "Pro" (accent)
- Divider
- "Pro License" label + input + Activate button
- Divider
- "LoupeX does not collect any data by default." (small, secondary text)
- "Check for updates" / "View on GitHub" / "Privacy Policy" text links

---

### Screen: Loupe Overlay

Purpose: The actual magnification lens shown on screen.

States:
- **Inactive:** Invisible (window hidden)
- **Active — following cursor:** Loupe visible, following cursor at configured position, rendering live screen capture
- **Active — frozen:** Loupe visible, fixed at frozen position, rendering static frame from moment of freeze; border shows a single pulse animation on state transition
- **Shape morph:** 120ms clip-path transition between circle and rectangle

Key Interactions:
- Scroll up/down → zoom in/out (intercepted by Rust global hook)
- Tab → toggle shape (intercepted by Rust hotkey handler)
- Space → toggle freeze (intercepted by Rust hotkey handler)
- Ctrl+Alt+M → deactivate (intercepted by Rust global shortcut)

Visual spec:
- Loupe border: `--loupe-border-width` (default 2px), `--color-loupe-border` (default #0078D4)
- Circle mode: `border-radius: 50%` equivalent clip applied to Win32 region
- Rectangle mode: rounded rectangle with 8px corner radius equivalent
- Zoom badge: semi-transparent dark pill (`rgba(0,0,0,0.6)`) at bottom-center of loupe, white text, `--text-sm`, showing current zoom level (e.g., "4×")
- First-use tooltip: white text on semi-transparent dark background, top of loupe, "Tab = switch shape  ·  Space = freeze", fades after 3 seconds

---

## 9. Design System

### Color Tokens

```css
/* globals.css — dark mode primary (system-aware via @media) */
:root {
  --color-bg-app:            #1C1C1E;
  --color-bg-surface:        #2C2C2E;
  --color-bg-raised:         #3A3A3C;
  --color-border:            #48484A;
  --color-border-focus:      #60CDFF;
  --color-text-primary:      #F5F5F7;
  --color-text-secondary:    #98989D;
  --color-text-disabled:     #636366;
  --color-accent:            #60CDFF;
  --color-accent-hover:      #80D8FF;
  --color-success:           #30D158;
  --color-warning:           #FFD60A;
  --color-error:             #FF453A;
  --color-loupe-border:      #0078D4;  /* overridden by user config */
  --loupe-border-width:      2px;
}

@media (prefers-color-scheme: light) {
  :root {
    --color-bg-app:           #F5F5F7;
    --color-bg-surface:       #FFFFFF;
    --color-bg-raised:        #E5E5EA;
    --color-border:           #D1D1D6;
    --color-border-focus:     #0078D4;
    --color-text-primary:     #1C1C1E;
    --color-text-secondary:   #6E6E73;
    --color-text-disabled:    #AEAEB2;
    --color-accent:           #0078D4;
    --color-accent-hover:     #0066B8;
  }
}
```

### Typography Tokens

```css
:root {
  --font-ui:   -apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
  --font-mono: 'Cascadia Code', 'Consolas', 'Menlo', monospace;

  --text-xs:   0.6875rem;
  --text-sm:   0.75rem;
  --text-base: 0.875rem;
  --text-md:   1rem;
  --text-lg:   1.125rem;

  --font-weight-normal:   400;
  --font-weight-medium:   500;
  --font-weight-semibold: 600;

  --line-height-tight:  1.3;
  --line-height-normal: 1.5;
}
```

### Spacing Tokens

```css
:root {
  --space-1:  4px;
  --space-2:  8px;
  --space-3:  12px;
  --space-4:  16px;
  --space-5:  20px;
  --space-6:  24px;
  --space-8:  32px;
  --space-10: 40px;
  --space-12: 48px;
}
```

### Component Specifications

**Button — Primary**
```css
background: var(--color-accent);
color: #000000;  /* Black on accent for contrast */
border: none;
border-radius: 6px;
height: 32px;
padding: 0 var(--space-3);
font-size: var(--text-base);
font-weight: var(--font-weight-medium);
cursor: pointer;

&:hover  { background: var(--color-accent-hover); }
&:active { transform: scale(0.98); }
&:focus-visible { outline: 2px solid var(--color-border-focus); outline-offset: 2px; }
&:disabled { opacity: 0.4; cursor: not-allowed; }
```

**Button — Secondary**
```css
background: transparent;
color: var(--color-text-primary);
border: 1px solid var(--color-border);
border-radius: 6px;
height: 32px;
padding: 0 var(--space-3);
font-size: var(--text-base);
cursor: pointer;

&:hover  { background: var(--color-bg-raised); }
&:active { transform: scale(0.98); }
&:focus-visible { outline: 2px solid var(--color-border-focus); outline-offset: 2px; }
```

**Input — Text**
```css
background: var(--color-bg-raised);
color: var(--color-text-primary);
border: 1px solid var(--color-border);
border-radius: 6px;
height: 32px;
padding: 0 var(--space-2);
font-size: var(--text-base);
font-family: var(--font-ui);
width: 100%;

&:focus { border-color: var(--color-border-focus); outline: none; box-shadow: 0 0 0 2px var(--color-border-focus); }
&:disabled { opacity: 0.4; }
```

**Toggle Switch**
```css
/* Pill: 36px × 20px */
.toggle {
  position: relative;
  width: 36px;
  height: 20px;
  border-radius: 10px;
  background: var(--color-bg-raised);
  border: 1px solid var(--color-border);
  cursor: pointer;
  transition: background 120ms ease;
}
.toggle.active {
  background: var(--color-accent);
  border-color: var(--color-accent);
}
.toggle-thumb {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: white;
  transition: transform 120ms ease;
}
.toggle.active .toggle-thumb { transform: translateX(16px); }
```

**KeyBadge** (keyboard shortcut display)
```css
font-family: var(--font-mono);
font-size: var(--text-xs);
background: var(--color-bg-raised);
border: 1px solid var(--color-border);
border-radius: 4px;
padding: 2px 6px;
color: var(--color-text-primary);
```

**Tab Bar**
```css
.tab-bar {
  display: flex;
  border-bottom: 1px solid var(--color-border);
  height: 40px;
}
.tab {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--text-base);
  color: var(--color-text-secondary);
  cursor: pointer;
  border-bottom: 2px solid transparent;
  transition: color 80ms ease;
}
.tab.active {
  color: var(--color-text-primary);
  border-bottom-color: var(--color-accent);
}
.tab:focus-visible {
  outline: 2px solid var(--color-border-focus);
  outline-offset: -2px;
}
```

### Tailwind Configuration

```typescript
// tailwind.config.ts
import type { Config } from 'tailwindcss';

export default {
  content: ['./src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        bg: {
          app:     'var(--color-bg-app)',
          surface: 'var(--color-bg-surface)',
          raised:  'var(--color-bg-raised)',
        },
        border: {
          DEFAULT: 'var(--color-border)',
          focus:   'var(--color-border-focus)',
        },
        text: {
          primary:   'var(--color-text-primary)',
          secondary: 'var(--color-text-secondary)',
          disabled:  'var(--color-text-disabled)',
        },
        accent: {
          DEFAULT: 'var(--color-accent)',
          hover:   'var(--color-accent-hover)',
        },
        success: 'var(--color-success)',
        warning: 'var(--color-warning)',
        error:   'var(--color-error)',
      },
      fontFamily: {
        ui:   'var(--font-ui)',
        mono: 'var(--font-mono)',
      },
      fontSize: {
        xs:   'var(--text-xs)',
        sm:   'var(--text-sm)',
        base: 'var(--text-base)',
        md:   'var(--text-md)',
        lg:   'var(--text-lg)',
      },
      spacing: {
        1:  'var(--space-1)',
        2:  'var(--space-2)',
        3:  'var(--space-3)',
        4:  'var(--space-4)',
        5:  'var(--space-5)',
        6:  'var(--space-6)',
        8:  'var(--space-8)',
        10: 'var(--space-10)',
        12: 'var(--space-12)',
      },
      borderRadius: {
        sm: '4px',
        md: '6px',
        lg: '10px',
      },
    },
  },
  plugins: [],
} satisfies Config;
```

---

## 10. Auth Implementation

LoupeX has no user authentication for the free tier. No account creation, no login, no session management.

### Pro License — No-Auth Approach

Pro access is gated by a license key entered in the About tab. The key is validated against Polar's license check endpoint and stored locally. There is no user identity, no JWT, and no session to manage.

```rust
// src-tauri/src/commands.rs

#[tauri::command]
async fn validate_license(
    state: State<'_, AppState>,
    key: String,
) -> Result<LicenseValidationResult, String> {
    // Call Polar license validation endpoint
    // POST https://api.polar.sh/v1/licenses/validate
    // Body: { "key": "<user_key>", "organization_id": "<your_polar_org_id>" }
    let client = reqwest::Client::new();
    let response = client
        .post("https://api.polar.sh/v1/licenses/validate")
        .json(&serde_json::json!({
            "key": key,
            "organization_id": std::env::var("POLAR_ORG_ID").unwrap_or_default()
        }))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    // Parse response and update local config accordingly
    // ...
}
```

**Protected features (Pro-gated):**
In v1 MVP, no features are Pro-gated (all features are in the free tier). The license infrastructure is implemented so Pro gating can be added in v1.1 without architectural changes. Feature flags are checked via `config.license.tier == LicenseTier::Pro`.

---

## 11. Payment Integration

### Provider

Polar — license key model for a desktop application.

### Setup

1. Create a Polar organization and product ("LoupeX Pro")
2. Configure two product variants:
   - One-time purchase: $29 USD, generates a license key
   - Monthly subscription: $4.99/month, generates a license key
3. Enable license key generation in the Polar product settings
4. Note the `organization_id` from the Polar dashboard — required for license validation

### License Key Flow

```
User purchases LoupeX Pro on polar.sh/loupex
→ Polar sends license key to user's email
→ User opens LoupeX settings → About tab
→ User enters license key → clicks "Activate"
→ LoupeX calls Polar validate API from Rust
→ On success: config.license.tier = Pro, key stored in config.json
→ On app restart: tier is read from config — no re-validation unless weekly check due
```

### Weekly Re-validation

```rust
// On app startup, if license.tier == Pro and validated_at is > 7 days ago:
// Re-validate the stored key silently.
// If validation fails (key revoked): downgrade to Free, show tray notification.
// If network is unavailable: keep Pro status, skip re-validation (fail open).
```

### No Webhook Required (v1)

There is no web backend to receive Polar webhooks. License validation is user-initiated via the Polar API. If a key is refunded/revoked, the weekly re-validation will catch it and downgrade the user. This is acceptable for v1.

### Pricing Display

The About tab shows a link to the Polar product page. Pricing is displayed on the Polar-hosted page, not hardcoded in the app (prevents stale pricing if it changes).

---

## 12. Edge Cases & Error Handling

### Feature: Screen Capture

| Scenario | Expected Behavior | Priority |
|---|---|---|
| DXGI not available (older GPU/driver) | Fall back to GDI BitBlt automatically; show tray notification "Using compatibility capture mode — performance may be reduced" | P0 |
| Secure Desktop (UAC prompt, lock screen) | Capture returns blank/black frame; loupe shows dark overlay; no crash. Tray notification: "LoupeX cannot capture this screen. Switch to your desktop." | P0 |
| User switches monitors while loupe is active | Loupe follows cursor to new monitor, capture region updates correctly | P1 |
| 4K display with fractional DPI scaling | Capture region accounts for DPI scaling factor; captured pixels are sharp, not blurry | P1 |
| Multiple monitors with different DPI | Capture uses per-monitor DPI; loupe size is consistent in physical pixels | P1 |

### Feature: Hotkey Registration

| Scenario | Expected Behavior | Priority |
|---|---|---|
| Hotkey already claimed by another app | Emit `hotkey-conflict` event; show warning in Hotkeys settings tab; loupe can still be activated via tray icon | P0 |
| User sets duplicate hotkeys (same combo for two actions) | Prevent save; show inline error "This shortcut is already used for [action]" | P1 |
| User clears all hotkeys | Allow this; loupe can still be activated via tray double-click | P2 |

### Feature: Config Persistence

| Scenario | Expected Behavior | Priority |
|---|---|---|
| Config file missing on startup | Write default config, continue normally | P0 |
| Config file is corrupt JSON | Log parse error, write default config, continue normally | P0 |
| Config file has unknown fields (future schema) | Ignore unknown fields, use known values | P1 |
| Config directory does not exist | Create directory and file; do not crash | P0 |
| Disk is full when writing config | Log error, show tray notification "Settings could not be saved — disk may be full" | P1 |

### Feature: License Validation

| Scenario | Expected Behavior | Priority |
|---|---|---|
| Network unavailable during validation | Show error "No internet connection. Check your connection and try again." Keep current tier. | P0 |
| Polar API returns 400 (invalid key) | Show "Invalid license key. Check that you entered the key correctly." | P0 |
| Polar API returns 403 (key already activated on max devices) | Show "This key is already active on another device. Visit polar.sh to manage your license." | P1 |
| Polar API is down (500 / timeout) | Show "Couldn't reach the license server. Try again in a few minutes." Fail open for existing Pro users. | P0 |

### Feature: Loupe Overlay

| Scenario | Expected Behavior | Priority |
|---|---|---|
| Loupe positioned near screen edge | Clamp loupe position to keep it fully within screen bounds | P0 |
| User has a virtual machine window in focus | Capture works; VM screen content is magnified | P1 |
| App crashes while loupe is frozen | Windows job object cleanup removes overlay window; no orphaned transparent window left | P0 |
| User activates loupe during fullscreen game | Loupe attempts to appear; may not capture game content (DirectX exclusive mode); no crash | P2 |

---

## 13. Dependencies & Integrations

### Rust (Cargo) Dependencies

```toml
[dependencies]
tauri = { version = "2", features = ["tray-icon", "image-png"] }
tauri-plugin-global-shortcut = "2"
tauri-plugin-fs = "2"
tauri-plugin-updater = "2"
tauri-plugin-autostart = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
windows = { version = "0.58", features = [
  "Win32_Graphics_Gdi",
  "Win32_UI_WindowsAndMessaging",
  "Win32_Graphics_Dxgi",
  "Win32_Graphics_Dxgi_Common",
  "Win32_Graphics_Direct3D11",
  "Win32_System_Threading",
] }
reqwest = { version = "0.12", features = ["json", "rustls-tls"], default-features = false }
tokio = { version = "1", features = ["full"] }
anyhow = "1"
log = "0.4"
env_logger = "0.11"
chrono = "0.4"
```

### npm Dependencies (Settings UI)

```json
{
  "dependencies": {
    "@tauri-apps/api": "^2",
    "@tauri-apps/plugin-global-shortcut": "^2",
    "@tauri-apps/plugin-fs": "^2",
    "@tauri-apps/plugin-updater": "^2",
    "react": "^18",
    "react-dom": "^18"
  },
  "devDependencies": {
    "@types/react": "^18",
    "@types/react-dom": "^18",
    "@vitejs/plugin-react": "^4",
    "typescript": "^5",
    "vite": "^5",
    "tailwindcss": "^3",
    "autoprefixer": "^10",
    "postcss": "^8",
    "@tauri-apps/cli": "^2",
    "eslint": "^9",
    "@typescript-eslint/eslint-plugin": "^7",
    "@typescript-eslint/parser": "^7"
  }
}
```

### Third-Party Services

| Service | Purpose | Pricing Tier | API Requirements |
|---|---|---|---|
| Polar | Pro license key generation and validation | Free tier (5% fee after $10k revenue) | `POLAR_ORG_ID` env var; no server-side secret in v1 |
| GitHub Releases | Binary distribution and auto-update endpoint | Free for public repos | `GITHUB_TOKEN` for release automation |
| Vercel (optional) | Landing page hosting | Free hobby tier | None for static deployment |

---

## 14. Out of Scope

**OCR text extraction.** The ability to recognize and copy text from the magnified zone (via Windows OCR API or Tesseract) is the top Pro feature candidate but is excluded from MVP. Adds 2–3 weeks of complexity. Revisit at 60 days post-launch.

**Multi-loupe mode.** Pinning multiple simultaneous magnified zones is architecturally complex (multiple overlay windows, independent freeze states). Excluded from MVP and Pro v1. Revisit at 6 months post-launch after single-loupe usage is validated.

**Annotation tools.** Drawing on the screen, arrows, highlights. ZoomIt does this; LoupeX is not competing in that space. Excluded permanently unless user research changes the direction.

**Mac build.** Tauri v2 supports macOS, but the screen capture implementation requires ScreenCaptureKit (different from DXGI). Excluded from v1. Target: 3–6 months post-launch.

**Color filters.** High-contrast mode, color inversion, grayscale for specific visual conditions. A P2 accessibility feature. Excluded from MVP, revisit at v1.1.

**Video recording.** Recording a magnified session to video. Not in scope.

**Linux build.** Low-priority for the target audience. Excluded from the roadmap entirely for now.

**Cloud settings sync.** Intentional exclusion — LoupeX is local-first and privacy-focused. Permanently excluded unless community demand is overwhelming.

---

## 15. Open Questions

**Q1: DXGI vs Windows Magnification API**
The Windows Magnification API (`magnification.dll`) is the "official" screen magnification API and may have better integration with accessibility features. DXGI Desktop Duplication is faster and more commonly used for screen recording. Which should be the primary capture path?
Options: (A) DXGI primary, GDI fallback. (B) Windows Magnification API primary, GDI fallback. (C) Spike both and benchmark.
Recommended default: **Option C** — spike both in the first phase, benchmark on reference hardware, commit to the faster path.

**Q2: Loupe rendering via Win32 or Tauri webview?**
The loupe overlay can be rendered as a Win32 window (faster, more direct) or as a Tauri webview window (easier to implement in web tech, potentially slower). Given the 60fps requirement, Win32 is the safer choice, but it requires more Rust code.
Options: (A) Win32 GDI/Direct2D rendering — maximum performance. (B) Tauri webview with CSS clip-path — faster to implement, uncertain performance.
Recommended default: **Option A (Win32)** — the 60fps requirement is non-negotiable and the webview approach risks performance issues on integrated graphics.

**Q3: Installer format — MSI or NSIS .exe?**
Tauri supports both. MSI is more "enterprise-trusted" and integrates with Windows Installer infrastructure. NSIS `.exe` is simpler and faster to sign.
Recommended default: **MSI** — it's the format Windows prefers for unsigned-software trust decisions, and Tauri's MSI bundler is mature.

**Q4: First-use discoverability — tray tooltip vs welcome notification?**
On first launch, should LoupeX show (A) a system tray notification "Press Ctrl+Alt+M to activate" or (B) open the settings panel automatically?
Recommended default: **Option A** — opening the settings panel uninvited violates the "zero friction" value. A tray notification is non-intrusive and immediately useful.
