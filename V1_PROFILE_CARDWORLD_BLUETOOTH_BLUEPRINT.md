# Maqam Pulse v1.0 Architecture Blueprint — Optional Profiles, Card World & Bluetooth Offline Bridge

## 1. Zero-Account Default + Optional User Profiles (`@handle`)
- **Works 100% locally with ZERO login wall.**
- **Optional Profile** unlocks:
  - **Adaptive UI Mode:** `Dev Mode` (dark, compact, microsecond telemetry) vs **`Wanis Senior / Extra-Large Mode`** (high-contrast warm linen, 1.15x typography, 1-tap guided self-help actions, zero jargon).
  - **Marketplace Creator Attribution:** Every Theme, Persona, Soundscape, or Action Pack carries the creator's `@handle`, portfolio link, and live install count.
  - **Multi-Device Sync:** Seamlessly lists & switches between `Home-PC`, `Mom-Laptop`, `Work-PC`, Tablet, and TV.

## 2. "Card World" (Consent, Co-Creation & Helper Acceptance Cards)
- Replaces scary technical permission popups with warm, visual **Consent Cards**:
  - **Helper Invite Card:** *"Grandma sent you a Wanis Help Card (Net Rescue) -> [Accept & View Read-Only] / [Decline]"*
  - **Marketplace Pack Card:** Live visual preview of a community Theme/Charm with creator credit (`by @handle`) + 1-tap install.

## 3. Bluetooth Offline Rescue Bridge (When Home Wi-Fi / Router Dies!)
- **Problem:** TeamViewer, AnyDesk, RustDesk, and Tailscale ALL fail when the home router dies — yet the person's phone still has 4G/5G!
- **3-Layer Hybrid Bridge:**
  1. **Bluetooth BLE / RFCOMM (`AF_BTH` in pure Rust Win32):** Offline laptop advertises an ECDH-authenticated, paired-only `Maqam-Wanis-Bridge` service. Phone (with 4G/5G) relays 200-byte encrypted `network_doctor` / `wanis_companion_card` JSON-RPC packets over Bluetooth!
     - **Android:** Works directly in Chrome Web Bluetooth (zero App Store install).
     - **iPhone (iOS):** Uses Layer 2 immediately on Day 1 + optional lightweight Swift/Capacitor bridge app in Phase 2.
  2. **Air-Gapped Auto-QR (100% iPhone + Android, Zero Pairing):** The moment `network_doctor` detects `internet_ok == false`, Wanis pops up a scannable QR encoding `MAQAM-RESCUE|...` right on the laptop screen so any phone camera decodes the exact Router vs Wi-Fi vs DNS fix in 3 seconds.
  3. **USB Charger Auto-Hook:** Our existing `0 Hz` Win32 `WM_DEVICECHANGE` hook detects USB phone tethering instantly.
