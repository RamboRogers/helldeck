# HellDeck

![HellDeck command pod](assets/brand/helldeck-64.png)

**Stop fat-fingering Reinforce while a Charger is breathing down your neck.**

HellDeck turns an **Elgato Stream Deck MK.2** into a physical Helldivers 2 stratagem panel on Linux. Tap one glowing key and HellDeck types the stratagem code for you — you still aim, throw, and take the credit for Managed Democracy.

![HellDeck running on an Elgato Stream Deck MK.2](docs/helldeck-mk2.jpg)

By **Matthew Rogers** · [@matthewrogers on X](https://x.com/matthewrogers)

[Quick start](#quick-start) · [What it does](#what-it-does) · [Setup](#setup) · [First dive](#first-dive) · [Troubleshooting](#troubleshooting) · [Advanced](#advanced)

---

## Quick start

After [setup](#setup), check your [in-game bindings](#1-match-your-in-game-bindings) and leave the deck paused while you sync.

1. **Show your four equipped stratagems** in Helldivers 2. Keep the game focused and tap **Sync** (top right on the Stream Deck).
2. When the deck says **DRAG ROW**, draw **one tight box around ONLY your four stratagem icons**. Drag from the top-left corner of the first icon to the bottom-right corner of the fourth. Include all four icons in full. Leave out names, boosters, teammates’ rows and the rest of the loadout screen.
3. **Check the top row** on the deck. If [Review](#4-fixing-a-missed-icon-edit--teach) opens, correct any missed slots and tap **Apply**. Once the row matches your loadout, tap **Arm** (bottom right).

**Next dive:** HellDeck saves the box automatically, even if the icons need review. The box survives restarts. When you change stratagems, show the same row and tap **Sync** again. It scans the new icons without asking you to draw another box.

**Need to redraw the box?** Tap **Set Row** (bottom row, second from the left) if the HUD moves, the game resolution changes or you selected the wrong area. **Edit** changes individual slots by hand and leaves the box alone.

## What it does

- **One-tap loadouts:** Your 4 equipped stratagems sit across the top row.
- **Always-ready essentials:** Reinforce, Resupply, Hellbomb, and SOS Beacon stay pinned right below — plus 12 mission objectives under **Missions**.
- **HUD Auto-Sync:** Tap **Sync** in-game to scan your 4 equipped icons onto the deck. Runs locally on the CPU — no cloud, no GPU, no model downloads.
- **Physical safety switch:** Starts paused. Tap **Arm** on the deck to go live; if you Alt-Tab out of Helldivers 2, it holds input (`WAIT GAME`) until the game is focused again.
- **100% local & offline:** No HTTP requests, no game memory reading, no anti-cheat hooks, and no saved screenshots. The desktop launcher even locks the service down to local Unix/netlink sockets only.

| Loadout 1 | Loadout 2 | Loadout 3 | Loadout 4 | **Sync** |
| :---: | :---: | :---: | :---: | :---: |
| Reinforce | Resupply | Hellbomb | SOS Beacon | **Missions** |
| **Edit** | **Set Row** | — | *Status* | **Arm / Pause** |

![Mission shortcuts page on the 15-key MK.2](docs/missions.png)

---

## Setup

**Supported rig:** x86-64 Linux running **Hyprland** (Wayland) — tested on Omarchy / Arch — with one 15-key **Elgato Stream Deck MK.2** (`0fd9:0080`). *(Other compositors and Stream Deck models don't have a live-game backend yet, though you can still preview layouts without hardware.)*

### 1. Host packages (Arch / Omarchy)

```sh
sudo pacman -S --needed hyprland grim slurp coreutils systemd-libs desktop-file-utils libnotify
```

*(Building from source? Also install `rust base-devel pkgconf`. A StatusNotifier tray host is optional for the tray icon.)*

### 2. Download or build

**Build from source for the Omarchy widget.** This checks out [the exact 0.2.0 source](https://github.com/RamboRogers/helldeck/tree/ce4b4428a142c317a2c5272825a5ec8edcb605e3) and builds offline using the vendored crates.

```sh
git clone --no-checkout https://github.com/RamboRogers/helldeck.git helldeck &&
  cd helldeck &&
  git checkout --detach ce4b4428a142c317a2c5272825a5ec8edcb605e3 &&
  cargo build --release --frozen
```

**Prebuilt x86-64 alternative.** In a fresh directory, verify the archive against the SHA-256 pinned here before extracting it. Stop if the check fails.

```sh
base=https://github.com/RamboRogers/helldeck/releases/download/v0.2.0
name=helldeck-0.2.0-x86_64-linux
digest=8ae57ec4be74dcc8f552a797a25bedfc62df2fb427f3ee329520df54de77fbe3
curl -fLO "$base/$name.tar.gz" &&
  echo "$digest  $name.tar.gz" | sha256sum -c - &&
  tar -xzf "$name.tar.gz" && cd "$name"
```

### 3. Check your deck & permissions

Close any other Stream Deck software, then run:

```sh
./target/release/helldeck doctor
```

You want to see your MK.2 detected and `/dev/uinput writable: true`.

<details>
<summary><strong>Permission error or missing <code>/dev/uinput</code>?</strong> Click for udev setup</summary>

Load `uinput` if missing (`sudo modprobe uinput`), review [`desktop/70-helldeck.rules`](desktop/70-helldeck.rules), and install it so your normal desktop user can access the MK.2 and virtual keyboard (don't run HellDeck with `sudo`):

```sh
sudo install -m 0644 desktop/70-helldeck.rules /etc/udev/rules.d/70-helldeck.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --action=add --subsystem-match=misc --sysname-match=uinput
```

Unplug and reconnect the deck, then re-run `./target/release/helldeck doctor`.

> **Note:** `/dev/uinput` permits seat-wide virtual keyboard input — only grant it on a trusted desktop.

</details>

### 4. Launch it

Install the desktop entry and start the background service:

```sh
./tools/install-desktop
~/.local/bin/helldeck-launch
```

- On **Omarchy**, press **Super + Space**, type **HellDeck**, and pick the gold command pod.
- There's no app window — HellDeck lives on your Stream Deck and in the system tray. Quit from the tray or run `systemctl --user stop helldeck.service`.
- The installer copies the runtime into `$XDG_DATA_HOME/helldeck/app` (normally `~/.local/share/helldeck/app`) and links both commands into `~/.local/bin`. You can move the source or extracted folder afterward.
- To upgrade, stop the service first and run the new installer. It migrates existing HellDeck desktop links.

### Optional Omarchy bar widget

With HellDeck 0.2.0 installed, add [HellDeck for Omarchy](https://github.com/RamboRogers/omarchy-helldeck) to see deck status, game focus and your four slots.

```sh
omarchy plugin add https://github.com/RamboRogers/omarchy-helldeck --enable
```

Run `~/.local/bin/helldeck status --json` to inspect the same read-only snapshot. The controller serves the current loadout and physical arm state over a local Unix socket in `$XDG_RUNTIME_DIR`. An unavailable controller returns false flags and four blank slots. Only the physical deck can arm input.

### Removal

If installed, remove the widget with `omarchy plugin remove io.github.ramborogers.helldeck`. Then stop HellDeck if running and remove the managed desktop files.

```sh
systemctl --user stop helldeck.service
"${XDG_DATA_HOME:-$HOME/.local/share}/helldeck/app/tools/uninstall-desktop"
```

This preserves saved data and system permissions. If you installed the optional udev rule yourself, review and remove that rule separately when no longer needed.

---

## First dive

### 1. Match your in-game bindings

HellDeck defaults to **Home (Press) + Arrow keys** so you can call stratagems on the move.

Prefer **Left Ctrl (Hold) + WASD**? Set `"preset": "ctrl-wasd"` in `~/.config/helldeck/config.json` before launching (a new file can be just `{"preset": "ctrl-wasd"}`).

### 2. Sync your loadout

Tap **Sync** with your four equipped icons visible. **DRAG ROW** means you need to [select the four icons](#quick-start). **SCANNING** means HellDeck is already using your saved box. To replace it, tap **Set Row**. Press **Esc** while selecting to keep the previous box.

### 3. Arm and drop

Tap **Arm** on the bottom-right key:

- **`WAIT GAME`** — armed, waiting for Helldivers 2 to be focused.
- **`READY`** — live. Tap a stratagem key to type the code.
- **`PAUSED`** — safe mode. HellDeck always starts paused, discards presses outside the game, and stops immediately when you tap **Pause**.

### 4. Fixing a missed icon (Edit & Teach)

- **Quick swap:** Tap **Edit** anytime to set any slot by hand.
- **Review screen:** If Sync hits a blank slot, tie, or duplicate, it opens **Review**. Tap a slot to pick the right icon, then hit **Apply** (or **Use Found** to keep just the recognized slots for this session without overwriting your saved profile).
- **Teach** helps HellDeck recognize an icon. You don’t need it to save the capture box. Fixed a stubborn icon in Review? Hit **Teach** instead of **Apply** to save a local fingerprint for the slots you picked (no screenshots saved). To clear learned fingerprints, stop HellDeck and delete `~/.config/helldeck/hud-v1.json`.

---

## Troubleshooting

| Symptom | What to try |
| --- | --- |
| **MK.2 missing or busy** | Connect one MK.2 and close competing deck managers. Don't run two HellDeck instances at once. |
| **Stuck on `WAIT GAME`** | Focus Helldivers 2 and check `hyprctl -j activewindow`. Accepted window classes are `steam_app_553850` and `helldivers2.exe`. |
| **Sync misses a slot** | Re-drag tightly with **Set Row**, or fix it with **Edit** / **Teach**. Check `journalctl --user -u helldeck.service` for per-slot match scores. |
| **No tray icon** | Check `systemctl --user status helldeck.service`. The physical deck still works without a StatusNotifier tray host. |
| **Missing library / glibc error** | Build from source on that machine with `cargo build --release --frozen` (prebuilt binaries target x86-64 GNU/Linux). |

**Try it without hardware:**

```sh
./target/release/helldeck layout missions             # print the panel layout
./target/release/helldeck dry-run hellbomb            # preview the key sequence
./target/release/helldeck preview missions.png missions
./target/release/helldeck recognize cropped-row.png   # test Sync on a cropped PNG
./target/release/helldeck catalog                     # list all 109 IDs and codes
```

---

## Advanced

<details>
<summary><strong>Offline verification, packaging & artwork rebuilds</strong></summary>

- **Zero-network build check** (Linux with unprivileged user namespaces):
  ```sh
  check=$(mktemp -d)
  unshare -Urn env CARGO_HOME="$check/cargo" CARGO_TARGET_DIR="$check/target" cargo build --release --frozen
  unshare -Urn env CARGO_HOME="$check/cargo" CARGO_TARGET_DIR="$check/target" cargo test --all-targets --frozen
  ```
- **Verify socket sandbox:** `systemctl --user show helldeck.service -p RestrictAddressFamilies` should list `AF_UNIX` and `AF_NETLINK` only.
- **Build a portable x86-64 bundle:** run `./tools/package-linux` to write a `.tar.gz` and `.sha256` under `dist/`.
- **Rebuild bundled artwork & catalog:** `python3 tools/import_assets.py` (catalog + atlas from `assets/source/` and `assets/catalog-overlay.json`) and `python3 tools/build_arm_keys.py` (Arm/Pause keys). Both require Pillow and `rsvg-convert` (`python-pillow`, `librsvg`).
- **Bundled data:** 109 stratagems ([`assets/catalog.json`](assets/catalog.json), [`assets/atlas.png`](assets/atlas.png)), 111 source SVGs ([`assets/source/icons/`](assets/source/icons/)), brand art ([`assets/brand/`](assets/brand/)), and vendored Cargo crates ([`vendor/registry/`](vendor/registry/)).

</details>

---

## Credits

HellDeck is an independent fan project by **Matthew Rogers** ([@matthewrogers](https://x.com/matthewrogers)). Not affiliated with Arrowhead, Sony, or Elgato. Check the game's rules before using macros.

Community icon artists and stratagem code tables are credited in [`assets/SOURCES.md`](assets/SOURCES.md). For bug reports, include `./target/release/helldeck --version`, your compositor, deck model, and the failing command.

## License

Original HellDeck code is licensed under [Apache 2.0](LICENSE). See [third-party notices](THIRD_PARTY.md) for dependency licenses and artwork attribution.
