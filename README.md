## Proxy

### Build

```bash
cargo build --package proxy --release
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
