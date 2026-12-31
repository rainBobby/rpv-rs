# rpv-rs

A tiny, single-file **residential-VPN client** written in Rust with a native GUI
(egui) **and** a headless CLI in the same executable. It runs a local **SOCKS5**
and/or **HTTP-CONNECT** proxy and exits your traffic through residential IPs.

- **One `.exe`, ~4 MB, no installer, no runtime** (static, pure-Rust TLS via `rustls`).
- **GUI**: START/STOP, ports, password, UID (+ randomize), searchable country picker, live log.
- **CLI**: same engine, no window, logs to the terminal.
- **Settings persistence**: your ports / country / UID / password are saved next to the exe and reloaded on launch.

## Download

Grab `rpv-rs.exe` from the [latest release](../../releases). Windows x64.

## Usage

**GUI** — just run it:
```
rpv-rs.exe
```
Press **START**, then point any app at SOCKS5 `127.0.0.1:10821` (default).
Verify the exit IP:
```
curl --socks5-hostname 127.0.0.1:10821 https://api.ipify.org
```

**CLI** — pass any argument to run headless:
```
rpv-rs.exe --socks 10821 --country us
rpv-rs.exe --socks 10821 --http 8118 --country jp --uid myid123
rpv-rs.exe --help
```

| flag | meaning | default |
|---|---|---|
| `--socks <port>` | SOCKS5 listen port, `0` = disabled | `10821` |
| `--http <port>` | HTTP-CONNECT listen port, `0` = disabled | `0` |
| `--country <code>` | exit country (us, de, jp, …) | `us` |
| `--uid <id>` | subaccount id, ≤ 16 chars | random 16 |
| `--password <pw>` | gateway password | built-in |

## How it works

The app talks to the target gateway as a standard **HTTPS forward proxy**:
`CONNECT <host>:<port>` + `Proxy-Authorization: Basic <user:pass>`. The username
follows the provider's subaccount template (`…-country-<code>-…-sid-<rand>-ttl-1800-pool-…`);
the `sid` is random per connection and the `{uid}` is advisory. The gateway
authenticates on the shared password and selects the exit region from the
`country` field. Traffic is relayed byte-for-byte between the local client and
the TLS tunnel.

## Build from source

Requires a Rust toolchain (stable) and, on Windows, the MSVC build tools + Windows SDK.
```
cargo build --release
# -> target/release/rpv-rs.exe
```
If an `icon.ico` is present in the project root, `build.rs` embeds it (plus version
metadata) into the exe automatically.

## Roadmap

- [ ] Linux build
- [ ] Android build
- [ ] Per-connection bandwidth cap / "appear-to-share" provider controls
- [ ] System-proxy auto-set + tray icon

## Legal / fair-use note

This is an independent, open-source client for interop and personal study. Using
it against a live service may be subject to that service's Terms of Service —
review them before use. You are responsible for how you use this software.

## License

MIT — see [LICENSE](LICENSE).
