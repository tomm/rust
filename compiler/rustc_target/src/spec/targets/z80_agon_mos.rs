//! Agon Light (eZ80 CPU) running MOS, with programs executing in eZ80 "Z80 mode"
//! (16-bit addresses relative to MBASE), as flagged in the MOS executable header.
//!
//! Code generation uses the (e)Z80 LLVM backend from CE-Programming's llvm-project
//! fork, which only emits assembly; object files are produced by running the
//! eZ80 GNU assembler from the AgDev toolchain (`ez80-none-elf-as`).

use crate::spec::{
    Arch, Cc, LinkerFlavor, Lld, Os, PanicStrategy, RelocModel, StdCrate, StdSupport, Target,
    TargetMetadata, TargetOptions, cvs,
};

pub(crate) fn target() -> Target {
    Target {
        arch: Arch::Z80,
        metadata: TargetMetadata {
            description: Some("Agon Light MOS, eZ80 in Z80 (16-bit) mode".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
            standard_library_support: StdSupport::from_crate(StdCrate::Core),
        },
        // Must match `computeZ80DataLayout` for a 16-bit Z80 triple in LLVM.
        data_layout: "e-m:z-p:16:8-p2:8:8-p3:16:8-i16:8-i24:8-i32:8-i48:8-i64:8-i96:8-f32:8-f64:8-a:8-n8:16-S16".into(),
        llvm_target: "z80-none-elf".into(),
        pointer_width: 16,
        options: TargetOptions {
            os: Os::Other("mos".into()),
            vendor: "agon".into(),
            // The eZ80 executes all documented Z80 instructions plus eZ80 extensions (MLT, LEA,
            // ...) in Z80 mode, but not the undocumented Z80 ones (SLL, ...).
            cpu: "ez80".into(),
            c_int_width: 16,
            exe_suffix: ".elf".into(),
            linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::No),
            linker: Some("ez80-none-elf-ld".into()),
            external_assembler: cvs!["ez80-none-elf-as", "-march=ez80"],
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
