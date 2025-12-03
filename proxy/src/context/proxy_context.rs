use key_exchange::KeyExchange;

#[derive(Debug)]
pub struct ProxyContext {
    pub proxy_host: &'static str,
    pub proxy_port: u16,
    pub server_host: String,
    pub server_port: u16,
    pub rsa: KeyExchange,
    pub verify_token: [u8; 4],
}
