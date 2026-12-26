//! The entries of the variadic routines in the 64-bit build.
//!
//! The engine's text routines read their arguments as the dwords the caller pushed. A 64-bit caller passes 8 bytes per
//! argument, the first four in registers: each entry here writes the registers to their places in the caller's frame,
//! copies the low dword of every argument to one list and calls the Rust routine with it. (A double or a 64-bit integer
//! must be passed as its two dwords: engenharia-reversa/conferir_abi64.py finds a caller that does not.)

/// The arguments an entry copies: the longest list is `gui_add_text_area`'s 35.
const WORDS: usize = 48;

unsafe fn words(slots: *const u64) -> [u32; WORDS] {
    core::array::from_fn(|k| *slots.add(k) as u32)
}

macro_rules! variadic_entry {
    ($name:ident, |$w:ident| $body:expr) => {
        #[unsafe(naked)]
        pub unsafe extern "C" fn $name() {
            unsafe extern "C" fn body(slots: *const u64) -> u32 {
                let $w = words(slots);
                ($body) as u32
            }
            core::arch::naked_asm!(
                "mov qword ptr [rsp + 8], rcx",
                "mov qword ptr [rsp + 16], rdx",
                "mov qword ptr [rsp + 24], r8",
                "mov qword ptr [rsp + 32], r9",
                "lea rcx, [rsp + 8]",
                "sub rsp, 40",
                "call {body}",
                "add rsp, 40",
                "ret",
                body = sym body,
            )
        }
    };
}

variadic_entry!(sprintf, |w| crate::vc6print::vsprintf(w[0], w[1], w[2..].as_ptr() as u32));
variadic_entry!(fprintf, |w| crate::vc6stdio::vfprintf(w[0], w[1], w[2..].as_ptr() as u32));
variadic_entry!(sscanf, |w| crate::vc6crt::sscanf_v(w[0], w[1], w[2..].as_ptr() as u32));
variadic_entry!(spawnlp, |w| crate::vc6spawn::spawnvp(w[0] as i32, w[1], w[2..].as_ptr() as u32));
variadic_entry!(langlib_sprintf, |w| crate::motor::langlib_sprintf(w[0], w[1], *(w[2..].as_ptr() as *const crate::motor::LanglibArgs)));
variadic_entry!(gui_add_text_area, |w| crate::motor::gui_add_text_area(*(w.as_ptr() as *const crate::motor::GuiTextAreaArgs)));
