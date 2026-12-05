//! Property tests of the measurement path: the byte decoding, the model round trip with
//! the hard-iron offset, and the conversion to physical units.

use core::cell::RefCell;
use lis2mdl::registers::CfgRegC;
use lis2mdl::{Lis2mdl, MagneticField, OutputDataRate, Temperature};
use lis2mdl_sim::{FakeI2c, Lis2mdlModel};
use proptest::prelude::*;

proptest! {
    /// Every six bytes decode into the little-endian or big-endian words in register order.
    #[test]
    fn field_decodes_words(bytes in any::<[u8; MagneticField::LEN]>()) {
        let [x0, x1, y0, y1, z0, z1] = bytes;
        let little = MagneticField::from_le_bytes(&bytes);
        prop_assert_eq!(
            [little.x, little.y, little.z],
            [
                i16::from_le_bytes([x0, x1]),
                i16::from_le_bytes([y0, y1]),
                i16::from_le_bytes([z0, z1]),
            ]
        );

        let big = MagneticField::from_be_bytes(&bytes);
        prop_assert_eq!(
            [big.x, big.y, big.z],
            [
                i16::from_be_bytes([x0, x1]),
                i16::from_be_bytes([y0, y1]),
                i16::from_be_bytes([z0, z1]),
            ]
        );
    }

    /// Encoding a field and decoding it again gives the same field.
    #[test]
    fn field_round_trips_through_bytes(x in any::<i16>(), y in any::<i16>(), z in any::<i16>()) {
        let field = MagneticField::new(x, y, z);
        prop_assert_eq!(MagneticField::from_le_bytes(&field.to_le_bytes()), field);
    }

    /// Both byte orders decode a temperature into the same value, if the bytes are swapped.
    #[test]
    fn temperature_byte_orders_agree(bytes in any::<[u8; Temperature::LEN]>()) {
        let swapped = [bytes[1], bytes[0]];
        prop_assert_eq!(
            Temperature::from_le_bytes(&bytes),
            Temperature::from_be_bytes(&swapped)
        );
    }

    /// A value in milligauss converts to the nearest LSB, and back to within one LSB.
    #[test]
    fn milligauss_round_trips(raw in any::<[i16; 3]>()) {
        let [x, y, z] = MagneticField::new(raw[0], raw[1], raw[2]).milligauss();
        let back = MagneticField::from_milligauss(x, y, z);
        prop_assert_eq!([back.x, back.y, back.z], raw);
    }

    /// The driver reads back the field of the model minus the hard-iron offset, in either
    /// byte order.
    #[test]
    fn driver_reads_field_minus_offset(
        field in any::<[i16; 3]>(),
        offset in any::<[i16; 3]>(),
        swapped in any::<bool>(),
    ) {
        let model = RefCell::new(Lis2mdlModel::new());
        model.borrow_mut().set_field(field[0], field[1], field[2]);
        let mut mag = Lis2mdl::new(FakeI2c::new(&model));
        mag.write_register(CfgRegC::new().with_ble(swapped)).unwrap();
        mag.set_hard_iron_offset(MagneticField::new(offset[0], offset[1], offset[2])).unwrap();
        mag.start_continuous(OutputDataRate::Hz100).unwrap();
        model.borrow_mut().tick(10_000);

        let read = mag.read_magnetic_field().unwrap();
        prop_assert_eq!(
            [read.x, read.y, read.z],
            [
                field[0].saturating_sub(offset[0]),
                field[1].saturating_sub(offset[1]),
                field[2].saturating_sub(offset[2]),
            ]
        );
    }
}
