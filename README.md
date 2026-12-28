# horizon-packetevents

## Port status

Compared with packetevents 2.x: the packet source, receive, send-to-player, user events and settings are wired on the combined SDK (no feature flags); a typed wrapper exists for every packet of 26.4.1 (generated from the engine's packet definitions with `tools/gen_wrappers.py`, plus hand-written ones in `manual.rs`); legacy pre-1.19.3 wrappers are not provided. Send and receive events are typed (`PacketSendEvent`, `PacketReceiveEvent`).

> **Unofficial Rust port of packetevents for the Horizon server (https://github.com/arismoko/horizon). Not affiliated with or endorsed by the packetevents authors.**

A packet API for [Horizon](https://github.com/arismoko/horizon) native mods, after
[packetevents](https://github.com/retrooper/packetevents): packet types, listeners with priorities,
cancellation, typed wrappers and sending a packet to a player, for Minecraft 26.4.1. Other native mods
depend on it instead of hooking raw bytes.

## Disconnect traces

The mod keeps the last 128 play packet types per logged-in client and appends the trace to
`plugins/PacketEvents/crash-traces.jsonl` when that client disconnects. Each record contains a
temporary session number, the client's protocol number, packet direction, packet type, and Unix
milliseconds, plus the Minecraft login name to identify the affected player. Packet bodies, UUIDs,
addresses, and chat are never written. This
captures client crashes that reach the server as a disconnect; a server process crash cannot run
the disconnect hook and therefore does not produce a final trace.

Derived from packetevents (GPL-3.0-or-later). The licence of this mod is therefore GPL-3.0-or-later (see LICENSE);
the copyright holders are in NOTICE.

Upstream: packetevents (https://github.com/retrooper/packetevents), commit `3e4e42ea9b8f2a6145a35c7fb80b618343266807`,
GPL-3.0. Horizon pin: `1453e0e614af4b2d04dd0d228a94162b5d459910`.

> **Built for and working only with [arismoko/horizon](https://github.com/arismoko/horizon)** (the Horizon fork that carries the mod API). [horizon-rust/horizon](https://github.com/horizon-rust/horizon) is experimental for mods and not supported: the earlier version for its native hooks / horizon-mixins is frozen on the `horizon-plain` branch (work stopped on 2026-11-12).

## Which Horizon

This is a native trait mod: `horizon-mod.toml`, a `Cargo.toml` that depends on `horizon-mod-api`, `src/lib.rs` with the hooks, and the plugin logic in the `core/` crate (plain Rust, no engine needed for its tests).

- Pin: `[native] horizon = "54090ee36c4e2c7b43b66db864220c577b94b7e0"` in `horizon-mod.toml` (game `26.3`). That is a development build of arismoko/horizon `main` plus mod API additions that are not all merged upstream yet, so a stock `main` may lack some host methods this mod calls until they land.
- It compiled and loaded on that build and was smoke-tested there; it has not seen a long run with real players. Treat it as experimental.
- Feature descriptions below were written for the earlier horizon-rust version; where they name engine calls (`native_*`) or old file paths, read them as descriptions only. The Known gaps list is current.

## What it gives a mod

```rust
use mod_packetevents::pe::{PacketEvent, PacketListener, Priority, Tag};
use mod_packetevents::pe::wrapper::clientbound::SetTitleText;

struct Titles;

impl PacketListener for Titles {
    fn priority(&self) -> Priority { Priority::High }

    fn on_packet_send(&self, event: &mut PacketEvent) {
        if event.is_cancelled() { return; }
        let registry = mod_packetevents::packet_events().registry();
        if let Ok(mut title) = event.read::<SetTitleText>(registry) {
            title.text = Tag::plain("Welcome");
            // the event now carries the changed packet, re-encoded when it is sent
            event.write(&title).ok();
        }
    }
}

// at start-up:
mod_packetevents::packet_events().add_listener(std::sync::Arc::new(Titles));
```

- **Packet types** (`pe::packet_type`): `PlayServer` (clientbound), `PlayClient` (serverbound),
  `ConfigurationServer`, `ConfigurationClient`, `LoginServer`, `LoginClient`, named as packetevents names
  them (`CHAT_MESSAGE`, `PLAYER_BLOCK_PLACEMENT` ...), with the 26.3 ids. The configuration and login enums
  use vanilla's names for some packets; packetevents' names for them (`LOGIN_SUCCESS`,
  `CONFIGURATION_END_ACK` ...) are associated constants of the same packet. Packets that 26.3 removed
  (`SPAWN_LIVING_ENTITY`, `TITLE`, `WINDOW_CONFIRMATION` ...) do not exist. The handshake and status packets are
  `HandshakingClient` / `HandshakingServer` / `StatusClient` / `StatusServer`. `PacketType::lookup` finds one by
  state, side and id.
- **Listeners** (`pe::event`): implement `PacketListener` with `priority()` (`Lowest` ... `Monitor`) and
  `on_packet_send` / `on_packet_receive`. Listeners run lowest priority first, and `Monitor` last.
- **Events** (`pe::event::PacketEvent`): `is_cancelled` / `set_cancelled`, `mark_for_reencode`, the user,
  the packet type, `read::<Wrapper>()` and `write(&wrapper)`. A changed event is re-encoded only when it is
  marked, as packetevents does.
- **Wrappers** (`pe::wrapper`): 43 typed wrappers, named as packetevents' without the
  `WrapperPlayServer` / `WrapperPlayClient` prefix (`SetTitleText` for `WrapperPlayServerSetTitleText`).
  Each round-trips its bytes exactly; every other packet is raw bytes.
- **Registry** (`pe::Registry`): item slots, particles and entity data values need the game's registries to
  be measured. The glue asks Horizon's own codecs for them; the core alone knows the simple cases.

## Build

Build it as a native trait mod with arismoko's launcher (see the "native mods" how-to in the arismoko/horizon docs):

```sh
horizon-launcher native-build <path to this folder> --server-output <dir> --version <tag> --trust-native-code
```

`--trust-native-code` is your consent to compile and run this code inside the server. The logic crate tests run without the engine: `(cd core && cargo test)`.

## Known gaps

Wired on the combined SDK (no cargo features): `server_packet` with `watch_outgoing_packets` (every play
packet id is watched while a listener exists), `serverbound_packet_body` with body rewrite and cancel,
`player_send_packet` (`send_to_player`), `registry_protocol_id` (`protocol_id`), `PacketEventsSettings` and the
user connect/login/disconnect callbacks on `PacketListener`. Still missing:

- a serverbound packet is found by its protocol id (`packet_protocol_id` of its vanilla name), so packetevents' own names (`PLUGIN_MESSAGE` for `custom_payload`) need no table; a packet the engine has no id for is not offered;
- a packet a mod sent is marked (`PacketEvent::is_from_mod`, the engine's `from_mod`), so a listener can skip its own sends;

- wrappers beyond those the rec plugins use are not built (no plugin on the rec servers calls them); `ClientVersion` is by protocol number only.

Player names: the mod keeps a uuid-to-name map, updated at each login and logout and rebuilt each tick, so `User::name`
is set at the login and kept right after it.

## Licence and credits

GPL-3.0-or-later. See LICENSE and NOTICE. Modifications for Horizon are by LionSpacer.

(rec100 2026-11-24: item list in audit/rec100/packetevents.md; wrappers added for destroy entities, equipment, head look, relative moves, rotation, velocity. Not compiled yet, build queued.)
