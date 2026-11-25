//! Ported from packetevents (https://github.com/retrooper/packetevents), Copyright (C) 2026
//! retrooper and contributors, GPL-3.0-or-later. See NOTICE. The structure (packet types,
//! events, priorities, wrappers) follows packetevents; the wire layouts are Minecraft 26.3's.
//!
//! Packet events, as packetevents' `PacketEvent` family: a packet in one direction, the player it
//! belongs to, the body, and the flags a listener sets (cancel, re-encode).

use crate::horizon_packetevents_core::pe::codec::{Registry, Result};
use crate::horizon_packetevents_core::pe::packet_type::{ConnectionState, PacketType};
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
