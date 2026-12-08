# network-daemon

A network manager daemon, written in Rust, that replaces NetworkManager. It drives [iwd](https://iwd.wiki.kernel.org/) for Wi-Fi and configures everything else itself over netlink. Clients such as [network-tui](https://github.com/adelmonte/network-tui) talk to it over a Unix socket.

- Wi-Fi: scan, connect, forget, hidden networks, hotspot
- Ethernet (built-in DHCP client), Wi-Fi, WireGuard, OpenVPN, VLAN, bridge and bond connections; import `.ovpn` and wg-quick files
- Static IP, DNS, routes, MAC privacy and enterprise Wi-Fi per connection
- Hostname, airplane mode, radios and connectivity check
- NetworkManager-compatible dispatcher scripts

## Install

### Arch Linux

A PKGBUILD is in [`packaging/`](packaging/PKGBUILD). It builds from a tarball of the release tag:

```sh
git clone https://github.com/adelmonte/network-daemon
cd network-daemon
git archive --prefix=network-daemon-0.4.0/ -o packaging/network-daemon-0.4.0.tar.gz v0.4.0
cd packaging
makepkg -si
```

### From source

Needs Rust 1.85+.

```sh
cargo build --release
sudo install -Dm755 target/release/network-daemon /usr/bin/network-daemon
```

## Running it

The daemon runs as root and needs iwd. Service files for systemd (`network-daemon.service`) and init-sv (`network-daemon.toml`) are in [`packaging/`](packaging/). Stop NetworkManager (or any other network manager) first: only one program should be configuring interfaces.

```
network-daemon [--ready-fd FD] [-v]
```

| Option | |
|---|---|
| `--ready-fd FD` | Write a newline to this file descriptor once the socket is up |
| `-v`, `--verbose` | Debug logging |

It logs to stderr.

iwd must do its own Wi-Fi addressing; the package installs `/etc/iwd/main.conf` with:

```ini
[General]
EnableNetworkConfiguration=true

[Network]
NameResolvingService=none
```

DNS is left to whatever runs your resolver (`/etc/resolv.conf` isn't touched).

- Profiles live in `/var/lib/network-daemon/profiles/` (JSON, root-only). Wi-Fi profiles are mirrored to iwd's files in `/var/lib/iwd/`, so iwd can auto-connect on its own; iwd networks without a profile are imported at startup.
- The socket is `/run/network-daemon.sock`. Anyone may watch and scan; changing things needs root or membership in the `wheel` or `network` group.
- Hotspots use iwd's access point mode, with NAT through nftables. OpenVPN connections need `openvpn`.
- WEP networks aren't supported (iwd dropped WEP).

### Dispatcher scripts

Executables in `/etc/network-daemon/dispatcher.d/` run when connections change, like NetworkManager's dispatcher, so existing scripts keep working: arguments `<interface> <action>` (`up`, `down`, `dhcp4-change`, `vpn-up`, `vpn-down`) and `CONNECTION_ID`, `CONNECTION_UUID`, `DEVICE_IFACE` and `NM_DISPATCHER_ACTION` in the environment. Scripts must be owned by root and not writable by others; they run one at a time in name order, with a 30 second limit each. `up` is also sent for connections that are already up when the daemon starts.

## Protocol

One JSON object per line each way: clients send `Cmd`s and receive `Ev`s (see [`src/proto/mod.rs`](src/proto/mod.rs)). A client gets a full `Snapshot` on connect and again after every change. The `proto` module is shared verbatim with network-tui.

## License

GPL-3.0-or-later
