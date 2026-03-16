# Flint

## Build

```bash
cargo build --package flint --release
```

## Usage

```
Proxy for your Minecraft server

Usage: flint [OPTIONS]

Options:
  -c, --config <CONFIG_PATH>  The config file path [default: flint.toml]
  -h, --help                  Print help
  -V, --version               Print version
```

## Configuration

Flint is configured via a TOML file (default: `flint.toml`).

```toml
[proxy]
bind = "127.0.0.1:25565"
default_server = "lobby"
accepts_transfers = false   # optional, defaults to false
online_mode = false         # optional, defaults to false (not yet implemented)
encryption_enabled = false  # optional, defaults to false (not yet implemented)
compression_enabled = true  # optional, defaults to true
compression_threshold = 256 # optional, defaults to 256 (bytes)

[[servers]]
name = "lobby"
address = "127.0.0.1:25566"

[[servers]]
name = "survival"
address = "127.0.0.1:25567"
```

| Field                         | Description                                               | Default    |
| ----------------------------- | --------------------------------------------------------- | ---------- |
| `proxy.bind`                  | Address the proxy listens on                              | _required_ |
| `proxy.default_server`        | Server to connect clients to                              | _required_ |
| `proxy.accepts_transfers`     | Whether to accept client transfers                        | `false`    |
| `proxy.online_mode`           | Authenticate players with Mojang                          | `false`    |
| `proxy.encryption_enabled`    | Encrypt client-proxy traffic (always on with online_mode) | `false`    |
| `proxy.compression_enabled`   | Whether packet compression is enabled                     | `true`     |
| `proxy.compression_threshold` | Minimum packet size (bytes) before compression            | `256`      |
| `servers[].name`              | Server name (must be unique)                              | _required_ |
| `servers[].address`           | Backend server address                                    | _required_ |

## License

The Flint proxy is licensed under the [`Mozilla Public License 2.0`](LICENSE-MPL).

The Flint libraries are licensed under either of [`Apache License 2.0`](LICENSE-APACHE) or [`MIT License`](LICENSE-MIT) at your option.
