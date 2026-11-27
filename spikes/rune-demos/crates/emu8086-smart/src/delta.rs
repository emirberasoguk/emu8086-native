use emu8086_core::types::{flag_masks, RegisterState};
use serde::Serialize;

use crate::i18n::Locale;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepDelta {
    pub changed_regs: Vec<(&'static str, u16, u16)>,
    pub changed_flags: Vec<(&'static str, bool, &'static str)>,
}

impl StepDelta {
    pub fn is_empty(&self) -> bool {
        self.changed_regs.is_empty() && self.changed_flags.is_empty()
    }
}

fn flag_reason(name: &str, new_val: bool, locale: Locale) -> &'static str {
    match (name, new_val, locale) {
        ("CF", true, Locale::Tr) => "Elde / borç oluştu (Carry Flag = 1)",
        ("CF", false, Locale::Tr) => "Elde / borç temizlendi (Carry Flag = 0)",
        ("CF", true, Locale::En) => "Carry or borrow occurred (CF = 1)",
        ("CF", false, Locale::En) => "Carry or borrow cleared (CF = 0)",

        ("PF", true, Locale::Tr) => "Alt baytta çift sayıda 1 biti (PF = 1)",
        ("PF", false, Locale::Tr) => "Alt baytta tek sayıda 1 biti (PF = 0)",
        ("PF", true, Locale::En) => "Even number of 1-bits in low byte (PF = 1)",
        ("PF", false, Locale::En) => "Odd number of 1-bits in low byte (PF = 0)",

        ("AF", true, Locale::Tr) => "Alt 4 bitte BCD elde/borç oluştu (AF = 1)",
        ("AF", false, Locale::Tr) => "Alt 4 bit BCD elde temizlendi (AF = 0)",
        ("AF", true, Locale::En) => "Auxiliary nibble carry/borrow (AF = 1)",
        ("AF", false, Locale::En) => "Auxiliary carry cleared (AF = 0)",

        ("ZF", true, Locale::Tr) => "İşlem sonucu sıfır (Zero Flag = 1)",
        ("ZF", false, Locale::Tr) => "İşlem sonucu sıfır değil (Zero Flag = 0)",
        ("ZF", true, Locale::En) => "Result is zero (ZF = 1)",
        ("ZF", false, Locale::En) => "Result is non-zero (ZF = 0)",

        ("SF", true, Locale::Tr) => "Sonuç negatif / işaret biti 1 (SF = 1)",
        ("SF", false, Locale::Tr) => "Sonuç pozitif veya sıfır (SF = 0)",
        ("SF", true, Locale::En) => "Result is negative / sign bit set (SF = 1)",
        ("SF", false, Locale::En) => "Result is non-negative (SF = 0)",

        ("TF", true, Locale::Tr) => "Tek adım izleme etkin (TF = 1)",
        ("TF", false, Locale::Tr) => "Tek adım izleme devre dışı (TF = 0)",
        ("TF", true, Locale::En) => "Single-step trap enabled (TF = 1)",
        ("TF", false, Locale::En) => "Single-step trap disabled (TF = 0)",

        ("IF", true, Locale::Tr) => "Donanım kesmeleri açık (IF = 1)",
        ("IF", false, Locale::Tr) => "Donanım kesmeleri maskeli (IF = 0)",
        ("IF", true, Locale::En) => "Hardware interrupts enabled (IF = 1)",
        ("IF", false, Locale::En) => "Hardware interrupts masked (IF = 0)",

        ("DF", true, Locale::Tr) => "Dizi işlemleri geri yönde (DF = 1)",
        ("DF", false, Locale::Tr) => "Dizi işlemleri ileri yönde (DF = 0)",
        ("DF", true, Locale::En) => "String ops auto-decrement (DF = 1)",
        ("DF", false, Locale::En) => "String ops auto-increment (DF = 0)",

        ("OF", true, Locale::Tr) => "İşaretli taşma oluştu (OF = 1)",
        ("OF", false, Locale::Tr) => "İşaretli taşma yok (OF = 0)",
        ("OF", true, Locale::En) => "Signed overflow occurred (OF = 1)",
        ("OF", false, Locale::En) => "No signed overflow (OF = 0)",

        _ => "",
    }
}

pub fn diff_regs(prev: &RegisterState, curr: &RegisterState, locale: Locale) -> StepDelta {
    let regs: [(&'static str, u16, u16); 13] = [
        ("AX", prev.ax, curr.ax),
        ("BX", prev.bx, curr.bx),
        ("CX", prev.cx, curr.cx),
        ("DX", prev.dx, curr.dx),
        ("SP", prev.sp, curr.sp),
        ("BP", prev.bp, curr.bp),
        ("SI", prev.si, curr.si),
        ("DI", prev.di, curr.di),
        ("CS", prev.cs, curr.cs),
        ("DS", prev.ds, curr.ds),
        ("ES", prev.es, curr.es),
        ("SS", prev.ss, curr.ss),
        ("IP", prev.ip, curr.ip),
    ];

    let changed_regs = regs
        .into_iter()
        .filter(|(_, old, new)| old != new)
        .collect();

    let flags: [(&'static str, u16); 9] = [
        ("CF", flag_masks::CF),
        ("PF", flag_masks::PF),
        ("AF", flag_masks::AF),
        ("ZF", flag_masks::ZF),
        ("SF", flag_masks::SF),
        ("TF", flag_masks::TF),
        ("IF", flag_masks::IF),
        ("DF", flag_masks::DF),
        ("OF", flag_masks::OF),
    ];

    let mut changed_flags = Vec::new();
    for (name, mask) in flags {
        let old_set = (prev.flags & mask) != 0;
        let new_set = (curr.flags & mask) != 0;
        if old_set != new_set {
            changed_flags.push((name, new_set, flag_reason(name, new_set, locale)));
        }
    }

    StepDelta {
        changed_regs,
        changed_flags,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs_registers_and_flags_with_reasons() {
        let prev = RegisterState::default();
        let mut curr = prev;
        curr.ax = 0x1234;
        curr.ip = prev.ip + 3;
        curr.flags |= flag_masks::ZF | flag_masks::CF;

        let delta_en = diff_regs(&prev, &curr, Locale::En);
        assert_eq!(delta_en.changed_regs.len(), 2);
        assert_eq!(delta_en.changed_regs[0], ("AX", 0, 0x1234));
        assert_eq!(delta_en.changed_regs[1], ("IP", 0x0100, 0x0103));
        assert_eq!(delta_en.changed_flags.len(), 2);
        assert_eq!(delta_en.changed_flags[0].0, "CF");
        assert!(delta_en.changed_flags[0].1);
        assert!(delta_en.changed_flags[0].2.contains("Carry"));

        let delta_tr = diff_regs(&prev, &curr, Locale::Tr);
        assert!(delta_tr.changed_flags[1].2.contains("sıfır"));
    }

    #[test]
    fn empty_delta_when_identical() {
        let reg = RegisterState::default();
        let delta = diff_regs(&reg, &reg, Locale::En);
        assert!(delta.is_empty());
    }
}
