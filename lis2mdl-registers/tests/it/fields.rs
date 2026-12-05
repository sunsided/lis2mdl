//! Exhaustive and property checks of the register types: every byte decodes, and a read
//! followed by a write back never changes the register.

use hardware_registers::Register;
use lis2mdl_registers::prelude::{R1, RegisterAddress8};
use lis2mdl_registers::{
    CfgRegA, CfgRegB, CfgRegC, IntCtrlReg, IntSourceReg, IntThsH, IntThsL, Mode, OffsetXH,
    OffsetXL, OutXH, OutXL, OutputDataRate, RegisterAddress, StatusReg, TempOutH, TempOutL, WhoAmI,
};
use proptest::prelude::*;

/// Defines a test for each register that decodes then encodes every byte. The second round
/// trip must return the first one: reserved bits may clear, but nothing else may change.
macro_rules! stable_for_every_byte {
    ($($name:ident: $type:ty),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                for byte in u8::MIN..=u8::MAX {
                    let once = u8::from(<$type>::from(byte));
                    let twice = u8::from(<$type>::from(once));
                    assert_eq!(once, twice, "not stable for {byte:#04x}");
                }
            }
        )+
    };
}

stable_for_every_byte!(
    who_am_i: WhoAmI,
    cfg_reg_a: CfgRegA,
    cfg_reg_b: CfgRegB,
    cfg_reg_c: CfgRegC,
    int_ctrl_reg: IntCtrlReg,
    int_source_reg: IntSourceReg,
    status_reg: StatusReg,
    int_ths_l: IntThsL,
    int_ths_h: IntThsH,
    offset_x_l: OffsetXL,
    offset_x_h: OffsetXH,
    out_x_l: OutXL,
    out_x_h: OutXH,
    temp_out_l: TempOutL,
    temp_out_h: TempOutH,
);

/// Checks that the field enums keep exactly the field bits.
#[test]
fn field_enums_round_trip_every_byte() {
    for byte in u8::MIN..=u8::MAX {
        assert_eq!(
            Mode::from_bits(byte).into_bits(),
            Mode::from_bits(byte & 0b11).into_bits()
        );
        assert_eq!(
            OutputDataRate::from_bits(byte).into_bits(),
            byte & 0b11,
            "the output data rate keeps both field bits of {byte:#04x}"
        );
    }

    // The datasheet maps both `10` and `11` to idle mode.
    assert_eq!(Mode::from_bits(0b10), Mode::Idle);
    assert_eq!(Mode::from_bits(0b11).into_bits(), 0b11);
}

/// Checks the register addresses against the datasheet.
#[test]
fn addresses_match_the_datasheet() {
    assert_eq!(
        *<WhoAmI as Register<RegisterAddress8, R1>>::REGISTER_ADDRESS,
        0x4F
    );
    assert_eq!(
        *<CfgRegA as Register<RegisterAddress8, R1>>::REGISTER_ADDRESS,
        RegisterAddress::CFG_REG_A.addr()
    );
    assert_eq!(RegisterAddress::OUTX_L_REG.addr(), 0x68);
    assert_eq!(u8::from(RegisterAddress::TEMP_OUT_H_REG), 0x6F);
}

proptest! {
    /// Setting `BDU` changes bit 4 of `CFG_REG_C` and no other bit.
    #[test]
    fn setting_one_field_keeps_the_other_bits(byte in any::<u8>(), value in any::<bool>()) {
        const BDU: u8 = 0x10;
        let register = CfgRegC::from(byte);
        let changed = u8::from(register.with_bdu(value));
        prop_assert_eq!(changed & !BDU, u8::from(register) & !BDU);
        prop_assert_eq!(changed & BDU != 0, value);
    }
}
