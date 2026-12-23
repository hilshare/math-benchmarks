//! The inputs and the f64 expected values of the scalar checks. generator/ writes this file: don't edit it.

#![allow(dead_code)]

pub const CALL_COUNT: usize = 32;

pub static EMPTY_LOOP_INPUTS: [f32; 32] = [
    f32::from_bits(0x3F7971F6), f32::from_bits(0x3E47A1B0), f32::from_bits(0x3F355ED6), f32::from_bits(0x3F19E6B6), f32::from_bits(0xBEA79944), f32::from_bits(0xBF44A5AC), f32::from_bits(0x3E9B5F94), f32::from_bits(0xBF5004D6),
    f32::from_bits(0xBF614E82), f32::from_bits(0xBF629360), f32::from_bits(0xBEBFB054), f32::from_bits(0x3CCD62C0), f32::from_bits(0xBD49D860), f32::from_bits(0x3E6EE2E0), f32::from_bits(0x3F3F3082), f32::from_bits(0xBF3B2934),
    f32::from_bits(0x3E4E7CD0), f32::from_bits(0xBF0DFDD6), f32::from_bits(0xBE093BC0), f32::from_bits(0x3D4BCFE0), f32::from_bits(0xBCC08AC0), f32::from_bits(0xBF65B596), f32::from_bits(0x3F31950C), f32::from_bits(0x3D894CC0),
    f32::from_bits(0xBF1B7B4A), f32::from_bits(0xBE8FBB08), f32::from_bits(0xBF7B6F7C), f32::from_bits(0xBEDD7A94), f32::from_bits(0xBF4A1EC4), f32::from_bits(0xBF259010), f32::from_bits(0x3E203CA0), f32::from_bits(0x3ED959B8),
];

pub static EMPTY_LOOP_EXPECTED: [f64; 32] = [
    f64::from_bits(0x3FEF2E3EC0000000), f64::from_bits(0x3FC8F43600000000), f64::from_bits(0x3FE6ABDAC0000000), f64::from_bits(0x3FE33CD6C0000000), f64::from_bits(0xBFD4F32880000000), f64::from_bits(0xBFE894B580000000), f64::from_bits(0x3FD36BF280000000), f64::from_bits(0xBFEA009AC0000000),
    f64::from_bits(0xBFEC29D040000000), f64::from_bits(0xBFEC526C00000000), f64::from_bits(0xBFD7F60A80000000), f64::from_bits(0x3F99AC5800000000), f64::from_bits(0xBFA93B0C00000000), f64::from_bits(0x3FCDDC5C00000000), f64::from_bits(0x3FE7E61040000000), f64::from_bits(0xBFE7652680000000),
    f64::from_bits(0x3FC9CF9A00000000), f64::from_bits(0xBFE1BFBAC0000000), f64::from_bits(0xBFC1277800000000), f64::from_bits(0x3FA979FC00000000), f64::from_bits(0xBF98115800000000), f64::from_bits(0xBFECB6B2C0000000), f64::from_bits(0x3FE632A180000000), f64::from_bits(0x3FB1299800000000),
    f64::from_bits(0xBFE36F6940000000), f64::from_bits(0xBFD1F76100000000), f64::from_bits(0xBFEF6DEF80000000), f64::from_bits(0xBFDBAF5280000000), f64::from_bits(0xBFE943D880000000), f64::from_bits(0xBFE4B20200000000), f64::from_bits(0x3FC4079400000000), f64::from_bits(0x3FDB2B3700000000),
];

pub static SQRT_INPUTS: [f32; 32] = [
    f32::from_bits(0x460DD912), f32::from_bits(0x4552D9A2), f32::from_bits(0x45F9C827), f32::from_bits(0x45A977FB), f32::from_bits(0x4615EC68), f32::from_bits(0x460520A0), f32::from_bits(0x460B98C2), f32::from_bits(0x4619601E),
    f32::from_bits(0x45ACEB19), f32::from_bits(0x45C949D7), f32::from_bits(0x456C741D), f32::from_bits(0x45B920ED), f32::from_bits(0x453E1356), f32::from_bits(0x46045C1F), f32::from_bits(0x4540B37C), f32::from_bits(0x4609F50F),
    f32::from_bits(0x45D3C108), f32::from_bits(0x44D5272A), f32::from_bits(0x4604EBC4), f32::from_bits(0x456D781D), f32::from_bits(0x43B88468), f32::from_bits(0x458C8B47), f32::from_bits(0x45DF2BC2), f32::from_bits(0x45990E84),
    f32::from_bits(0x46083ACD), f32::from_bits(0x449AD10C), f32::from_bits(0x4465A28B), f32::from_bits(0x4583568B), f32::from_bits(0x45D71853), f32::from_bits(0x460FFC6D), f32::from_bits(0x460FF4A3), f32::from_bits(0x45AA0E36),
];

pub static SQRT_EXPECTED: [f64; 32] = [
    f64::from_bits(0x4057D1EA96ED0EDB), f64::from_bits(0x404D0A967B22FA6B), f64::from_bits(0x405659D5FD29518D), f64::from_bits(0x40526906382919A2), f64::from_bits(0x40587D17FDAAD349), f64::from_bits(0x4057138014CCF923), f64::from_bits(0x4057A1557709AF98), f64::from_bits(0x4058C4DB28F394EE),
    f64::from_bits(0x405298C05C7D5769), f64::from_bits(0x405410772C134A21), f64::from_bits(0x404EC10C465B007D), f64::from_bits(0x40533DF841AED342), f64::from_bits(0x404B92D5E9C09EB9), f64::from_bits(0x40570271DEBC7E20), f64::from_bits(0x404BC36BE5AD9FBB), f64::from_bits(0x40577DB4E8CCDD23),
    f64::from_bits(0x4054944DC00ED7EF), f64::from_bits(0x4044A5AD791BBBC7), f64::from_bits(0x40570EEAD08F9DCA), f64::from_bits(0x404ED1F02A8DAE47), f64::from_bits(0x403335D42B879FC9), f64::from_bits(0x4050C403C1F77791), f64::from_bits(0x405520763E542137), f64::from_bits(0x40517F003336200F),
    f64::from_bits(0x405757EF4B076310), f64::from_bits(0x404198AD75284114), f64::from_bits(0x403E4EB31B2B3E7A), f64::from_bits(0x40503510B0AE0AFE), f64::from_bits(0x4054BDB3AE124D59), f64::from_bits(0x4057FFB3BF86DE2A), f64::from_bits(0x4057FF0D908CDB34), f64::from_bits(0x4052712D69CB02F4),
];

pub static SIN_INPUTS: [f32; 32] = [
    f32::from_bits(0xBFA8C6A5), f32::from_bits(0xBFB93104), f32::from_bits(0x3FB811AE), f32::from_bits(0xBFF32DA1), f32::from_bits(0xBF73D1BA), f32::from_bits(0x401F5D84), f32::from_bits(0x40149864), f32::from_bits(0xBFE487C5),
    f32::from_bits(0xBF652525), f32::from_bits(0x4041B891), f32::from_bits(0x3ED33E26), f32::from_bits(0x403DA5E1), f32::from_bits(0x4009400D), f32::from_bits(0xC03A5DAB), f32::from_bits(0xC0273798), f32::from_bits(0x3DC2D28D),
    f32::from_bits(0xC019FEE0), f32::from_bits(0xC03C061D), f32::from_bits(0x4020F5CE), f32::from_bits(0x3F33F1F5), f32::from_bits(0xBF7248DB), f32::from_bits(0x3FB1CC37), f32::from_bits(0x3F934FA1), f32::from_bits(0xBF2BAB40),
    f32::from_bits(0xC02B2644), f32::from_bits(0x3FE2DFB1), f32::from_bits(0xBE370119), f32::from_bits(0xBFFCC24B), f32::from_bits(0x4003A734), f32::from_bits(0xC002F2C7), f32::from_bits(0xC021C379), f32::from_bits(0xC0150EA5),
];

pub static SIN_EXPECTED: [f64; 32] = [
    f64::from_bits(0xBFEEFCC85D3628E1), f64::from_bits(0xBFEFC11CDBE90194), f64::from_bits(0x3FEFB7EAA41D4F69), f64::from_bits(0xBFEE488A5C98C909), f64::from_bits(0xBFEA1301C00FD12F), f64::from_bits(0x3FE367873EFE5A2B), f64::from_bits(0x3FE764618DF46855), f64::from_bits(0xBFEF441821501D88),
    f64::from_bits(0xBFE8F7F99FD9DF26), f64::from_bits(0x3FBD4CAD8A470D71), f64::from_bits(0x3FD9A99D21583D02), f64::from_bits(0x3FC6B5053A0B46D3), f64::from_bits(0x3FEAE047B440B222), f64::from_bits(0xBFCD226C12B3C1CE), f64::from_bits(0xBFE025047F058486), f64::from_bits(0x3FB850EB9AACF47C),
    f64::from_bits(0xBFE577F2F9F36C76), f64::from_bits(0xBFC9E5673FDE144F), f64::from_bits(0x3FE2C3AC5F3827AB), f64::from_bits(0x3FE4AFA5734738D6), f64::from_bits(0xBFE9F66B00040A4C), f64::from_bits(0x3FEF7910EDD95F5A), f64::from_bits(0x3FED3843398DA9F8), f64::from_bits(0xBFE3E2DA2C0BAFB0),
    f64::from_bits(0xBFDCD5D29EE138EF), f64::from_bits(0x3FEF5A00263C7025), f64::from_bits(0xBFC6C1037F75CC82), f64::from_bits(0xBFED6CE3344C5BE9), f64::from_bits(0x3FEC4A58FCBC7978), f64::from_bits(0xBFEC74116C01E8FC), f64::from_bits(0xBFE26FFF8CFA36C7), f64::from_bits(0xBFE73BE0F6E4F54F),
];

pub static COS_INPUTS: [f32; 32] = [
    f32::from_bits(0x3FBCC557), f32::from_bits(0xBF988785), f32::from_bits(0x4002EA47), f32::from_bits(0xC00499AB), f32::from_bits(0x403F7B69), f32::from_bits(0x403D483A), f32::from_bits(0xC0078B4D), f32::from_bits(0xBF60086D),
    f32::from_bits(0x3E327523), f32::from_bits(0xBF69A680), f32::from_bits(0x402B5A35), f32::from_bits(0x402D58EE), f32::from_bits(0x3F9471EF), f32::from_bits(0x40101A9B), f32::from_bits(0xC002199A), f32::from_bits(0x4027CEC4),
    f32::from_bits(0x3F661891), f32::from_bits(0xBFDF5D4B), f32::from_bits(0xBE82F5F3), f32::from_bits(0xC01D1EBB), f32::from_bits(0x401A7030), f32::from_bits(0x3EA16FCC), f32::from_bits(0xC047D8B0), f32::from_bits(0x3FBA0CF3),
    f32::from_bits(0x4004E0DD), f32::from_bits(0x3D0689AC), f32::from_bits(0xC01B4EA7), f32::from_bits(0x3FEF59CB), f32::from_bits(0xBEA78151), f32::from_bits(0xC010D2D0), f32::from_bits(0xBFF74DC1), f32::from_bits(0xBF37C1F7),
];

pub static COS_EXPECTED: [f64; 32] = [
    f64::from_bits(0x3FB88B5CA6BBF6C4), f64::from_bits(0x3FD7B0631BAFFF2F), f64::from_bits(0xBFDD416E79A5F7FA), f64::from_bits(0xBFDEBE78FA0A8B57), f64::from_bits(0xBFEFA465C4834403), f64::from_bits(0xBFEF75A0B3BBBF1D), f64::from_bits(0xBFE0A572F4A60D94), f64::from_bits(0x3FE4823CE2108679),
    f64::from_bits(0x3FEF83E96B933C25), f64::from_bits(0x3FE3925845371B8A), f64::from_bits(0xBFEC9D1448862B98), f64::from_bits(0xBFED0BD500DD549B), f64::from_bits(0x3FD992E130E6A266), f64::from_bits(0xBFE424578F3638C8), f64::from_bits(0xBFDC873B4E6DA9DF), f64::from_bits(0xBFEBC6CFCF744AF3),
    f64::from_bits(0x3FE3EBD8AE5C5E0C), f64::from_bits(0xBFC630980EAE6514), f64::from_bits(0x3FEEF57A5A0E039C), f64::from_bits(0xBFE8BFC817CBACBE), f64::from_bits(0xBFE7E0AE9EF7AC69), f64::from_bits(0x3FEE6C2592850974), f64::from_bits(0xBFEFFE85CA4C05EA), f64::from_bits(0x3FBDF43425B2F341),
    f64::from_bits(0xBFDEFCD7409B48DA), f64::from_bits(0x3FEFFB94D367B624), f64::from_bits(0xBFE82A2B488BDEFF), f64::from_bits(0xBFD2DC34CF9FAF1F), f64::from_bits(0x3FEE4D7D95A8D230), f64::from_bits(0xBFE46B957784170E), f64::from_bits(0xBFD69F09EDC2DAD0), f64::from_bits(0x3FE81AA494AB96DB),
];

pub static ATAN2_Y: [f32; 32] = [
    f32::from_bits(0x420DB65B), f32::from_bits(0x42A1B342), f32::from_bits(0xC0B4A631), f32::from_bits(0x4238223C), f32::from_bits(0xC1DCB0AE), f32::from_bits(0xC1E1DD05), f32::from_bits(0x425204A9), f32::from_bits(0xC219057C),
    f32::from_bits(0xC2AA562C), f32::from_bits(0x41C0E666), f32::from_bits(0xC1B4FA0E), f32::from_bits(0xBEAD1EC0), f32::from_bits(0xC24B58F2), f32::from_bits(0x42A2A4DE), f32::from_bits(0x412E4122), f32::from_bits(0x40AF8809),
    f32::from_bits(0x423A0268), f32::from_bits(0xC2995081), f32::from_bits(0x4233CFA4), f32::from_bits(0x42328B4D), f32::from_bits(0x3F046818), f32::from_bits(0xC1C8934A), f32::from_bits(0x429A6A19), f32::from_bits(0xC18701F0),
    f32::from_bits(0xC2245B51), f32::from_bits(0xC26F5F8A), f32::from_bits(0x41974CD6), f32::from_bits(0xC296469E), f32::from_bits(0xC21787AD), f32::from_bits(0xC2AC48AB), f32::from_bits(0x4181E396), f32::from_bits(0x4220018C),
];

pub static ATAN2_X: [f32; 32] = [
    f32::from_bits(0xC183D1AE), f32::from_bits(0xC22EA29B), f32::from_bits(0xC2605235), f32::from_bits(0x4160075E), f32::from_bits(0x42BD35B4), f32::from_bits(0xC25A1070), f32::from_bits(0x42B61340), f32::from_bits(0xC20D57CD),
    f32::from_bits(0x42C0DBC2), f32::from_bits(0xC1DF93D7), f32::from_bits(0x41CFC6DE), f32::from_bits(0xC0634F9A), f32::from_bits(0xC23A8AC3), f32::from_bits(0xC095B596), f32::from_bits(0x426A572D), f32::from_bits(0xC2B3DD88),
    f32::from_bits(0x42A22C87), f32::from_bits(0xC18573B2), f32::from_bits(0xC220D820), f32::from_bits(0x413A6CC2), f32::from_bits(0xC204F3C7), f32::from_bits(0xC2AE3740), f32::from_bits(0x4293E1CE), f32::from_bits(0x423ACC95),
    f32::from_bits(0xC23D9906), f32::from_bits(0x42470AAD), f32::from_bits(0xC270E857), f32::from_bits(0x40C34849), f32::from_bits(0xC240510E), f32::from_bits(0x40D2C99F), f32::from_bits(0xC2C517DC), f32::from_bits(0xC1908A8A),
];

pub static ATAN2_EXPECTED: [f64; 32] = [
    f64::from_bits(0x40000C8E7E178DFB), f64::from_bits(0x40008704C131044A), f64::from_bits(0xC0085483646298C0), f64::from_bits(0x3FF46889CADDC496), f64::from_bits(0xBFD22897F8A8B7C5), f64::from_bits(0xC0054F57AE1DE0F2), f64::from_bits(0x3FE0BD89EAA402F3), f64::from_bits(0xC002884715CE5577),
    f64::from_bits(0xBFE726A4AEE7CB34), f64::from_bits(0x40037011A5B555F9), f64::from_bits(0xBFE6EE216AF59B21), f64::from_bits(0xC0085F990D95E7D2), f64::from_bits(0xC002814417BE4077), f64::from_bits(0x3FFA0D5CFCECB11D), f64::from_bits(0x3FC786C749311743), f64::from_bits(0x4008A538766F66E5),
    f64::from_bits(0x3FE0A98C348DABFA), f64::from_bits(0xBFFC8FA2A2F08F31), f64::from_bits(0x400267938738825B), f64::from_bits(0x3FF50C1F2079B189), f64::from_bits(0x4009021D9B931F79), f64::from_bits(0xC006E407283BB096), f64::from_bits(0x3FE9D2FA1DEB1063), f64::from_bits(0xBFD631755AB3690D),
    f64::from_bits(0xC0036B491B4914E5), f64::from_bits(0xBFEC117B0936D191), f64::from_bits(0x4006B2D62F19E27F), f64::from_bits(0xBFF7D60A4C30DCEE), f64::from_bits(0xC003CB499D1B9E3D), f64::from_bits(0xBFF7E9606D59E70C), f64::from_bits(0x4007D390EAF40CEB), f64::from_bits(0x3FFFEBB0B23A8957),
];

pub static EXP_INPUTS: [f32; 32] = [
    f32::from_bits(0x4104C75D), f32::from_bits(0x40D05794), f32::from_bits(0x3FA4B906), f32::from_bits(0xC0F41E51), f32::from_bits(0x3F19C938), f32::from_bits(0x4036C2C7), f32::from_bits(0x410C8AD6), f32::from_bits(0xC051F3AD),
    f32::from_bits(0xC11996A1), f32::from_bits(0x40FEB6C4), f32::from_bits(0x40DE30FF), f32::from_bits(0xC063E72F), f32::from_bits(0xC11EA8CC), f32::from_bits(0xC0C45DEA), f32::from_bits(0x4091C508), f32::from_bits(0xBFCFFEE0),
    f32::from_bits(0xC0E2C8B3), f32::from_bits(0x410A9A34), f32::from_bits(0xC116C4F6), f32::from_bits(0xC0F34F78), f32::from_bits(0xBFFAAA28), f32::from_bits(0x3FCA49B4), f32::from_bits(0xC1142C17), f32::from_bits(0x4099F5E6),
    f32::from_bits(0x3DB31AA0), f32::from_bits(0xC0B92528), f32::from_bits(0xC0E7B8BC), f32::from_bits(0xBFDE152A), f32::from_bits(0x408F8E30), f32::from_bits(0xC03C7028), f32::from_bits(0xC110786A), f32::from_bits(0x4107E763),
];

pub static EXP_EXPECTED: [f64; 32] = [
    f64::from_bits(0x40AF6511E598B778), f64::from_bits(0x4085025326A4CAD5), f64::from_bits(0x400CF8E47D899C06), f64::from_bits(0x3F3FDEA166FC1598), f64::from_bits(0x3FFD2CD2D1EDF045), f64::from_bits(0x403162B21C5514C1), f64::from_bits(0x40B980422C37DD16), f64::from_bits(0x3FA3418E6F379BDD),
    f64::from_bits(0x3F11C47F26FC1498), f64::from_bits(0x40A65F0F234B37DB), f64::from_bits(0x4090317C6FB65F8B), f64::from_bits(0x3F9D17B9A71ED940), f64::from_bits(0x3F09E20C12CFA8E3), f64::from_bits(0x3F61B735C3FE0C3C), f64::from_bits(0x4057C8AB36BD4CC8), f64::from_bits(0x3FC9349F90C12712),
    f64::from_bits(0x3F4B640D722DE163), f64::from_bits(0x40B696D2AED493C1), f64::from_bits(0x3F1530D2A7F60C8E), f64::from_bits(0x3F4057A1130B15C5), f64::from_bits(0x3FC20F6B7F9A00D0), f64::from_bits(0x40136D55EBB6B4A7), f64::from_bits(0x3F18ECE35CB9CF71), f64::from_bits(0x405EB8C7F5ED93DD),
    f64::from_bits(0x3FF17656854FE6DC), f64::from_bits(0x3F6928231CCAB982), f64::from_bits(0x3F47796D23CE08D5), f64::from_bits(0x3FC694293D8DAB75), f64::from_bits(0x4056319C357E9C0D), f64::from_bits(0x3FAAF32BE05AA5DF), f64::from_bits(0x3F1F69F7077DC145), f64::from_bits(0x40B31552F4FBD315),
];

pub static LN_INPUTS: [f32; 32] = [
    f32::from_bits(0x3B8B33BD), f32::from_bits(0x41D6E6E5), f32::from_bits(0x43D0EEBA), f32::from_bits(0x3D9E4781), f32::from_bits(0x41B63240), f32::from_bits(0x3CBB4AF4), f32::from_bits(0x441F38AD), f32::from_bits(0x3C1BC1A5),
    f32::from_bits(0x42BC81F5), f32::from_bits(0x4174F21B), f32::from_bits(0x3F2D0357), f32::from_bits(0x3D9658E9), f32::from_bits(0x3DE43CF9), f32::from_bits(0x3B03ED84), f32::from_bits(0x44620DC5), f32::from_bits(0x3B079B23),
    f32::from_bits(0x43D7ABD7), f32::from_bits(0x418227D5), f32::from_bits(0x406F39A7), f32::from_bits(0x3C85F2B5), f32::from_bits(0x3AB79222), f32::from_bits(0x42ACDD87), f32::from_bits(0x3EE25522), f32::from_bits(0x3CA3059E),
    f32::from_bits(0x3E51E698), f32::from_bits(0x3BDCD5F5), f32::from_bits(0x43BF5BA1), f32::from_bits(0x4292306F), f32::from_bits(0x3FE96B6E), f32::from_bits(0x419CB20A), f32::from_bits(0x3D1D3A4B), f32::from_bits(0x41739A95),
];

pub static LN_EXPECTED: [f64; 32] = [
    f64::from_bits(0xC015D85A022EF19A), f64::from_bits(0x400A536F9FEF315B), f64::from_bits(0x4018240099729294), f64::from_bits(0xC0047B6865AC63E6), f64::from_bits(0x400901512823C814), f64::from_bits(0xC00E39D6070721D9), f64::from_bits(0x4019D38C5318D91A), f64::from_bits(0xC0129F816ADBA875),
    f64::from_bits(0x40122F185D4FF20F), f64::from_bits(0x4005D3DC8245DDC4), f64::from_bits(0xBFD9136C1976D9FA), f64::from_bits(0xC004E4B3C3DE94CE), f64::from_bits(0xC0018DC8145DB611), f64::from_bits(0xC018D51832AF699F), f64::from_bits(0x401B3A6FDB995034), f64::from_bits(0xC018B8EF8873B701),
    f64::from_bits(0x40184482126E02C1), f64::from_bits(0x40065076C9949592), f64::from_bits(0x3FF518AAD7A7E42D), f64::from_bits(0xC010742F275D4AAC), f64::from_bits(0xC01A489A656F4FF5), f64::from_bits(0x4011D663F8B792B0), f64::from_bits(0xBFEA1F498A928680), f64::from_bits(0xC00F56130F4F16F5),
    f64::from_bits(0xBFF95B7E038E0A9A), f64::from_bits(0xC013FFC88839CC78), f64::from_bits(0x4017CA07205AAC4B), f64::from_bits(0x40112AC1ADAFAA7C), f64::from_bits(0x3FE339D0ECA0F5C3), f64::from_bits(0x4007CC84CC4CCE60), f64::from_bits(0xC00A14A021672214), f64::from_bits(0x4005C89C669A8420),
];
