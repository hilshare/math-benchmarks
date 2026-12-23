// The inputs and the f64 expected values of the scalar checks. generator/ writes this file: don't edit it.

#ifndef MATH_BENCHMARKS_INPUTS_H
#define MATH_BENCHMARKS_INPUTS_H

#include <bit>
#include <stdint.h>

namespace {

constexpr uint32_t call_count = 32;

constexpr float empty_loop_inputs[32] = {
    std::bit_cast<float>(0x3F7971F6u), std::bit_cast<float>(0x3E47A1B0u), std::bit_cast<float>(0x3F355ED6u), std::bit_cast<float>(0x3F19E6B6u), std::bit_cast<float>(0xBEA79944u), std::bit_cast<float>(0xBF44A5ACu), std::bit_cast<float>(0x3E9B5F94u), std::bit_cast<float>(0xBF5004D6u),
    std::bit_cast<float>(0xBF614E82u), std::bit_cast<float>(0xBF629360u), std::bit_cast<float>(0xBEBFB054u), std::bit_cast<float>(0x3CCD62C0u), std::bit_cast<float>(0xBD49D860u), std::bit_cast<float>(0x3E6EE2E0u), std::bit_cast<float>(0x3F3F3082u), std::bit_cast<float>(0xBF3B2934u),
    std::bit_cast<float>(0x3E4E7CD0u), std::bit_cast<float>(0xBF0DFDD6u), std::bit_cast<float>(0xBE093BC0u), std::bit_cast<float>(0x3D4BCFE0u), std::bit_cast<float>(0xBCC08AC0u), std::bit_cast<float>(0xBF65B596u), std::bit_cast<float>(0x3F31950Cu), std::bit_cast<float>(0x3D894CC0u),
    std::bit_cast<float>(0xBF1B7B4Au), std::bit_cast<float>(0xBE8FBB08u), std::bit_cast<float>(0xBF7B6F7Cu), std::bit_cast<float>(0xBEDD7A94u), std::bit_cast<float>(0xBF4A1EC4u), std::bit_cast<float>(0xBF259010u), std::bit_cast<float>(0x3E203CA0u), std::bit_cast<float>(0x3ED959B8u),
};

constexpr double empty_loop_expected[32] = {
    std::bit_cast<double>(0x3FEF2E3EC0000000ull), std::bit_cast<double>(0x3FC8F43600000000ull), std::bit_cast<double>(0x3FE6ABDAC0000000ull), std::bit_cast<double>(0x3FE33CD6C0000000ull), std::bit_cast<double>(0xBFD4F32880000000ull), std::bit_cast<double>(0xBFE894B580000000ull), std::bit_cast<double>(0x3FD36BF280000000ull), std::bit_cast<double>(0xBFEA009AC0000000ull),
    std::bit_cast<double>(0xBFEC29D040000000ull), std::bit_cast<double>(0xBFEC526C00000000ull), std::bit_cast<double>(0xBFD7F60A80000000ull), std::bit_cast<double>(0x3F99AC5800000000ull), std::bit_cast<double>(0xBFA93B0C00000000ull), std::bit_cast<double>(0x3FCDDC5C00000000ull), std::bit_cast<double>(0x3FE7E61040000000ull), std::bit_cast<double>(0xBFE7652680000000ull),
    std::bit_cast<double>(0x3FC9CF9A00000000ull), std::bit_cast<double>(0xBFE1BFBAC0000000ull), std::bit_cast<double>(0xBFC1277800000000ull), std::bit_cast<double>(0x3FA979FC00000000ull), std::bit_cast<double>(0xBF98115800000000ull), std::bit_cast<double>(0xBFECB6B2C0000000ull), std::bit_cast<double>(0x3FE632A180000000ull), std::bit_cast<double>(0x3FB1299800000000ull),
    std::bit_cast<double>(0xBFE36F6940000000ull), std::bit_cast<double>(0xBFD1F76100000000ull), std::bit_cast<double>(0xBFEF6DEF80000000ull), std::bit_cast<double>(0xBFDBAF5280000000ull), std::bit_cast<double>(0xBFE943D880000000ull), std::bit_cast<double>(0xBFE4B20200000000ull), std::bit_cast<double>(0x3FC4079400000000ull), std::bit_cast<double>(0x3FDB2B3700000000ull),
};

constexpr float sqrt_inputs[32] = {
    std::bit_cast<float>(0x460DD912u), std::bit_cast<float>(0x4552D9A2u), std::bit_cast<float>(0x45F9C827u), std::bit_cast<float>(0x45A977FBu), std::bit_cast<float>(0x4615EC68u), std::bit_cast<float>(0x460520A0u), std::bit_cast<float>(0x460B98C2u), std::bit_cast<float>(0x4619601Eu),
    std::bit_cast<float>(0x45ACEB19u), std::bit_cast<float>(0x45C949D7u), std::bit_cast<float>(0x456C741Du), std::bit_cast<float>(0x45B920EDu), std::bit_cast<float>(0x453E1356u), std::bit_cast<float>(0x46045C1Fu), std::bit_cast<float>(0x4540B37Cu), std::bit_cast<float>(0x4609F50Fu),
    std::bit_cast<float>(0x45D3C108u), std::bit_cast<float>(0x44D5272Au), std::bit_cast<float>(0x4604EBC4u), std::bit_cast<float>(0x456D781Du), std::bit_cast<float>(0x43B88468u), std::bit_cast<float>(0x458C8B47u), std::bit_cast<float>(0x45DF2BC2u), std::bit_cast<float>(0x45990E84u),
    std::bit_cast<float>(0x46083ACDu), std::bit_cast<float>(0x449AD10Cu), std::bit_cast<float>(0x4465A28Bu), std::bit_cast<float>(0x4583568Bu), std::bit_cast<float>(0x45D71853u), std::bit_cast<float>(0x460FFC6Du), std::bit_cast<float>(0x460FF4A3u), std::bit_cast<float>(0x45AA0E36u),
};

constexpr double sqrt_expected[32] = {
    std::bit_cast<double>(0x4057D1EA96ED0EDBull), std::bit_cast<double>(0x404D0A967B22FA6Bull), std::bit_cast<double>(0x405659D5FD29518Dull), std::bit_cast<double>(0x40526906382919A2ull), std::bit_cast<double>(0x40587D17FDAAD349ull), std::bit_cast<double>(0x4057138014CCF923ull), std::bit_cast<double>(0x4057A1557709AF98ull), std::bit_cast<double>(0x4058C4DB28F394EEull),
    std::bit_cast<double>(0x405298C05C7D5769ull), std::bit_cast<double>(0x405410772C134A21ull), std::bit_cast<double>(0x404EC10C465B007Dull), std::bit_cast<double>(0x40533DF841AED342ull), std::bit_cast<double>(0x404B92D5E9C09EB9ull), std::bit_cast<double>(0x40570271DEBC7E20ull), std::bit_cast<double>(0x404BC36BE5AD9FBBull), std::bit_cast<double>(0x40577DB4E8CCDD23ull),
    std::bit_cast<double>(0x4054944DC00ED7EFull), std::bit_cast<double>(0x4044A5AD791BBBC7ull), std::bit_cast<double>(0x40570EEAD08F9DCAull), std::bit_cast<double>(0x404ED1F02A8DAE47ull), std::bit_cast<double>(0x403335D42B879FC9ull), std::bit_cast<double>(0x4050C403C1F77791ull), std::bit_cast<double>(0x405520763E542137ull), std::bit_cast<double>(0x40517F003336200Full),
    std::bit_cast<double>(0x405757EF4B076310ull), std::bit_cast<double>(0x404198AD75284114ull), std::bit_cast<double>(0x403E4EB31B2B3E7Aull), std::bit_cast<double>(0x40503510B0AE0AFEull), std::bit_cast<double>(0x4054BDB3AE124D59ull), std::bit_cast<double>(0x4057FFB3BF86DE2Aull), std::bit_cast<double>(0x4057FF0D908CDB34ull), std::bit_cast<double>(0x4052712D69CB02F4ull),
};

constexpr float sin_inputs[32] = {
    std::bit_cast<float>(0xBFA8C6A5u), std::bit_cast<float>(0xBFB93104u), std::bit_cast<float>(0x3FB811AEu), std::bit_cast<float>(0xBFF32DA1u), std::bit_cast<float>(0xBF73D1BAu), std::bit_cast<float>(0x401F5D84u), std::bit_cast<float>(0x40149864u), std::bit_cast<float>(0xBFE487C5u),
    std::bit_cast<float>(0xBF652525u), std::bit_cast<float>(0x4041B891u), std::bit_cast<float>(0x3ED33E26u), std::bit_cast<float>(0x403DA5E1u), std::bit_cast<float>(0x4009400Du), std::bit_cast<float>(0xC03A5DABu), std::bit_cast<float>(0xC0273798u), std::bit_cast<float>(0x3DC2D28Du),
    std::bit_cast<float>(0xC019FEE0u), std::bit_cast<float>(0xC03C061Du), std::bit_cast<float>(0x4020F5CEu), std::bit_cast<float>(0x3F33F1F5u), std::bit_cast<float>(0xBF7248DBu), std::bit_cast<float>(0x3FB1CC37u), std::bit_cast<float>(0x3F934FA1u), std::bit_cast<float>(0xBF2BAB40u),
    std::bit_cast<float>(0xC02B2644u), std::bit_cast<float>(0x3FE2DFB1u), std::bit_cast<float>(0xBE370119u), std::bit_cast<float>(0xBFFCC24Bu), std::bit_cast<float>(0x4003A734u), std::bit_cast<float>(0xC002F2C7u), std::bit_cast<float>(0xC021C379u), std::bit_cast<float>(0xC0150EA5u),
};

constexpr double sin_expected[32] = {
    std::bit_cast<double>(0xBFEEFCC85D3628E1ull), std::bit_cast<double>(0xBFEFC11CDBE90194ull), std::bit_cast<double>(0x3FEFB7EAA41D4F69ull), std::bit_cast<double>(0xBFEE488A5C98C909ull), std::bit_cast<double>(0xBFEA1301C00FD12Full), std::bit_cast<double>(0x3FE367873EFE5A2Bull), std::bit_cast<double>(0x3FE764618DF46855ull), std::bit_cast<double>(0xBFEF441821501D88ull),
    std::bit_cast<double>(0xBFE8F7F99FD9DF26ull), std::bit_cast<double>(0x3FBD4CAD8A470D71ull), std::bit_cast<double>(0x3FD9A99D21583D02ull), std::bit_cast<double>(0x3FC6B5053A0B46D3ull), std::bit_cast<double>(0x3FEAE047B440B222ull), std::bit_cast<double>(0xBFCD226C12B3C1CEull), std::bit_cast<double>(0xBFE025047F058486ull), std::bit_cast<double>(0x3FB850EB9AACF47Cull),
    std::bit_cast<double>(0xBFE577F2F9F36C76ull), std::bit_cast<double>(0xBFC9E5673FDE144Full), std::bit_cast<double>(0x3FE2C3AC5F3827ABull), std::bit_cast<double>(0x3FE4AFA5734738D6ull), std::bit_cast<double>(0xBFE9F66B00040A4Cull), std::bit_cast<double>(0x3FEF7910EDD95F5Aull), std::bit_cast<double>(0x3FED3843398DA9F8ull), std::bit_cast<double>(0xBFE3E2DA2C0BAFB0ull),
    std::bit_cast<double>(0xBFDCD5D29EE138EFull), std::bit_cast<double>(0x3FEF5A00263C7025ull), std::bit_cast<double>(0xBFC6C1037F75CC82ull), std::bit_cast<double>(0xBFED6CE3344C5BE9ull), std::bit_cast<double>(0x3FEC4A58FCBC7978ull), std::bit_cast<double>(0xBFEC74116C01E8FCull), std::bit_cast<double>(0xBFE26FFF8CFA36C7ull), std::bit_cast<double>(0xBFE73BE0F6E4F54Full),
};

constexpr float cos_inputs[32] = {
    std::bit_cast<float>(0x3FBCC557u), std::bit_cast<float>(0xBF988785u), std::bit_cast<float>(0x4002EA47u), std::bit_cast<float>(0xC00499ABu), std::bit_cast<float>(0x403F7B69u), std::bit_cast<float>(0x403D483Au), std::bit_cast<float>(0xC0078B4Du), std::bit_cast<float>(0xBF60086Du),
    std::bit_cast<float>(0x3E327523u), std::bit_cast<float>(0xBF69A680u), std::bit_cast<float>(0x402B5A35u), std::bit_cast<float>(0x402D58EEu), std::bit_cast<float>(0x3F9471EFu), std::bit_cast<float>(0x40101A9Bu), std::bit_cast<float>(0xC002199Au), std::bit_cast<float>(0x4027CEC4u),
    std::bit_cast<float>(0x3F661891u), std::bit_cast<float>(0xBFDF5D4Bu), std::bit_cast<float>(0xBE82F5F3u), std::bit_cast<float>(0xC01D1EBBu), std::bit_cast<float>(0x401A7030u), std::bit_cast<float>(0x3EA16FCCu), std::bit_cast<float>(0xC047D8B0u), std::bit_cast<float>(0x3FBA0CF3u),
    std::bit_cast<float>(0x4004E0DDu), std::bit_cast<float>(0x3D0689ACu), std::bit_cast<float>(0xC01B4EA7u), std::bit_cast<float>(0x3FEF59CBu), std::bit_cast<float>(0xBEA78151u), std::bit_cast<float>(0xC010D2D0u), std::bit_cast<float>(0xBFF74DC1u), std::bit_cast<float>(0xBF37C1F7u),
};

constexpr double cos_expected[32] = {
    std::bit_cast<double>(0x3FB88B5CA6BBF6C4ull), std::bit_cast<double>(0x3FD7B0631BAFFF2Full), std::bit_cast<double>(0xBFDD416E79A5F7FAull), std::bit_cast<double>(0xBFDEBE78FA0A8B57ull), std::bit_cast<double>(0xBFEFA465C4834403ull), std::bit_cast<double>(0xBFEF75A0B3BBBF1Dull), std::bit_cast<double>(0xBFE0A572F4A60D94ull), std::bit_cast<double>(0x3FE4823CE2108679ull),
    std::bit_cast<double>(0x3FEF83E96B933C25ull), std::bit_cast<double>(0x3FE3925845371B8Aull), std::bit_cast<double>(0xBFEC9D1448862B98ull), std::bit_cast<double>(0xBFED0BD500DD549Bull), std::bit_cast<double>(0x3FD992E130E6A266ull), std::bit_cast<double>(0xBFE424578F3638C8ull), std::bit_cast<double>(0xBFDC873B4E6DA9DFull), std::bit_cast<double>(0xBFEBC6CFCF744AF3ull),
    std::bit_cast<double>(0x3FE3EBD8AE5C5E0Cull), std::bit_cast<double>(0xBFC630980EAE6514ull), std::bit_cast<double>(0x3FEEF57A5A0E039Cull), std::bit_cast<double>(0xBFE8BFC817CBACBEull), std::bit_cast<double>(0xBFE7E0AE9EF7AC69ull), std::bit_cast<double>(0x3FEE6C2592850974ull), std::bit_cast<double>(0xBFEFFE85CA4C05EAull), std::bit_cast<double>(0x3FBDF43425B2F341ull),
    std::bit_cast<double>(0xBFDEFCD7409B48DAull), std::bit_cast<double>(0x3FEFFB94D367B624ull), std::bit_cast<double>(0xBFE82A2B488BDEFFull), std::bit_cast<double>(0xBFD2DC34CF9FAF1Full), std::bit_cast<double>(0x3FEE4D7D95A8D230ull), std::bit_cast<double>(0xBFE46B957784170Eull), std::bit_cast<double>(0xBFD69F09EDC2DAD0ull), std::bit_cast<double>(0x3FE81AA494AB96DBull),
};

constexpr float atan2_y[32] = {
    std::bit_cast<float>(0x420DB65Bu), std::bit_cast<float>(0x42A1B342u), std::bit_cast<float>(0xC0B4A631u), std::bit_cast<float>(0x4238223Cu), std::bit_cast<float>(0xC1DCB0AEu), std::bit_cast<float>(0xC1E1DD05u), std::bit_cast<float>(0x425204A9u), std::bit_cast<float>(0xC219057Cu),
    std::bit_cast<float>(0xC2AA562Cu), std::bit_cast<float>(0x41C0E666u), std::bit_cast<float>(0xC1B4FA0Eu), std::bit_cast<float>(0xBEAD1EC0u), std::bit_cast<float>(0xC24B58F2u), std::bit_cast<float>(0x42A2A4DEu), std::bit_cast<float>(0x412E4122u), std::bit_cast<float>(0x40AF8809u),
    std::bit_cast<float>(0x423A0268u), std::bit_cast<float>(0xC2995081u), std::bit_cast<float>(0x4233CFA4u), std::bit_cast<float>(0x42328B4Du), std::bit_cast<float>(0x3F046818u), std::bit_cast<float>(0xC1C8934Au), std::bit_cast<float>(0x429A6A19u), std::bit_cast<float>(0xC18701F0u),
    std::bit_cast<float>(0xC2245B51u), std::bit_cast<float>(0xC26F5F8Au), std::bit_cast<float>(0x41974CD6u), std::bit_cast<float>(0xC296469Eu), std::bit_cast<float>(0xC21787ADu), std::bit_cast<float>(0xC2AC48ABu), std::bit_cast<float>(0x4181E396u), std::bit_cast<float>(0x4220018Cu),
};

constexpr float atan2_x[32] = {
    std::bit_cast<float>(0xC183D1AEu), std::bit_cast<float>(0xC22EA29Bu), std::bit_cast<float>(0xC2605235u), std::bit_cast<float>(0x4160075Eu), std::bit_cast<float>(0x42BD35B4u), std::bit_cast<float>(0xC25A1070u), std::bit_cast<float>(0x42B61340u), std::bit_cast<float>(0xC20D57CDu),
    std::bit_cast<float>(0x42C0DBC2u), std::bit_cast<float>(0xC1DF93D7u), std::bit_cast<float>(0x41CFC6DEu), std::bit_cast<float>(0xC0634F9Au), std::bit_cast<float>(0xC23A8AC3u), std::bit_cast<float>(0xC095B596u), std::bit_cast<float>(0x426A572Du), std::bit_cast<float>(0xC2B3DD88u),
    std::bit_cast<float>(0x42A22C87u), std::bit_cast<float>(0xC18573B2u), std::bit_cast<float>(0xC220D820u), std::bit_cast<float>(0x413A6CC2u), std::bit_cast<float>(0xC204F3C7u), std::bit_cast<float>(0xC2AE3740u), std::bit_cast<float>(0x4293E1CEu), std::bit_cast<float>(0x423ACC95u),
    std::bit_cast<float>(0xC23D9906u), std::bit_cast<float>(0x42470AADu), std::bit_cast<float>(0xC270E857u), std::bit_cast<float>(0x40C34849u), std::bit_cast<float>(0xC240510Eu), std::bit_cast<float>(0x40D2C99Fu), std::bit_cast<float>(0xC2C517DCu), std::bit_cast<float>(0xC1908A8Au),
};

constexpr double atan2_expected[32] = {
    std::bit_cast<double>(0x40000C8E7E178DFBull), std::bit_cast<double>(0x40008704C131044Aull), std::bit_cast<double>(0xC0085483646298C0ull), std::bit_cast<double>(0x3FF46889CADDC496ull), std::bit_cast<double>(0xBFD22897F8A8B7C5ull), std::bit_cast<double>(0xC0054F57AE1DE0F2ull), std::bit_cast<double>(0x3FE0BD89EAA402F3ull), std::bit_cast<double>(0xC002884715CE5577ull),
    std::bit_cast<double>(0xBFE726A4AEE7CB34ull), std::bit_cast<double>(0x40037011A5B555F9ull), std::bit_cast<double>(0xBFE6EE216AF59B21ull), std::bit_cast<double>(0xC0085F990D95E7D2ull), std::bit_cast<double>(0xC002814417BE4077ull), std::bit_cast<double>(0x3FFA0D5CFCECB11Dull), std::bit_cast<double>(0x3FC786C749311743ull), std::bit_cast<double>(0x4008A538766F66E5ull),
    std::bit_cast<double>(0x3FE0A98C348DABFAull), std::bit_cast<double>(0xBFFC8FA2A2F08F31ull), std::bit_cast<double>(0x400267938738825Bull), std::bit_cast<double>(0x3FF50C1F2079B189ull), std::bit_cast<double>(0x4009021D9B931F79ull), std::bit_cast<double>(0xC006E407283BB096ull), std::bit_cast<double>(0x3FE9D2FA1DEB1063ull), std::bit_cast<double>(0xBFD631755AB3690Dull),
    std::bit_cast<double>(0xC0036B491B4914E5ull), std::bit_cast<double>(0xBFEC117B0936D191ull), std::bit_cast<double>(0x4006B2D62F19E27Full), std::bit_cast<double>(0xBFF7D60A4C30DCEEull), std::bit_cast<double>(0xC003CB499D1B9E3Dull), std::bit_cast<double>(0xBFF7E9606D59E70Cull), std::bit_cast<double>(0x4007D390EAF40CEBull), std::bit_cast<double>(0x3FFFEBB0B23A8957ull),
};

constexpr float exp_inputs[32] = {
    std::bit_cast<float>(0x4104C75Du), std::bit_cast<float>(0x40D05794u), std::bit_cast<float>(0x3FA4B906u), std::bit_cast<float>(0xC0F41E51u), std::bit_cast<float>(0x3F19C938u), std::bit_cast<float>(0x4036C2C7u), std::bit_cast<float>(0x410C8AD6u), std::bit_cast<float>(0xC051F3ADu),
    std::bit_cast<float>(0xC11996A1u), std::bit_cast<float>(0x40FEB6C4u), std::bit_cast<float>(0x40DE30FFu), std::bit_cast<float>(0xC063E72Fu), std::bit_cast<float>(0xC11EA8CCu), std::bit_cast<float>(0xC0C45DEAu), std::bit_cast<float>(0x4091C508u), std::bit_cast<float>(0xBFCFFEE0u),
    std::bit_cast<float>(0xC0E2C8B3u), std::bit_cast<float>(0x410A9A34u), std::bit_cast<float>(0xC116C4F6u), std::bit_cast<float>(0xC0F34F78u), std::bit_cast<float>(0xBFFAAA28u), std::bit_cast<float>(0x3FCA49B4u), std::bit_cast<float>(0xC1142C17u), std::bit_cast<float>(0x4099F5E6u),
    std::bit_cast<float>(0x3DB31AA0u), std::bit_cast<float>(0xC0B92528u), std::bit_cast<float>(0xC0E7B8BCu), std::bit_cast<float>(0xBFDE152Au), std::bit_cast<float>(0x408F8E30u), std::bit_cast<float>(0xC03C7028u), std::bit_cast<float>(0xC110786Au), std::bit_cast<float>(0x4107E763u),
};

constexpr double exp_expected[32] = {
    std::bit_cast<double>(0x40AF6511E598B778ull), std::bit_cast<double>(0x4085025326A4CAD5ull), std::bit_cast<double>(0x400CF8E47D899C06ull), std::bit_cast<double>(0x3F3FDEA166FC1598ull), std::bit_cast<double>(0x3FFD2CD2D1EDF045ull), std::bit_cast<double>(0x403162B21C5514C1ull), std::bit_cast<double>(0x40B980422C37DD16ull), std::bit_cast<double>(0x3FA3418E6F379BDDull),
    std::bit_cast<double>(0x3F11C47F26FC1498ull), std::bit_cast<double>(0x40A65F0F234B37DBull), std::bit_cast<double>(0x4090317C6FB65F8Bull), std::bit_cast<double>(0x3F9D17B9A71ED940ull), std::bit_cast<double>(0x3F09E20C12CFA8E3ull), std::bit_cast<double>(0x3F61B735C3FE0C3Cull), std::bit_cast<double>(0x4057C8AB36BD4CC8ull), std::bit_cast<double>(0x3FC9349F90C12712ull),
    std::bit_cast<double>(0x3F4B640D722DE163ull), std::bit_cast<double>(0x40B696D2AED493C1ull), std::bit_cast<double>(0x3F1530D2A7F60C8Eull), std::bit_cast<double>(0x3F4057A1130B15C5ull), std::bit_cast<double>(0x3FC20F6B7F9A00D0ull), std::bit_cast<double>(0x40136D55EBB6B4A7ull), std::bit_cast<double>(0x3F18ECE35CB9CF71ull), std::bit_cast<double>(0x405EB8C7F5ED93DDull),
    std::bit_cast<double>(0x3FF17656854FE6DCull), std::bit_cast<double>(0x3F6928231CCAB982ull), std::bit_cast<double>(0x3F47796D23CE08D5ull), std::bit_cast<double>(0x3FC694293D8DAB75ull), std::bit_cast<double>(0x4056319C357E9C0Dull), std::bit_cast<double>(0x3FAAF32BE05AA5DFull), std::bit_cast<double>(0x3F1F69F7077DC145ull), std::bit_cast<double>(0x40B31552F4FBD315ull),
};

constexpr float ln_inputs[32] = {
    std::bit_cast<float>(0x3B8B33BDu), std::bit_cast<float>(0x41D6E6E5u), std::bit_cast<float>(0x43D0EEBAu), std::bit_cast<float>(0x3D9E4781u), std::bit_cast<float>(0x41B63240u), std::bit_cast<float>(0x3CBB4AF4u), std::bit_cast<float>(0x441F38ADu), std::bit_cast<float>(0x3C1BC1A5u),
    std::bit_cast<float>(0x42BC81F5u), std::bit_cast<float>(0x4174F21Bu), std::bit_cast<float>(0x3F2D0357u), std::bit_cast<float>(0x3D9658E9u), std::bit_cast<float>(0x3DE43CF9u), std::bit_cast<float>(0x3B03ED84u), std::bit_cast<float>(0x44620DC5u), std::bit_cast<float>(0x3B079B23u),
    std::bit_cast<float>(0x43D7ABD7u), std::bit_cast<float>(0x418227D5u), std::bit_cast<float>(0x406F39A7u), std::bit_cast<float>(0x3C85F2B5u), std::bit_cast<float>(0x3AB79222u), std::bit_cast<float>(0x42ACDD87u), std::bit_cast<float>(0x3EE25522u), std::bit_cast<float>(0x3CA3059Eu),
    std::bit_cast<float>(0x3E51E698u), std::bit_cast<float>(0x3BDCD5F5u), std::bit_cast<float>(0x43BF5BA1u), std::bit_cast<float>(0x4292306Fu), std::bit_cast<float>(0x3FE96B6Eu), std::bit_cast<float>(0x419CB20Au), std::bit_cast<float>(0x3D1D3A4Bu), std::bit_cast<float>(0x41739A95u),
};

constexpr double ln_expected[32] = {
    std::bit_cast<double>(0xC015D85A022EF19Aull), std::bit_cast<double>(0x400A536F9FEF315Bull), std::bit_cast<double>(0x4018240099729294ull), std::bit_cast<double>(0xC0047B6865AC63E6ull), std::bit_cast<double>(0x400901512823C814ull), std::bit_cast<double>(0xC00E39D6070721D9ull), std::bit_cast<double>(0x4019D38C5318D91Aull), std::bit_cast<double>(0xC0129F816ADBA875ull),
    std::bit_cast<double>(0x40122F185D4FF20Full), std::bit_cast<double>(0x4005D3DC8245DDC4ull), std::bit_cast<double>(0xBFD9136C1976D9FAull), std::bit_cast<double>(0xC004E4B3C3DE94CEull), std::bit_cast<double>(0xC0018DC8145DB611ull), std::bit_cast<double>(0xC018D51832AF699Full), std::bit_cast<double>(0x401B3A6FDB995034ull), std::bit_cast<double>(0xC018B8EF8873B701ull),
    std::bit_cast<double>(0x40184482126E02C1ull), std::bit_cast<double>(0x40065076C9949592ull), std::bit_cast<double>(0x3FF518AAD7A7E42Dull), std::bit_cast<double>(0xC010742F275D4AACull), std::bit_cast<double>(0xC01A489A656F4FF5ull), std::bit_cast<double>(0x4011D663F8B792B0ull), std::bit_cast<double>(0xBFEA1F498A928680ull), std::bit_cast<double>(0xC00F56130F4F16F5ull),
    std::bit_cast<double>(0xBFF95B7E038E0A9Aull), std::bit_cast<double>(0xC013FFC88839CC78ull), std::bit_cast<double>(0x4017CA07205AAC4Bull), std::bit_cast<double>(0x40112AC1ADAFAA7Cull), std::bit_cast<double>(0x3FE339D0ECA0F5C3ull), std::bit_cast<double>(0x4007CC84CC4CCE60ull), std::bit_cast<double>(0xC00A14A021672214ull), std::bit_cast<double>(0x4005C89C669A8420ull),
};

}  // namespace

#endif
