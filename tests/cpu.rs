use nes_emu_rust::nes_emulator::NesEmulator;

/// Compares the execution of nestest.nes with the reference log of a real NES.
///
/// The ROM is not stored in the repository: run `tests/download_test_roms.sh` first.
#[test]
fn nestest() {
    simple_logger::init_with_level(log::Level::Info).unwrap();
    let mut emulator = NesEmulator::new(String::from("tests/nestest/nestest.nes"));
    emulator.set_test_mode("tests/nestest/nestest.log");
    emulator.start(Some(0xc000));
    assert!(
        emulator.is_test_successful(),
        "nestest stopped before the end of the log"
    );
}
