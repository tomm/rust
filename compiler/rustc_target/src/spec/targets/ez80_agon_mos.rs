//! Agon Light (eZ80 CPU) running MOS, with programs executing in eZ80 ADL mode: 24-bit flat
//! addresses, so `usize`/`isize` and pointers are 24 bits wide.
//!
//! Code generation uses the (e)Z80 LLVM backend from CE-Programming's llvm-project fork, which
//! only emits assembly; object files are produced by running the eZ80 GNU assembler from the
//! AgonDev toolchain (`ez80-none-elf-as`).
//!
//! C `int` is 24 bits on this platform, so `core::ffi::c_int`/`c_uint` are aliases of
//! `isize`/`usize` here (the only 24-bit Rust integers).
//!
//! Programs link against AgonDev's `linker.conf` and `libagon.a` (startup code, `exit`, libc,
//! runtime helpers). The `agon-mos` crate puts their directories on the link search path.

use crate::spec::{
    Arch, Cc, LinkerFlavor, Lld, Os, PanicStrategy, RelocModel, StdCrate, StdSupport, Target,
    TargetMetadata, TargetOptions, cvs,
};

pub(crate) fn target() -> Target {
    Target {
        arch: Arch::Ez80,
        metadata: TargetMetadata {
            description: Some("Agon Light MOS, eZ80 in ADL (24-bit) mode".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
            standard_library_support: StdSupport::from_crate(StdCrate::Core),
        },
        // Must match `computeZ80DataLayout` for a 24-bit eZ80 triple in LLVM.
        data_layout: "e-m:z-p:24:8-p1:16:8-p2:8:8-p3:16:8-p4:24:8-i16:8-i24:8-i32:8-i48:8-i64:8-i96:8-f32:8-f64:8-a:8-n8:16:24-S8".into(),
        llvm_target: "ez80-none-elf".into(),
        pointer_width: 24,
        options: TargetOptions {
            os: Os::Other("mos".into()),
            vendor: "agon".into(),
            cpu: "ez80".into(),
            c_int_width: 24,
            exe_suffix: ".elf".into(),
            linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::No),
            linker: Some("ez80-none-elf-ld".into()),
            pre_link_args: TargetOptions::link_args(
                LinkerFlavor::Gnu(Cc::No, Lld::No),
                &[
                    // AgonDev's memory layout (RAM_START/RAM_SIZE as in AgonDev's
                    // makefile.inc). A program can pass its own --defsym with `-C link-arg`,
                    // which comes later on the link line and wins.
                    "--defsym=RAM_START=0x40000",
                    "--defsym=RAM_SIZE=0x70000",
                    "--defsym=_has_exit_handler=0",
                    // AgonDev's startup code reaches its exit path (.fini: ___exithl ->
                    // _exit -> __Exit, which restores SP/IY and returns to MOS with main's
                    // HL) by falling through from `call _main`. Nothing references it unless
                    // the program calls exit(), so --gc-sections would drop it.
                    "--undefined=_exit",
                    "--no-warn-rwx-segments",
                ],
            ),
            post_link_args: TargetOptions::link_args(
                LinkerFlavor::Gnu(Cc::No, Lld::No),
                &[
                    // AgonDev's linker script: after the -L options (ld looks for it when it
                    // reads the option), which include agon-mos's search path for it.
                    "-Tlinker.conf",
                    // Last on the link line, after the program's own archives (agon-mos's
                    // helpers must win over libagon.a's) and compiler_builtins, which also
                    // calls its helpers.
                    "-lagon",
                ],
            ),
            external_assembler: cvs!["ez80-none-elf-as", "-march=ez80+full"],
            llvm_args: cvs!["-z80-gas-style"],
            max_atomic_width: Some(0),
            atomic_cas: false,
            singlethread: true,
            panic_strategy: PanicStrategy::Abort,
            relocation_model: RelocModel::Static,
            trap_unreachable: false,
            emit_debug_gdb_scripts: false,
            eh_frame_header: false,
            generate_arange_section: false,
            default_codegen_units: Some(1),
            ..
        },
    }
}
