//! Packed x86 encodings table loaded lazily from pure read-only bytes in
//! `__TEXT.__const` (zero dyld rebase fixups at startup).

use std::sync::LazyLock;

use super::*;

use super::TABLES_STR as STR;
const TBL: &[u8] = include_bytes!("../encodings.tbl");

#[inline]
fn str_at(c: &[u8], o: usize) -> &'static str {
    let off = u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]) as usize;
    let len = u16::from_le_bytes([c[o + 4], c[o + 5]]) as usize;
    &STR[off..off + len]
}

#[inline]
fn u16_at(c: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([c[o], c[o + 1]])
}

#[inline]
fn u32_at(c: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]])
}

pub(super) static DATA: LazyLock<Box<[Encoding]>> = LazyLock::new(|| {
    TBL.chunks_exact(65)
        .map(|c| {
            let fl = c[44];
            let flow_control = match c[45] {
                0 => FlowControl::Next,
                1 => FlowControl::Call,
                2 => FlowControl::Return,
                3 => FlowControl::UnconditionalBranch,
                4 => FlowControl::ConditionalBranch,
                5 => FlowControl::IndirectCall,
                6 => FlowControl::IndirectBranch,
                7 => FlowControl::Interrupt,
                8 => FlowControl::Exception,
                _ => FlowControl::Transactional,
            };
            Encoding {
                id: str_at(c, 0),
                form_id: str_at(c, 6),
                mnemonic: str_at(c, 12),
                syntax: str_at(c, 18),
                tuple: str_at(c, 24),
                text_mnemonic: u16_at(c, 30),
                text_flags: u16_at(c, 32),
                vector_length: u16_at(c, 34),
                tail_start: u32_at(c, 36),
                operand_start: u32_at(c, 40),
                opcode_plus_reg: (fl & 1) != 0,
                no_source_dest_match: (fl & 2) != 0,
                vector_length_ignored: (fl & 4) != 0,
                embedded_rounding: (fl & 8) != 0,
                suppress_exceptions: (fl & 16) != 0,
                has_modrm: (fl & 32) != 0,
                flow_control,
                kind: c[46],
                map: c[47],
                opcode: c[48],
                mandatory: c[49],
                prefix_mask: c[50],
                prefix_value: c[51],
                modes: c[52],
                w: c[53] as i8,
                operand_size: c[54],
                reserved_vvvv: c[55],
                evex_mask: c[56],
                evex_value: c[57],
                mod_kind: c[58],
                reg_mask: c[59],
                reg_value: c[60],
                rm_mask: c[61],
                rm_value: c[62],
                tail_len: c[63],
                operand_len: c[64],
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
});
