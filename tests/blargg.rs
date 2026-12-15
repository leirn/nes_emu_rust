//! blargg's test ROMs (https://github.com/christopherpow/nes-test-roms)
//!
//! ROMs are not stored in the repository: run `tests/download_test_roms.sh` first.
//! Each ROM reports its result in cartridge RAM at $6000 (see `NesEmulator::run_test_rom`).
//!
//! Tests that do not pass yet are `#[ignore]`d with the reason, so that
//! `cargo test -- --ignored` shows the remaining work.

use nes_emu_rust::nes_emulator::NesEmulator;
use std::path::Path;
use std::sync::Mutex;

/// SDL can only be initialised once at a time: test ROMs run one after the other
static SDL_LOCK: Mutex<()> = Mutex::new(());

/// Emulated time limit for a single ROM (60 frames per second)
const MAX_FRAMES: u32 = 60 * 60;

fn run(rom: &str) {
    let path = format!("tests/roms/{}.nes", rom);
    assert!(
        Path::new(&path).exists(),
        "{} is missing: run tests/download_test_roms.sh",
        path
    );
    // A failed test poisons the lock, which is harmless here
    let _guard = SDL_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut emulator = NesEmulator::new(path);
    match emulator.run_test_rom(MAX_FRAMES) {
        Ok(message) => println!("{}: {}", rom, message),
        Err(error) => panic!("{} failed: {}", rom, error),
    }
}

macro_rules! blargg_test {
    ($name:ident, $rom:literal) => {
        #[test]
        fn $name() {
            run($rom);
        }
    };
    ($name:ident, $rom:literal, ignore = $reason:literal) => {
        #[test]
        #[ignore = $reason]
        fn $name() {
            run($rom);
        }
    };
}

blargg_test!(
    instr_test_v5_01_basics,
    "instr_test-v5/rom_singles/01-basics"
);
blargg_test!(
    instr_test_v5_02_implied,
    "instr_test-v5/rom_singles/02-implied"
);
blargg_test!(
    instr_test_v5_03_immediate,
    "instr_test-v5/rom_singles/03-immediate",
    ignore = "unofficial immediate opcodes (ANC, ALR, ARR, XAA, AXS...) not implemented"
);
blargg_test!(
    instr_test_v5_04_zero_page,
    "instr_test-v5/rom_singles/04-zero_page"
);
blargg_test!(instr_test_v5_05_zp_xy, "instr_test-v5/rom_singles/05-zp_xy");
blargg_test!(
    instr_test_v5_06_absolute,
    "instr_test-v5/rom_singles/06-absolute"
);
blargg_test!(
    instr_test_v5_07_abs_xy,
    "instr_test-v5/rom_singles/07-abs_xy",
    ignore = "unofficial opcodes SHY, SHX, TAS, LAS, AHX not implemented"
);
blargg_test!(instr_test_v5_08_ind_x, "instr_test-v5/rom_singles/08-ind_x");
blargg_test!(instr_test_v5_09_ind_y, "instr_test-v5/rom_singles/09-ind_y");
blargg_test!(
    instr_test_v5_10_branches,
    "instr_test-v5/rom_singles/10-branches"
);
blargg_test!(instr_test_v5_11_stack, "instr_test-v5/rom_singles/11-stack");
blargg_test!(
    instr_test_v5_12_jmp_jsr,
    "instr_test-v5/rom_singles/12-jmp_jsr"
);
blargg_test!(instr_test_v5_13_rts, "instr_test-v5/rom_singles/13-rts");
blargg_test!(instr_test_v5_14_rti, "instr_test-v5/rom_singles/14-rti");
blargg_test!(instr_test_v5_15_brk, "instr_test-v5/rom_singles/15-brk");
blargg_test!(
    instr_test_v5_16_special,
    "instr_test-v5/rom_singles/16-special"
);
blargg_test!(
    instr_timing_1_instr_timing,
    "instr_timing/rom_singles/1-instr_timing",
    ignore = "cycle timing needs a cycle accurate CPU (#21) and the APU (#3)"
);
blargg_test!(
    instr_timing_2_branch_timing,
    "instr_timing/rom_singles/2-branch_timing",
    ignore = "cycle timing needs a cycle accurate CPU (#21) and the APU (#3)"
);
blargg_test!(
    instr_misc_01_abs_x_wrap,
    "instr_misc/rom_singles/01-abs_x_wrap"
);
blargg_test!(
    instr_misc_02_branch_wrap,
    "instr_misc/rom_singles/02-branch_wrap"
);
blargg_test!(
    instr_misc_03_dummy_reads,
    "instr_misc/rom_singles/03-dummy_reads",
    ignore = "dummy reads not emulated, needs a cycle accurate CPU (#21)"
);
blargg_test!(
    instr_misc_04_dummy_reads_apu,
    "instr_misc/rom_singles/04-dummy_reads_apu",
    ignore = "dummy reads not emulated, needs a cycle accurate CPU (#21)"
);
blargg_test!(
    cpu_interrupts_v2_1_cli_latency,
    "cpu_interrupts_v2/rom_singles/1-cli_latency",
    ignore = "APU frame IRQ not implemented yet (#3)"
);
blargg_test!(
    cpu_interrupts_v2_2_nmi_and_brk,
    "cpu_interrupts_v2/rom_singles/2-nmi_and_brk",
    ignore = "interrupt timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    cpu_interrupts_v2_3_nmi_and_irq,
    "cpu_interrupts_v2/rom_singles/3-nmi_and_irq",
    ignore = "interrupt timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    cpu_interrupts_v2_4_irq_and_dma,
    "cpu_interrupts_v2/rom_singles/4-irq_and_dma",
    ignore = "interrupt timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    cpu_interrupts_v2_5_branch_delays_irq,
    "cpu_interrupts_v2/rom_singles/5-branch_delays_irq",
    ignore = "interrupt timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    ppu_vbl_nmi_01_vbl_basics,
    "ppu_vbl_nmi/rom_singles/01-vbl_basics"
);
blargg_test!(
    ppu_vbl_nmi_02_vbl_set_time,
    "ppu_vbl_nmi/rom_singles/02-vbl_set_time",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    ppu_vbl_nmi_03_vbl_clear_time,
    "ppu_vbl_nmi/rom_singles/03-vbl_clear_time"
);
blargg_test!(
    ppu_vbl_nmi_04_nmi_control,
    "ppu_vbl_nmi/rom_singles/04-nmi_control",
    ignore = "NMI when enabling it during VBL not emulated"
);
blargg_test!(
    ppu_vbl_nmi_05_nmi_timing,
    "ppu_vbl_nmi/rom_singles/05-nmi_timing",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    ppu_vbl_nmi_06_suppression,
    "ppu_vbl_nmi/rom_singles/06-suppression",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    ppu_vbl_nmi_07_nmi_on_timing,
    "ppu_vbl_nmi/rom_singles/07-nmi_on_timing",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    ppu_vbl_nmi_08_nmi_off_timing,
    "ppu_vbl_nmi/rom_singles/08-nmi_off_timing",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    ppu_vbl_nmi_09_even_odd_frames,
    "ppu_vbl_nmi/rom_singles/09-even_odd_frames"
);
blargg_test!(
    ppu_vbl_nmi_10_even_odd_timing,
    "ppu_vbl_nmi/rom_singles/10-even_odd_timing",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    apu_test_1_len_ctr,
    "apu_test/rom_singles/1-len_ctr",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_2_len_table,
    "apu_test/rom_singles/2-len_table",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_3_irq_flag,
    "apu_test/rom_singles/3-irq_flag",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_4_jitter,
    "apu_test/rom_singles/4-jitter",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_5_len_timing,
    "apu_test/rom_singles/5-len_timing",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_6_irq_flag_timing,
    "apu_test/rom_singles/6-irq_flag_timing",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_7_dmc_basics,
    "apu_test/rom_singles/7-dmc_basics",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    apu_test_8_dmc_rates,
    "apu_test/rom_singles/8-dmc_rates",
    ignore = "APU not implemented yet (#3)"
);
blargg_test!(
    cpu_dummy_writes_cpu_dummy_writes_oam,
    "cpu_dummy_writes/cpu_dummy_writes_oam",
    ignore = "dummy writes not emulated, needs a cycle accurate CPU (#21)"
);
blargg_test!(
    cpu_dummy_writes_cpu_dummy_writes_ppumem,
    "cpu_dummy_writes/cpu_dummy_writes_ppumem",
    ignore = "dummy writes not emulated, needs a cycle accurate CPU (#21)"
);
blargg_test!(oam_read_oam_read, "oam_read/oam_read");
blargg_test!(
    ppu_open_bus_ppu_open_bus,
    "ppu_open_bus/ppu_open_bus",
    ignore = "PPU open bus decay not emulated"
);
blargg_test!(cpu_reset_ram_after_reset, "cpu_reset/ram_after_reset");
blargg_test!(cpu_reset_registers, "cpu_reset/registers");

// Combined ROMs: same tests as the singles above, on a MMC1 cartridge (mapper 1)
blargg_test!(
    mmc1_instr_test_v5_official_only,
    "instr_test-v5/official_only"
);
blargg_test!(
    mmc1_instr_test_v5_all_instrs,
    "instr_test-v5/all_instrs",
    ignore = "unofficial opcodes not implemented (see instr_test_v5_03 and 07)"
);
blargg_test!(
    mmc1_instr_misc,
    "instr_misc/instr_misc",
    ignore = "dummy reads not emulated, needs a cycle accurate CPU (#21)"
);
blargg_test!(
    mmc1_instr_timing,
    "instr_timing/instr_timing",
    ignore = "cycle timing needs a cycle accurate CPU (#21) and the APU (#3)"
);
blargg_test!(
    mmc1_cpu_interrupts,
    "cpu_interrupts_v2/cpu_interrupts",
    ignore = "APU frame IRQ (#3) and interrupt timing (#21)"
);
blargg_test!(
    mmc1_ppu_vbl_nmi,
    "ppu_vbl_nmi/ppu_vbl_nmi",
    ignore = "VBL/NMI timing needs a cycle accurate CPU (#21)"
);
blargg_test!(
    mmc1_apu_test,
    "apu_test/apu_test",
    ignore = "APU not implemented yet (#3)"
);
