# Flint

## Build

```bash
cargo build --package flint --release
```

## Usage

```
Proxy for your minecraft server

Usage: flint [OPTIONS]

Options:
      --proxy-ip <PROXY_IP>        The proxy IP [env: PROXY_IP=] [default: 127.0.0.1]
      --proxy-port <PROXY_PORT>    The proxy port [env: PROXY_PORT=] [default: 35565]
      --server-ip <SERVER_IP>      The proxied server IP [env: SERVER_IP=] [default: 127.0.0.1]
      --server-port <SERVER_PORT>  The proxied server port [env: SERVER_PORT=] [default: 25565]
  -h, --help                       Print help
  -V, --version                    Print version
```

## License

The Flint proxy is licensed under the [`Mozilla Public License 2.0`](LICENSE-MPL).

The Flint libraries are licensed under either of [`Apache License 2.0`](LICENSE-APACHE) or [`MIT License`](LICENSE-MIT) at your option.
