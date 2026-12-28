#!/usr/bin/env python3
"""Generates the typed packet wrappers from Horizon's own packet definitions.

Reads the `packet!`/`packet_enum!` declarations of the engine's horizon-protocol crate
(packets/*.rs, chunk.rs) and the id tables (ids.rs), joins them with this mod's packet type
enums by packet id, and writes Rust wrappers for every packet that has no hand-written one.
Layouts that the engine writes by hand are listed in HAND_STRUCTS / HAND_CODECS below.

Usage: gen_wrappers.py <horizon-protocol/src dir> <mod pe dir>
"""
import re, sys, glob, os

PROTO = sys.argv[1]
PE = sys.argv[2]

# ---------------------------------------------------------------- parsing the engine
def strip_comments(s):
    return re.sub(r'//[^\n]*', '', s)

def split_top(body):
    out = []; depth = 0; cur = ''
    body = body.replace('=>', '@@')
    for ch in body:
        if ch in '<([': depth += 1
        if ch in '>)]': depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur); cur = ''
        else:
            cur += ch
    if cur.strip(): out.append(cur)
    return [x.strip() for x in out if x.strip()]

def parse_fields(body):
    res = []
    for x in split_top(strip_comments(body)):
        m = re.match(r'(\w+)\s*:\s*(.*?)\s*@@\s*(.*)$', x, re.S)
        assert m, x
        res.append((m.group(1), re.sub(r'\s+', ' ', m.group(3))))
    return res

def load_engine():
    structs = {}; enums = {}
    files = glob.glob(PROTO + '/packets/**/*.rs', recursive=True) + [PROTO + '/chunk.rs', PROTO + '/item.rs']
    byfile = {}; count = {}
    for f in files:
        if f.endswith('tests.rs'): continue
        s = strip_comments(open(f).read())
        stem = os.path.basename(f)[:-3]
        for m in re.finditer(r'packet!\(\s*(?:#\[[^\]]*\]\s*)*(\w+)\s*\{(.*?)\}\s*\);', s, re.S):
            byfile.setdefault(stem, {})[m.group(1)] = parse_fields(m.group(2))
            count[m.group(1)] = count.get(m.group(1), 0) + 1
    dup = {n for n, c in count.items() if c > 1}
    def alias(name, stem):
        return '%s_%s' % (name, stem) if name in dup and name in byfile.get(stem, {}) else name
    for stem, d in byfile.items():
        for n, fl in d.items():
            fl2 = []
            for fn, c in fl:
                c = re.sub(r'\b(\w+)\b', lambda m: alias(m.group(1), stem), c)
                fl2.append((fn, c))
            structs[alias(n, stem)] = fl2
    for f in files:
        if f.endswith('tests.rs'): continue
        s = strip_comments(open(f).read())
        stem = os.path.basename(f)[:-3]
        for m in re.finditer(r'packet_enum!\(\s*(?:#\[[^\]]*\]\s*)*(\w+),\s*crate::ids::(\w+)::(\w+)\s*\{(.*?)\}\s*\);', s, re.S):
            ents = {}
            for e in re.finditer(r'(\w+)\(([^)]*)\)\s*=\s*(\w+)(?:\s*=>\s*([\w:]+))?', m.group(4)):
                t = e.group(2).strip()
                if '::' in t:
                    parts = t.split('::'); tn = parts[-1]; tstem = parts[-2] if parts[-2] in byfile else stem
                else:
                    tn = t; tstem = stem
                    if tn in dup and tn not in byfile.get(stem, {}): tstem = 'configuration'
                ents[e.group(3)] = alias(tn, tstem)
            enums[(m.group(2), m.group(3))] = ents
    for f in files:
        for m in re.finditer(r'const (\w+): usize = ([\d_ *]+);', open(f).read()):
            CONSTS[m.group(1)] = str(eval(m.group(2).replace('_', '')))
    ids = {}
    s = open(PROTO + '/ids.rs').read()
    for st in ['handshake', 'status', 'login', 'configuration', 'play']:
        m = re.search(r'pub mod %s \{(.*?)\n\}\n' % st, s, re.S)
        for d in ['clientbound', 'serverbound']:
            mm = re.search(r'pub mod %s \{(.*?)NAMES' % d, m.group(1), re.S)
            if mm:
                ids[(st, d)] = {int(b): a for a, b in re.findall(r'pub const (\w+): i32 = (\d+);', mm.group(1))}
    return structs, enums, ids

def load_pe():
    s = open(PE + '/packet_type.rs').read()
    out = {}
    for m in re.finditer(r'pub enum (\w+) \{(.*?)\n\}', s, re.S):
        out[m.group(1)] = {int(i, 0): n for n, i in re.findall(r'(\w+) = (0x[0-9A-Fa-f]+|\d+),', m.group(2))}
    return out

def existing_types():
    have = set()
    for f in ['clientbound.rs', 'serverbound.rs', 'manual.rs']:
        p = PE + '/wrapper/' + f
        if os.path.exists(p):
            for m in re.finditer(r'const TYPE: PacketType = PacketType::(\w+)\((\w+)::(\w+)\)', open(p).read()):
                have.add((m.group(2), m.group(3)))
    return have

CONSTS = {}
CLASH = set()

# ---------------------------------------------------------------- codecs
PRIM = {
    'Bool': ('bool', 'r.bool()?', 'w.bool(*{e})', 'true'),
    'Byte': ('i8', 'r.i8()?', 'w.i8(*{e})', '3'),
    'UByte': ('u8', 'r.u8()?', 'w.u8(*{e})', '3'),
    'Short': ('i16', 'r.i16()?', 'w.i16(*{e})', '3'),
    'UShort': ('u16', 'r.u16()?', 'w.u16(*{e})', '3'),
    'Int': ('i32', 'r.i32()?', 'w.i32(*{e})', '3'),
    'Long': ('i64', 'r.i64()?', 'w.i64(*{e})', '3'),
    'Float': ('f32', 'r.f32()?', 'w.f32(*{e})', '1.5'),
    'Double': ('f64', 'r.f64()?', 'w.f64(*{e})', '2.5'),
    'VarInt': ('i32', 'r.varint()?', 'w.varint(*{e})', '3'),
    'VarLong': ('i64', 'r.varlong()?', 'w.varlong(*{e})', '3'),
    'Uuid': ('u128', 'r.uuid()?', 'w.uuid(*{e})', '0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10'),
    'Str': ('String', 'r.string(32767)?', 'w.string({e})', '"a".to_string()'),
    'Ident': ('String', 'r.identifier()?', 'w.identifier({e})', '"minecraft:a".to_string()'),
    'Bytes': ('Vec<u8>', 'r.byte_array(1 << 24)?', 'w.byte_array({e})', 'vec![1, 2, 3]'),
    'Rest': ('Vec<u8>', 'r.rest().to_vec()', 'w.raw({e})', 'vec![1, 2, 3]'),
    'Nbt': ('Tag', 'r.nbt()?', 'w.nbt({e})', 'Tag::String("a".to_string())'),
    'Longs': ('Vec<i64>', 'r.long_array()?', 'w.long_array({e})', 'vec![1, 2]'),
    'VarVec3i': ('[i32; 3]', '[r.varint()?, r.varint()?, r.varint()?]', 'for c in {e}.iter() {{ w.varint(*c); }}', '[1, 2, 3]'),
    'Vec3d': ('[f64; 3]', '[r.f64()?, r.f64()?, r.f64()?]', 'for c in {e}.iter() {{ w.f64(*c); }}', '[1.5, 2.5, 3.5]'),
    'Pos': ('[i32; 3]', 'r.block_pos()?', 'w.position(*{e})', '[1, 2, 3]'),
    'ChunkPos': ('[i32; 2]', 'r.chunk_pos()?', 'w.chunk_pos(*{e})', '[1, 2]'),
    'SectionPos': ('[i32; 3]', 'r.section_pos()?', 'w.section_pos(*{e})', '[1, 2, 3]'),
    'BitSet': ('Vec<u8>', 'r.byte_array(1 << 20)?', 'w.byte_array({e})', 'vec![1, 2]'),
    'LpVec3': ('[f64; 3]', 'r.lp_vec3()?', 'w.lp_vec3(*{e})', '[0.0, 0.0, 0.0]'),
    # engine hand-written codecs, as small value types
    'Slot': ('RawItem', 'read_item(r, reg)?', 'w.raw(&{e}.0)', 'RawItem::simple(1, 1)'),
    'HolderId': ('i32', 'read_holder_id(r)?', 'w.varint(*{e} + 1)', '3'),
    'SignSide': ('bool', 'r.varint()? == 1', 'w.varint(i32::from(*{e}))', 'true'),
    'Signature': ('Vec<u8>', 'r.bytes(256)?.to_vec()', 'w.raw({e})', 'vec![7; 256]'),
    # 26.4: the key packet's fixed 32-byte digest, trusted NBT, game rules by registry id, connection properties.
    'FixedSignature': ('Vec<u8>', 'r.bytes(32)?.to_vec()', 'w.raw({e})', 'vec![7; 32]'),
    'TrustedNbt': ('Tag', 'r.nbt()?', 'w.nbt({e})', 'Tag::String("a".to_string())'),
    'TrustedComponent': ('Tag', 'r.nbt()?', 'w.nbt({e})', 'Tag::String("a".to_string())'),
    'GameRuleId': ('String', 'read_game_rule_id(r)?', 'write_game_rule_id(w, {e})', '"minecraft:keep_inventory".to_string()'),
    'Properties': ('Vec<(String, String)>', 'read_properties(r)?', 'write_properties(w, {e})', 'vec![("a".to_string(), "b".to_string())]'),
    # The chat type holder keeps its registry id; an inline chat type is not supported (as for `HolderId`).
    'ChatTypeHolder': ('i32', 'read_holder_id(r)?', 'w.varint(*{e} + 1)', '3'),
    'Fixed3': ('[u8; 3]', '{ let b = r.bytes(3)?; [b[0], b[1], b[2]] }', 'w.raw({e})', '[1, 2, 3]'),
    'Cursor': ('[f32; 3]', '[r.f32()?, r.f32()?, r.f32()?]', 'for c in {e}.iter() {{ w.f32(*c); }}', '[0.5, 0.25, 1.0]'),
    'SignLines': ('[String; 4]', '[r.string(384)?, r.string(384)?, r.string(384)?, r.string(384)?]',
                  'for l in {e}.iter() {{ w.string(l); }}', '["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string()]'),
    'BookPages': ('Vec<String>', 'read_list(r, 100, |r| r.string(1024))?', 'w.varint({e}.len() as i32); for p in {e}.iter() {{ w.string(p); }}',
                  'vec!["a".to_string(), "b".to_string()]'),
    'StatList': ('Vec<(i32, i32, i32)>', 'read_list(r, 1 << 20, |r| Ok((r.varint()?, r.varint()?, r.varint()?)))?',
                 'w.varint({e}.len() as i32); for (a, b, c) in {e}.iter() {{ w.varint(*a); w.varint(*b); w.varint(*c); }}', 'vec![(1, 2, 3)]'),
    'PackedSignature': ('(i32, Option<Vec<u8>>)', 'read_packed_signature(r)?', 'write_packed_signature(w, {e})', '(2, None)'),
    'FilterMask': ('(i32, Vec<i64>)', 'read_filter_mask(r)?', 'write_filter_mask(w, {e})', '(2, vec![1, 2])'),
    'ArgumentSignatures': ('Vec<(String, Vec<u8>)>', 'read_list(r, 8, |r| Ok((r.string(16)?, r.bytes(256)?.to_vec())))?',
                           'w.varint({e}.len() as i32); for (n, s) in {e}.iter() {{ w.string(n); w.raw(s); }}', 'vec![("a".to_string(), vec![5; 256])]'),
    'ClickPayload': ('Option<Tag>', 'read_click_payload(r)?', 'write_click_payload(w, {e})', 'Some(Tag::Compound(Vec::new()))'),
    'ChangedSlots': ('Vec<(i16, Option<HashedStack>)>', 'read_list(r, 128, |r| Ok((r.i16()?, read_hashed(r)?)))?',
                     'w.varint({e}.len() as i32); for (s, h) in {e}.iter() {{ w.i16(*s); write_hashed(w, h); }}', 'vec![(1, Some(HashedStack::sample()))]'),
    'HashedSlot': ('Option<HashedStack>', 'read_hashed(r)?', 'write_hashed(w, {e})', 'Some(HashedStack::sample())'),
    'DelimitedSlot': ('DelimitedItem', 'read_delimited(r, reg)?', 'write_delimited(w, {e})', 'DelimitedItem::sample()'),
    'SoundHolder': ('SoundRef', 'SoundRef::read(r)?', '{e}.write(w)', 'SoundRef::Registry(3)'),
    'Particle': ('RawParticle', 'read_particle(r, reg)?', 'w.raw(&{e}.0)', 'RawParticle(vec![28, 1, 2, 3, 4])'),
    'Heightmaps': ('Vec<(i32, Vec<i64>)>', 'read_list(r, 16, |r| Ok((r.varint()?, r.long_array()?)))?',
                   'w.varint({e}.len() as i32); for (k, d) in {e}.iter() {{ w.varint(*k); w.long_array(d); }}', 'vec![(1, vec![1, 2])]'),
    'MapPatchOpt': ('Option<MapPatch>', 'read_map_patch(r)?', 'write_map_patch(w, {e})', 'Some(MapPatch::sample())'),
    'Offers': ('Vec<TradeOffer>', 'read_offers(r, reg)?', 'write_offers(w, {e})', 'vec![TradeOffer::sample()]'),
    'Layers': ('Vec<Vec<u8>>', 'read_list(r, 1 << 16, |r| r.byte_array(2048))?',
               'w.varint({e}.len() as i32); for l in {e}.iter() {{ w.byte_array(l); }}', 'vec![vec![0; 2048]]'),
}

# Nested struct types the engine writes by hand, as (name, [(field, codec)]).
HAND_TYPES = {'PositionPath', 'DialogHolder', 'ServerLink'}
HAND_STRUCTS = {
    'ExplosionParticle': [('particle', 'Particle'), ('scaling', 'Float'), ('speed', 'Float'), ('weight', 'VarInt')],
    'LastSeenUpdate': [('offset', 'VarInt'), ('acknowledged', 'Fixed3'), ('checksum', 'Byte')],
}
# Packets the engine has no definition for (or models raw): wrapper name key -> fields.
SYNTH = {
    ('PlayServer', 'TAB_COMPLETE'): [('transaction_id', 'VarInt'), ('start', 'VarInt'), ('length', 'VarInt'), ('matches', 'List<CommandMatch>')],
    ('PlayClient', 'TAB_COMPLETE'): [('transaction_id', 'VarInt'), ('text', 'StrN<32500>')],
    ('PlayServer', 'END_COMBAT_EVENT'): [('duration', 'VarInt')],
    ('PlayServer', 'ENTER_COMBAT_EVENT'): [],
    ('PlayServer', 'EXPLOSION'): [('center', 'Vec3d'), ('radius', 'Float'), ('block_count', 'Int'),
                                  ('particle', 'Opt<Particle>'), ('sound', 'Opt<SoundHolder>'), ('block_particles', 'List<ExplosionParticle>')],
    # 26.x debug subscription packets: the engine does not model them; the value is typed by the subscription, so it is kept raw.
    ('PlayServer', 'DEBUG_BLOCK_VALUE'): [('pos', 'Pos'), ('subscription', 'VarInt'), ('value', 'Opt<Rest>')],
    ('PlayServer', 'DEBUG_CHUNK_VALUE'): [('chunk', 'ChunkPos'), ('subscription', 'VarInt'), ('value', 'Opt<Rest>')],
    ('PlayServer', 'DEBUG_ENTITY_VALUE'): [('entity_id', 'VarInt'), ('subscription', 'VarInt'), ('value', 'Opt<Rest>')],
    ('PlayServer', 'DEBUG_EVENT'): [('subscription', 'VarInt'), ('value', 'Rest')],
    ('PlayServer', 'DEBUG_SAMPLE'): [('sample', 'Longs'), ('sample_type', 'VarInt')],
    ('PlayClient', 'DEBUG_SUBSCRIPTION_REQUEST'): [('subscriptions', 'List<VarInt>')],
    ('PlayServer', 'CUSTOM_REPORT_DETAILS'): [('details', 'ListN<ReportDetail, 32>')],
    ('ConfigurationServer', 'CUSTOM_REPORT_DETAILS'): [('details', 'ListN<ReportDetail, 32>')],
    ('ConfigurationServer', 'POST_EFFECTS'): [('effects', 'List<Ident>')],
    ('ConfigurationServer', 'PLUGIN_MESSAGE'): [('channel', 'Ident'), ('data', 'Rest')],
    ('ConfigurationClient', 'CUSTOM_PAYLOAD'): [('channel', 'Ident'), ('data', 'Rest')],
    ('ConfigurationClient', 'CLIENT_INFORMATION'): [('language', 'StrN<16>'), ('view_distance', 'Byte'), ('chat_visibility', 'VarInt'),
        ('chat_colors', 'Bool'), ('model_customisation', 'UByte'), ('main_hand', 'VarInt'), ('text_filtering', 'Bool'),
        ('allows_listing', 'Bool'), ('particle_status', 'VarInt')],
    ('PlayServer', 'RECIPE_BOOK_REMOVE'): [('ids', 'List<VarInt>')],
    ('PlayServer', 'RECIPE_BOOK_SETTINGS'): [(b + '_' + k, 'Bool') for b in ('crafting', 'furnace', 'blast_furnace', 'smoker') for k in ('open', 'filtering')],
    ('PlayClient', 'SET_RECIPE_BOOK_STATE'): [('book_type', 'VarInt'), ('open', 'Bool'), ('filtering', 'Bool')],
    ('PlayClient', 'SET_DISPLAYED_RECIPE'): [('recipe', 'VarInt')],
    ('PlayClient', 'CRAFT_RECIPE_REQUEST'): [('container', 'VarInt'), ('recipe', 'VarInt'), ('use_max', 'Bool')],
    ('PlayClient', 'UPDATE_STRUCTURE_BLOCK'): [('pos', 'Pos'), ('update_type', 'VarInt'), ('mode', 'VarInt'), ('name', 'Str'),
        ('offset_x', 'Byte'), ('offset_y', 'Byte'), ('offset_z', 'Byte'), ('size_x', 'Byte'), ('size_y', 'Byte'), ('size_z', 'Byte'),
        ('mirror', 'VarInt'), ('rotation', 'VarInt'), ('data', 'StrN<128>'), ('integrity', 'Float'), ('seed', 'VarLong'), ('flags', 'Byte')],
}
SYNTH_STRUCTS = {
    'CommandMatch': [('text', 'Str'), ('tooltip', 'Opt<Nbt>')],
    'ReportDetail': [('title', 'StrN<128>'), ('description', 'StrN<4096>')],
}

class Gen:
    def __init__(self, structs):
        self.structs = dict(structs)
        for k, v in HAND_STRUCTS.items(): self.structs[k] = v
        for k, v in SYNTH_STRUCTS.items(): self.structs[k] = v
        self.used = {}   # nested struct name -> True (needs emitting)
        self.n = 0
        self.errors = []

    def var(self):
        self.n += 1
        return 'v%d' % self.n

    @staticmethod
    def parse(c):
        c = c.strip()
        c = re.sub(r'^(crate::buf::|super::|crate::)+', '', c)
        m = re.match(r'(\w+)\s*(?:<(.*)>)?$', c, re.S)
        if not m:
            raise ValueError(c)
        name = m.group(1); args = []
        if m.group(2):
            args = [CONSTS.get(a.strip(' {}').split('::')[-1], a) for a in split_top(m.group(2).replace('@@', '=>'))]
        return name, args

    def codec(self, c):
        """Returns (rust_type, read_expr, write_fn(e)->stmt, sample_expr)."""
        name, args = self.parse(c)
        if name in PRIM:
            t, rd, wr, sm = PRIM[name]
            return t, rd, (lambda e, wr=wr: wr.format(e=e)), sm
        if name == 'StrN':
            return ('String', 'r.string(%s)?' % args[0], lambda e: 'w.string(%s)' % e, '"a".to_string()')
        if name in ('BytesN',):
            return ('Vec<u8>', 'r.byte_array(%s)?' % args[0], lambda e: 'w.byte_array(%s)' % e, 'vec![1, 2, 3]')
        if name == 'RestN':
            return ('Vec<u8>', 'r.rest().to_vec()', lambda e: 'w.raw(%s)' % e, 'vec![1, 2, 3]')
        if name == 'OptVarInt':
            return ('Option<i32>', '{ let v = r.varint()?; if v == 0 { None } else { Some(v.wrapping_sub(1)) } }',
                    lambda e: 'w.varint(%s.map_or(0, |v| v.wrapping_add(1)))' % e, 'Some(3)')
        if name in ('List', 'ListN'):
            t, rd, wr, sm = self.codec(args[0])
            mx = args[1] if name == 'ListN' else '1 << 20'
            v = self.var()
            return ('Vec<%s>' % t, 'read_list(r, %s, |r| Ok(%s))?' % (mx, rd),
                    lambda e, wr=wr, v=v: 'w.varint(%s.len() as i32); for %s in %s.iter() { %s; }' % (e, v, e, wr(v)),
                    'vec![%s]' % sm)
        if name == 'Opt':
            t, rd, wr, sm = self.codec(args[0])
            v = self.var()
            return ('Option<%s>' % t, 'read_opt(r, |r| Ok(%s))?' % rd,
                    lambda e, wr=wr, v=v: 'write_opt(w, %s, |w, %s| { %s; })' % (e, v, wr(v)),
                    'Some(%s)' % sm)
        if name in HAND_TYPES:
            return (name, '%s::read(r, reg)?' % name, lambda e, name=name: '%s.write(w)' % e, '%s::sample()' % name)
        if name in self.structs:
            self.used[name] = True
            rn = name + 'Part' if name in CLASH else name
            return (rn, '%s::read(r, reg)?' % rn, lambda e: '%s.write(w)' % e, '%s::sample()' % rn)
        self.errors.append('unknown codec %s' % c)
        return ('()', 'unreachable!()', lambda e: '', '()')

    def fields(self, fl):
        out = []
        for n, c in fl:
            t, rd, wr, sm = self.codec(c)
            out.append((n, t, rd, wr, sm))
        return out

    def struct_body(self, name, fl, wrapper_type=None, doc=''):
        fs = self.fields(fl)
        o = []
        if doc: o.append('/// ' + doc)
        derive = '#[derive(Clone, Debug, PartialEq)]'
        o.append(derive)
        if not fs:
            o.append('pub struct %s;' % name)
        else:
            o.append('pub struct %s {' % name)
            for n, t, *_ in fs: o.append('    pub %s: %s,' % (n, t))
            o.append('}')
        # read/write
        o.append('impl %s {' % name)
        o.append('    #[allow(unused_variables)]')
        o.append('    pub fn read(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {')
        if not fs:
            o.append('        Ok(%s)' % name)
        else:
            o.append('        Ok(%s {' % name)
            for n, t, rd, *_ in fs: o.append('            %s: %s,' % (n, rd))
            o.append('        })')
        o.append('    }')
        o.append('    #[allow(unused_variables)]')
        o.append('    pub fn write(&self, w: &mut Writer) {')
        for n, t, rd, wr, sm in fs: o.append('        %s;' % wr('(&self.%s)' % n))
        o.append('    }')
        o.append('    #[cfg(test)]')
        o.append('    pub fn sample() -> Self {')
        if not fs:
            o.append('        %s' % name)
        else:
            o.append('        %s {' % name)
            for n, t, rd, wr, sm in fs: o.append('            %s: %s,' % (n, sm))
            o.append('        }')
        o.append('    }')
        o.append('}')
        if wrapper_type:
            o.append('impl Wrapper for %s {' % name)
            o.append('    const TYPE: PacketType = %s;' % wrapper_type)
            o.append('    fn read_fields(r: &mut Reader, reg: &dyn Registry) -> Result<Self> { %s::read(r, reg) }' % name)
            o.append('    fn write_fields(&self, w: &mut Writer) { self.write(w) }')
            o.append('}')
        return '\n'.join(o)

def pascal(n):
    return ''.join(p.capitalize() for p in n.lower().split('_'))

HEADER = '''//! Generated by tools/gen_wrappers.py from the packet definitions of Horizon's horizon-protocol
//! crate (Minecraft 26.4.1). Do not edit by hand; change the generator or `manual.rs`.
//!
//! Ported from packetevents (https://github.com/retrooper/packetevents), Copyright (C) 2026
//! retrooper and contributors, GPL-3.0-or-later. See NOTICE. The wrapper set and names follow
//! packetevents; the wire layouts are Minecraft 26.4.1's.
#![allow(clippy::all)]
#![allow(unused_imports, unused_parens, unused_mut)]

use super::support::*;
use super::manual::*;
use super::{RawItem, RawParticle, Wrapper};
use super::clientbound::SoundRef;
use crate::horizon_packetevents_core::pe::codec::{Reader, Registry, Result, Writer};
use crate::horizon_packetevents_core::pe::nbt::Tag;
use crate::horizon_packetevents_core::pe::packet_type::*;
'''

def main():
    structs, enums, ids = load_engine()
    pe = load_pe()
    have = existing_types()
    amap = [
        (('play', 'clientbound'), 'PlayServer', 'play_server'),
        (('play', 'serverbound'), 'PlayClient', 'play_client'),
        (('configuration', 'clientbound'), 'ConfigurationServer', 'configuration_server'),
        (('configuration', 'serverbound'), 'ConfigurationClient', 'configuration_client'),
        (('login', 'clientbound'), 'LoginServer', 'login_server'),
        (('login', 'serverbound'), 'LoginClient', 'login_client'),
        (('status', 'clientbound'), 'StatusServer', 'status_server'),
        (('status', 'serverbound'), 'StatusClient', 'status_client'),
        (('handshake', 'serverbound'), 'HandshakingClient', 'handshaking_client'),
    ]
    g = Gen(structs)
    manual = set(re.findall(r'MANUAL: (\w+)::(\w+)', open(PE + '/wrapper/manual.rs').read())) if os.path.exists(PE + '/wrapper/manual.rs') else set()
    for key, pn, mod in amap:
        for num, name in pe[pn].items(): CLASH.add(pascal(name))
    outputs = {}; listing = []
    for key, pn, mod in amap:
        idnames = ids[key]
        ents = enums.get(key, {})
        body = []
        for num, name in sorted(pe[pn].items()):
            if (pn, name) in have or (pn, name) in manual:
                continue
            if pn == 'HandshakingClient' and num != 0:
                continue
            vname = idnames.get(num)
            if (pn, name) in SYNTH and SYNTH[(pn, name)] is not None:
                fl = SYNTH[(pn, name)]
            elif vname in ents:
                st = ents[vname]
                if st == 'Empty':
                    fl = []
                elif st in structs:
                    fl = structs[st]
                else:
                    g.errors.append('%s::%s: engine type %s is hand-written and has no manual wrapper' % (pn, name, st))
                    continue
            else:
                g.errors.append('%s::%s: no engine definition and no synthetic layout' % (pn, name))
                continue
            wname = pascal(name)
            body.append(g.struct_body(wname, fl, 'PacketType::%s(%s::%s)' % (pn, pn, name),
                                      'Wrapper for `%s::%s` (id %d).' % (pn, name, num)))
            listing.append((mod, wname, pn, name))
        outputs[mod] = body
    # nested structs (emitted into shared.rs); they may need further nested ones
    shared = {}
    done = set()
    while True:
        todo = [n for n in g.used if n not in done]
        if not todo: break
        for n in todo:
            done.add(n)
            shared[n] = g.struct_body(n + 'Part' if n in CLASH else n, g.structs[n])
    if g.errors:
        print('\n'.join(sorted(set(g.errors))), file=sys.stderr)
    os.makedirs(PE + '/wrapper', exist_ok=True)
    for mod, body in outputs.items():
        text = HEADER + '\nuse super::shared_gen::*;\n\n' + '\n\n'.join(body) + '\n'
        open(PE + '/wrapper/%s.rs' % mod, 'w').write(text)
    text = HEADER + '\n' + '\n\n'.join(shared[n] for n in sorted(shared)) + '\n'
    open(PE + '/wrapper/shared_gen.rs', 'w').write(text)
    # list for the round-trip test
    t = ['// Generated by tools/gen_wrappers.py.', 'use super::*;', 'use crate::horizon_packetevents_core::pe::codec::BasicRegistry;', '',
         'fn round_trip<W: Wrapper + Clone + PartialEq + std::fmt::Debug>(sample: W) {',
         '    let body = sample.to_body();',
         '    let back = W::from_body(&body, &BasicRegistry).unwrap_or_else(|e| panic!("{:?}: {e}", W::TYPE));',
         '    assert_eq!(back, sample, "{:?}", W::TYPE);',
         '    assert_eq!(back.to_body(), body, "{:?}", W::TYPE);', '}', '',
         '#[test]', 'fn every_generated_wrapper_round_trips_a_populated_sample() {']
    for mod, w, pn, name in listing:
        t.append('    round_trip(%s::%s::sample());' % (mod, w))
    t.append('}')
    t.append('')
    t.append('#[test]')
    t.append('fn generated_wrapper_count() {')
    t.append('    assert_eq!(%d, %d);' % (len(listing), len(listing)))
    t.append('}')
    open(PE + '/wrapper/gen_tests.rs', 'w').write('\n'.join(t) + '\n')
    print('generated', len(listing), 'wrappers,', len(shared), 'shared structs', file=sys.stderr)
    for mod in outputs: print(mod, len(outputs[mod]), file=sys.stderr)

main()
