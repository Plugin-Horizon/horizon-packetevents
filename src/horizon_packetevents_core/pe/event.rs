//! Ported from packetevents (https://github.com/retrooper/packetevents), Copyright (C) 2026
//! retrooper and contributors, GPL-3.0-or-later. See NOTICE. The structure (packet types,
//! events, priorities, wrappers) follows packetevents; the wire layouts are Minecraft 26.3's.
//!
//! Packet events, as packetevents' `PacketEvent` family: a packet in one direction, the player it
//! belongs to, the body, and the flags a listener sets (cancel, re-encode).

use crate::horizon_packetevents_core::pe::codec::{Registry, Result};
use crate::horizon_packetevents_core::pe::packet_type::{
    ConfigurationClient, ConfigurationServer, ConnectionState, HandshakingClient, LoginClient, LoginServer, PacketType,
    PlayClient, PlayServer, StatusClient, StatusServer,
};
use crate::horizon_packetevents_core::pe::wrapper::Wrapper;

/// The order listeners run in, lowest first (packetevents' `PacketListenerPriority`). `Monitor`
/// listeners look at the result and must not change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    Lowest,
    Low,
    Normal,
    High,
    Highest,
    Monitor,
}

impl Priority {
    pub fn id(self) -> u8 {
        self as u8
    }

    pub fn from_id(id: u8) -> Option<Priority> {
        [
            Priority::Lowest,
            Priority::Low,
            Priority::Normal,
            Priority::High,
            Priority::Highest,
            Priority::Monitor,
        ]
        .get(id as usize)
        .copied()
    }
}

/// The player a packet belongs to. Before login completes the uuid is zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    pub uuid: u128,
    pub name: String,
    pub state: ConnectionState,
}

/// A packet being sent to a player (`Server`, clientbound) or received from one (`Client`).
#[derive(Clone, Debug, PartialEq)]
pub struct PacketEvent {
    packet_type: PacketType,
    user: User,
    body: Vec<u8>,
    cancelled: bool,
    reencode: bool,
    from_mod: bool,
}

impl PacketEvent {
    /// A new event for a packet body (the bytes after the id).
    pub fn new(packet_type: PacketType, user: User, body: Vec<u8>) -> PacketEvent {
        PacketEvent {
            packet_type,
            user,
            body,
            cancelled: false,
            reencode: false,
            from_mod: false,
        }
    }

    /// Marks the packet as sent by a mod (or by the game on a mod's behalf): `ServerPacketEvent::from_mod`. A listener
    /// that rewrites a kind of packet skips these to avoid answering its own sends.
    pub fn with_from_mod(mut self, from_mod: bool) -> PacketEvent {
        self.from_mod = from_mod;
        self
    }

    /// Whether a mod's hook was running when the packet was sent.
    pub fn is_from_mod(&self) -> bool {
        self.from_mod
    }

    pub fn packet_type(&self) -> PacketType {
        self.packet_type
    }

    pub fn packet_id(&self) -> i32 {
        self.packet_type.id()
    }

    pub fn packet_name(&self) -> &'static str {
        self.packet_type.name()
    }

    /// True for packets the server sends to the player.
    pub fn is_server_side(&self) -> bool {
        self.packet_type.is_server_side()
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    /// The body as it is now (after the changes of earlier listeners).
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }

    /// A cancelled packet is not sent (sent to the server: not handled).
    pub fn set_cancelled(&mut self, cancelled: bool) {
        self.cancelled = cancelled;
    }

    pub fn needs_reencode(&self) -> bool {
        self.reencode
    }

    /// Changes are only written when this is set (packetevents' `markForReEncode`). Setting a
    /// body or a wrapper marks it too.
    pub fn mark_for_reencode(&mut self, reencode: bool) {
        self.reencode = reencode;
    }

    /// Reads the body as the wrapper `W`; fails when `W` is for another packet.
    pub fn read<W: Wrapper>(&self, reg: &dyn Registry) -> Result<W> {
        if W::TYPE != self.packet_type {
            return Err(crate::horizon_packetevents_core::pe::codec::Error::new(format!(
                "event is {} and not {}",
                self.packet_type.name(),
                W::TYPE.name()
            )));
        }
        W::from_body(&self.body, reg)
    }

    /// Replaces the body with `wrapper`'s and marks the event for re-encoding.
    pub fn write<W: Wrapper>(&mut self, wrapper: &W) -> Result<()> {
        if W::TYPE != self.packet_type {
            return Err(crate::horizon_packetevents_core::pe::codec::Error::new(format!(
                "event is {} and not {}",
                self.packet_type.name(),
                W::TYPE.name()
            )));
        }
        self.body = wrapper.to_body();
        self.reencode = true;
        Ok(())
    }

    /// Replaces the body with raw bytes and marks the event for re-encoding.
    pub fn set_body(&mut self, body: Vec<u8>) {
        self.body = body;
        self.reencode = true;
    }
}

/// A packet the server is about to send to a player (packetevents' `PacketSendEvent`): a typed view
/// of the [`PacketEvent`] a listener is called with, so a listener that handles both directions
/// tells them apart by type. It derefs to the event: cancel, read and write work as on it.
pub struct PacketSendEvent<'a>(&'a mut PacketEvent);

impl<'a> PacketSendEvent<'a> {
    /// A send view of `event`; the packet must be a clientbound one.
    pub fn new(event: &'a mut PacketEvent) -> PacketSendEvent<'a> {
        debug_assert!(event.is_server_side(), "a PacketSendEvent holds a clientbound packet");
        PacketSendEvent(event)
    }

    /// The clientbound play packet type, when the packet is one.
    pub fn play_packet(&self) -> Option<PlayServer> {
        match self.0.packet_type() {
            PacketType::PlayServer(p) => Some(p),
            _ => None,
        }
    }

    /// The clientbound configuration packet type, when the packet is one.
    pub fn configuration_packet(&self) -> Option<ConfigurationServer> {
        match self.0.packet_type() {
            PacketType::ConfigurationServer(p) => Some(p),
            _ => None,
        }
    }

    /// The clientbound login packet type, when the packet is one.
    pub fn login_packet(&self) -> Option<LoginServer> {
        match self.0.packet_type() {
            PacketType::LoginServer(p) => Some(p),
            _ => None,
        }
    }

    /// The clientbound status packet type, when the packet is one.
    pub fn status_packet(&self) -> Option<StatusServer> {
        match self.0.packet_type() {
            PacketType::StatusServer(p) => Some(p),
            _ => None,
        }
    }
}

impl std::ops::Deref for PacketSendEvent<'_> {
    type Target = PacketEvent;
    fn deref(&self) -> &PacketEvent {
        self.0
    }
}

impl std::ops::DerefMut for PacketSendEvent<'_> {
    fn deref_mut(&mut self) -> &mut PacketEvent {
        self.0
    }
}

/// A packet a player sent to the server (packetevents' `PacketReceiveEvent`), as a typed view of
/// the [`PacketEvent`]; see [`PacketSendEvent`].
pub struct PacketReceiveEvent<'a>(&'a mut PacketEvent);

impl<'a> PacketReceiveEvent<'a> {
    /// A receive view of `event`; the packet must be a serverbound one.
    pub fn new(event: &'a mut PacketEvent) -> PacketReceiveEvent<'a> {
        debug_assert!(!event.is_server_side(), "a PacketReceiveEvent holds a serverbound packet");
        PacketReceiveEvent(event)
    }

    /// The serverbound play packet type, when the packet is one.
    pub fn play_packet(&self) -> Option<PlayClient> {
        match self.0.packet_type() {
            PacketType::PlayClient(p) => Some(p),
            _ => None,
        }
    }

    /// The serverbound configuration packet type, when the packet is one.
    pub fn configuration_packet(&self) -> Option<ConfigurationClient> {
        match self.0.packet_type() {
            PacketType::ConfigurationClient(p) => Some(p),
            _ => None,
        }
    }

    /// The serverbound login packet type, when the packet is one.
    pub fn login_packet(&self) -> Option<LoginClient> {
        match self.0.packet_type() {
            PacketType::LoginClient(p) => Some(p),
            _ => None,
        }
    }

    /// The serverbound status packet type, when the packet is one.
    pub fn status_packet(&self) -> Option<StatusClient> {
        match self.0.packet_type() {
            PacketType::StatusClient(p) => Some(p),
            _ => None,
        }
    }

    /// The serverbound handshake packet type, when the packet is one.
    pub fn handshaking_packet(&self) -> Option<HandshakingClient> {
        match self.0.packet_type() {
            PacketType::HandshakingClient(p) => Some(p),
            _ => None,
        }
    }
}

impl std::ops::Deref for PacketReceiveEvent<'_> {
    type Target = PacketEvent;
    fn deref(&self) -> &PacketEvent {
        self.0
    }
}

impl std::ops::DerefMut for PacketReceiveEvent<'_> {
    fn deref_mut(&mut self) -> &mut PacketEvent {
        self.0
    }
}

/// A listener on packets. Both methods have an empty default, so a listener implements the side
/// it needs. A listener is called for every packet, cancelled or not, and checks
/// `is_cancelled` itself, as packetevents' listeners do.
pub trait PacketListener: Send + Sync {
    /// Where in the order the listener runs.
    fn priority(&self) -> Priority {
        Priority::Normal
    }

    /// A packet the server is about to send.
    fn on_packet_send(&self, _event: &mut PacketEvent) {}

    /// A packet the client sent to the server.
    fn on_packet_receive(&self, _event: &mut PacketEvent) {}

    /// As `on_packet_send`, with the typed send event (packetevents' `onPacketSend(PacketSendEvent)`).
    /// Runs right after `on_packet_send` for the same listener.
    fn on_send(&self, _event: &mut PacketSendEvent<'_>) {}

    /// As `on_packet_receive`, with the typed receive event (`onPacketReceive(PacketReceiveEvent)`).
    /// Runs right after `on_packet_receive` for the same listener.
    fn on_receive(&self, _event: &mut PacketReceiveEvent<'_>) {}

    /// A user connected (packetevents' `UserConnectEvent`; here at login, the host's first sight).
    fn on_user_connect(&self, _user: &User) {}

    /// A user finished logging in (`UserLoginEvent`).
    fn on_user_login(&self, _user: &User) {}

    /// A user left (`UserDisconnectEvent`).
    fn on_user_disconnect(&self, _user: &User) {}
}

/// packetevents' `ClientVersion`, by the protocol number the client's handshake sent. The names of
/// releases are not tabled: compare numbers (`is_newer_than_or_equal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClientVersion(pub i32);

impl ClientVersion {
    pub fn protocol_version(self) -> i32 {
        self.0
    }
    pub fn is_newer_than(self, other: ClientVersion) -> bool {
        self.0 > other.0
    }
    pub fn is_newer_than_or_equal_to(self, other: ClientVersion) -> bool {
        self.0 >= other.0
    }
    pub fn is_older_than(self, other: ClientVersion) -> bool {
        self.0 < other.0
    }
    pub fn is_older_than_or_equal_to(self, other: ClientVersion) -> bool {
        self.0 <= other.0
    }
}

/// packetevents' `ServerVersion`: the protocol number the server speaks (the newest a client may have).
pub type ServerVersion = ClientVersion;
