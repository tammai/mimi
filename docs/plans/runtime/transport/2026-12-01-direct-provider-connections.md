# Direct provider connections

**Decision:** Mimi has no proxy support. Every provider HTTP request and
WebSocket goes straight to the configured provider host, with that host's TLS
verification. This replaces the earlier global and per-profile proxy settings.

## Contract

- `shared/mimi-runtime/src/clients/transport/provider_network.rs` is the only
  place that opens provider connections. `http_client_builder()` disables
  reqwest's system and `HTTP(S)_PROXY`/`ALL_PROXY` proxies (`.no_proxy()`) and
  turns redirects off, so a provider response cannot forward credential headers
  to another host. `websocket()` and `websocket_with_message_limit()` connect a
  plain `TcpStream` with `TCP_NODELAY`, then perform TLS and the upgrade.
- Every text client uses that builder in its constructor. No client is built
  with reqwest defaults first and reconfigured later.
- reqwest is built without `system-proxy` and `socks`; `hyper-util`'s system
  proxy matcher is no longer a dependency.

## Stored settings

Old `preferences.json` `network_proxy` values and profile
`speechNetworkProxy`/`textNetworkProxy` values are ignored on load: neither type
denies unknown fields. They are not written back, so the next save of
preferences or the profile catalog drops them. IPC no longer accepts or returns
proxy fields; a stale `networkProxy` settings draft field is ignored.

## Verification

Shared tests cover direct HTTP using an origin-form request line, direct
WebSocket with `TCP_NODELAY`, the recognition message limit, unfollowed
redirects, and a fresh-process first HTTP client. Store tests cover loading and
re-saving legacy preferences and profiles that contain proxy fields.
