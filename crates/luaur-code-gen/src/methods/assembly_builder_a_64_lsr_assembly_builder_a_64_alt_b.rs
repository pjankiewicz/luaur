use crate::enums::kind_a_64::KindA64;
use crate::macros::codegen_assert::CODEGEN_ASSERT;
use crate::records::assembly_builder_a_64::AssemblyBuilderA64;
use crate::records::register_a_64::RegisterA64;

impl AssemblyBuilderA64 {
    pub fn lsr_register_a_64_register_a_64_u8(
        &mut self,
        dst: RegisterA64,
        src1: RegisterA64,
        src2: u8,
    ) {
        let size = if dst.kind() == KindA64::x { 64 } else { 32 };
        CODEGEN_ASSERT!(src2 < size as u8);

        self.place_bfm(
            c"lsr".as_ptr(),
            dst,
            src1,
            src2 as i32,
            0b10_100110,
            src2 as i32,
            size - 1,
        );
    }
}
