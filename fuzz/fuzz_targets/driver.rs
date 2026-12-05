//! Fuzzes the driver against a device in an arbitrary state.
//!
//! The input sets the magnetic field, the temperature, the hard-iron offset, the interrupt
//! threshold and the configuration registers. The driver must never panic. With the
//! interrupt disabled, it must read the field minus the offset, in either byte order.

#![no_main]

use core::cell::RefCell;
use libfuzzer_sys::fuzz_target;
use lis2mdl::registers::CfgRegC;
use lis2mdl::{Lis2mdl, MagneticField, OutputDataRate};
use lis2mdl_sim::{FakeI2c, Lis2mdlModel};

/// The decoded input of one run.
#[derive(Debug, arbitrary::Arbitrary)]
struct Input {
    /// The field the sensor sees, in LSB.
    field: [i16; 3],
    /// The die temperature, in LSB.
    temperature: i16,
    /// The hard-iron offset, in LSB.
    offset: [i16; 3],
    /// The interrupt threshold, in LSB.
    threshold: u16,
    /// The value written to `CFG_REG_C`, except for the blocked bits.
    cfg_c: u8,
}

/// The bits of `CFG_REG_C` that the input must not set: `I2C_DIS` (bit 5), with which the
/// device leaves the I²C bus, and `Self_test` (bit 1), which adds a field to the outputs.
const BLOCKED_BITS: u8 = 0x20 | 0x02;

fuzz_target!(|input: Input| {
    let model = RefCell::new(Lis2mdlModel::new());
    model
        .borrow_mut()
        .set_field(input.field[0], input.field[1], input.field[2]);
    model.borrow_mut().set_temperature(input.temperature);

    let mut mag = Lis2mdl::new(FakeI2c::new(&model));
    mag.write_register(CfgRegC::from(input.cfg_c & !BLOCKED_BITS))
        .unwrap();
    mag.set_hard_iron_offset(MagneticField::new(
        input.offset[0],
        input.offset[1],
        input.offset[2],
    ))
    .unwrap();
    mag.set_interrupt_threshold(input.threshold).unwrap();
    mag.start_continuous(OutputDataRate::Hz100).unwrap();
    model.borrow_mut().tick(10_000);

    let read = mag.read_magnetic_field().unwrap();
    for ((read, field), offset) in [read.x, read.y, read.z]
        .into_iter()
        .zip(input.field)
        .zip(input.offset)
    {
        assert_eq!(read, field.saturating_sub(offset));
    }

    mag.read_temperature().unwrap();
    mag.interrupt_source().unwrap();
});
