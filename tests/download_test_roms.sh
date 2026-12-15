#!/usr/bin/env bash
# Download the test ROMs used by `cargo test` (they are not stored in this repository).
# Source: https://github.com/christopherpow/nes-test-roms, pinned to a fixed commit.
set -euo pipefail

COMMIT=95d8f621ae55cee0d09b91519a8989ae0e64753b
BASE_URL="https://raw.githubusercontent.com/christopherpow/nes-test-roms/${COMMIT}"
cd "$(dirname "$0")"

download() {
    local source="$1" target="$2"
    if [ ! -f "$target" ]; then
        mkdir -p "$(dirname "$target")"
        curl -sSfL -o "$target" "${BASE_URL}/${source}"
    fi
}

download other/nestest.nes nestest/nestest.nes

ROMS=(
    instr_test-v5/rom_singles/{01-basics,02-implied,03-immediate,04-zero_page,05-zp_xy,06-absolute,07-abs_xy,08-ind_x,09-ind_y,10-branches,11-stack,12-jmp_jsr,13-rts,14-rti,15-brk,16-special}.nes
    instr_test-v5/{official_only,all_instrs}.nes
    instr_timing/rom_singles/{1-instr_timing,2-branch_timing}.nes
    instr_timing/instr_timing.nes
    instr_misc/rom_singles/{01-abs_x_wrap,02-branch_wrap,03-dummy_reads,04-dummy_reads_apu}.nes
    instr_misc/instr_misc.nes
    cpu_interrupts_v2/rom_singles/{1-cli_latency,2-nmi_and_brk,3-nmi_and_irq,4-irq_and_dma,5-branch_delays_irq}.nes
    cpu_interrupts_v2/cpu_interrupts.nes
    ppu_vbl_nmi/rom_singles/{01-vbl_basics,02-vbl_set_time,03-vbl_clear_time,04-nmi_control,05-nmi_timing,06-suppression,07-nmi_on_timing,08-nmi_off_timing,09-even_odd_frames,10-even_odd_timing}.nes
    ppu_vbl_nmi/ppu_vbl_nmi.nes
    apu_test/rom_singles/{1-len_ctr,2-len_table,3-irq_flag,4-jitter,5-len_timing,6-irq_flag_timing,7-dmc_basics,8-dmc_rates}.nes
    apu_test/apu_test.nes
    cpu_dummy_writes/{cpu_dummy_writes_oam,cpu_dummy_writes_ppumem}.nes
    oam_read/oam_read.nes
    ppu_open_bus/ppu_open_bus.nes
    cpu_reset/{ram_after_reset,registers}.nes
)
for rom in "${ROMS[@]}"; do
    download "$rom" "roms/$rom"
done
echo "Test ROMs ready"
