# Mimi shared live runtime

The desktop app imports these Rust provider implementations. This crate owns
live provider clients/protocols, immutable configurations and language
capabilities, recognition with independent text translation, speculative drafts
and prioritized finals, bounded PCM/events, the session controller, MT budget
continuity, reconnect schedule and health/pending timing. `mimi-core` owns pure
subtitle reduction and the realtime display projection.

Desktop `clients`/portable `core` modules re-export this crate; Apple native
bindings are behind `apple-native`. Development debugger hooks use the same
state through the matching feature.

The crate's tests use synthetic fixtures and local mock sockets. Provider
account/capture/device acceptance requires separate explicit runtime evidence.
