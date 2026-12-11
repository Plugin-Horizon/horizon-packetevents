//! horizon-packetevents as an arismoko native mod (trait mod on `mod_api`). The packet model
//! (packet types, events, listeners with priorities, typed wrappers) is the unchanged
//! `horizon-packetevents-core` crate (`core/`); this file wires it to the hooks of the SDK:
//! `server_packet` (with `watch_outgoing_packets`) for the send side, `serverbound_packet_body` for the
//! receive side and `player_send_packet` for sending a packet to one player.

pub mod horizon_packetevents_core;
use crate::horizon_packetevents_core::pe::packet_type::{PlayClient, PlayServer};
use crate::horizon_packetevents_core::pe::{
    BasicRegistry, ConnectionState, Outcome, PacketEvents, PacketType, User,
};
use crate::horizon_packetevents_core::pe::{PacketEvent, PacketListener, Priority};
use mod_api::{ClientboundPlayPacket, Flow, ServerPacketEvent, ServerboundPacketBodyEvent};
use mod_api::{
    Hooks, Identifier, PlayerLoggedInEvent, PlayerLoggedOutEvent, ServerAboutToStartEvent,
    ServerHost, ServerTickEvent, ServerTickPhase,
};
use std::collections::{HashMap, VecDeque};
use std::fs::{OpenOptions, create_dir_all};
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Whether the send side is wired: the outgoing packets of the watched ids reach the send listeners.
pub const PACKET_SOURCE_WIRED: bool = true;

/// Whether the receive side is wired (`serverbound_packet_body`).
pub const RECEIVE_SOURCE_WIRED: bool = true;

/// Whether the outgoing watch is on.
static WATCHING: AtomicBool = AtomicBool::new(false);
const TRACE_CAPACITY: usize = 128;
static NEXT_TRACE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct TracePacket {
    at_ms: u128,
    direction: &'static str,
    name: &'static str,
}

#[derive(Default)]
struct TraceSession {
    id: u64,
    player: String,
    protocol: Option<i32>,
    packets: VecDeque<TracePacket>,
}

#[derive(Default)]
struct TraceStore(Mutex<HashMap<u128, TraceSession>>);

impl TraceStore {
    fn begin(&self, user: &User, protocol: Option<i32>) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(
            user.uuid,
            TraceSession {
                id: NEXT_TRACE_ID.fetch_add(1, Ordering::Relaxed),
                player: user.name.clone(),
                protocol,
                packets: VecDeque::with_capacity(TRACE_CAPACITY),
            },
        );
    }

    fn packet(&self, event: &PacketEvent) {
        let mut sessions = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let Some(session) = sessions.get_mut(&event.user().uuid) else {
            return;
        };
        if session.packets.len() == TRACE_CAPACITY {
            session.packets.pop_front();
        }
        session.packets.push_back(TracePacket {
            at_ms: now_ms(),
            direction: if event.is_server_side() {
                "clientbound"
            } else {
                "serverbound"
            },
            name: event.packet_name(),
        });
    }

    fn finish(&self, user: &User) {
        let Some(session) = self
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&user.uuid)
        else {
            return;
        };
        let result = (|| -> std::io::Result<()> {
            create_dir_all("plugins/PacketEvents")?;
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open("plugins/PacketEvents/crash-traces.jsonl")?;
            write!(
                file,
                "{{\"session\":{},\"player\":{},\"protocol\":{},\"reason\":\"disconnect\",\"packets\":[",
                session.id,
                json_string(&session.player),
                session
                    .protocol
                    .map_or("null".to_owned(), |v| v.to_string())
            )?;
            for (i, packet) in session.packets.iter().enumerate() {
                if i > 0 {
                    write!(file, ",")?;
                }
                write!(
                    file,
                    "{{\"at_ms\":{},\"direction\":\"{}\",\"type\":\"{}\"}}",
                    packet.at_ms, packet.direction, packet.name
                )?;
            }
            writeln!(file, "]}}")?;
            file.sync_data()
        })();
        if let Err(error) = result {
            eprintln!("[PacketEvents] Could not write disconnect trace: {error}");
        }
    }
}

fn trace_store() -> &'static Arc<TraceStore> {
    static STORE: OnceLock<Arc<TraceStore>> = OnceLock::new();
    STORE.get_or_init(|| Arc::new(TraceStore::default()))
}

#[derive(Default)]
struct TraceListener;
impl PacketListener for TraceListener {
    fn priority(&self) -> Priority {
        Priority::Monitor
    }
    fn on_packet_send(&self, event: &mut PacketEvent) {
        trace_store().packet(event);
    }
    fn on_packet_receive(&self, event: &mut PacketEvent) {
        trace_store().packet(event);
    }
    fn on_user_disconnect(&self, user: &User) {
        trace_store().finish(user);
    }
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The mod's packet API, for other mods that depend on this crate: `packet_events().add_listener`.
pub fn packet_events() -> &'static PacketEvents {
    static API: OnceLock<PacketEvents> = OnceLock::new();
    API.get_or_init(|| PacketEvents::new(Box::new(BasicRegistry)))
}

#[derive(Default)]
struct Mod {
    /// Player names by uuid, rebuilt every tick: a packet hook has no host to ask.
    names: Mutex<HashMap<u128, String>>,
}

/// What a send-side dispatch tells the engine to do with the packet.
enum SendAction {
    /// Sent as it was.
    Keep,
    /// Not sent.
    Cancel,
    /// Sent with this packet id and body instead.
    Replace(i32, Vec<u8>),
}

impl Mod {
    fn user(&self, uuid: u128) -> User {
        let name = self
            .names
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&uuid)
            .cloned()
            .unwrap_or_default();
        User {
            uuid,
            name,
            state: ConnectionState::Play,
        }
    }

    /// The send-side dispatch of one play packet (id and body, without the frame), as a packet
    /// hook hands it over.
    fn dispatch_server_packet(
        &self,
        uuid: u128,
        id: i32,
        body: &[u8],
        from_mod: bool,
    ) -> SendAction {
        let Some(packet_type) = PacketType::lookup(ConnectionState::Play, true, id) else {
            return SendAction::Keep;
        };
        match packet_events().dispatch_send_from(&self.user(uuid), packet_type, body, from_mod) {
            Outcome::Unchanged => SendAction::Keep,
            Outcome::Cancelled => SendAction::Cancel,
            // A body that no longer decodes leaves the packet as it was; the listener is at fault.
            Outcome::Changed(new_body) => SendAction::Replace(id, new_body),
        }
    }

    /// A packet a player's client sent, as the serverbound hook hands it over (the body is the
    /// bytes after the id). `Changed` carries the rewritten body.
    fn dispatch_client_packet(&self, uuid: u128, packet: PlayClient, body: &[u8]) -> Outcome {
        packet_events().dispatch_receive(&self.user(uuid), PacketType::PlayClient(packet), body)
    }
}

/// Keeps the name map in step with the join and the leave, not only at the next tick.
impl Mod {
    fn remember_name(&self, uuid: u128, name: &str) {
        packet_events().dispatch_user_login(&User {
            uuid,
            name: name.to_owned(),
            state: ConnectionState::Play,
        });
        self.names
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(uuid, name.to_owned());
    }

    fn forget_name(&self, uuid: u128) {
        packet_events().dispatch_user_disconnect(&self.user(uuid));
        self.names
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&uuid);
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn server_about_to_start(&self, _: &mut dyn ServerHost, _: &mut ServerAboutToStartEvent) {
        packet_events().add_listener(Arc::new(TraceListener));
    }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(
            event.phase,
            ServerTickPhase::ServerTickStart {
                world_running: true,
                ..
            }
        ) {
            return;
        }
        // The outgoing watch follows the listeners: every play packet id while one listens, none
        // while no one does (a watched packet holds its player's packets until the end of the tick).
        let want = packet_events().listener_count() > 0;
        if want != WATCHING.swap(want, Ordering::Relaxed) {
            let ids: Vec<i32> = PlayServer::ALL.iter().map(|p| p.id()).collect();
            host.watch_outgoing_packets(&ids, want);
        }
        // Rebuilt, not added to: a player who left is gone and one who joined has a name at once.
        let mut names = HashMap::new();
        for p in host.players().server_players() {
            // UNVERIFIED: `PlayerRef::name(host)` is named in docs/modding (001, "Server services
            // and player handles"); its exact return type is not in the source tree.
            if let Some(name) = p.name(&*host) {
                names.insert(p.uuid(), name);
            }
        }
        *self.names.lock().unwrap_or_else(|e| e.into_inner()) = names;
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        self.remember_name(event.player, event.name);
        let user = self.user(event.player);
        trace_store().begin(
            &user,
            client_version(host, event.player).map(|v| v.protocol_version()),
        );
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        self.forget_name(event.player);
    }

    /// Receive side: every play packet a client sent. The packet type is found by its protocol id
    /// (`packet_protocol_id` of the vanilla name, so a packet packetevents calls differently, like a custom payload
    /// that is `PLUGIN_MESSAGE`, is offered as well). A listener's cancel drops the packet, a changed body is
    /// handled by the server.
    fn serverbound_packet_body(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ServerboundPacketBodyEvent<'_>,
    ) -> Flow {
        if packet_events().listener_count() == 0 {
            return Flow::Continue;
        }
        let Some(packet) = client_packet_for(&*host, event.packet.id.path()) else {
            return Flow::Continue;
        };
        match self.dispatch_client_packet(event.player, packet, &event.body[..]) {
            Outcome::Cancelled => Flow::Cancel,
            Outcome::Changed(body) => {
                *event.body = body;
                Flow::Continue
            }
            Outcome::Unchanged => Flow::Continue,
        }
    }

    /// Send side: the play packets of the ids the mod watches.
    fn server_packet(&self, _host: &mut dyn ServerHost, event: &mut ServerPacketEvent<'_>) -> Flow {
        match self.dispatch_server_packet(
            event.player,
            event.packet_id,
            &event.body[..],
            event.from_mod,
        ) {
            SendAction::Keep => Flow::Continue,
            SendAction::Cancel => Flow::Cancel,
            SendAction::Replace(_, body) => {
                *event.body = body;
                Flow::Continue
            }
        }
    }
}

/// The serverbound packet a vanilla type path (`move_player_pos`) names: the engine says its id in the protocol the
/// server speaks (`packet_protocol_id`), which is looked up in the packet table.
fn client_packet_for(host: &dyn ServerHost, path: &str) -> Option<PlayClient> {
    PlayClient::from_id(host.packet_protocol_id(true, path)?)
}

/// The id of a registry entry in the game's protocol (an item or entity type id a wrapper
/// writes), None for an unknown name (`registry_protocol_id`).
pub fn protocol_id(host: &dyn ServerHost, registry: &str, name: &str) -> Option<i32> {
    host.registry_protocol_id(
        &Identifier::parse(registry).ok()?,
        &Identifier::parse(name).ok()?,
    )
}

/// Sending a typed packet to one player (`send_to_player` in the horizon-rust port). `name` is the
/// vanilla packet type with its namespace (`minecraft:set_player_team`), not the core's PacketEvents name: the core calls
/// some packets differently (`teams`), so the core's id-to-name is not used here. `player_send_packet`
/// checks the body and sends it as it is.
pub fn send_to_player(host: &mut dyn ServerHost, uuid: u128, name: &str, body: &[u8]) -> bool {
    let Ok(name) = Identifier::parse(name) else {
        return false;
    };
    let Some(player) = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.uuid() == uuid)
    else {
        return false;
    };
    host.player_send_packet(player, ClientboundPlayPacket::new(name, body.to_vec()))
        .is_ok()
}

/// Splits a frame (VarInt id, then the body) into the id and the body.
pub fn split_frame(frame: &[u8]) -> Option<(i32, &[u8])> {
    let mut id: u32 = 0;
    for (i, byte) in frame.iter().enumerate().take(5) {
        id |= u32::from(byte & 0x7F) << (7 * i);
        if byte & 0x80 == 0 {
            return Some((id as i32, &frame[i + 1..]));
        }
    }
    None
}

/// The protocol number of a player's client (`ClientVersion`), None for a fake or unknown player.
pub fn client_version(
    host: &dyn ServerHost,
    uuid: u128,
) -> Option<crate::horizon_packetevents_core::pe::ClientVersion> {
    let player = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.uuid() == uuid)?;
    player
        .protocol_version(host)
        .map(crate::horizon_packetevents_core::pe::ClientVersion)
}
