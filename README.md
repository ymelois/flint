## Proxy

### Build

```bash
cargo build --package flint --release
```

### Usage

```
A proxy server for Minecraft

Usage: proxy [OPTIONS] --server-host <SERVER_HOST>

Options:
      --proxy-port <PROXY_PORT>    [env: PROXY_PORT=] [default: 35565]
      --server-host <SERVER_HOST>  [env: SERVER_HOST=]
      --server-port <SERVER_PORT>  [env: SERVER_PORT=] [default: 25565]
  -h, --help                       Print help
  -V, --version                    Print version
```

## License

The Flint proxy is licensed under the [`Mozilla Public License 2.0`](LICENSE-MPL).

The Flint libraries are licensed under either of [`Apache License 2.0`](LICENSE-APACHE) or [`MIT License`](LICENSE-MIT) at your option.
