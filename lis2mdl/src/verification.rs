//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The bus harnesses run the driver against [`ModelBus`], a bus whose answers are free
//! (`kani::any()`): every register value, and a bus error on any transfer. A proof therefore
//! covers every device behavior, not one scripted run.

use crate::{Interface, Lis2mdl, MagneticField, Temperature};

/// A bus that answers every read with free bytes and may fail any transfer.
struct ModelBus;

impl Interface for ModelBus {
    type Error = ();

    fn read(&mut self, _start: u8, buffer: &mut [u8]) -> Result<(), ()> {
        if kani::any() {
            return Err(());
        }

        for byte in buffer.iter_mut() {
            *byte = kani::any();
        }

        Ok(())
    }

    fn write(&mut self, _start: u8, _data: &[u8]) -> Result<(), ()> {
        if kani::any() { Err(()) } else { Ok(()) }
    }
}

/// Every burst decodes into the words in register order, in both byte orders.
#[kani::proof]
fn field_decodes_words() {
    let bytes: [u8; MagneticField::LEN] = kani::any();
    let [x0, x1, y0, y1, z0, z1] = bytes;

    let little = MagneticField::from_le_bytes(&bytes);
    assert_eq!(little.x, i16::from_le_bytes([x0, x1]));
    assert_eq!(little.y, i16::from_le_bytes([y0, y1]));
    assert_eq!(little.z, i16::from_le_bytes([z0, z1]));

    let big = MagneticField::from_be_bytes(&bytes);
    assert_eq!(big.x, i16::from_be_bytes([x0, x1]));
    assert_eq!(big.y, i16::from_be_bytes([y0, y1]));
    assert_eq!(big.z, i16::from_be_bytes([z0, z1]));
}

/// The temperature in °C is finite for every raw value.
#[kani::proof]
fn temperature_is_finite() {
    let temperature = Temperature { raw: kani::any() };

    assert!(temperature.celsius().is_finite());
}

/// Reading the field, the temperature and the thresholds never panics on any device answer.
#[kani::proof]
fn reads_never_panic() {
    let mut mag = Lis2mdl::from_interface(ModelBus);

    let _ = mag.read_magnetic_field();
    let _ = mag.read_temperature();
    let _ = mag.hard_iron_offset();
    let _ = mag.interrupt_threshold();
    let _ = mag.status();
}

/// `identify` and `data_ready` never panic on any device answer.
#[kani::proof]
fn identity_never_panics() {
    let mut mag = Lis2mdl::from_interface(ModelBus);

    let _ = mag.identify();
    let _ = mag.data_ready();
}
