# Product Vision — LoupeX

## 1. Vision & Mission

### Vision Statement

A world where every desktop user — whether presenting to a boardroom, reading fine print with low vision, or inspecting a pixel-level UI detail — can magnify any part of their screen in exactly the shape and scale they need, without friction, without cost, and without a 500-page enterprise manual.

### Mission Statement

LoupeX delivers a lightweight, beautiful, cross-platform screen magnifier with shape-switching and freeze modes — free for everyone, with Pro features that power users will pay for — built and distributed through the communities it serves.

### Founder's Why

Suresh has shipped multiple applications across different domains and has a builder's instinct for where the market has left a gap. The screen magnifier space is one of those gaps that should embarrass the industry: it's 2026, and the best tool most Windows users know about is either the ancient built-in Magnifier or a $500 accessibility suite designed for enterprise procurement cycles. The people who need magnification most — accessibility users, busy presenters, anyone staring at dense fine print — are the least served.

The open-source alternatives on GitHub are minimal proofs of concept: they show it's technically possible, not that it's been done well. OneLoupe hasn't been updated in years. ZoomIt is a fullscreen zoom tool that happens to have "zoom" in the name but gives you no floating loupe. Milky Warp is promising but Windows-only, barely configurable, and rough around the edges. Nobody has shipped the obvious product: a modern, cross-platform loupe that switches shapes, lets you freeze a zone, and runs in your tray without getting in the way.

Suresh isn't building LoupeX because he read a market report. He's building it because it's the tool that should have existed years ago, the accessibility community deserves better than what they have, and the technical pieces — Tauri v2, Rust, the Windows Magnification API — are now mature enough to do it right in a part-time sprint.

### Core Values

**Instant above everything.** LoupeX must activate in under 100ms from hotkey press to visible loupe. If the tool has a perceptible lag before the loupe appears, it fails the use case it was built for. Every architectural and performance decision runs through this filter: does this make it faster to activate and smoother to use?

**Zero friction for free users.** The free tier is not a trial. It is a complete, genuinely useful product. No account creation, no watermarks, no "upgrade to continue" walls mid-task. Accessibility users especially should never encounter a paywall when they need to read something on their screen.

**Trust through restraint.** LoupeX never shows a splash screen. It never nags for updates during a session. It never sends telemetry without explicit opt-in. The settings panel is a tool, not a marketing surface. Users should feel they can trust this software the way they trust a well-made command-line utility.

**Ship incrementally, break nothing.** Every release is smaller than it could be and more stable than it needs to be. Shipping a new feature that breaks the hotkey for existing users is unacceptable. Reliability is a feature, especially for accessibility users who depend on the tool daily.

**Serve the community, not the algorithm.** LoupeX's GTM is community-first — accessibility forums, presenter communities, developer Discords. That means listening to real users, building what they ask for, and measuring success by how many people say "I use this every day" rather than how many impressions the Product Hunt listing got.

### Strategic Pillars

**The loupe is the product.** Everything in LoupeX flows from the quality of the magnification experience: rendering fidelity, latency, shape accuracy, zoom smoothness. Settings, payments, and UI are supporting infrastructure. If the loupe isn't exceptional, nothing else matters.

**Accessibility is a first-class requirement, not an afterthought.** WCAG 2.1 AA compliance in the settings panel. Keyboard-navigable everything. Screen reader-tested. The tool exists partly to serve users with visual impairments — it must be usable by them to configure it.

**Local-first, privacy-by-design.** No cloud sync, no telemetry by default, no accounts for free users. The only data that leaves the machine is the Pro license validation ping to Polar. Users should be able to use LoupeX for years without an internet connection.

**Community before conversion.** The goal of the first 90 days is not revenue — it is feedback and trust. Get the tool into the hands of people who will use it daily and tell their communities about it. Revenue follows utility.

### Success Looks Like

Twelve months from now: LoupeX has over 1,000 active users on Windows, with a Mac build in beta. The accessibility community knows the name — it's recommended in r/lowvision threads, linked in accessibility resource lists, and mentioned by at least one YouTube reviewer covering assistive tech. Pro conversion sits at 7–10%, generating $400–700 MRR. The settings panel is polished enough that non-technical users can configure it without confusion. Suresh has shipped at least two major Pro features based directly on user requests — OCR inside the loupe, and named presets — and has a clear backlog of the next six features prioritized by community vote.

---

## 2. User Research

### Primary Persona

**Alex Chen, 38, Senior Project Manager, financial services firm.**

Alex runs three cross-functional teams and gives four to five presentations per week — internal reviews, board updates, client demos. The presentations are dense: financial models, compliance tables, process diagrams with small labels, regulatory text that the audience is expected to read on-screen. Alex uses a Dell laptop connected to a 32-inch external monitor and has mild astigmatism that makes small on-screen text genuinely hard to read, especially in bright conference rooms.

Alex's current workaround is a patchwork: zooming the browser with Ctrl+scroll (doesn't work in PowerPoint), using the pointer highlight in presentation mode (not magnification), or physically walking to the screen to point at small text (embarrassing in a client meeting). Alex has heard of Windows Magnifier but tried it once, found it fullscreen and disorienting, and never returned.

Alex is tech-comfortable — uses keyboard shortcuts, knows what a system tray is, can install an unsigned app — but is not a developer and does not want to read documentation to use a magnifier. The bar for switching is low: if something appears in the tray, activates with a hotkey, and makes the loupe appear where the cursor is within one second, Alex will use it. The bar for paying is moderate: Alex would pay $4.99/month or $25 one-time for a tool used daily, but only after validating the free tier.

### Secondary Personas

**Morgan, 52, retired teacher with moderate low vision.** Morgan uses a Windows desktop at home for email, web browsing, and reading documents. Windows Accessibility settings are already maxed out, but they affect the whole screen — Morgan needs targeted magnification for specific zones without reorganizing the entire display. Morgan is not price-sensitive for genuinely useful tools but is deeply skeptical of software that requires account creation. The free tier of LoupeX is the product Morgan actually needs.

**Dev, 29, UI/UX designer at a startup.** Dev uses LoupeX to inspect fine pixel-level details during design reviews — checking whether spacing is consistent, verifying that icon stroke widths are uniform, reading small labels in Figma or browser DevTools. Dev appreciates the rectangular loupe for framing exact UI regions and would pay for the Pro multi-loupe feature to compare two zones side by side. Dev found LoupeX on GitHub or Product Hunt.

**Priya, 44, corporate trainer.** Priya delivers software training to enterprise teams via screen share and in-room projector. She needs to draw attention to specific UI elements in SAP, Oracle, or internal tools with tiny text. ZoomIt's fullscreen zoom interrupts her workflow; she wants a loupe that follows her cursor in the exact region she's pointing at, so remote participants can see what she's highlighting. Priya is the "I'll ask IT to install it for everyone" user — if she likes it, she'll evangelize it.

### Jobs To Be Done

**Functional jobs:**
Draw attention to a specific, small region of the screen without changing application focus or interrupting a presentation. Read fine-print text in any application — browser, PDF reader, Word, spreadsheet — without zooming the whole window. Inspect pixel-level UI details during design or code review. Help an audience follow along with on-screen content during a demo or training.

**Emotional jobs:**
Feel confident and professional during presentations rather than frustrated by content that's too small to see. Feel in control of the magnification experience rather than fighting a tool that takes over the screen. Feel like the tool respects your time — it should activate, do its job, and get out of the way.

**Social jobs:**
Be the person who recommends the right tool in an accessibility forum. Be the designer who catches details others miss. Be the presenter whose technical setup looks competent and prepared. Be the developer who ships a solution to a problem the accessibility community has needed solved for years.

### Pain Points

**Ranked by severity:**

1. **No floating loupe in any free tool (critical, daily occurrence).** Every free magnifier either takes over the full screen or offers a crude fixed-position lens. There is no lightweight floating loupe that follows the cursor and stays out of the way. This is the foundational gap LoupeX fills.

2. **No shape toggle (high, affects power users and presenters).** Sometimes you want a circle to highlight a point; sometimes you want a rectangle to frame a table column or UI region. No existing free tool lets you switch shapes without closing and reopening a different application.

3. **Freeze mode doesn't exist in free tools (high, affects accessibility users and comparison tasks).** Accessibility users often need to read a small text zone while doing something else — filling in a form, typing a response. No free tool lets you pin a magnified region in place.

4. **Outdated, unsupported tools feel unsafe (moderate, affects cautious users).** OneLoupe's last update was years ago. Users in accessibility communities are rightly cautious about installing unmaintained software. The "last updated 2019" timestamp on the download page costs conversions.

5. **Enterprise tools are financially inaccessible (moderate, affects accessibility users).** ZoomText at $400+ is inaccessible for individual users who just need a better magnifier. The gap between "free but primitive" and "paid but enterprise" is where LoupeX lives.

### Current Alternatives & Competitive Landscape

**Windows built-in Magnifier.** Does the job of basic magnification but only in fullscreen, lens, or docked modes — none of which behave like a floating loupe. The lens mode is closest but is large, slow, and cannot be resized or shaped. Requires no install; this is the "do nothing" baseline. Switching to LoupeX from this is easy because the experience gap is enormous.

**ZoomIt (Microsoft/Sysinternals).** Genuinely good for presentation zoom but operates in fullscreen — it captures the entire screen and zooms it, rather than showing a floating loupe. No shape control, no freeze mode, no following-cursor loupe. Widely trusted because it's from Microsoft, which gives it an unfair brand advantage. LoupeX must be clearly differentiated in messaging: "ZoomIt zooms your screen. LoupeX zooms a zone."

**OneLoupe.** The closest existing analog — a circular floating loupe that follows the cursor. Last updated years ago, Windows-only, no shape toggle, no freeze mode, no settings beyond basic zoom level. Looks like 2008 software. Users who find it tend to tolerate it rather than love it. LoupeX wins on every dimension: shape toggle, freeze, customization, modern build, active maintenance.

**ZoomText / SuperNova.** Enterprise accessibility suites priced at $400–600. Screen magnification is one of dozens of features including screen reader, Braille output, OCR, and application-specific profiles. Completely out of scope for users who just want a magnifier. LoupeX is not competing with these tools — it is the free/cheap option for users who can't or won't justify the price.

**"Do nothing."** Many users have simply adapted: zooming browsers manually, using OS accessibility settings globally, or walking to the screen. The switching cost from "do nothing" is the easiest to clear — LoupeX just needs to be findable, free, and trustworthy.

### Key Assumptions to Validate

1. **We assume the shape toggle is a meaningful differentiator.** We believe users switch between circular and rectangular zones regularly enough that this drives adoption. To validate: in the first feedback survey, ask "which shape do you use most? Do you switch shapes during a session?" If 80%+ only ever use one shape, the toggle is a nice-to-have, not a headline feature.

2. **We assume accessibility users will find us through community seeding.** We believe posting in r/blind, r/lowvision, and accessibility Discord servers will generate real users. To validate: track referral source in the first 90 days. If community posts don't drive at least 30% of installs, paid channels or partnerships need to be explored.

3. **We assume the free tier is sustainable as a GTM tool.** We believe offering a genuinely complete free tier will generate word-of-mouth that converts to Pro upgrades. To validate: measure free-to-Pro conversion after 60 days. If it's below 3%, either the Pro features are wrong or the free tier is too complete to motivate upgrades.

4. **We assume OCR inside the loupe is the top Pro feature.** We believe being able to copy text from a magnified zone is the feature most likely to drive upgrades. To validate: ask in the feedback survey "which of these features would you pay for?" before building any Pro features.

5. **We assume Tauri v2 + Rust can render the loupe at 60fps with less than 100ms activation latency on typical Windows hardware.** This is a technical assumption. To validate: benchmark on a mid-range Windows laptop (Intel i5, integrated graphics) during the foundation phase before writing feature code.

6. **We assume users will tolerate a tray-based activation model.** We believe users are comfortable with a system tray app that activates via hotkey. To validate: in onboarding feedback, ask "how did you activate LoupeX the first time?" If many users couldn't find the tray icon, the activation UX needs rethinking.

7. **We assume the Mac build can follow within 6 months.** Tauri v2 supports macOS, but the screen capture implementation differs (macOS uses ScreenCaptureKit). To validate: spike the Mac screen capture implementation in the foundation phase to confirm the approach before committing to the 6-month timeline publicly.

### User Journey Map

**Awareness.** Alex sees a thread in r/msp or LinkedIn where someone asks "is there a magnifier that follows your cursor and doesn't take over the whole screen?" A reply mentions LoupeX with a link. The GitHub page or landing site has a clear GIF showing the loupe in action. Alex downloads the installer immediately — no account required.

**Installation.** The installer is a single `.exe` or `.msi`. It installs, the tray icon appears, and a brief tooltip says "Press Ctrl+Alt+M to activate." No splash screen. No wizard. Alex is mildly pleased that it "just works."

**First use.** Alex presses the hotkey. The loupe appears. Alex hovers over a dense spreadsheet. The text is crisp and readable. Alex scrolls to zoom in further. Alex discovers Tab toggles to a rectangle by accident and grins. *This is the magic moment.* Alex minimizes the settings panel they haven't touched yet and keeps working.

**Friction points in early use.** Alex notices the loupe sometimes obscures the cursor on small screens. Alex wants to move the loupe to the other side of the cursor. This is a P1 setting that should be in v1. If it's not there, Alex posts feedback and waits.

**Habit formation.** Within a week, Alex uses LoupeX in every presentation. The hotkey is muscle memory. Alex recommends it to a colleague who also gives a lot of presentations.

**Pro consideration.** Two weeks in, Alex wants to freeze the loupe and still be able to click on the screen behind it. Alex finds this is a Pro feature and sees the upgrade prompt in the settings panel. $4.99/month feels reasonable for a daily-use tool. Alex upgrades.

**Advocacy.** Alex mentions LoupeX in a LinkedIn post about presentation tools. This is the highest-value acquisition channel — trusted peer recommendation.

---

## 3. Product Strategy

### Product Principles

**The loupe is the only thing that matters in v1.** The settings panel, the tray icon, the landing page — all of these are supporting infrastructure. The loupe's rendering quality, activation speed, and shape accuracy are the product. If a feature doesn't make the loupe better, it waits.

**Fast path to the magic moment.** A user who downloads LoupeX should experience the shape-toggle magic moment within 60 seconds of installation. This means: no account creation, no mandatory onboarding, no settings that must be configured before use. The default configuration should be immediately useful.

**Freeze before OCR before multi-loupe.** If the Pro feature backlog needs sequencing, this is the order: freeze mode (highest utility, lowest complexity), then OCR (high utility, moderate complexity), then multi-loupe (high utility, high complexity). Don't build multi-loupe before freeze.

**Accessibility is a constraint, not a feature.** The settings panel must be keyboard-navigable, screen-reader-friendly, and high-contrast. This is not an optional enhancement — it is a requirement given who the audience is. Building it right from the start is cheaper than retrofitting it.

**Never break the hotkey.** The global hotkey is the activation mechanism for every user. A release that breaks the hotkey is a catastrophic failure. Every release includes a hotkey smoke test before shipping.

**Community feedback drives the Pro roadmap.** The free tier ships first. Pro features are decided by asking users — in the feedback survey, in forum threads, in the GitHub issues list — what they would pay for. Don't guess.

### Market Differentiation

LoupeX occupies a position no existing tool holds: a modern, actively maintained, cross-platform floating loupe that gives users control over shape, zoom, and behavior — free at the baseline, with Pro features priced for individuals rather than enterprise procurement.

ZoomIt is the tool most presenters have heard of, but it operates by zooming the entire screen — a fundamentally different mental model. When ZoomIt activates, your screen becomes the zoom surface. When LoupeX activates, a lens appears on your screen. For presenters, the difference is enormous: ZoomIt requires you to navigate around a zoomed screen; LoupeX lets you point at a specific region while everything else stays visible and interactive.

OneLoupe is the closest existing product but has been effectively abandoned. It is circular-only, Windows-only, and has no freeze mode or meaningful customization. It looks like software from a decade ago because it is. LoupeX wins on recency, cross-platform roadmap, shape toggle, and the perception of active development and community.

The defensibility of this position is not technical — the magnification approach is not patented or obscure. The defensibility is community trust and execution speed. A well-maintained, free tool with an active developer responding to accessibility community feedback is sticky in a way that a one-person open-source project cannot easily be disrupted by a larger competitor who doesn't care about this niche.

### Magic Moment Design

The magic moment is: *user presses hotkey → loupe appears under cursor → user scrolls to zoom → user presses Tab to switch shape → loupe snaps to rectangle → user freezes it.*

For this moment to happen reliably, the following must be true in the MVP:
- Hotkey activation latency is under 100ms (imperceptible)
- The loupe renders the magnified content at 60fps (smooth)
- The default zoom level (4x) is immediately useful without adjustment
- The shape toggle hotkey (Tab, while loupe is active) is discoverable — a one-line tooltip on first activation is sufficient
- The freeze hotkey (Space or F, while loupe is active) works in v1

The freeze feature in the magic moment is important: it's what separates LoupeX from "just another circular magnifier." Freeze mode must be in v1, not deferred to Pro.

**Shortest path from install to magic moment:**
1. Download installer (one file, no account)
2. Run installer (30 seconds, no wizard)
3. See tray icon + tooltip showing hotkey
4. Press hotkey during any open application
5. Hover, scroll, Tab to switch shape, Space to freeze
6. Magic moment achieved in under 60 seconds from download

### MVP Definition

**In scope for v1:**

The floating loupe with circular and rectangular shape modes. The loupe must follow the cursor smoothly, render at 60fps, and be resizable by scroll wheel. Shape toggle via Tab key while active.

Global hotkey activation and deactivation. Default: Ctrl+Alt+M. Configurable in settings.

Freeze mode (free tier). Space key freezes the loupe in place. The user can then click through the frozen loupe area to interact with the underlying screen. Unfreeze with Space again.

Loupe customization (in settings panel): loupe size (small/medium/large/custom), border color (color picker), border thickness, zoom level preset (2x/4x/8x/custom). These settings persist between sessions via local JSON config.

System tray integration. LoupeX lives in the system tray. Right-click: Show Settings, Toggle Loupe, Exit. Double-click: toggle loupe.

Settings panel (minimal webview UI). Four sections: Hotkeys, Appearance, Behavior, About/License. Must be keyboard-navigable.

Local config persistence. Settings saved to `%APPDATA%\LoupeX\config.json`. No cloud sync.

Basic error handling. If screen capture fails (permissions, Secure Desktop), show a tray notification with a plain-language explanation and a link to the troubleshooting docs.

**Done looks like:** A user can install LoupeX on Windows 10 or 11, activate the loupe with a hotkey, hover it over PowerPoint, a browser, and a PDF reader, switch shapes, freeze it, and configure appearance — without reading any documentation.

### Explicitly Out of Scope

**OCR inside the loupe.** Tempting because it's the most-requested Pro feature, but adds significant complexity (Tesseract or Windows OCR API integration, text extraction from a captured bitmap). Deferred to Pro v1, targeting the 3-month post-launch milestone. The free tier is complete without it.

**Multi-loupe mode.** Pinning multiple simultaneous magnified zones requires significant window management complexity in Tauri. Deferred to Pro v2 (6+ months post-launch). Validate demand first.

**Annotation tools (draw on screen).** ZoomIt does this and does it well. LoupeX is a magnifier, not a presentation annotation tool. Out of scope permanently unless user research changes the direction.

**Mac build.** Tauri v2 supports macOS, and the plan includes it, but the Windows Magnification API implementation must come first. Mac is a v2 target (3–6 months post-launch). Don't promise it in the v1 launch announcement.

**Color filters (invert, grayscale, high-contrast).** Useful for accessibility users with specific visual conditions. A P2 feature for v1.1 after the core experience is validated.

**Cloud sync of settings.** LoupeX is deliberately local-first. Cloud sync adds infrastructure complexity, accounts, and privacy considerations. Permanently deferred unless the community specifically requests it.

### Feature Priority (MoSCoW)

**Must have (MVP):**
Floating loupe (circular + rectangular, shape toggle), global hotkey activation, scroll-to-zoom, freeze mode, system tray integration, settings panel (hotkeys + appearance), local config persistence, basic error handling for screen capture failure.

**Should have (v1.1 within 30 days post-launch):**
Configurable cursor-relative loupe position (above/below/right/left of cursor), zoom level memory per shape, dimming of surroundings outside loupe zone (optional, configurable opacity), keyboard shortcuts cheat sheet accessible from tray.

**Could have (Pro v1, 60–90 days):**
OCR text extraction from loupe zone (copy to clipboard), named zoom presets with hotkeys, loupe border animation on activate/deactivate, auto-hide loupe when typing.

**Won't have (this time):**
Annotation/draw tools, video recording, multi-monitor independent loupe per monitor, cloud settings sync, Linux build, mobile companion app.

### Core User Flows

**Flow 1: Basic magnification during a presentation**
Trigger: User is in PowerPoint, fullscreen presentation mode, and needs to highlight a small chart label.
Steps: Press Ctrl+Alt+M → loupe appears at cursor position with 4x zoom → move cursor to chart label → audience can see the magnified label in the loupe → press Ctrl+Alt+M again to dismiss.
Outcome: Audience sees the specific content without presenter losing slide context.
Success criteria: Loupe appears in under 100ms, renders clearly at 4x, dismisses cleanly without leaving artifacts on screen.

**Flow 2: Reading fine print while filling a form**
Trigger: User is on a web form with dense legal text and small input labels.
Steps: Press Ctrl+Alt+M → loupe appears → hover over legal text → press Space to freeze loupe at current position → use keyboard to fill in the form fields below → reference the frozen loupe as needed → press Space to unfreeze → press Ctrl+Alt+M to dismiss.
Outcome: User can read fine print and fill in the form simultaneously without zooming the whole browser window.
Success criteria: Freeze is instant, the frozen loupe does not block keyboard input, unfreezing returns to follow-cursor mode immediately.

**Flow 3: Changing loupe appearance**
Trigger: User wants a larger loupe with a blue border to match their presentation theme.
Steps: Right-click tray icon → "Settings" → navigate to Appearance tab → adjust Size slider to Large → click border color picker → select blue → settings auto-save → close settings panel → reactivate loupe to confirm appearance.
Outcome: Loupe appearance updates immediately and persists across sessions.
Success criteria: Settings changes take effect without restarting the application, config file is written correctly, settings survive app restart.

### Success Metrics

**Primary metric:** 7-day retention rate (% of users who activate the loupe at least once in their first week and again in the second week). Target: 40% at 90 days. "Great" threshold: 55%.

**Secondary metrics:**
- Total installs (target: 200 in 90 days; great: 500)
- Free-to-Pro conversion rate (target: 5% at 90 days; great: 10%)
- Time-to-magic-moment (target: median under 90 seconds from install; great: under 60 seconds)
- Crash rate (target: under 1% of sessions; great: under 0.1%)
- Community mentions (target: mentioned in at least 3 accessibility/productivity forum threads organically in 90 days)

**Leading indicators:**
- Shape toggle usage rate (if < 20% of users ever toggle, reconsider the feature as a headline differentiator)
- Freeze mode usage rate (if < 30% of users ever freeze, reconsider whether it's discoverable enough)
- Settings panel open rate (if < 40% of users open settings, the defaults may be good enough OR the settings panel is not discoverable)

### Risks

**Risk 1: Screen capture latency is too high on integrated graphics.** The Windows Magnification API may not deliver 60fps on mid-range hardware. Likelihood: moderate. Impact: critical — laggy loupe is unusable. Mitigation: benchmark early in Phase 0. Fall back to GDI or DirectX capture if needed.

**Risk 2: Windows Defender / SmartScreen blocks installation.** Unsigned binaries get SmartScreen warnings on Windows. Likelihood: high for unsigned builds. Impact: high — users who see "Windows protected your PC" often stop. Mitigation: code-sign the binary with an EV code signing certificate (~$300/year). Budget for this before launch.

**Risk 3: The accessibility community doesn't find LoupeX organically.** Community seeding posts may not gain traction if the communities are skeptical of commercial products. Likelihood: moderate. Impact: high on 90-day goal. Mitigation: engage authentically — post as a builder sharing work, not as a marketer. Offer the free tier as a genuine gift, not a lead magnet.

**Risk 4: Free tier is too complete, no one upgrades.** If freeze mode is in the free tier and OCR is the only Pro feature, upgrade motivation may be too low. Likelihood: moderate. Impact: high on revenue. Mitigation: validate upgrade intent before building Pro features by surveying free users. Consider adding named presets and the surrounding-dim feature to Pro if OCR alone isn't enough.

**Risk 5: Tauri v2 has an unresolved issue with the Windows Magnification API.** Tauri is still maturing and may have interaction issues with low-level Windows APIs. Likelihood: low-moderate. Impact: high. Mitigation: spike the screen capture implementation in Week 1 before any other code is written.

**Risk 6: A larger competitor (Microsoft PowerToys) ships a loupe feature.** Microsoft has repeatedly added features to PowerToys that compete with third-party tools. Likelihood: low in 90-day window but non-zero over 12 months. Impact: moderate — LoupeX would need to differentiate on cross-platform and accessibility focus. Mitigation: move fast, build community loyalty, and differentiate on features PowerToys wouldn't prioritize (OCR, accessibility-first design).

**Risk 7: Code-signing cost delays launch.** EV certificates require identity verification that can take 1–2 weeks. Likelihood: moderate. Impact: moderate — a SmartScreen warning will reduce conversions but not prevent them. Mitigation: start the EV certificate process in parallel with development, not after.

---

## 4. Brand Strategy

### Positioning Statement

For desktop users who need to magnify a specific area of their screen — whether presenting, reading fine print, or inspecting UI details — LoupeX is the floating screen magnifier that lets you switch between circular and rectangular zoom zones instantly, for free. Unlike ZoomIt which zooms your entire screen, or OneLoupe which is a frozen relic, LoupeX is the modern, actively maintained tool built for people who actually need it.

### Brand Personality

LoupeX is the sharp, understated expert in the room — the developer who builds tools that other developers recommend to their non-developer friends. Not flashy. Not trying to win a design award. Just exceptionally good at what it does.

If LoupeX were a person, they would show up with a well-worn notebook, a precise answer to your question, and no small talk. They wouldn't wear a branded t-shirt. They wouldn't use the word "innovative." They'd say "here's how it works" and mean it literally. They respect your time, they don't waste yours with preamble, and they fix bugs faster than they ship features.

The aesthetic and tone references are: Windows Sysinternals tools, Raycast, Linear, and well-maintained open-source utilities with excellent READMEs. The anti-references are: enterprise software landing pages, consumer apps with emoji in their error messages, and anything with a "✨" in the product description.

### Voice & Tone Guide

The voice is constant: precise, direct, respectful of the user's intelligence. The tone shifts slightly by context but never becomes warm or promotional.

| Context | DO | DON'T |
|---|---|---|
| Onboarding tooltip | "Press Ctrl+Alt+M to activate the loupe. Tab switches shape. Space freezes." | "Welcome to LoupeX! Let's get you set up for an amazing experience! 🎉" |
| Error state | "Screen capture failed. LoupeX requires screen recording permission. Open Settings → Privacy → Screen Recording and add LoupeX." | "Oops! Something went wrong. Please try again." |
| Empty state (first launch) | "LoupeX is running in your system tray. Press Ctrl+Alt+M or right-click the tray icon to begin." | "You're all set! Click here to explore LoupeX's amazing features." |
| Success message | "Settings saved." | "Great! Your settings have been saved successfully!" |
| Pro upgrade prompt | "Freeze mode, OCR, and named presets are Pro features. Upgrade for $4.99/month or $29 one-time." | "Unlock the FULL power of LoupeX and supercharge your productivity! 🚀" |

### Messaging Framework

**Tagline:** Zoom any zone. Any shape. Instantly.

**Homepage headline:** The floating magnifier Windows should have shipped.

**Value propositions:**
1. Works everywhere — PowerPoint, PDFs, browsers, any app on your screen, no integration required.
2. Your shape, your call — circle for highlighting, rectangle for framing. Switch with a keystroke.
3. Actually free — no account, no trial limit, no "upgrade to continue." The free tier is the product.

**Feature descriptions:**
- Shape toggle: "Switch between circular and rectangular loupe zones with Tab — no reconfiguring, no reopening."
- Freeze mode: "Lock the loupe in place and keep working. Read fine print while filling out a form."
- Hotkey activation: "Activates in under 100ms. Lives in your tray and stays out of your way until you need it."

**Objection handlers:**
- "I already use Windows Magnifier" → "Windows Magnifier zooms your whole screen or locks you into a docked panel. LoupeX puts a floating lens exactly where your cursor is."
- "ZoomIt is free and from Microsoft" → "ZoomIt zooms your entire screen. LoupeX zooms a zone. Different tool, different use case."
- "I'm worried about installing unknown software" → "LoupeX is open-source, code-signed, and stores zero data outside your machine."

### Elevator Pitches

**5 seconds:** "It's a floating screen magnifier that switches between circle and rectangle. Hotkey to activate, anywhere on Windows."

**30 seconds:** "LoupeX is a lightweight screen magnifier for Windows. You press a hotkey, a floating lens appears under your cursor, and you can zoom in on any part of your screen — a PowerPoint slide, a PDF, a webpage — without zooming the whole window. You can toggle between a circular loupe and a rectangular zone with one key, and freeze it in place while you keep working. It's free, it installs in 30 seconds, no account required."

**2 minutes:** "The problem is that desktop magnification is stuck in 2010. You have Windows Magnifier, which takes over your screen in fullscreen mode or locks into a docked panel — not useful when you're mid-presentation. You have ZoomIt, which is great for screen zoom but zooms the entire screen, not a zone. And you have OneLoupe, which is a circular loupe that follows your cursor — but it's been unmaintained for years, it's circular only, and there's no way to freeze it in place. Meanwhile, accessibility users who need a daily magnifier are either buying $400 enterprise suites or coping with the Windows built-in tool. LoupeX fills this gap. It's a floating loupe — circular or rectangular, switchable with a keystroke — that lives in your system tray and activates in under 100ms. You hover it over any screen content, scroll to zoom, freeze it if you need to read while doing something else, and dismiss it when you're done. The free tier is the real product — no account, no trial limit, no surprise walls. Pro adds OCR (copy text from the zoomed zone), named presets, and multi-loupe mode. We're launching on Windows first, with Mac in the pipeline. The 90-day goal is to get it into the hands of accessibility communities and presentation professionals, collect feedback, and validate which Pro features people actually want to pay for."

### Competitive Differentiation Narrative

The screen magnification market has two kinds of products: enterprise accessibility suites that cost hundreds of dollars and serve visual impairment as a medical necessity, and free utilities that haven't been updated since the Obama administration. LoupeX exists in the gap between them — a well-engineered, actively maintained, free tool for the vast majority of users who just want to zoom a zone.

What makes LoupeX different is not the magnification itself — the underlying technology is not exotic. What makes it different is the combination of design decisions that no existing tool has made: a floating loupe that follows the cursor (not fullscreen), switchable between circular and rectangular shapes (not a fixed shape), with a freeze mode for reference use cases, cross-platform ambitions, and a freemium model that treats the free tier as the real product. Each of these features exists somewhere in the landscape. No tool has all of them. LoupeX is the only one trying to.

### Brand Anti-Patterns

Never use the words "innovative," "powerful," "robust," "seamless," "leverage," or "game-changing" in any copy. These words are the verbal equivalent of stock photography — they signal that the writer couldn't think of anything specific to say.

Never show a stock photo in the product or marketing materials. Screenshots of the actual product only. The loupe in action on a real screen is more persuasive than any lifestyle image.

Never add a splash screen, onboarding wizard, or feature tour unless the user explicitly requests help. The product should be self-explanatory from the moment the tray icon appears. If it isn't, fix the defaults, not with documentation.

Never put an upgrade prompt inside an active loupe session. The loupe is a tool in use. Interrupting it with a subscription pitch is a betrayal of the user's trust.

Never send telemetry, crash reports, or usage analytics without explicit opt-in. The About section of the settings panel should state clearly: "LoupeX does not collect any data by default." This is a trust signal, especially for accessibility users who are often using the tool on sensitive work.

---

## 5. Design Direction

### Design Philosophy

**Pixel precision over decoration.** Every element in the LoupeX UI earns its place by communicating information or enabling interaction. No gradients, no shadows for their own sake, no decorative icons. The loupe border is functional (it defines the active zone) and should look functional.

**Dark-first, system-aware.** The settings panel defaults to dark mode and respects the system color scheme preference. Accessibility users often prefer dark UI for light sensitivity reasons. The dark theme is the primary design direction; light mode is a secondary implementation.

**Density without overwhelm.** The settings panel is compact — not a sprawling preferences dialog, but not so minimal that options are hidden. Four tabs, clear labels, no nesting more than one level deep. The goal is a user who can find any setting in under 10 seconds.

**The loupe is the hero.** The loupe visual design — its border, its shape, its zoom quality — is where design effort should be concentrated. The settings panel is a utility; the loupe is the product.

### Visual Mood

The aesthetic sits at the intersection of Windows PowerToys and a well-designed terminal application. Dark background surfaces (`#1C1C1E` or similar), precise 1px borders in medium-contrast gray, clean monospace or geometric sans-serif type, no gradients, no rounded corners on structural elements. The loupe itself has a 2px border in the user's chosen color with a subtle inner glow to define the active capture region. Think: an oscilloscope's precision, a developer tool's directness, and enough visual quality to not look embarrassing on a 4K display.

### Color Palette

| Role | Name | Light Mode Hex | Dark Mode Hex | CSS Variable | Usage |
|---|---|---|---|---|---|
| Primary accent | Blue | #0078D4 | #60CDFF | `--color-accent` | Active elements, hotkey badges, links |
| Background (app) | Near-black | — | #1C1C1E | `--color-bg-app` | Settings panel background |
| Surface | Dark gray | — | #2C2C2E | `--color-bg-surface` | Cards, tab panels |
| Surface raised | Mid gray | — | #3A3A3C | `--color-bg-raised` | Input backgrounds, hover states |
| Border | Subtle gray | #D1D1D6 | #48484A | `--color-border` | All borders |
| Border focus | Accent | #0078D4 | #60CDFF | `--color-border-focus` | Focused input rings |
| Text primary | Near-white / near-black | #1C1C1E | #F5F5F7 | `--color-text-primary` | Labels, headings |
| Text secondary | Medium gray | #6E6E73 | #98989D | `--color-text-secondary` | Descriptions, hints |
| Text disabled | Light gray | #AEAEB2 | #636366 | `--color-text-disabled` | Disabled controls |
| Success | Green | #34C759 | #30D158 | `--color-success` | Saved state, valid license |
| Warning | Amber | #FF9F0A | #FFD60A | `--color-warning` | Non-critical alerts |
| Error | Red | #FF3B30 | #FF453A | `--color-error` | Errors, invalid input |
| Loupe border default | Blue | #0078D4 | #0078D4 | `--color-loupe-border` | Default loupe ring (user-overridable) |

### Typography

The settings panel uses system fonts for maximum legibility and native feel. Avoid loading external fonts — the settings panel is a utility, not a marketing page.

```css
:root {
  --font-ui: -apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
  --font-mono: 'Cascadia Code', 'Consolas', 'Menlo', monospace;

  --text-xs:   0.6875rem;  /* 11px — smallest labels, keyboard shortcut badges */
  --text-sm:   0.75rem;    /* 12px — secondary text, descriptions */
  --text-base: 0.875rem;   /* 14px — primary UI text */
  --text-md:   1rem;       /* 16px — section headings */
  --text-lg:   1.125rem;   /* 18px — panel title */

  --font-weight-normal: 400;
  --font-weight-medium: 500;
  --font-weight-semibold: 600;

  --line-height-tight:  1.3;
  --line-height-normal: 1.5;
  --line-height-loose:  1.7;
}
```

Keyboard shortcut keys are displayed in `--font-mono` with a badge style: `background: var(--color-bg-raised)`, `border: 1px solid var(--color-border)`, `border-radius: 4px`, `padding: 2px 6px`.

### Spacing & Layout

Base unit: 4px. All spacing is a multiple of 4.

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

Settings panel window size: 480px × 560px (fixed, not resizable in v1). Four tabs horizontally at the top: Hotkeys, Appearance, Behavior, About. Tab height: 40px. Content area padding: 24px. Minimum spacing between form rows: 16px. Section separator: 1px border in `--color-border`, with 20px margin above and below.

### Component Philosophy

**Buttons:** Two variants — primary (accent-colored background, white text) and secondary (transparent background, `--color-border` border). No ghost buttons for destructive actions — use secondary with `--color-error` text. Border-radius: 6px. Height: 32px. Horizontal padding: 12px.

**Inputs:** Height 32px. Background: `--color-bg-raised`. Border: 1px `--color-border`. Border-radius: 6px. Focus ring: 2px `--color-border-focus` with 1px offset. No label floats — labels are always above the input, in `--text-sm`, `--color-text-secondary`.

**Sliders (zoom level, loupe size):** Native HTML range input, styled. Track height: 4px. Thumb: 16px diameter, accent color. Always show current value to the right of the slider.

**Toggle switches:** For boolean settings (enable/disable). 36px × 20px pill shape. Active: accent color fill. Inactive: `--color-bg-raised` with border.

**Color picker:** Swatch button (24px square, showing current color) that opens a native color picker dialog via Tauri. No inline color wheel — native dialog is simpler and more accessible.

**Tabs:** Full-width horizontal tab bar at top of settings panel. Active tab: `--color-text-primary`, 2px bottom border in `--color-accent`. Inactive: `--color-text-secondary`. No tab background fill — just the bottom border for active state.

### Iconography & Imagery

Icon library: Lucide Icons (MIT license, consistent stroke-based style, available as React components). Icon size: 16px for inline UI icons, 20px for tray-context menu icons. Stroke width: 1.5px. No filled icons — outline only for consistency with the minimal aesthetic.

No illustrations in the settings panel. No stock photography anywhere in the product or marketing materials. The marketing site (if any) should use screen recordings of the actual product, not mockups.

The app icon is a stylized loupe: clean, geometric, icon-style, works at 16px (tray), 32px, 64px, and 256px. Primary color is the accent blue on a dark background for the tray icon; transparent background for the high-resolution app icon. Commission or create with Inkscape/Figma — do not use a stock icon.

### Accessibility Commitments

WCAG 2.1 AA compliance for the settings panel. Specific commitments:

- Color contrast ratio: minimum 4.5:1 for all text against its background. The `--color-text-secondary` / `--color-bg-surface` combination must be verified — adjust if it fails the 4.5:1 threshold.
- All interactive controls are reachable and operable by keyboard alone (Tab navigation, Enter/Space to activate).
- Focus indicators are always visible: 2px `--color-border-focus` ring, never removed with `outline: none` without a replacement.
- All form inputs have associated labels (not placeholder-only).
- Screen reader: all interactive elements have accessible names. Test with NVDA on Windows before release.
- Minimum touch/click target: 32px × 32px for all interactive elements.
- The loupe overlay is a transparent click-through window — it must never block access to system controls or the taskbar.
- All tray menu items are keyboard-accessible via the Windows accessibility APIs.

### Motion & Interaction

The loupe activates with a 80ms scale-in animation: `transform: scale(0.85) → scale(1.0)`, `opacity: 0 → 1`. Easing: `cubic-bezier(0.34, 1.56, 0.64, 1)` (slight overshoot for a "snap into place" feel). Deactivation: 60ms fade-out, `opacity: 1 → 0`. No bounce on deactivation.

Shape transition (circle → rectangle): 120ms morph using CSS clip-path animation. The border morphs smoothly between `border-radius: 50%` (circle) and `border-radius: 8px` (rounded rectangle). This is the one moment where animation is expressive rather than purely functional — it should feel satisfying.

Freeze state: loupe border pulses once (120ms opacity dip to 60% then back to 100%) to confirm the freeze. No persistent animation while frozen.

Settings panel: standard OS window animation (no custom animation — let Windows handle it).

All animations respect `prefers-reduced-motion`. If the user has enabled "Reduce motion" in Windows accessibility settings, all loupe animations are disabled and changes are instant.

### Design Tokens

Complete reference table for implementation:

| Token | CSS Variable | Tailwind Key | Value (Dark) |
|---|---|---|---|
| Background app | `--color-bg-app` | `colors.bg.app` | `#1C1C1E` |
| Background surface | `--color-bg-surface` | `colors.bg.surface` | `#2C2C2E` |
| Background raised | `--color-bg-raised` | `colors.bg.raised` | `#3A3A3C` |
| Border default | `--color-border` | `colors.border.default` | `#48484A` |
| Border focus | `--color-border-focus` | `colors.border.focus` | `#60CDFF` |
| Text primary | `--color-text-primary` | `colors.text.primary` | `#F5F5F7` |
| Text secondary | `--color-text-secondary` | `colors.text.secondary` | `#98989D` |
| Text disabled | `--color-text-disabled` | `colors.text.disabled` | `#636366` |
| Accent | `--color-accent` | `colors.accent.DEFAULT` | `#60CDFF` |
| Accent hover | `--color-accent-hover` | `colors.accent.hover` | `#80D8FF` |
| Success | `--color-success` | `colors.success` | `#30D158` |
| Warning | `--color-warning` | `colors.warning` | `#FFD60A` |
| Error | `--color-error` | `colors.error` | `#FF453A` |
| Space 1 | `--space-1` | `spacing.1` | `4px` |
| Space 2 | `--space-2` | `spacing.2` | `8px` |
| Space 3 | `--space-3` | `spacing.3` | `12px` |
| Space 4 | `--space-4` | `spacing.4` | `16px` |
| Space 6 | `--space-6` | `spacing.6` | `24px` |
| Space 8 | `--space-8` | `spacing.8` | `32px` |
| Text xs | `--text-xs` | `fontSize.xs` | `0.6875rem` |
| Text sm | `--text-sm` | `fontSize.sm` | `0.75rem` |
| Text base | `--text-base` | `fontSize.base` | `0.875rem` |
| Text md | `--text-md` | `fontSize.md` | `1rem` |
| Text lg | `--text-lg` | `fontSize.lg` | `1.125rem` |
| Border radius sm | `--radius-sm` | `borderRadius.sm` | `4px` |
| Border radius md | `--radius-md` | `borderRadius.md` | `6px` |
| Border radius lg | `--radius-lg` | `borderRadius.lg` | `10px` |
| Transition fast | `--transition-fast` | — | `80ms ease-out` |
| Transition normal | `--transition-normal` | — | `120ms ease-out` |
| Loupe border default | `--color-loupe-border` | — | `#0078D4` |
| Loupe border width | `--loupe-border-width` | — | `2px` |
