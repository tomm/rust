//! Inline assembly for the Z80 and the eZ80 (`Arch::Z80`, `Arch::Ez80`).
//!
//! In ADL mode (`Arch::Ez80`) the register pairs are 24 bits wide; `usize` and pointers go
//! in them whole. The assembler takes `hl` for the full 24-bit register there, so register
//! operands are printed by their pair name in both modes.

use std::fmt;

use rustc_span::Symbol;

use super::{InlineAsmArch, InlineAsmType, ModifierInfo};

def_reg_class! {
    Z80 Z80InlineAsmRegClass {
        reg,
        reg_pair,
        reg_index,
    }
}

impl Z80InlineAsmRegClass {
    pub fn valid_modifiers(self, _arch: super::InlineAsmArch) -> &'static [char] {
        &[]
    }

    pub fn suggest_class(self, _arch: InlineAsmArch, _ty: InlineAsmType) -> Option<Self> {
        None
    }

    pub fn suggest_modifier(
        self,
        _arch: InlineAsmArch,
        _ty: InlineAsmType,
    ) -> Option<ModifierInfo> {
        None
    }

    pub fn default_modifier(self, _arch: InlineAsmArch) -> Option<ModifierInfo> {
        None
    }

    pub fn supported_types(
        self,
        arch: InlineAsmArch,
    ) -> &'static [(InlineAsmType, Option<Symbol>)] {
        match (self, arch) {
            (Self::reg, _) => types! { _: I8; },
            (Self::reg_pair | Self::reg_index, InlineAsmArch::Ez80) => types! { _: I16, I24; },
            (Self::reg_pair | Self::reg_index, _) => types! { _: I16; },
        }
    }
}

// IX is the frame pointer and always reserved by the backend (Z80RegisterInfo.cpp).
def_regs! {
    Z80 Z80InlineAsmReg Z80InlineAsmRegClass {
        a: reg = ["a"],
        b: reg = ["b"],
        c: reg = ["c"],
        d: reg = ["d"],
        e: reg = ["e"],
        h: reg = ["h"],
        l: reg = ["l"],
        bc: reg_pair = ["bc"],
        de: reg_pair = ["de"],
        hl: reg_pair = ["hl"],
        iy: reg_index = ["iy"],

        #error = ["ix"] =>
            "the frame pointer cannot be used as an operand for inline asm",
        #error = ["sp"] =>
            "the stack pointer cannot be used as an operand for inline asm",
        #error = ["pc"] =>
            "the program counter cannot be used as an operand for inline asm",
        #error = ["f", "af"] =>
            "the flags register cannot be used as an operand for inline asm",
        #error = ["ixh", "ixl", "iyh", "iyl"] =>
            "halves of the index registers cannot be used as operands for inline asm",
    }
}

impl Z80InlineAsmReg {
    pub fn emit(
        self,
        out: &mut dyn fmt::Write,
        _arch: InlineAsmArch,
        _modifier: Option<char>,
    ) -> fmt::Result {
        out.write_str(self.name())
    }

    pub fn overlapping_regs(self, mut cb: impl FnMut(Z80InlineAsmReg)) {
        cb(self);
        macro_rules! pairs {
            ($($pair:ident: $hi:ident $lo:ident,)*) => {
                match self {
                    $(
                        Self::$pair => {
                            cb(Self::$hi);
                            cb(Self::$lo);
                        }
                        Self::$hi | Self::$lo => cb(Self::$pair),
                    )*
                    _ => {}
                }
            };
        }
        pairs! {
            bc: b c,
            de: d e,
            hl: h l,
        }
    }
}
