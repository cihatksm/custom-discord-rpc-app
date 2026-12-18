# Custom Discord RPC — Rust Desktop Application

<p align="center">
  <img src="assets/logo.png" alt="Custom Discord RPC logo" width="220">
</p>

Native Rust desktop application for easily managing Discord Rich Presence.
**All Discord RPC settings are fully customizable by the user.**

---

## 🚀 Installation

### Requirements
- **Rust** (stable toolchain — installable via `rustup`)
- **Discord** desktop application (must be running)

> On Windows, Visual Studio C++ Build Tools may be required for building from source.

### Run from source

```bash
# Run in development mode
cargo run

# Build optimized release
cargo build --release --target x86_64-pc-windows-msvc

# Run the release build
cargo run --release --target x86_64-pc-windows-msvc
```

### Portable Windows executable

The application is distributed as a single portable `.exe` with no installer required.
Download the latest `custom-discord-rpc.exe` from the **Releases** page and run it directly.

The compiled binary is also available at:

```
target/x86_64-pc-windows-msvc/release/custom-discord-rpc.exe
```

---

## ⚙️ Customizable Fields

You can change all of the following fields from the Settings tab:

| Field | Description |
|-------|-------------|
| **Client ID** | Application ID from the Discord Developer Portal |
| **Game Name** | Name shown on your Discord profile |
| **Large Image Key** | Image asset key under Developer Portal → Rich Presence → Art Assets |
| **Details** | First text line under the large image |
| **URL** | Link opened when the details line is clicked |
| **State** | Second description line |
| **State URL** | Link opened when the state line is clicked |
| **Start Date** | Start of the "Playing for X" counter |
| **Buttons** | Up to 2 clickable buttons (label + URL) |

---

## 🔌 How It Works

1. Open Discord and make sure **Show current activity** is enabled under **Settings → Game Activity**
2. Launch the application
3. Customize your fields in the **Settings** tab and click **Save Settings**
4. Click **Connect to Discord** on the **Home** tab
5. Rich Presence will appear on your Discord profile!

---

## 🔄 Update Checking

The **Home** tab includes an **Application Updates** card that checks the latest GitHub Release and compares it with the running version.

- Shows whether you are up to date or a newer version is available
- Provides an **Open Releases Page** button when an update is found
- Runs the check in the background without freezing the interface

---

## 🛠 Technical Details

- **Language:** Rust (edition 2021)
- **UI:** eframe / egui with a minimalist dark theme and non-blocking toast notifications
- **Discord RPC:** Direct Discord IPC protocol over local Windows named pipes (`discord-ipc-0` to `discord-ipc-9`), without an external RPC library
- **Storage:** Settings are stored as JSON in `%APPDATA%\custom-discord-rpc\config.json`
- **Update Check:** Queries the GitHub Releases API in the background (`ureq`)
- **Portable Build:** Statically linked C runtime (crt-static) for a single-file executable
- **App Icon:** DRPC gradient wordmark embedded in the executable and shown in the window/UI
- **Clipboard:** Copy/paste shortcuts (Ctrl+C, Ctrl+V, Ctrl+X) are enabled in all text fields
- **Single Instance:** A Windows named mutex prevents multiple copies from running and shows a warning if the app is already open

---

## 🅳 Logo

The DRPC wordmark logo is generated procedurally by `tools/generate_logo.py`
using Pillow. It produces:

- `assets/logo.png` — 1024×1024 master logo
- `assets/icon.png` — 256×256 window icon
- `assets/icon.ico` — multi-resolution Windows executable icon

To regenerate the assets:

```bash
python tools/generate_logo.py
```

---

## 📁 Project Structure

```
.
├── Cargo.toml                 # Dependencies and project settings
├── build.rs                   # Embeds Windows icon and version metadata
├── README.md
├── .cargo/
│   └── config.toml            # Static CRT target configuration
├── assets/
│   ├── logo.png               # Master logo
│   ├── icon.png               # Window icon
│   └── icon.ico               # Windows executable icon
├── tools/
│   └── generate_logo.py       # Procedural logo generator
└── src/
    ├── main.rs                # Entry point (single-instance guard, window setup)
    ├── app.rs                 # egui interface (Home / Settings)
    ├── config.rs              # Settings types, defaults, JSON storage
    ├── rpc.rs                 # Discord IPC service over Windows named pipes
    ├── single_instance.rs     # Windows mutex guard and duplicate-instance warning
    └── update.rs              # GitHub Releases update checker
```
