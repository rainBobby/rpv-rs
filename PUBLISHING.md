# Publishing rpv-rs v1.0 to GitHub

Everything below is done by **you** (I can't push to your GitHub account). Run the
git commands from the folder that contains this repo.

---

## 0) Before you build the final exe (icon)

The Windows icon is embedded by `build.rs` **only if `icon.ico` exists in the project
root**. Once the icon is approved, drop `icon.ico` next to `Cargo.toml`, then:
```powershell
cargo build --release
```
The output `target\release\rpv-rs.exe` will carry the icon + version metadata.

---

## 1) Create the repository on GitHub (web)

1. Go to https://github.com/new
2. **Repository name:** `rpv-rs`
3. **Description** (paste this):
   > Tiny single-file residential-VPN client (Rust + egui). Local SOCKS5/HTTP proxy that exits through residential IPs. GUI + headless CLI in one ~4 MB exe, no runtime.
4. **Public**, tick **Add a README** = **off** (we already have one), then **Create repository**.
5. (Optional) On the repo page → **Settings → General → Features** → make sure **Releases** is enabled.

---

## 2) Push the code (PowerShell, from the repo folder)

```powershell
cd path\to\rpv-rs-repo

git init
git add .
git commit -m "rpv-rs v1.0: single-file residential-VPN client (GUI + CLI, persistence)"

# rename default branch to main
git branch -M main

# connect to your repo (edit the username if different)
git remote add origin https://github.com/BobbyZeeto/rpv-rs.git

git push -u origin main
```

> If GitHub asks to sign in, use a **Personal Access Token** (Settings → Developer
> settings → Personal access tokens → fine-grained, with Contents:Read/Write) as the
> password, or use the GitHub Desktop / `gh` CLI.

---

## 3) Tag the release

```powershell
git tag -a v1.0.0 -m "rpv-rs v1.0"
git push origin v1.0.0
```

---

## 4) Create the GitHub Release + attach the exe

**Option A — web UI**
1. Repo → **Releases → Draft a new release**.
2. **Choose a tag:** `v1.0.0` (create new).
3. **Release title:** `rpv-rs v1.0`
4. **Description** (paste):

```
## rpv-rs v1.0

First stable release.

### What's included
- Single-file Windows x64 client (~4 MB), no runtime or installer.
- Native GUI: START/STOP, SOCKS/HTTP ports, password, UID + randomize, searchable country picker, live log.
- Headless CLI in the same exe (pass any argument).
- Settings persistence (saved next to the exe).
- Pure-Rust TLS (rustls), no OpenSSL.

### Quick start
Run `rpv-rs.exe` → START → point an app at SOCKS5 `127.0.0.1:10821`.
CLI: `rpv-rs.exe --socks 10821 --country us`

### Verify the exit IP
`curl --socks5-hostname 127.0.0.1:10821 https://api.ipify.org`

### Assets
- `rpv-rs.exe` — Windows x64.

Linux and Android builds are on the roadmap.
```
5. **Attach binaries:** drag `rpv-rs.exe` (from `target\release\`) into the assets box.
6. **Publish release.**

**Option B — `gh` CLI** (if installed):
```powershell
gh release create v1.0.0 target\release\rpv-rs.exe --title "rpv-rs v1.0" --notes-file release-notes.md
```

---

## 5) Done

Your repo is live and the binary is downloadable from
`https://github.com/BobbyZeeto/rpv-rs/releases/latest`.

---

## Notes for later (Linux / Android)

- **Linux:** `cargo build --release --target x86_64-unknown-linux-gnu` (needs a Linux
  toolchain / container). egui works on X11/Wayland; ship an AppImage or a tarball.
- **Android:** egui supports Android via `cargo-ndk` + an Android Studio/NDK setup —
  this is a bigger lift (packaging, permissions, a foreground service for the proxy).
- Keep one tag per release (`v1.0.0`, `v1.1.0`, …) and attach the per-platform binaries
  as release assets.
