//! Ported from packetevents (https://github.com/retrooper/packetevents), Copyright (C) 2026
//! retrooper and contributors, GPL-3.0-or-later. See NOTICE. The structure (packet types,
//! events, priorities, wrappers) follows packetevents; the wire layouts are Minecraft 26.3's.
//!
//! Packet type names and ids of Minecraft 26.3. Generated once from packetevents' 26.3 packet
//! type lists (play, configuration clientbound) and Horizon's id tables (configuration
//! serverbound, login). The ids are the enum positions, which packetevents'
//! 26.3 lists keep in the protocol's order; the play lists were checked against Horizon's ids
//! (same count, same id for every packet the wrappers use).
//!
//! `Server` is the server's side (clientbound), `Client` the client's (serverbound), as in
//! packetevents' `PacketType`.
#![allow(non_camel_case_types)]
/// Clientbound play packets (server to client).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayServer {
    BUNDLE = 0,
    SPAWN_ENTITY = 1,
    ADD_ENTITY_MOTION = 2,
    ENTITY_ANIMATION = 3,
    STATISTICS = 4,
    ACKNOWLEDGE_BLOCK_CHANGES = 5,
    BLOCK_BREAK_ANIMATION = 6,
    BLOCK_ENTITY_DATA = 7,
    BLOCK_ACTION = 8,
    BLOCK_CHANGE = 9,
    BOSS_BAR = 10,
    SERVER_DIFFICULTY = 11,
    CHUNK_BATCH_END = 12,
    CHUNK_BATCH_BEGIN = 13,
    CHUNK_BIOMES = 14,
    CLEAR_TITLES = 15,
    TAB_COMPLETE = 16,
    DECLARE_COMMANDS = 17,
    CLOSE_WINDOW = 18,
    WINDOW_ITEMS = 19,
    WINDOW_PROPERTY = 20,
    SET_SLOT = 21,
    COOKIE_REQUEST = 22,
    SET_COOLDOWN = 23,
    CUSTOM_CHAT_COMPLETIONS = 24,
    PLUGIN_MESSAGE = 25,
    DAMAGE_EVENT = 26,
    DEBUG_BLOCK_VALUE = 27,
    DEBUG_CHUNK_VALUE = 28,
    DEBUG_ENTITY_VALUE = 29,
    DEBUG_EVENT = 30,
    DEBUG_SAMPLE = 31,
    DELETE_CHAT = 32,
    DISCONNECT = 33,
    DISGUISED_CHAT = 34,
    ENTITY_STATUS = 35,
    ENTITY_POSITION_SYNC = 36,
    EXPLOSION = 37,
    ADD_TRANSIENT_BLOCK = 38,
    UNLOAD_CHUNK = 39,
    CHANGE_GAME_STATE = 40,
    GAME_RULE_VALUES = 41,
    GAME_TEST_HIGHLIGHT_POS = 42,
    OPEN_HORSE_WINDOW = 43,
    HURT_ANIMATION = 44,
    INITIALIZE_WORLD_BORDER = 45,
    KEEP_ALIVE = 46,
    CHUNK_DATA = 47,
    EFFECT = 48,
    PARTICLE = 49,
    UPDATE_LIGHT = 50,
    JOIN_GAME = 51,
    LOW_DISK_SPACE_WARNING = 52,
    MAP_DATA = 53,
    MERCHANT_OFFERS = 54,
    ENTITY_RELATIVE_MOVE = 55,
    ENTITY_RELATIVE_MOVE_AND_ROTATION = 56,
    MOVE_MINECART = 57,
    ENTITY_ROTATION = 58,
    VEHICLE_MOVE = 59,
    OPEN_BOOK = 60,
    OPEN_WINDOW = 61,
    OPEN_SIGN_EDITOR = 62,
    PING = 63,
    DEBUG_PONG = 64,
    CRAFT_RECIPE_RESPONSE = 65,
    PLAYER_ABILITIES = 66,
    CHAT_MESSAGE = 67,
    END_COMBAT_EVENT = 68,
    ENTER_COMBAT_EVENT = 69,
    DEATH_COMBAT_EVENT = 70,
    PLAYER_INFO_REMOVE = 71,
    PLAYER_INFO_UPDATE = 72,
    FACE_PLAYER = 73,
    PLAYER_POSITION_AND_LOOK = 74,
    PLAYER_ROTATION = 75,
    RECIPE_BOOK_ADD = 76,
    RECIPE_BOOK_REMOVE = 77,
    RECIPE_BOOK_SETTINGS = 78,
    DESTROY_ENTITIES = 79,
    REMOVE_ENTITY_EFFECT = 80,
    RESET_SCORE = 81,
    RESOURCE_PACK_REMOVE = 82,
    RESOURCE_PACK_SEND = 83,
    POST_EFFECTS = 84,
    RESPAWN = 85,
    ENTITY_HEAD_LOOK = 86,
    MULTI_BLOCK_CHANGE = 87,
    SELECT_ADVANCEMENTS_TAB = 88,
    SERVER_DATA = 89,
    ACTION_BAR = 90,
    WORLD_BORDER_CENTER = 91,
    WORLD_BORDER_LERP_SIZE = 92,
    WORLD_BORDER_SIZE = 93,
    WORLD_BORDER_WARNING_DELAY = 94,
    WORLD_BORDER_WARNING_REACH = 95,
    CAMERA = 96,
    UPDATE_VIEW_POSITION = 97,
    UPDATE_VIEW_DISTANCE = 98,
    SET_CURSOR_ITEM = 99,
    SPAWN_POSITION = 100,
    DISPLAY_SCOREBOARD = 101,
    ENTITY_METADATA = 102,
    ATTACH_ENTITY = 103,
    ENTITY_VELOCITY = 104,
    ENTITY_EQUIPMENT = 105,
    SET_EXPERIENCE = 106,
    UPDATE_HEALTH = 107,
    HELD_ITEM_CHANGE = 108,
    SCOREBOARD_OBJECTIVE = 109,
    SET_PASSENGERS = 110,
    SET_PLAYER_INVENTORY = 111,
    TEAMS = 112,
    UPDATE_SCORE = 113,
    UPDATE_SIMULATION_DISTANCE = 114,
    SET_TITLE_SUBTITLE = 115,
    TIME_UPDATE = 116,
    SET_TITLE_TEXT = 117,
    SET_TITLE_TIMES = 118,
    ENTITY_SOUND_EFFECT = 119,
    SOUND_EFFECT = 120,
    CONFIGURATION_START = 121,
    STOP_SOUND = 122,
    STORE_COOKIE = 123,
    SWING_ANIMATION = 124,
    SYSTEM_CHAT_MESSAGE = 125,
    PLAYER_LIST_HEADER_AND_FOOTER = 126,
    NBT_QUERY_RESPONSE = 127,
    COLLECT_ITEM = 128,
    ENTITY_TELEPORT = 129,
    TEST_INSTANCE_BLOCK_STATUS = 130,
    TICKING_STATE = 131,
    TICKING_STEP = 132,
    TRANSFER = 133,
    UPDATE_ADVANCEMENTS = 134,
    UPDATE_ATTRIBUTES = 135,
    ENTITY_EFFECT = 136,
    DECLARE_RECIPES = 137,
    TAGS = 138,
    PROJECTILE_POWER = 139,
    CUSTOM_REPORT_DETAILS = 140,
    SERVER_LINKS = 141,
    WAYPOINT = 142,
    CLEAR_DIALOG = 143,
    SHOW_DIALOG = 144,
}

impl PlayServer {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [PlayServer] = &[
        PlayServer::BUNDLE,
        PlayServer::SPAWN_ENTITY,
        PlayServer::ADD_ENTITY_MOTION,
        PlayServer::ENTITY_ANIMATION,
        PlayServer::STATISTICS,
        PlayServer::ACKNOWLEDGE_BLOCK_CHANGES,
        PlayServer::BLOCK_BREAK_ANIMATION,
        PlayServer::BLOCK_ENTITY_DATA,
        PlayServer::BLOCK_ACTION,
        PlayServer::BLOCK_CHANGE,
        PlayServer::BOSS_BAR,
        PlayServer::SERVER_DIFFICULTY,
        PlayServer::CHUNK_BATCH_END,
        PlayServer::CHUNK_BATCH_BEGIN,
        PlayServer::CHUNK_BIOMES,
        PlayServer::CLEAR_TITLES,
        PlayServer::TAB_COMPLETE,
        PlayServer::DECLARE_COMMANDS,
        PlayServer::CLOSE_WINDOW,
        PlayServer::WINDOW_ITEMS,
        PlayServer::WINDOW_PROPERTY,
        PlayServer::SET_SLOT,
        PlayServer::COOKIE_REQUEST,
        PlayServer::SET_COOLDOWN,
        PlayServer::CUSTOM_CHAT_COMPLETIONS,
        PlayServer::PLUGIN_MESSAGE,
        PlayServer::DAMAGE_EVENT,
        PlayServer::DEBUG_BLOCK_VALUE,
        PlayServer::DEBUG_CHUNK_VALUE,
        PlayServer::DEBUG_ENTITY_VALUE,
        PlayServer::DEBUG_EVENT,
        PlayServer::DEBUG_SAMPLE,
        PlayServer::DELETE_CHAT,
        PlayServer::DISCONNECT,
        PlayServer::DISGUISED_CHAT,
        PlayServer::ENTITY_STATUS,
        PlayServer::ENTITY_POSITION_SYNC,
        PlayServer::EXPLOSION,
        PlayServer::ADD_TRANSIENT_BLOCK,
        PlayServer::UNLOAD_CHUNK,
        PlayServer::CHANGE_GAME_STATE,
        PlayServer::GAME_RULE_VALUES,
        PlayServer::GAME_TEST_HIGHLIGHT_POS,
        PlayServer::OPEN_HORSE_WINDOW,
        PlayServer::HURT_ANIMATION,
        PlayServer::INITIALIZE_WORLD_BORDER,
        PlayServer::KEEP_ALIVE,
        PlayServer::CHUNK_DATA,
        PlayServer::EFFECT,
        PlayServer::PARTICLE,
        PlayServer::UPDATE_LIGHT,
        PlayServer::JOIN_GAME,
        PlayServer::LOW_DISK_SPACE_WARNING,
        PlayServer::MAP_DATA,
        PlayServer::MERCHANT_OFFERS,
        PlayServer::ENTITY_RELATIVE_MOVE,
        PlayServer::ENTITY_RELATIVE_MOVE_AND_ROTATION,
        PlayServer::MOVE_MINECART,
        PlayServer::ENTITY_ROTATION,
        PlayServer::VEHICLE_MOVE,
        PlayServer::OPEN_BOOK,
        PlayServer::OPEN_WINDOW,
        PlayServer::OPEN_SIGN_EDITOR,
        PlayServer::PING,
        PlayServer::DEBUG_PONG,
        PlayServer::CRAFT_RECIPE_RESPONSE,
        PlayServer::PLAYER_ABILITIES,
        PlayServer::CHAT_MESSAGE,
        PlayServer::END_COMBAT_EVENT,
        PlayServer::ENTER_COMBAT_EVENT,
        PlayServer::DEATH_COMBAT_EVENT,
        PlayServer::PLAYER_INFO_REMOVE,
        PlayServer::PLAYER_INFO_UPDATE,
        PlayServer::FACE_PLAYER,
        PlayServer::PLAYER_POSITION_AND_LOOK,
        PlayServer::PLAYER_ROTATION,
        PlayServer::RECIPE_BOOK_ADD,
        PlayServer::RECIPE_BOOK_REMOVE,
        PlayServer::RECIPE_BOOK_SETTINGS,
        PlayServer::DESTROY_ENTITIES,
        PlayServer::REMOVE_ENTITY_EFFECT,
        PlayServer::RESET_SCORE,
        PlayServer::RESOURCE_PACK_REMOVE,
        PlayServer::RESOURCE_PACK_SEND,
        PlayServer::POST_EFFECTS,
        PlayServer::RESPAWN,
        PlayServer::ENTITY_HEAD_LOOK,
        PlayServer::MULTI_BLOCK_CHANGE,
        PlayServer::SELECT_ADVANCEMENTS_TAB,
        PlayServer::SERVER_DATA,
        PlayServer::ACTION_BAR,
        PlayServer::WORLD_BORDER_CENTER,
        PlayServer::WORLD_BORDER_LERP_SIZE,
        PlayServer::WORLD_BORDER_SIZE,
        PlayServer::WORLD_BORDER_WARNING_DELAY,
        PlayServer::WORLD_BORDER_WARNING_REACH,
        PlayServer::CAMERA,
        PlayServer::UPDATE_VIEW_POSITION,
        PlayServer::UPDATE_VIEW_DISTANCE,
        PlayServer::SET_CURSOR_ITEM,
        PlayServer::SPAWN_POSITION,
        PlayServer::DISPLAY_SCOREBOARD,
        PlayServer::ENTITY_METADATA,
        PlayServer::ATTACH_ENTITY,
        PlayServer::ENTITY_VELOCITY,
        PlayServer::ENTITY_EQUIPMENT,
        PlayServer::SET_EXPERIENCE,
        PlayServer::UPDATE_HEALTH,
        PlayServer::HELD_ITEM_CHANGE,
        PlayServer::SCOREBOARD_OBJECTIVE,
        PlayServer::SET_PASSENGERS,
        PlayServer::SET_PLAYER_INVENTORY,
        PlayServer::TEAMS,
        PlayServer::UPDATE_SCORE,
        PlayServer::UPDATE_SIMULATION_DISTANCE,
        PlayServer::SET_TITLE_SUBTITLE,
        PlayServer::TIME_UPDATE,
        PlayServer::SET_TITLE_TEXT,
        PlayServer::SET_TITLE_TIMES,
        PlayServer::ENTITY_SOUND_EFFECT,
        PlayServer::SOUND_EFFECT,
        PlayServer::CONFIGURATION_START,
        PlayServer::STOP_SOUND,
        PlayServer::STORE_COOKIE,
        PlayServer::SWING_ANIMATION,
        PlayServer::SYSTEM_CHAT_MESSAGE,
        PlayServer::PLAYER_LIST_HEADER_AND_FOOTER,
        PlayServer::NBT_QUERY_RESPONSE,
        PlayServer::COLLECT_ITEM,
        PlayServer::ENTITY_TELEPORT,
        PlayServer::TEST_INSTANCE_BLOCK_STATUS,
        PlayServer::TICKING_STATE,
        PlayServer::TICKING_STEP,
        PlayServer::TRANSFER,
        PlayServer::UPDATE_ADVANCEMENTS,
        PlayServer::UPDATE_ATTRIBUTES,
        PlayServer::ENTITY_EFFECT,
        PlayServer::DECLARE_RECIPES,
        PlayServer::TAGS,
        PlayServer::PROJECTILE_POWER,
        PlayServer::CUSTOM_REPORT_DETAILS,
        PlayServer::SERVER_LINKS,
        PlayServer::WAYPOINT,
        PlayServer::CLEAR_DIALOG,
        PlayServer::SHOW_DIALOG,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<PlayServer> {
        match id {
            0 => Some(PlayServer::BUNDLE),
            1 => Some(PlayServer::SPAWN_ENTITY),
            2 => Some(PlayServer::ADD_ENTITY_MOTION),
            3 => Some(PlayServer::ENTITY_ANIMATION),
            4 => Some(PlayServer::STATISTICS),
            5 => Some(PlayServer::ACKNOWLEDGE_BLOCK_CHANGES),
            6 => Some(PlayServer::BLOCK_BREAK_ANIMATION),
            7 => Some(PlayServer::BLOCK_ENTITY_DATA),
            8 => Some(PlayServer::BLOCK_ACTION),
            9 => Some(PlayServer::BLOCK_CHANGE),
            10 => Some(PlayServer::BOSS_BAR),
            11 => Some(PlayServer::SERVER_DIFFICULTY),
            12 => Some(PlayServer::CHUNK_BATCH_END),
            13 => Some(PlayServer::CHUNK_BATCH_BEGIN),
            14 => Some(PlayServer::CHUNK_BIOMES),
            15 => Some(PlayServer::CLEAR_TITLES),
            16 => Some(PlayServer::TAB_COMPLETE),
            17 => Some(PlayServer::DECLARE_COMMANDS),
            18 => Some(PlayServer::CLOSE_WINDOW),
            19 => Some(PlayServer::WINDOW_ITEMS),
            20 => Some(PlayServer::WINDOW_PROPERTY),
            21 => Some(PlayServer::SET_SLOT),
            22 => Some(PlayServer::COOKIE_REQUEST),
            23 => Some(PlayServer::SET_COOLDOWN),
            24 => Some(PlayServer::CUSTOM_CHAT_COMPLETIONS),
            25 => Some(PlayServer::PLUGIN_MESSAGE),
            26 => Some(PlayServer::DAMAGE_EVENT),
            27 => Some(PlayServer::DEBUG_BLOCK_VALUE),
            28 => Some(PlayServer::DEBUG_CHUNK_VALUE),
            29 => Some(PlayServer::DEBUG_ENTITY_VALUE),
            30 => Some(PlayServer::DEBUG_EVENT),
            31 => Some(PlayServer::DEBUG_SAMPLE),
            32 => Some(PlayServer::DELETE_CHAT),
            33 => Some(PlayServer::DISCONNECT),
            34 => Some(PlayServer::DISGUISED_CHAT),
            35 => Some(PlayServer::ENTITY_STATUS),
            36 => Some(PlayServer::ENTITY_POSITION_SYNC),
            37 => Some(PlayServer::EXPLOSION),
            38 => Some(PlayServer::ADD_TRANSIENT_BLOCK),
            39 => Some(PlayServer::UNLOAD_CHUNK),
            40 => Some(PlayServer::CHANGE_GAME_STATE),
            41 => Some(PlayServer::GAME_RULE_VALUES),
            42 => Some(PlayServer::GAME_TEST_HIGHLIGHT_POS),
            43 => Some(PlayServer::OPEN_HORSE_WINDOW),
            44 => Some(PlayServer::HURT_ANIMATION),
            45 => Some(PlayServer::INITIALIZE_WORLD_BORDER),
            46 => Some(PlayServer::KEEP_ALIVE),
            47 => Some(PlayServer::CHUNK_DATA),
            48 => Some(PlayServer::EFFECT),
            49 => Some(PlayServer::PARTICLE),
            50 => Some(PlayServer::UPDATE_LIGHT),
            51 => Some(PlayServer::JOIN_GAME),
            52 => Some(PlayServer::LOW_DISK_SPACE_WARNING),
            53 => Some(PlayServer::MAP_DATA),
            54 => Some(PlayServer::MERCHANT_OFFERS),
            55 => Some(PlayServer::ENTITY_RELATIVE_MOVE),
            56 => Some(PlayServer::ENTITY_RELATIVE_MOVE_AND_ROTATION),
            57 => Some(PlayServer::MOVE_MINECART),
            58 => Some(PlayServer::ENTITY_ROTATION),
            59 => Some(PlayServer::VEHICLE_MOVE),
            60 => Some(PlayServer::OPEN_BOOK),
            61 => Some(PlayServer::OPEN_WINDOW),
            62 => Some(PlayServer::OPEN_SIGN_EDITOR),
            63 => Some(PlayServer::PING),
            64 => Some(PlayServer::DEBUG_PONG),
            65 => Some(PlayServer::CRAFT_RECIPE_RESPONSE),
            66 => Some(PlayServer::PLAYER_ABILITIES),
            67 => Some(PlayServer::CHAT_MESSAGE),
            68 => Some(PlayServer::END_COMBAT_EVENT),
            69 => Some(PlayServer::ENTER_COMBAT_EVENT),
            70 => Some(PlayServer::DEATH_COMBAT_EVENT),
            71 => Some(PlayServer::PLAYER_INFO_REMOVE),
            72 => Some(PlayServer::PLAYER_INFO_UPDATE),
            73 => Some(PlayServer::FACE_PLAYER),
            74 => Some(PlayServer::PLAYER_POSITION_AND_LOOK),
            75 => Some(PlayServer::PLAYER_ROTATION),
            76 => Some(PlayServer::RECIPE_BOOK_ADD),
            77 => Some(PlayServer::RECIPE_BOOK_REMOVE),
            78 => Some(PlayServer::RECIPE_BOOK_SETTINGS),
            79 => Some(PlayServer::DESTROY_ENTITIES),
            80 => Some(PlayServer::REMOVE_ENTITY_EFFECT),
            81 => Some(PlayServer::RESET_SCORE),
            82 => Some(PlayServer::RESOURCE_PACK_REMOVE),
            83 => Some(PlayServer::RESOURCE_PACK_SEND),
            84 => Some(PlayServer::POST_EFFECTS),
            85 => Some(PlayServer::RESPAWN),
            86 => Some(PlayServer::ENTITY_HEAD_LOOK),
            87 => Some(PlayServer::MULTI_BLOCK_CHANGE),
            88 => Some(PlayServer::SELECT_ADVANCEMENTS_TAB),
            89 => Some(PlayServer::SERVER_DATA),
            90 => Some(PlayServer::ACTION_BAR),
            91 => Some(PlayServer::WORLD_BORDER_CENTER),
            92 => Some(PlayServer::WORLD_BORDER_LERP_SIZE),
            93 => Some(PlayServer::WORLD_BORDER_SIZE),
            94 => Some(PlayServer::WORLD_BORDER_WARNING_DELAY),
            95 => Some(PlayServer::WORLD_BORDER_WARNING_REACH),
            96 => Some(PlayServer::CAMERA),
            97 => Some(PlayServer::UPDATE_VIEW_POSITION),
            98 => Some(PlayServer::UPDATE_VIEW_DISTANCE),
            99 => Some(PlayServer::SET_CURSOR_ITEM),
            100 => Some(PlayServer::SPAWN_POSITION),
            101 => Some(PlayServer::DISPLAY_SCOREBOARD),
            102 => Some(PlayServer::ENTITY_METADATA),
            103 => Some(PlayServer::ATTACH_ENTITY),
            104 => Some(PlayServer::ENTITY_VELOCITY),
            105 => Some(PlayServer::ENTITY_EQUIPMENT),
            106 => Some(PlayServer::SET_EXPERIENCE),
            107 => Some(PlayServer::UPDATE_HEALTH),
            108 => Some(PlayServer::HELD_ITEM_CHANGE),
            109 => Some(PlayServer::SCOREBOARD_OBJECTIVE),
            110 => Some(PlayServer::SET_PASSENGERS),
            111 => Some(PlayServer::SET_PLAYER_INVENTORY),
            112 => Some(PlayServer::TEAMS),
            113 => Some(PlayServer::UPDATE_SCORE),
            114 => Some(PlayServer::UPDATE_SIMULATION_DISTANCE),
            115 => Some(PlayServer::SET_TITLE_SUBTITLE),
            116 => Some(PlayServer::TIME_UPDATE),
            117 => Some(PlayServer::SET_TITLE_TEXT),
            118 => Some(PlayServer::SET_TITLE_TIMES),
            119 => Some(PlayServer::ENTITY_SOUND_EFFECT),
            120 => Some(PlayServer::SOUND_EFFECT),
            121 => Some(PlayServer::CONFIGURATION_START),
            122 => Some(PlayServer::STOP_SOUND),
            123 => Some(PlayServer::STORE_COOKIE),
            124 => Some(PlayServer::SWING_ANIMATION),
            125 => Some(PlayServer::SYSTEM_CHAT_MESSAGE),
            126 => Some(PlayServer::PLAYER_LIST_HEADER_AND_FOOTER),
            127 => Some(PlayServer::NBT_QUERY_RESPONSE),
            128 => Some(PlayServer::COLLECT_ITEM),
            129 => Some(PlayServer::ENTITY_TELEPORT),
            130 => Some(PlayServer::TEST_INSTANCE_BLOCK_STATUS),
            131 => Some(PlayServer::TICKING_STATE),
            132 => Some(PlayServer::TICKING_STEP),
            133 => Some(PlayServer::TRANSFER),
            134 => Some(PlayServer::UPDATE_ADVANCEMENTS),
            135 => Some(PlayServer::UPDATE_ATTRIBUTES),
            136 => Some(PlayServer::ENTITY_EFFECT),
            137 => Some(PlayServer::DECLARE_RECIPES),
            138 => Some(PlayServer::TAGS),
            139 => Some(PlayServer::PROJECTILE_POWER),
            140 => Some(PlayServer::CUSTOM_REPORT_DETAILS),
            141 => Some(PlayServer::SERVER_LINKS),
            142 => Some(PlayServer::WAYPOINT),
            143 => Some(PlayServer::CLEAR_DIALOG),
            144 => Some(PlayServer::SHOW_DIALOG),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            PlayServer::BUNDLE => "bundle",
            PlayServer::SPAWN_ENTITY => "spawn_entity",
            PlayServer::ADD_ENTITY_MOTION => "add_entity_motion",
            PlayServer::ENTITY_ANIMATION => "entity_animation",
            PlayServer::STATISTICS => "statistics",
            PlayServer::ACKNOWLEDGE_BLOCK_CHANGES => "acknowledge_block_changes",
            PlayServer::BLOCK_BREAK_ANIMATION => "block_break_animation",
            PlayServer::BLOCK_ENTITY_DATA => "block_entity_data",
            PlayServer::BLOCK_ACTION => "block_action",
            PlayServer::BLOCK_CHANGE => "block_change",
            PlayServer::BOSS_BAR => "boss_bar",
            PlayServer::SERVER_DIFFICULTY => "server_difficulty",
            PlayServer::CHUNK_BATCH_END => "chunk_batch_end",
            PlayServer::CHUNK_BATCH_BEGIN => "chunk_batch_begin",
            PlayServer::CHUNK_BIOMES => "chunk_biomes",
            PlayServer::CLEAR_TITLES => "clear_titles",
            PlayServer::TAB_COMPLETE => "tab_complete",
            PlayServer::DECLARE_COMMANDS => "declare_commands",
            PlayServer::CLOSE_WINDOW => "close_window",
            PlayServer::WINDOW_ITEMS => "window_items",
            PlayServer::WINDOW_PROPERTY => "window_property",
            PlayServer::SET_SLOT => "set_slot",
            PlayServer::COOKIE_REQUEST => "cookie_request",
            PlayServer::SET_COOLDOWN => "set_cooldown",
            PlayServer::CUSTOM_CHAT_COMPLETIONS => "custom_chat_completions",
            PlayServer::PLUGIN_MESSAGE => "plugin_message",
            PlayServer::DAMAGE_EVENT => "damage_event",
            PlayServer::DEBUG_BLOCK_VALUE => "debug_block_value",
            PlayServer::DEBUG_CHUNK_VALUE => "debug_chunk_value",
            PlayServer::DEBUG_ENTITY_VALUE => "debug_entity_value",
            PlayServer::DEBUG_EVENT => "debug_event",
            PlayServer::DEBUG_SAMPLE => "debug_sample",
            PlayServer::DELETE_CHAT => "delete_chat",
            PlayServer::DISCONNECT => "disconnect",
            PlayServer::DISGUISED_CHAT => "disguised_chat",
            PlayServer::ENTITY_STATUS => "entity_status",
            PlayServer::ENTITY_POSITION_SYNC => "entity_position_sync",
            PlayServer::EXPLOSION => "explosion",
            PlayServer::ADD_TRANSIENT_BLOCK => "add_transient_block",
            PlayServer::UNLOAD_CHUNK => "unload_chunk",
            PlayServer::CHANGE_GAME_STATE => "change_game_state",
            PlayServer::GAME_RULE_VALUES => "game_rule_values",
            PlayServer::GAME_TEST_HIGHLIGHT_POS => "game_test_highlight_pos",
            PlayServer::OPEN_HORSE_WINDOW => "open_horse_window",
            PlayServer::HURT_ANIMATION => "hurt_animation",
            PlayServer::INITIALIZE_WORLD_BORDER => "initialize_world_border",
            PlayServer::KEEP_ALIVE => "keep_alive",
            PlayServer::CHUNK_DATA => "chunk_data",
            PlayServer::EFFECT => "effect",
            PlayServer::PARTICLE => "particle",
            PlayServer::UPDATE_LIGHT => "update_light",
            PlayServer::JOIN_GAME => "join_game",
            PlayServer::LOW_DISK_SPACE_WARNING => "low_disk_space_warning",
            PlayServer::MAP_DATA => "map_data",
            PlayServer::MERCHANT_OFFERS => "merchant_offers",
            PlayServer::ENTITY_RELATIVE_MOVE => "entity_relative_move",
            PlayServer::ENTITY_RELATIVE_MOVE_AND_ROTATION => "entity_relative_move_and_rotation",
            PlayServer::MOVE_MINECART => "move_minecart",
            PlayServer::ENTITY_ROTATION => "entity_rotation",
            PlayServer::VEHICLE_MOVE => "vehicle_move",
            PlayServer::OPEN_BOOK => "open_book",
            PlayServer::OPEN_WINDOW => "open_window",
            PlayServer::OPEN_SIGN_EDITOR => "open_sign_editor",
            PlayServer::PING => "ping",
            PlayServer::DEBUG_PONG => "debug_pong",
            PlayServer::CRAFT_RECIPE_RESPONSE => "craft_recipe_response",
            PlayServer::PLAYER_ABILITIES => "player_abilities",
            PlayServer::CHAT_MESSAGE => "chat_message",
            PlayServer::END_COMBAT_EVENT => "end_combat_event",
            PlayServer::ENTER_COMBAT_EVENT => "enter_combat_event",
            PlayServer::DEATH_COMBAT_EVENT => "death_combat_event",
            PlayServer::PLAYER_INFO_REMOVE => "player_info_remove",
            PlayServer::PLAYER_INFO_UPDATE => "player_info_update",
            PlayServer::FACE_PLAYER => "face_player",
            PlayServer::PLAYER_POSITION_AND_LOOK => "player_position_and_look",
            PlayServer::PLAYER_ROTATION => "player_rotation",
            PlayServer::RECIPE_BOOK_ADD => "recipe_book_add",
            PlayServer::RECIPE_BOOK_REMOVE => "recipe_book_remove",
            PlayServer::RECIPE_BOOK_SETTINGS => "recipe_book_settings",
            PlayServer::DESTROY_ENTITIES => "destroy_entities",
            PlayServer::REMOVE_ENTITY_EFFECT => "remove_entity_effect",
            PlayServer::RESET_SCORE => "reset_score",
            PlayServer::RESOURCE_PACK_REMOVE => "resource_pack_remove",
            PlayServer::RESOURCE_PACK_SEND => "resource_pack_send",
            PlayServer::POST_EFFECTS => "post_effects",
            PlayServer::RESPAWN => "respawn",
            PlayServer::ENTITY_HEAD_LOOK => "entity_head_look",
            PlayServer::MULTI_BLOCK_CHANGE => "multi_block_change",
            PlayServer::SELECT_ADVANCEMENTS_TAB => "select_advancements_tab",
            PlayServer::SERVER_DATA => "server_data",
            PlayServer::ACTION_BAR => "action_bar",
            PlayServer::WORLD_BORDER_CENTER => "world_border_center",
            PlayServer::WORLD_BORDER_LERP_SIZE => "world_border_lerp_size",
            PlayServer::WORLD_BORDER_SIZE => "world_border_size",
            PlayServer::WORLD_BORDER_WARNING_DELAY => "world_border_warning_delay",
            PlayServer::WORLD_BORDER_WARNING_REACH => "world_border_warning_reach",
            PlayServer::CAMERA => "camera",
            PlayServer::UPDATE_VIEW_POSITION => "update_view_position",
            PlayServer::UPDATE_VIEW_DISTANCE => "update_view_distance",
            PlayServer::SET_CURSOR_ITEM => "set_cursor_item",
            PlayServer::SPAWN_POSITION => "spawn_position",
            PlayServer::DISPLAY_SCOREBOARD => "display_scoreboard",
            PlayServer::ENTITY_METADATA => "entity_metadata",
            PlayServer::ATTACH_ENTITY => "attach_entity",
            PlayServer::ENTITY_VELOCITY => "entity_velocity",
            PlayServer::ENTITY_EQUIPMENT => "entity_equipment",
            PlayServer::SET_EXPERIENCE => "set_experience",
            PlayServer::UPDATE_HEALTH => "update_health",
            PlayServer::HELD_ITEM_CHANGE => "held_item_change",
            PlayServer::SCOREBOARD_OBJECTIVE => "scoreboard_objective",
            PlayServer::SET_PASSENGERS => "set_passengers",
            PlayServer::SET_PLAYER_INVENTORY => "set_player_inventory",
            PlayServer::TEAMS => "teams",
            PlayServer::UPDATE_SCORE => "update_score",
            PlayServer::UPDATE_SIMULATION_DISTANCE => "update_simulation_distance",
            PlayServer::SET_TITLE_SUBTITLE => "set_title_subtitle",
            PlayServer::TIME_UPDATE => "time_update",
            PlayServer::SET_TITLE_TEXT => "set_title_text",
            PlayServer::SET_TITLE_TIMES => "set_title_times",
            PlayServer::ENTITY_SOUND_EFFECT => "entity_sound_effect",
            PlayServer::SOUND_EFFECT => "sound_effect",
            PlayServer::CONFIGURATION_START => "configuration_start",
            PlayServer::STOP_SOUND => "stop_sound",
            PlayServer::STORE_COOKIE => "store_cookie",
            PlayServer::SWING_ANIMATION => "swing_animation",
            PlayServer::SYSTEM_CHAT_MESSAGE => "system_chat_message",
            PlayServer::PLAYER_LIST_HEADER_AND_FOOTER => "player_list_header_and_footer",
            PlayServer::NBT_QUERY_RESPONSE => "nbt_query_response",
            PlayServer::COLLECT_ITEM => "collect_item",
            PlayServer::ENTITY_TELEPORT => "entity_teleport",
            PlayServer::TEST_INSTANCE_BLOCK_STATUS => "test_instance_block_status",
            PlayServer::TICKING_STATE => "ticking_state",
            PlayServer::TICKING_STEP => "ticking_step",
            PlayServer::TRANSFER => "transfer",
            PlayServer::UPDATE_ADVANCEMENTS => "update_advancements",
            PlayServer::UPDATE_ATTRIBUTES => "update_attributes",
            PlayServer::ENTITY_EFFECT => "entity_effect",
            PlayServer::DECLARE_RECIPES => "declare_recipes",
            PlayServer::TAGS => "tags",
            PlayServer::PROJECTILE_POWER => "projectile_power",
            PlayServer::CUSTOM_REPORT_DETAILS => "custom_report_details",
            PlayServer::SERVER_LINKS => "server_links",
            PlayServer::WAYPOINT => "waypoint",
            PlayServer::CLEAR_DIALOG => "clear_dialog",
            PlayServer::SHOW_DIALOG => "show_dialog",
        }
    }
}
/// Serverbound play packets (client to server).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayClient {
    TELEPORT_CONFIRM = 0,
    ATTACK = 1,
    QUERY_BLOCK_NBT = 2,
    SELECT_BUNDLE_ITEM = 3,
    SET_DIFFICULTY = 4,
    CHANGE_GAME_MODE = 5,
    CHAT_ACK = 6,
    CHAT_COMMAND_UNSIGNED = 7,
    CHAT_COMMAND = 8,
    CHAT_MESSAGE = 9,
    CHAT_SESSION_UPDATE = 10,
    CHUNK_BATCH_ACK = 11,
    CLIENT_STATUS = 12,
    CLIENT_TICK_END = 13,
    CLIENT_SETTINGS = 14,
    TAB_COMPLETE = 15,
    CONFIGURATION_ACK = 16,
    CLICK_WINDOW_BUTTON = 17,
    CLICK_WINDOW = 18,
    CLOSE_WINDOW = 19,
    SLOT_STATE_CHANGE = 20,
    COOKIE_RESPONSE = 21,
    PLUGIN_MESSAGE = 22,
    DEBUG_SUBSCRIPTION_REQUEST = 23,
    EDIT_BOOK = 24,
    QUERY_ENTITY_NBT = 25,
    INTERACT_ENTITY = 26,
    GENERATE_STRUCTURE = 27,
    KEEP_ALIVE = 28,
    LOCK_DIFFICULTY = 29,
    PLAYER_POSITION = 30,
    PLAYER_POSITION_AND_ROTATION = 31,
    PLAYER_ROTATION = 32,
    PLAYER_FLYING = 33,
    VEHICLE_MOVE = 34,
    STEER_BOAT = 35,
    PICK_ITEM_FROM_BLOCK = 36,
    PICK_ITEM_FROM_ENTITY = 37,
    DEBUG_PING = 38,
    CRAFT_RECIPE_REQUEST = 39,
    PLAYER_ABILITIES = 40,
    PLAYER_DIGGING = 41,
    ENTITY_ACTION = 42,
    PLAYER_INPUT = 43,
    PLAYER_LOADED = 44,
    PONG = 45,
    PUNCH = 46,
    SET_RECIPE_BOOK_STATE = 47,
    SET_DISPLAYED_RECIPE = 48,
    NAME_ITEM = 49,
    RESOURCE_PACK_STATUS = 50,
    ADVANCEMENT_TAB = 51,
    SELECT_TRADE = 52,
    SET_BEACON_EFFECT = 53,
    HELD_ITEM_CHANGE = 54,
    UPDATE_COMMAND_BLOCK = 55,
    UPDATE_COMMAND_BLOCK_MINECART = 56,
    CREATIVE_INVENTORY_ACTION = 57,
    SET_GAME_RULE = 58,
    UPDATE_JIGSAW_BLOCK = 59,
    UPDATE_STRUCTURE_BLOCK = 60,
    SET_TEST_BLOCK = 61,
    UPDATE_SIGN = 62,
    SPECTATE_ENTITY = 63,
    SPECTATE = 64,
    TEST_INSTANCE_BLOCK_ACTION = 65,
    PLAYER_BLOCK_PLACEMENT = 66,
    USE_ITEM = 67,
    CUSTOM_CLICK_ACTION = 68,
}

impl PlayClient {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [PlayClient] = &[
        PlayClient::TELEPORT_CONFIRM,
        PlayClient::ATTACK,
        PlayClient::QUERY_BLOCK_NBT,
        PlayClient::SELECT_BUNDLE_ITEM,
        PlayClient::SET_DIFFICULTY,
        PlayClient::CHANGE_GAME_MODE,
        PlayClient::CHAT_ACK,
        PlayClient::CHAT_COMMAND_UNSIGNED,
        PlayClient::CHAT_COMMAND,
        PlayClient::CHAT_MESSAGE,
        PlayClient::CHAT_SESSION_UPDATE,
        PlayClient::CHUNK_BATCH_ACK,
        PlayClient::CLIENT_STATUS,
        PlayClient::CLIENT_TICK_END,
        PlayClient::CLIENT_SETTINGS,
        PlayClient::TAB_COMPLETE,
        PlayClient::CONFIGURATION_ACK,
        PlayClient::CLICK_WINDOW_BUTTON,
        PlayClient::CLICK_WINDOW,
        PlayClient::CLOSE_WINDOW,
        PlayClient::SLOT_STATE_CHANGE,
        PlayClient::COOKIE_RESPONSE,
        PlayClient::PLUGIN_MESSAGE,
        PlayClient::DEBUG_SUBSCRIPTION_REQUEST,
        PlayClient::EDIT_BOOK,
        PlayClient::QUERY_ENTITY_NBT,
        PlayClient::INTERACT_ENTITY,
        PlayClient::GENERATE_STRUCTURE,
        PlayClient::KEEP_ALIVE,
        PlayClient::LOCK_DIFFICULTY,
        PlayClient::PLAYER_POSITION,
        PlayClient::PLAYER_POSITION_AND_ROTATION,
        PlayClient::PLAYER_ROTATION,
        PlayClient::PLAYER_FLYING,
        PlayClient::VEHICLE_MOVE,
        PlayClient::STEER_BOAT,
        PlayClient::PICK_ITEM_FROM_BLOCK,
        PlayClient::PICK_ITEM_FROM_ENTITY,
        PlayClient::DEBUG_PING,
        PlayClient::CRAFT_RECIPE_REQUEST,
        PlayClient::PLAYER_ABILITIES,
        PlayClient::PLAYER_DIGGING,
        PlayClient::ENTITY_ACTION,
        PlayClient::PLAYER_INPUT,
        PlayClient::PLAYER_LOADED,
        PlayClient::PONG,
        PlayClient::PUNCH,
        PlayClient::SET_RECIPE_BOOK_STATE,
        PlayClient::SET_DISPLAYED_RECIPE,
        PlayClient::NAME_ITEM,
        PlayClient::RESOURCE_PACK_STATUS,
        PlayClient::ADVANCEMENT_TAB,
        PlayClient::SELECT_TRADE,
        PlayClient::SET_BEACON_EFFECT,
        PlayClient::HELD_ITEM_CHANGE,
        PlayClient::UPDATE_COMMAND_BLOCK,
        PlayClient::UPDATE_COMMAND_BLOCK_MINECART,
        PlayClient::CREATIVE_INVENTORY_ACTION,
        PlayClient::SET_GAME_RULE,
        PlayClient::UPDATE_JIGSAW_BLOCK,
        PlayClient::UPDATE_STRUCTURE_BLOCK,
        PlayClient::SET_TEST_BLOCK,
        PlayClient::UPDATE_SIGN,
        PlayClient::SPECTATE_ENTITY,
        PlayClient::SPECTATE,
        PlayClient::TEST_INSTANCE_BLOCK_ACTION,
        PlayClient::PLAYER_BLOCK_PLACEMENT,
        PlayClient::USE_ITEM,
        PlayClient::CUSTOM_CLICK_ACTION,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<PlayClient> {
        match id {
            0 => Some(PlayClient::TELEPORT_CONFIRM),
            1 => Some(PlayClient::ATTACK),
            2 => Some(PlayClient::QUERY_BLOCK_NBT),
            3 => Some(PlayClient::SELECT_BUNDLE_ITEM),
            4 => Some(PlayClient::SET_DIFFICULTY),
            5 => Some(PlayClient::CHANGE_GAME_MODE),
            6 => Some(PlayClient::CHAT_ACK),
            7 => Some(PlayClient::CHAT_COMMAND_UNSIGNED),
            8 => Some(PlayClient::CHAT_COMMAND),
            9 => Some(PlayClient::CHAT_MESSAGE),
            10 => Some(PlayClient::CHAT_SESSION_UPDATE),
            11 => Some(PlayClient::CHUNK_BATCH_ACK),
            12 => Some(PlayClient::CLIENT_STATUS),
            13 => Some(PlayClient::CLIENT_TICK_END),
            14 => Some(PlayClient::CLIENT_SETTINGS),
            15 => Some(PlayClient::TAB_COMPLETE),
            16 => Some(PlayClient::CONFIGURATION_ACK),
            17 => Some(PlayClient::CLICK_WINDOW_BUTTON),
            18 => Some(PlayClient::CLICK_WINDOW),
            19 => Some(PlayClient::CLOSE_WINDOW),
            20 => Some(PlayClient::SLOT_STATE_CHANGE),
            21 => Some(PlayClient::COOKIE_RESPONSE),
            22 => Some(PlayClient::PLUGIN_MESSAGE),
            23 => Some(PlayClient::DEBUG_SUBSCRIPTION_REQUEST),
            24 => Some(PlayClient::EDIT_BOOK),
            25 => Some(PlayClient::QUERY_ENTITY_NBT),
            26 => Some(PlayClient::INTERACT_ENTITY),
            27 => Some(PlayClient::GENERATE_STRUCTURE),
            28 => Some(PlayClient::KEEP_ALIVE),
            29 => Some(PlayClient::LOCK_DIFFICULTY),
            30 => Some(PlayClient::PLAYER_POSITION),
            31 => Some(PlayClient::PLAYER_POSITION_AND_ROTATION),
            32 => Some(PlayClient::PLAYER_ROTATION),
            33 => Some(PlayClient::PLAYER_FLYING),
            34 => Some(PlayClient::VEHICLE_MOVE),
            35 => Some(PlayClient::STEER_BOAT),
            36 => Some(PlayClient::PICK_ITEM_FROM_BLOCK),
            37 => Some(PlayClient::PICK_ITEM_FROM_ENTITY),
            38 => Some(PlayClient::DEBUG_PING),
            39 => Some(PlayClient::CRAFT_RECIPE_REQUEST),
            40 => Some(PlayClient::PLAYER_ABILITIES),
            41 => Some(PlayClient::PLAYER_DIGGING),
            42 => Some(PlayClient::ENTITY_ACTION),
            43 => Some(PlayClient::PLAYER_INPUT),
            44 => Some(PlayClient::PLAYER_LOADED),
            45 => Some(PlayClient::PONG),
            46 => Some(PlayClient::PUNCH),
            47 => Some(PlayClient::SET_RECIPE_BOOK_STATE),
            48 => Some(PlayClient::SET_DISPLAYED_RECIPE),
            49 => Some(PlayClient::NAME_ITEM),
            50 => Some(PlayClient::RESOURCE_PACK_STATUS),
            51 => Some(PlayClient::ADVANCEMENT_TAB),
            52 => Some(PlayClient::SELECT_TRADE),
            53 => Some(PlayClient::SET_BEACON_EFFECT),
            54 => Some(PlayClient::HELD_ITEM_CHANGE),
            55 => Some(PlayClient::UPDATE_COMMAND_BLOCK),
            56 => Some(PlayClient::UPDATE_COMMAND_BLOCK_MINECART),
            57 => Some(PlayClient::CREATIVE_INVENTORY_ACTION),
            58 => Some(PlayClient::SET_GAME_RULE),
            59 => Some(PlayClient::UPDATE_JIGSAW_BLOCK),
            60 => Some(PlayClient::UPDATE_STRUCTURE_BLOCK),
            61 => Some(PlayClient::SET_TEST_BLOCK),
            62 => Some(PlayClient::UPDATE_SIGN),
            63 => Some(PlayClient::SPECTATE_ENTITY),
            64 => Some(PlayClient::SPECTATE),
            65 => Some(PlayClient::TEST_INSTANCE_BLOCK_ACTION),
            66 => Some(PlayClient::PLAYER_BLOCK_PLACEMENT),
            67 => Some(PlayClient::USE_ITEM),
            68 => Some(PlayClient::CUSTOM_CLICK_ACTION),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            PlayClient::TELEPORT_CONFIRM => "teleport_confirm",
            PlayClient::ATTACK => "attack",
            PlayClient::QUERY_BLOCK_NBT => "query_block_nbt",
            PlayClient::SELECT_BUNDLE_ITEM => "select_bundle_item",
            PlayClient::SET_DIFFICULTY => "set_difficulty",
            PlayClient::CHANGE_GAME_MODE => "change_game_mode",
            PlayClient::CHAT_ACK => "chat_ack",
            PlayClient::CHAT_COMMAND_UNSIGNED => "chat_command_unsigned",
            PlayClient::CHAT_COMMAND => "chat_command",
            PlayClient::CHAT_MESSAGE => "chat_message",
            PlayClient::CHAT_SESSION_UPDATE => "chat_session_update",
            PlayClient::CHUNK_BATCH_ACK => "chunk_batch_ack",
            PlayClient::CLIENT_STATUS => "client_status",
            PlayClient::CLIENT_TICK_END => "client_tick_end",
            PlayClient::CLIENT_SETTINGS => "client_settings",
            PlayClient::TAB_COMPLETE => "tab_complete",
            PlayClient::CONFIGURATION_ACK => "configuration_ack",
            PlayClient::CLICK_WINDOW_BUTTON => "click_window_button",
            PlayClient::CLICK_WINDOW => "click_window",
            PlayClient::CLOSE_WINDOW => "close_window",
            PlayClient::SLOT_STATE_CHANGE => "slot_state_change",
            PlayClient::COOKIE_RESPONSE => "cookie_response",
            PlayClient::PLUGIN_MESSAGE => "plugin_message",
            PlayClient::DEBUG_SUBSCRIPTION_REQUEST => "debug_subscription_request",
            PlayClient::EDIT_BOOK => "edit_book",
            PlayClient::QUERY_ENTITY_NBT => "query_entity_nbt",
            PlayClient::INTERACT_ENTITY => "interact_entity",
            PlayClient::GENERATE_STRUCTURE => "generate_structure",
            PlayClient::KEEP_ALIVE => "keep_alive",
            PlayClient::LOCK_DIFFICULTY => "lock_difficulty",
            PlayClient::PLAYER_POSITION => "player_position",
            PlayClient::PLAYER_POSITION_AND_ROTATION => "player_position_and_rotation",
            PlayClient::PLAYER_ROTATION => "player_rotation",
            PlayClient::PLAYER_FLYING => "player_flying",
            PlayClient::VEHICLE_MOVE => "vehicle_move",
            PlayClient::STEER_BOAT => "steer_boat",
            PlayClient::PICK_ITEM_FROM_BLOCK => "pick_item_from_block",
            PlayClient::PICK_ITEM_FROM_ENTITY => "pick_item_from_entity",
            PlayClient::DEBUG_PING => "debug_ping",
            PlayClient::CRAFT_RECIPE_REQUEST => "craft_recipe_request",
            PlayClient::PLAYER_ABILITIES => "player_abilities",
            PlayClient::PLAYER_DIGGING => "player_digging",
            PlayClient::ENTITY_ACTION => "entity_action",
            PlayClient::PLAYER_INPUT => "player_input",
            PlayClient::PLAYER_LOADED => "player_loaded",
            PlayClient::PONG => "pong",
            PlayClient::PUNCH => "punch",
            PlayClient::SET_RECIPE_BOOK_STATE => "set_recipe_book_state",
            PlayClient::SET_DISPLAYED_RECIPE => "set_displayed_recipe",
            PlayClient::NAME_ITEM => "name_item",
            PlayClient::RESOURCE_PACK_STATUS => "resource_pack_status",
            PlayClient::ADVANCEMENT_TAB => "advancement_tab",
            PlayClient::SELECT_TRADE => "select_trade",
            PlayClient::SET_BEACON_EFFECT => "set_beacon_effect",
            PlayClient::HELD_ITEM_CHANGE => "held_item_change",
            PlayClient::UPDATE_COMMAND_BLOCK => "update_command_block",
            PlayClient::UPDATE_COMMAND_BLOCK_MINECART => "update_command_block_minecart",
            PlayClient::CREATIVE_INVENTORY_ACTION => "creative_inventory_action",
            PlayClient::SET_GAME_RULE => "set_game_rule",
            PlayClient::UPDATE_JIGSAW_BLOCK => "update_jigsaw_block",
            PlayClient::UPDATE_STRUCTURE_BLOCK => "update_structure_block",
            PlayClient::SET_TEST_BLOCK => "set_test_block",
            PlayClient::UPDATE_SIGN => "update_sign",
            PlayClient::SPECTATE_ENTITY => "spectate_entity",
            PlayClient::SPECTATE => "spectate",
            PlayClient::TEST_INSTANCE_BLOCK_ACTION => "test_instance_block_action",
            PlayClient::PLAYER_BLOCK_PLACEMENT => "player_block_placement",
            PlayClient::USE_ITEM => "use_item",
            PlayClient::CUSTOM_CLICK_ACTION => "custom_click_action",
        }
    }
}
/// Clientbound configuration packets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConfigurationServer {
    COOKIE_REQUEST = 0,
    PLUGIN_MESSAGE = 1,
    DISCONNECT = 2,
    CONFIGURATION_END = 3,
    KEEP_ALIVE = 4,
    PING = 5,
    RESET_CHAT = 6,
    REGISTRY_DATA = 7,
    RESOURCE_PACK_REMOVE = 8,
    RESOURCE_PACK_SEND = 9,
    POST_EFFECTS = 10,
    STORE_COOKIE = 11,
    TRANSFER = 12,
    UPDATE_ENABLED_FEATURES = 13,
    UPDATE_TAGS = 14,
    SELECT_KNOWN_PACKS = 15,
    CUSTOM_REPORT_DETAILS = 16,
    SERVER_LINKS = 17,
    CLEAR_DIALOG = 18,
    SHOW_DIALOG = 19,
    CODE_OF_CONDUCT = 20,
}

impl ConfigurationServer {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [ConfigurationServer] = &[
        ConfigurationServer::COOKIE_REQUEST,
        ConfigurationServer::PLUGIN_MESSAGE,
        ConfigurationServer::DISCONNECT,
        ConfigurationServer::CONFIGURATION_END,
        ConfigurationServer::KEEP_ALIVE,
        ConfigurationServer::PING,
        ConfigurationServer::RESET_CHAT,
        ConfigurationServer::REGISTRY_DATA,
        ConfigurationServer::RESOURCE_PACK_REMOVE,
        ConfigurationServer::RESOURCE_PACK_SEND,
        ConfigurationServer::POST_EFFECTS,
        ConfigurationServer::STORE_COOKIE,
        ConfigurationServer::TRANSFER,
        ConfigurationServer::UPDATE_ENABLED_FEATURES,
        ConfigurationServer::UPDATE_TAGS,
        ConfigurationServer::SELECT_KNOWN_PACKS,
        ConfigurationServer::CUSTOM_REPORT_DETAILS,
        ConfigurationServer::SERVER_LINKS,
        ConfigurationServer::CLEAR_DIALOG,
        ConfigurationServer::SHOW_DIALOG,
        ConfigurationServer::CODE_OF_CONDUCT,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<ConfigurationServer> {
        match id {
            0 => Some(ConfigurationServer::COOKIE_REQUEST),
            1 => Some(ConfigurationServer::PLUGIN_MESSAGE),
            2 => Some(ConfigurationServer::DISCONNECT),
            3 => Some(ConfigurationServer::CONFIGURATION_END),
            4 => Some(ConfigurationServer::KEEP_ALIVE),
            5 => Some(ConfigurationServer::PING),
            6 => Some(ConfigurationServer::RESET_CHAT),
            7 => Some(ConfigurationServer::REGISTRY_DATA),
            8 => Some(ConfigurationServer::RESOURCE_PACK_REMOVE),
            9 => Some(ConfigurationServer::RESOURCE_PACK_SEND),
            10 => Some(ConfigurationServer::POST_EFFECTS),
            11 => Some(ConfigurationServer::STORE_COOKIE),
            12 => Some(ConfigurationServer::TRANSFER),
            13 => Some(ConfigurationServer::UPDATE_ENABLED_FEATURES),
            14 => Some(ConfigurationServer::UPDATE_TAGS),
            15 => Some(ConfigurationServer::SELECT_KNOWN_PACKS),
            16 => Some(ConfigurationServer::CUSTOM_REPORT_DETAILS),
            17 => Some(ConfigurationServer::SERVER_LINKS),
            18 => Some(ConfigurationServer::CLEAR_DIALOG),
            19 => Some(ConfigurationServer::SHOW_DIALOG),
            20 => Some(ConfigurationServer::CODE_OF_CONDUCT),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            ConfigurationServer::COOKIE_REQUEST => "cookie_request",
            ConfigurationServer::PLUGIN_MESSAGE => "plugin_message",
            ConfigurationServer::DISCONNECT => "disconnect",
            ConfigurationServer::CONFIGURATION_END => "configuration_end",
            ConfigurationServer::KEEP_ALIVE => "keep_alive",
            ConfigurationServer::PING => "ping",
            ConfigurationServer::RESET_CHAT => "reset_chat",
            ConfigurationServer::REGISTRY_DATA => "registry_data",
            ConfigurationServer::RESOURCE_PACK_REMOVE => "resource_pack_remove",
            ConfigurationServer::RESOURCE_PACK_SEND => "resource_pack_send",
            ConfigurationServer::POST_EFFECTS => "post_effects",
            ConfigurationServer::STORE_COOKIE => "store_cookie",
            ConfigurationServer::TRANSFER => "transfer",
            ConfigurationServer::UPDATE_ENABLED_FEATURES => "update_enabled_features",
            ConfigurationServer::UPDATE_TAGS => "update_tags",
            ConfigurationServer::SELECT_KNOWN_PACKS => "select_known_packs",
            ConfigurationServer::CUSTOM_REPORT_DETAILS => "custom_report_details",
            ConfigurationServer::SERVER_LINKS => "server_links",
            ConfigurationServer::CLEAR_DIALOG => "clear_dialog",
            ConfigurationServer::SHOW_DIALOG => "show_dialog",
            ConfigurationServer::CODE_OF_CONDUCT => "code_of_conduct",
        }
    }
}
/// Serverbound configuration packets (names as Horizon has them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConfigurationClient {
    CLIENT_INFORMATION = 0,
    COOKIE_RESPONSE = 1,
    CUSTOM_PAYLOAD = 2,
    FINISH_CONFIGURATION = 3,
    KEEP_ALIVE = 4,
    PONG = 5,
    RESOURCE_PACK = 6,
    SELECT_KNOWN_PACKS = 7,
    CUSTOM_CLICK_ACTION = 8,
    ACCEPT_CODE_OF_CONDUCT = 9,
}

impl ConfigurationClient {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [ConfigurationClient] = &[
        ConfigurationClient::CLIENT_INFORMATION,
        ConfigurationClient::COOKIE_RESPONSE,
        ConfigurationClient::CUSTOM_PAYLOAD,
        ConfigurationClient::FINISH_CONFIGURATION,
        ConfigurationClient::KEEP_ALIVE,
        ConfigurationClient::PONG,
        ConfigurationClient::RESOURCE_PACK,
        ConfigurationClient::SELECT_KNOWN_PACKS,
        ConfigurationClient::CUSTOM_CLICK_ACTION,
        ConfigurationClient::ACCEPT_CODE_OF_CONDUCT,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<ConfigurationClient> {
        match id {
            0 => Some(ConfigurationClient::CLIENT_INFORMATION),
            1 => Some(ConfigurationClient::COOKIE_RESPONSE),
            2 => Some(ConfigurationClient::CUSTOM_PAYLOAD),
            3 => Some(ConfigurationClient::FINISH_CONFIGURATION),
            4 => Some(ConfigurationClient::KEEP_ALIVE),
            5 => Some(ConfigurationClient::PONG),
            6 => Some(ConfigurationClient::RESOURCE_PACK),
            7 => Some(ConfigurationClient::SELECT_KNOWN_PACKS),
            8 => Some(ConfigurationClient::CUSTOM_CLICK_ACTION),
            9 => Some(ConfigurationClient::ACCEPT_CODE_OF_CONDUCT),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            ConfigurationClient::CLIENT_INFORMATION => "client_information",
            ConfigurationClient::COOKIE_RESPONSE => "cookie_response",
            ConfigurationClient::CUSTOM_PAYLOAD => "custom_payload",
            ConfigurationClient::FINISH_CONFIGURATION => "finish_configuration",
            ConfigurationClient::KEEP_ALIVE => "keep_alive",
            ConfigurationClient::PONG => "pong",
            ConfigurationClient::RESOURCE_PACK => "resource_pack",
            ConfigurationClient::SELECT_KNOWN_PACKS => "select_known_packs",
            ConfigurationClient::CUSTOM_CLICK_ACTION => "custom_click_action",
            ConfigurationClient::ACCEPT_CODE_OF_CONDUCT => "accept_code_of_conduct",
        }
    }
}
/// Clientbound login packets (names as Horizon has them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoginServer {
    LOGIN_DISCONNECT = 0,
    HELLO = 1,
    LOGIN_FINISHED = 2,
    LOGIN_COMPRESSION = 3,
    CUSTOM_QUERY = 4,
    COOKIE_REQUEST = 5,
    APPLY_OPTIONS = 6,
}

impl LoginServer {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [LoginServer] = &[
        LoginServer::LOGIN_DISCONNECT,
        LoginServer::HELLO,
        LoginServer::LOGIN_FINISHED,
        LoginServer::LOGIN_COMPRESSION,
        LoginServer::CUSTOM_QUERY,
        LoginServer::COOKIE_REQUEST,
        LoginServer::APPLY_OPTIONS,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<LoginServer> {
        match id {
            0 => Some(LoginServer::LOGIN_DISCONNECT),
            1 => Some(LoginServer::HELLO),
            2 => Some(LoginServer::LOGIN_FINISHED),
            3 => Some(LoginServer::LOGIN_COMPRESSION),
            4 => Some(LoginServer::CUSTOM_QUERY),
            5 => Some(LoginServer::COOKIE_REQUEST),
            6 => Some(LoginServer::APPLY_OPTIONS),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            LoginServer::LOGIN_DISCONNECT => "login_disconnect",
            LoginServer::HELLO => "hello",
            LoginServer::LOGIN_FINISHED => "login_finished",
            LoginServer::LOGIN_COMPRESSION => "login_compression",
            LoginServer::CUSTOM_QUERY => "custom_query",
            LoginServer::COOKIE_REQUEST => "cookie_request",
            LoginServer::APPLY_OPTIONS => "apply_options",
        }
    }
}
/// Serverbound login packets (names as Horizon has them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoginClient {
    HELLO = 0,
    KEY = 1,
    CUSTOM_QUERY_ANSWER = 2,
    LOGIN_ACKNOWLEDGED = 3,
    COOKIE_RESPONSE = 4,
    OPTIONS_APPLIED = 5,
}

impl LoginClient {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [LoginClient] = &[
        LoginClient::HELLO,
        LoginClient::KEY,
        LoginClient::CUSTOM_QUERY_ANSWER,
        LoginClient::LOGIN_ACKNOWLEDGED,
        LoginClient::COOKIE_RESPONSE,
        LoginClient::OPTIONS_APPLIED,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<LoginClient> {
        match id {
            0 => Some(LoginClient::HELLO),
            1 => Some(LoginClient::KEY),
            2 => Some(LoginClient::CUSTOM_QUERY_ANSWER),
            3 => Some(LoginClient::LOGIN_ACKNOWLEDGED),
            4 => Some(LoginClient::COOKIE_RESPONSE),
            5 => Some(LoginClient::OPTIONS_APPLIED),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            LoginClient::HELLO => "hello",
            LoginClient::KEY => "key",
            LoginClient::CUSTOM_QUERY_ANSWER => "custom_query_answer",
            LoginClient::LOGIN_ACKNOWLEDGED => "login_acknowledged",
            LoginClient::COOKIE_RESPONSE => "cookie_response",
            LoginClient::OPTIONS_APPLIED => "options_applied",
        }
    }
}
/// packetevents' names for the configuration and login packets, as associated constants: the enums
/// above use the vanilla 26.3 names, packetevents calls these packets differently, so code written
/// against packetevents finds them under its own names (the same packet, the same id).
impl ConfigurationClient {
    pub const CLIENT_SETTINGS: ConfigurationClient = ConfigurationClient::CLIENT_INFORMATION;
    pub const PLUGIN_MESSAGE: ConfigurationClient = ConfigurationClient::CUSTOM_PAYLOAD;
    pub const CONFIGURATION_END_ACK: ConfigurationClient = ConfigurationClient::FINISH_CONFIGURATION;
    pub const RESOURCE_PACK_STATUS: ConfigurationClient = ConfigurationClient::RESOURCE_PACK;
}

impl LoginServer {
    pub const DISCONNECT: LoginServer = LoginServer::LOGIN_DISCONNECT;
    pub const ENCRYPTION_REQUEST: LoginServer = LoginServer::HELLO;
    pub const LOGIN_SUCCESS: LoginServer = LoginServer::LOGIN_FINISHED;
    pub const SET_COMPRESSION: LoginServer = LoginServer::LOGIN_COMPRESSION;
    pub const LOGIN_PLUGIN_REQUEST: LoginServer = LoginServer::CUSTOM_QUERY;
}

impl LoginClient {
    pub const LOGIN_START: LoginClient = LoginClient::HELLO;
    pub const ENCRYPTION_RESPONSE: LoginClient = LoginClient::KEY;
    pub const LOGIN_PLUGIN_RESPONSE: LoginClient = LoginClient::CUSTOM_QUERY_ANSWER;
    pub const LOGIN_SUCCESS_ACK: LoginClient = LoginClient::LOGIN_ACKNOWLEDGED;
}

impl PlayClient {
    /// packetevents' name for the arm swing (`ServerboundSwingPacket` in Mojang's names, `Punch` here).
    pub const ANIMATION: PlayClient = PlayClient::PUNCH;
}

#[cfg(test)]
mod packetevents_names {
    use super::*;

    #[test]
    fn packetevents_names_are_the_same_packets() {
        assert_eq!(ConfigurationClient::CLIENT_SETTINGS.id(), 0);
        assert_eq!(ConfigurationClient::PLUGIN_MESSAGE.id(), 2);
        assert_eq!(ConfigurationClient::CONFIGURATION_END_ACK.id(), 3);
        assert_eq!(ConfigurationClient::RESOURCE_PACK_STATUS.id(), 6);
        assert_eq!(LoginServer::DISCONNECT.id(), 0);
        assert_eq!(LoginServer::ENCRYPTION_REQUEST.id(), 1);
        assert_eq!(LoginServer::LOGIN_SUCCESS.id(), 2);
        assert_eq!(LoginServer::SET_COMPRESSION.id(), 3);
        assert_eq!(LoginServer::LOGIN_PLUGIN_REQUEST.id(), 4);
        assert_eq!(LoginClient::LOGIN_START.id(), 0);
        assert_eq!(LoginClient::ENCRYPTION_RESPONSE.id(), 1);
        assert_eq!(LoginClient::LOGIN_PLUGIN_RESPONSE.id(), 2);
        assert_eq!(LoginClient::LOGIN_SUCCESS_ACK.id(), 3);
        assert_eq!(PlayClient::ANIMATION.id(), 46);
        assert_eq!(
            PacketType::lookup(ConnectionState::Login, true, 2),
            Some(PacketType::LoginServer(LoginServer::LOGIN_SUCCESS))
        );
    }
}

/// Serverbound handshake packets (names and ids as packetevents has them; the legacy server list
/// ping is not a VarInt packet, it is the single byte 0xFE that starts an old-style ping).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HandshakingClient {
    HANDSHAKE = 0,
    LEGACY_SERVER_LIST_PING = 0xFE,
}

impl HandshakingClient {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [HandshakingClient] = &[
        HandshakingClient::HANDSHAKE,
        HandshakingClient::LEGACY_SERVER_LIST_PING,
    ];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<HandshakingClient> {
        match id {
            0 => Some(HandshakingClient::HANDSHAKE),
            0xFE => Some(HandshakingClient::LEGACY_SERVER_LIST_PING),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            HandshakingClient::HANDSHAKE => "handshake",
            HandshakingClient::LEGACY_SERVER_LIST_PING => "legacy_server_list_ping",
        }
    }
}

/// Clientbound legacy server list response (the answer to the 0xFE ping).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HandshakingServer {
    LEGACY_SERVER_LIST_RESPONSE = 0xFE,
}

impl HandshakingServer {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [HandshakingServer] = &[HandshakingServer::LEGACY_SERVER_LIST_RESPONSE];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<HandshakingServer> {
        match id {
            0xFE => Some(HandshakingServer::LEGACY_SERVER_LIST_RESPONSE),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            HandshakingServer::LEGACY_SERVER_LIST_RESPONSE => "legacy_server_list_response",
        }
    }
}

/// Serverbound status packets (the server list ping).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusClient {
    REQUEST = 0,
    PING = 1,
}

impl StatusClient {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [StatusClient] = &[StatusClient::REQUEST, StatusClient::PING];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<StatusClient> {
        match id {
            0 => Some(StatusClient::REQUEST),
            1 => Some(StatusClient::PING),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            StatusClient::REQUEST => "request",
            StatusClient::PING => "ping",
        }
    }
}

/// Clientbound status packets (the server list answer and its pong).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusServer {
    RESPONSE = 0,
    PONG = 1,
}

impl StatusServer {
    /// Every packet of this state and side, in id order.
    pub const ALL: &'static [StatusServer] = &[StatusServer::RESPONSE, StatusServer::PONG];

    /// The packet with this id, if the protocol has one.
    pub fn from_id(id: i32) -> Option<StatusServer> {
        match id {
            0 => Some(StatusServer::RESPONSE),
            1 => Some(StatusServer::PONG),
            _ => None,
        }
    }

    /// The packet's id.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            StatusServer::RESPONSE => "response",
            StatusServer::PONG => "pong",
        }
    }
}

/// The protocol states a packet can be in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConnectionState {
    Handshaking,
    Status,
    Login,
    Configuration,
    Play,
}

/// Any packet type of 26.3, with its side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PacketType {
    PlayServer(PlayServer),
    PlayClient(PlayClient),
    ConfigurationServer(ConfigurationServer),
    ConfigurationClient(ConfigurationClient),
    LoginServer(LoginServer),
    LoginClient(LoginClient),
    HandshakingServer(HandshakingServer),
    HandshakingClient(HandshakingClient),
    StatusServer(StatusServer),
    StatusClient(StatusClient),
}

impl PacketType {
    /// The state the packet belongs to.
    pub fn state(self) -> ConnectionState {
        match self {
            PacketType::PlayServer(_) | PacketType::PlayClient(_) => ConnectionState::Play,
            PacketType::ConfigurationServer(_) | PacketType::ConfigurationClient(_) => {
                ConnectionState::Configuration
            }
            PacketType::LoginServer(_) | PacketType::LoginClient(_) => ConnectionState::Login,
            PacketType::HandshakingServer(_) | PacketType::HandshakingClient(_) => {
                ConnectionState::Handshaking
            }
            PacketType::StatusServer(_) | PacketType::StatusClient(_) => ConnectionState::Status,
        }
    }

    /// True for packets the server sends (clientbound).
    pub fn is_server_side(self) -> bool {
        matches!(
            self,
            PacketType::PlayServer(_)
                | PacketType::ConfigurationServer(_)
                | PacketType::LoginServer(_)
                | PacketType::HandshakingServer(_)
                | PacketType::StatusServer(_)
        )
    }

    /// The packet's id within its state and side.
    pub fn id(self) -> i32 {
        match self {
            PacketType::PlayServer(p) => p.id(),
            PacketType::PlayClient(p) => p.id(),
            PacketType::ConfigurationServer(p) => p.id(),
            PacketType::ConfigurationClient(p) => p.id(),
            PacketType::LoginServer(p) => p.id(),
            PacketType::LoginClient(p) => p.id(),
            PacketType::HandshakingServer(p) => p.id(),
            PacketType::HandshakingClient(p) => p.id(),
            PacketType::StatusServer(p) => p.id(),
            PacketType::StatusClient(p) => p.id(),
        }
    }

    /// The packet's name in lower case.
    pub fn name(self) -> &'static str {
        match self {
            PacketType::PlayServer(p) => p.name(),
            PacketType::PlayClient(p) => p.name(),
            PacketType::ConfigurationServer(p) => p.name(),
            PacketType::ConfigurationClient(p) => p.name(),
            PacketType::LoginServer(p) => p.name(),
            PacketType::LoginClient(p) => p.name(),
            PacketType::HandshakingServer(p) => p.name(),
            PacketType::HandshakingClient(p) => p.name(),
            PacketType::StatusServer(p) => p.name(),
            PacketType::StatusClient(p) => p.name(),
        }
    }

    /// The packet with this id in a state and side, if any.
    pub fn lookup(state: ConnectionState, server_side: bool, id: i32) -> Option<PacketType> {
        match (state, server_side) {
            (ConnectionState::Play, true) => PlayServer::from_id(id).map(PacketType::PlayServer),
            (ConnectionState::Play, false) => PlayClient::from_id(id).map(PacketType::PlayClient),
            (ConnectionState::Configuration, true) => {
                ConfigurationServer::from_id(id).map(PacketType::ConfigurationServer)
            }
            (ConnectionState::Configuration, false) => {
                ConfigurationClient::from_id(id).map(PacketType::ConfigurationClient)
            }
            (ConnectionState::Login, true) => LoginServer::from_id(id).map(PacketType::LoginServer),
            (ConnectionState::Login, false) => {
                LoginClient::from_id(id).map(PacketType::LoginClient)
            }
            (ConnectionState::Handshaking, true) => {
                HandshakingServer::from_id(id).map(PacketType::HandshakingServer)
            }
            (ConnectionState::Handshaking, false) => {
                HandshakingClient::from_id(id).map(PacketType::HandshakingClient)
            }
            (ConnectionState::Status, true) => StatusServer::from_id(id).map(PacketType::StatusServer),
            (ConnectionState::Status, false) => StatusClient::from_id(id).map(PacketType::StatusClient),
        }
    }
}
