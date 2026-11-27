//! Boss loot rows from AtlasLoot Instances (classic). Generated; do not edit by hand.
//! Source: AtlasLoot/Instances/instances.en.lua + AtlasLootBossButtons.

/// One notable drop on a boss.
#[derive(Clone, Copy, Debug)]
pub struct AtlasDrop {
    pub entry: u32,
    pub quality: u8,
    pub icon: &'static str,
    pub chance: &'static str,
}

const DROPS_AQ20ANDOROV: &[AtlasDrop] = &[
    AtlasDrop { entry: 22221, quality: 1, icon: "INV_Scroll_03", chance: "" },
    AtlasDrop { entry: 22219, quality: 1, icon: "INV_Scroll_03", chance: "" },
    AtlasDrop { entry: 22191, quality: 4, icon: "INV_Chest_Chain_17", chance: "" },
    AtlasDrop { entry: 22198, quality: 4, icon: "INV_Shield_22", chance: "" },
];

const DROPS_AQ20AYAMISS: &[AtlasDrop] = &[
    AtlasDrop { entry: 21479, quality: 4, icon: "INV_Gauntlets_31", chance: "6.18%" },
    AtlasDrop { entry: 21478, quality: 4, icon: "INV_Weapon_Bow_13", chance: "10.14%" },
    AtlasDrop { entry: 21466, quality: 4, icon: "INV_Mace23", chance: "2.06%" },
    AtlasDrop { entry: 21484, quality: 3, icon: "INV_Helmet_15", chance: "15.85%" },
    AtlasDrop { entry: 21480, quality: 3, icon: "INV_Gauntlets_10", chance: "17.10%" },
    AtlasDrop { entry: 21482, quality: 3, icon: "INV_Boots_Chain_02", chance: "4.92%" },
    AtlasDrop { entry: 21481, quality: 3, icon: "INV_Boots_Plate_05", chance: "11.08%" },
    AtlasDrop { entry: 21483, quality: 3, icon: "INV_Jewelry_Ring_AhnQiraj_05", chance: "16.32%" },
    AtlasDrop { entry: 20890, quality: 4, icon: "INV_Qiraj_HiltOrnate", chance: "8.21%" },
    AtlasDrop { entry: 20886, quality: 4, icon: "INV_Qiraj_HiltSpiked", chance: "8.24%" },
    AtlasDrop { entry: 20885, quality: 3, icon: "INV_Qiraj_DrapeMartial", chance: "10.97%" },
    AtlasDrop { entry: 20889, quality: 3, icon: "INV_Bracer_18", chance: "8.85%" },
    AtlasDrop { entry: 20888, quality: 3, icon: "INV_Qiraj_RingCeremonial", chance: "27.50%" },
    AtlasDrop { entry: 20884, quality: 3, icon: "INV_Qiraj_RingMagisterial", chance: "26.98%" },
];

const DROPS_AQ20BURU: &[AtlasDrop] = &[
    AtlasDrop { entry: 21487, quality: 4, icon: "INV_Gauntlets_12", chance: "2.64%" },
    AtlasDrop { entry: 21486, quality: 4, icon: "INV_Gauntlets_30", chance: "5.22%" },
    AtlasDrop { entry: 21485, quality: 4, icon: "INV_Shield_22", chance: "7.88%" },
    AtlasDrop { entry: 21491, quality: 3, icon: "INV_Bracer_03", chance: "16.51%" },
    AtlasDrop { entry: 21489, quality: 3, icon: "INV_Boots_Cloth_05", chance: "15.95%" },
    AtlasDrop { entry: 21490, quality: 3, icon: "INV_Boots_Plate_04", chance: "15.99%" },
    AtlasDrop { entry: 21488, quality: 3, icon: "INV_Misc_AhnQirajTrinket_02", chance: "17.22%" },
    AtlasDrop { entry: 20890, quality: 4, icon: "INV_Qiraj_HiltOrnate", chance: "8.98%" },
    AtlasDrop { entry: 20886, quality: 4, icon: "INV_Qiraj_HiltSpiked", chance: "8.31%" },
    AtlasDrop { entry: 20885, quality: 3, icon: "INV_Qiraj_DrapeMartial", chance: "9.84%" },
    AtlasDrop { entry: 20889, quality: 3, icon: "INV_Bracer_18", chance: "9.77%" },
    AtlasDrop { entry: 20888, quality: 3, icon: "INV_Qiraj_RingCeremonial", chance: "25.58%" },
    AtlasDrop { entry: 20884, quality: 3, icon: "INV_Qiraj_RingMagisterial", chance: "26.98%" },
];

const DROPS_AQ20CAPTAIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 21809, quality: 3, icon: "INV_Jewelry_Necklace_14", chance: "3.20%" },
    AtlasDrop { entry: 21810, quality: 3, icon: "INV_Boots_Cloth_05", chance: "3.11%" },
    AtlasDrop { entry: 21806, quality: 3, icon: "INV_Hammer_04", chance: "3.04%" },
];

const DROPS_AQ20CLASSBOOKS: &[AtlasDrop] = &[
    AtlasDrop { entry: 21284, quality: 3, icon: "INV_Misc_Book_09", chance: "5.15%" },
    AtlasDrop { entry: 21287, quality: 3, icon: "INV_Misc_Book_09", chance: "4.89%" },
    AtlasDrop { entry: 21285, quality: 3, icon: "INV_Misc_Book_09", chance: "4.91%" },
    AtlasDrop { entry: 21279, quality: 3, icon: "INV_Misc_Book_07", chance: "5.15%" },
    AtlasDrop { entry: 21214, quality: 3, icon: "INV_Misc_Book_07", chance: "5.10%" },
    AtlasDrop { entry: 21280, quality: 3, icon: "INV_Misc_Book_07", chance: "5.03%" },
    AtlasDrop { entry: 21281, quality: 3, icon: "INV_Misc_Book_06", chance: "4.23%" },
    AtlasDrop { entry: 21283, quality: 3, icon: "INV_Misc_Book_06", chance: "3.82%" },
    AtlasDrop { entry: 21282, quality: 3, icon: "INV_Misc_Book_06", chance: "4.51%" },
    AtlasDrop { entry: 21300, quality: 3, icon: "INV_Misc_Book_10", chance: "4.29%" },
    AtlasDrop { entry: 21303, quality: 3, icon: "INV_Misc_Book_10", chance: "4.79%" },
    AtlasDrop { entry: 21302, quality: 3, icon: "INV_Misc_Book_10", chance: "5.47%" },
    AtlasDrop { entry: 21294, quality: 3, icon: "INV_Misc_Book_11", chance: "4.12%" },
    AtlasDrop { entry: 21296, quality: 3, icon: "INV_Misc_Book_11", chance: "4.20%" },
    AtlasDrop { entry: 21295, quality: 3, icon: "INV_Misc_Book_11", chance: "4.00%" },
    AtlasDrop { entry: 21306, quality: 3, icon: "INV_Misc_Book_02", chance: "4.85%" },
    AtlasDrop { entry: 21304, quality: 3, icon: "INV_Misc_Book_02", chance: "4.66%" },
    AtlasDrop { entry: 21307, quality: 3, icon: "INV_Misc_Book_02", chance: "4.65%" },
    AtlasDrop { entry: 21291, quality: 3, icon: "INV_Misc_StoneTablet_11", chance: "2.05%" },
    AtlasDrop { entry: 21292, quality: 3, icon: "INV_Misc_StoneTablet_11", chance: "1.67%" },
    AtlasDrop { entry: 21293, quality: 3, icon: "INV_Misc_StoneTablet_11", chance: "1.81%" },
    AtlasDrop { entry: 21288, quality: 3, icon: "INV_Misc_Book_08", chance: "3.50%" },
    AtlasDrop { entry: 21289, quality: 3, icon: "INV_Misc_Book_08", chance: "3.07%" },
    AtlasDrop { entry: 21290, quality: 3, icon: "INV_Misc_Book_08", chance: "3.09%" },
    AtlasDrop { entry: 21298, quality: 3, icon: "INV_Misc_Book_03", chance: "4.84%" },
    AtlasDrop { entry: 21299, quality: 3, icon: "INV_Misc_Book_03", chance: "4.78%" },
    AtlasDrop { entry: 21297, quality: 3, icon: "INV_Misc_Book_03", chance: "4.83%" },
];

const DROPS_AQ20KURINNAXX: &[AtlasDrop] = &[
    AtlasDrop { entry: 21499, quality: 4, icon: "INV_Chest_Cloth_17", chance: "7.34%" },
    AtlasDrop { entry: 21498, quality: 4, icon: "INV_Weapon_ShortBlade_12", chance: "7.53%" },
    AtlasDrop { entry: 21502, quality: 3, icon: "INV_Bracer_19", chance: "13.79%" },
    AtlasDrop { entry: 21501, quality: 3, icon: "INV_Gauntlets_24", chance: "12.91%" },
    AtlasDrop { entry: 21500, quality: 3, icon: "INV_Belt_05", chance: "14.84%" },
    AtlasDrop { entry: 21503, quality: 3, icon: "INV_Belt_13", chance: "14.38%" },
    AtlasDrop { entry: 20885, quality: 3, icon: "INV_Qiraj_DrapeMartial", chance: "30.25%" },
    AtlasDrop { entry: 20889, quality: 3, icon: "INV_Bracer_18", chance: "30.83%" },
    AtlasDrop { entry: 20888, quality: 3, icon: "INV_Qiraj_RingCeremonial", chance: "7.80%" },
    AtlasDrop { entry: 20884, quality: 3, icon: "INV_Qiraj_RingMagisterial", chance: "7.98%" },
];

const DROPS_AQ20MOAM: &[AtlasDrop] = &[
    AtlasDrop { entry: 21472, quality: 4, icon: "INV_Helmet_62", chance: "7.76%" },
    AtlasDrop { entry: 21467, quality: 4, icon: "INV_Chest_Leather_07", chance: "6.76%" },
    AtlasDrop { entry: 21479, quality: 4, icon: "INV_Gauntlets_31", chance: "7.12%" },
    AtlasDrop { entry: 21471, quality: 4, icon: "INV_Mace_21", chance: "7.39%" },
    AtlasDrop { entry: 21455, quality: 3, icon: "INV_Helmet_01", chance: "14.08%" },
    AtlasDrop { entry: 21468, quality: 3, icon: "INV_Shoulder_25", chance: "15.86%" },
    AtlasDrop { entry: 21474, quality: 3, icon: "INV_Shoulder_29", chance: "15.25%" },
    AtlasDrop { entry: 21470, quality: 3, icon: "INV_Misc_Cape_16", chance: "14.23%" },
    AtlasDrop { entry: 21469, quality: 3, icon: "INV_Gauntlets_05", chance: "15.28%" },
    AtlasDrop { entry: 21476, quality: 3, icon: "INV_Pants_Mail_15", chance: "6.81%" },
    AtlasDrop { entry: 21475, quality: 3, icon: "INV_Pants_Plate_01", chance: "10.39%" },
    AtlasDrop { entry: 21477, quality: 3, icon: "INV_Jewelry_Ring_AhnQiraj_04", chance: "14.42%" },
    AtlasDrop { entry: 21473, quality: 3, icon: "INV_Misc_Eye_01", chance: "14.74%" },
    AtlasDrop { entry: 20890, quality: 4, icon: "INV_Qiraj_HiltOrnate", chance: "33.16%" },
    AtlasDrop { entry: 20886, quality: 4, icon: "INV_Qiraj_HiltSpiked", chance: "36.38%" },
    AtlasDrop { entry: 20888, quality: 3, icon: "INV_Qiraj_RingCeremonial", chance: "8.34%" },
    AtlasDrop { entry: 20884, quality: 3, icon: "INV_Qiraj_RingMagisterial", chance: "7.56%" },
    AtlasDrop { entry: 22220, quality: 3, icon: "INV_Scroll_05", chance: "4.11%" },
    AtlasDrop { entry: 22194, quality: 4, icon: "INV_Gauntlets_31", chance: "" },
];

const DROPS_AQ20OSSIRIAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 21460, quality: 4, icon: "INV_Helmet_09", chance: "12.18%" },
    AtlasDrop { entry: 21454, quality: 4, icon: "INV_Shoulder_18", chance: "4.10%" },
    AtlasDrop { entry: 21453, quality: 4, icon: "INV_Shoulder_28", chance: "6.96%" },
    AtlasDrop { entry: 21456, quality: 4, icon: "INV_Misc_Cape_06", chance: "10.89%" },
    AtlasDrop { entry: 21464, quality: 4, icon: "INV_Bracer_07", chance: "12.62%" },
    AtlasDrop { entry: 21457, quality: 4, icon: "INV_Bracer_19", chance: "10.74%" },
    AtlasDrop { entry: 21462, quality: 4, icon: "INV_Gauntlets_19", chance: "11.89%" },
    AtlasDrop { entry: 21458, quality: 4, icon: "INV_Gauntlets_24", chance: "13.25%" },
    AtlasDrop { entry: 21463, quality: 4, icon: "INV_Belt_18", chance: "12.27%" },
    AtlasDrop { entry: 21461, quality: 4, icon: "INV_Pants_Cloth_06", chance: "12.83%" },
    AtlasDrop { entry: 21459, quality: 4, icon: "INV_Weapon_Crossbow_06", chance: "6.12%" },
    AtlasDrop { entry: 21715, quality: 4, icon: "INV_Mace_24", chance: "5.95%" },
    AtlasDrop { entry: 21452, quality: 4, icon: "INV_Staff_12", chance: "10.32%" },
    AtlasDrop { entry: 20890, quality: 4, icon: "INV_Qiraj_HiltOrnate", chance: "30.69%" },
    AtlasDrop { entry: 20886, quality: 4, icon: "INV_Qiraj_HiltSpiked", chance: "35.27%" },
    AtlasDrop { entry: 20888, quality: 3, icon: "INV_Qiraj_RingCeremonial", chance: "8.53%" },
    AtlasDrop { entry: 20884, quality: 3, icon: "INV_Qiraj_RingMagisterial", chance: "9.65%" },
    AtlasDrop { entry: 21220, quality: 4, icon: "Ability_Hunter_Pet_Owl", chance: "100.00%" },
    AtlasDrop { entry: 21504, quality: 4, icon: "INV_Jewelry_Necklace_AhnQiraj_03", chance: "" },
    AtlasDrop { entry: 21507, quality: 4, icon: "INV_Jewelry_Necklace_AhnQiraj_03", chance: "" },
    AtlasDrop { entry: 21505, quality: 4, icon: "INV_Jewelry_Necklace_AhnQiraj_03", chance: "" },
    AtlasDrop { entry: 21506, quality: 4, icon: "INV_Jewelry_Necklace_AhnQiraj_03", chance: "" },
];

const DROPS_AQ20RAJAXX: &[AtlasDrop] = &[
    AtlasDrop { entry: 21493, quality: 4, icon: "INV_Boots_08", chance: "8.13%" },
    AtlasDrop { entry: 21492, quality: 4, icon: "INV_Sword_56", chance: "10.04%" },
    AtlasDrop { entry: 21496, quality: 3, icon: "INV_Bracer_13", chance: "15.79%" },
    AtlasDrop { entry: 21494, quality: 3, icon: "INV_Belt_25", chance: "15.13%" },
    AtlasDrop { entry: 21495, quality: 3, icon: "INV_Pants_Plate_15", chance: "15.47" },
    AtlasDrop { entry: 21497, quality: 3, icon: "INV_Boots_Chain_11", chance: "15.45%" },
    AtlasDrop { entry: 20885, quality: 3, icon: "INV_Qiraj_DrapeMartial", chance: "33.97%" },
    AtlasDrop { entry: 20889, quality: 3, icon: "INV_Bracer_18", chance: "36.51%" },
    AtlasDrop { entry: 20888, quality: 3, icon: "INV_Qiraj_RingCeremonial", chance: "8.56%" },
    AtlasDrop { entry: 20884, quality: 3, icon: "INV_Qiraj_RingMagisterial", chance: "8.82%" },
];

const DROPS_AQ20TRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 21804, quality: 3, icon: "INV_Helmet_24", chance: "0.12%" },
    AtlasDrop { entry: 21803, quality: 3, icon: "INV_Helmet_03", chance: "0.14%" },
    AtlasDrop { entry: 21805, quality: 3, icon: "INV_Shoulder_26", chance: "0.25%" },
    AtlasDrop { entry: 20873, quality: 3, icon: "INV_QirajIdol_Alabaster", chance: "0.5%" },
    AtlasDrop { entry: 20869, quality: 3, icon: "INV_QirajIdol_Amber", chance: "0.6%" },
    AtlasDrop { entry: 20866, quality: 3, icon: "INV_QirajIdol_Azure", chance: "0.6%" },
    AtlasDrop { entry: 20870, quality: 3, icon: "INV_QirajIdol_Jasper", chance: "0.6%" },
    AtlasDrop { entry: 20868, quality: 3, icon: "INV_QirajIdol_Lambent", chance: "0.6%" },
    AtlasDrop { entry: 20871, quality: 3, icon: "INV_QirajIdol_Obsidian", chance: "0.6%" },
    AtlasDrop { entry: 20867, quality: 3, icon: "INV_QirajIdol_Onyx", chance: "0.5%" },
    AtlasDrop { entry: 20872, quality: 3, icon: "INV_QirajIdol_Vermillion", chance: "0.5%" },
    AtlasDrop { entry: 21761, quality: 1, icon: "INV_Misc_Key_08", chance: "8.78%" },
    AtlasDrop { entry: 21156, quality: 1, icon: "INV_Misc_Bag_13", chance: "100%" },
    AtlasDrop { entry: 21801, quality: 3, icon: "INV_Wand_04", chance: "0.17%" },
    AtlasDrop { entry: 21800, quality: 3, icon: "INV_Weapon_Rifle_10", chance: "0.10%" },
    AtlasDrop { entry: 21802, quality: 3, icon: "INV_Sword_32", chance: "0.14%" },
    AtlasDrop { entry: 20864, quality: 2, icon: "INV_Scarab_Bone", chance: "0.84%" },
    AtlasDrop { entry: 20861, quality: 2, icon: "INV_Scarab_Bronze", chance: "0.88%" },
    AtlasDrop { entry: 20863, quality: 2, icon: "INV_Scarab_Clay", chance: "0.95%" },
    AtlasDrop { entry: 20862, quality: 2, icon: "INV_Scarab_Crystal", chance: "0.99%" },
    AtlasDrop { entry: 20859, quality: 2, icon: "INV_Scarab_Gold", chance: "0.96%" },
    AtlasDrop { entry: 20865, quality: 2, icon: "INV_Scarab_Ivory", chance: "0.93%" },
    AtlasDrop { entry: 20860, quality: 2, icon: "INV_Scarab_Silver", chance: "1.82%" },
    AtlasDrop { entry: 20858, quality: 2, icon: "INV_Scarab_Stone", chance: "0.86%" },
    AtlasDrop { entry: 22203, quality: 1, icon: "INV_Stone_15", chance: "" },
    AtlasDrop { entry: 22202, quality: 1, icon: "INV_Misc_StoneTablet_01", chance: "" },
];

const DROPS_AQ40CTHUN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22732, quality: 4, icon: "INV_Jewelry_Necklace_AhnQiraj_04", chance: "10.62%" },
    AtlasDrop { entry: 21583, quality: 4, icon: "INV_Misc_Cape_02", chance: "14.45%" },
    AtlasDrop { entry: 22731, quality: 4, icon: "INV_Misc_Cape_18", chance: "16.34%" },
    AtlasDrop { entry: 22730, quality: 4, icon: "INV_Belt_12", chance: "10.41%" },
    AtlasDrop { entry: 21582, quality: 4, icon: "INV_Belt_31", chance: "15.04%" },
    AtlasDrop { entry: 21586, quality: 4, icon: "INV_Belt_26", chance: "11.24%" },
    AtlasDrop { entry: 21585, quality: 4, icon: "INV_Gauntlets_17", chance: "13.63%" },
    AtlasDrop { entry: 21581, quality: 4, icon: "INV_Gauntlets_31", chance: "12.04%" },
    AtlasDrop { entry: 21596, quality: 4, icon: "INV_Jewelry_Ring_AhnQiraj_06", chance: "11.83%" },
    AtlasDrop { entry: 21579, quality: 4, icon: "INV_Misc_AhnQirajTrinket_05", chance: "12.18%" },
    AtlasDrop { entry: 21839, quality: 4, icon: "INV_Mace22", chance: "4.75%" },
    AtlasDrop { entry: 21126, quality: 4, icon: "INV_Weapon_Shortblade_33", chance: "6.84%" },
    AtlasDrop { entry: 21134, quality: 4, icon: "INV_Axe_24", chance: "5.93%" },
    AtlasDrop { entry: 20929, quality: 4, icon: "INV_Qiraj_CarapaceOldGod", chance: "100%" },
    AtlasDrop { entry: 20933, quality: 4, icon: "INV_Qiraj_HuskOldGod", chance: "100%" },
    AtlasDrop { entry: 21221, quality: 4, icon: "Spell_Shadow_DetectInvisibility", chance: "100%" },
    AtlasDrop { entry: 21712, quality: 4, icon: "INV_Jewelry_Necklace_AhnQiraj_02", chance: "" },
    AtlasDrop { entry: 21710, quality: 4, icon: "INV_Misc_Cape_10", chance: "" },
    AtlasDrop { entry: 21709, quality: 4, icon: "INV_Jewelry_Ring_AhnQiraj_02", chance: "" },
    AtlasDrop { entry: 22734, quality: 5, icon: "INV_QirajIdol_Sun", chance: "100%" },
    AtlasDrop { entry: 22631, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
    AtlasDrop { entry: 22589, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
    AtlasDrop { entry: 22630, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
    AtlasDrop { entry: 22632, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
];

const DROPS_AQ40OURO: &[AtlasDrop] = &[
    AtlasDrop { entry: 21615, quality: 4, icon: "INV_Helmet_51", chance: "28.63%" },
    AtlasDrop { entry: 21611, quality: 4, icon: "INV_Bracer_13", chance: "24.44%" },
    AtlasDrop { entry: 23558, quality: 4, icon: "INV_Shield_23", chance: "2.90%" },
    AtlasDrop { entry: 23570, quality: 4, icon: "INV_Misc_EngGizmos_19", chance: "2.80%" },
    AtlasDrop { entry: 21610, quality: 4, icon: "INV_Shield_24", chance: "16.54%" },
    AtlasDrop { entry: 23557, quality: 4, icon: "INV_Weapon_Rifle_10", chance: "3.95%" },
    AtlasDrop { entry: 20927, quality: 4, icon: "INV_Qiraj_OuroHide", chance: "100%" },
    AtlasDrop { entry: 20931, quality: 4, icon: "INV_Qiraj_SkinSandworm", chance: "100%" },
    AtlasDrop { entry: 21237, quality: 4, icon: "INV_Staff_20", chance: "5.20%" },
    AtlasDrop { entry: 21268, quality: 4, icon: "INV_Mace_24", chance: "" },
    AtlasDrop { entry: 21273, quality: 4, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 21275, quality: 4, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 21232, quality: 4, icon: "INV_Staff_24", chance: "4.10%" },
    AtlasDrop { entry: 21242, quality: 4, icon: "INV_Axe_26", chance: "" },
    AtlasDrop { entry: 21244, quality: 4, icon: "INV_Weapon_Shortblade_35", chance: "" },
    AtlasDrop { entry: 21272, quality: 4, icon: "INV_Weapon_Rifle_11", chance: "" },
    AtlasDrop { entry: 21269, quality: 4, icon: "INV_Shield_23", chance: "" },
];

const DROPS_AQ40TRASH1: &[AtlasDrop] = &[
    AtlasDrop { entry: 21838, quality: 4, icon: "INV_Chest_Cloth_48", chance: "0.20%" },
    AtlasDrop { entry: 21888, quality: 4, icon: "INV_Gauntlets_14", chance: "0.16%" },
    AtlasDrop { entry: 21889, quality: 4, icon: "INV_Gauntlets_19", chance: "0.39%" },
    AtlasDrop { entry: 21856, quality: 4, icon: "INV_Axe_09", chance: "0.20%" },
    AtlasDrop { entry: 21837, quality: 4, icon: "INV_Hammer_11", chance: "0.21%" },
    AtlasDrop { entry: 21836, quality: 4, icon: "INV_Jewelry_Ring_34", chance: "0.18%" },
    AtlasDrop { entry: 21891, quality: 4, icon: "INV_Misc_AhnQirajTrinket_04", chance: "0.59%" },
    AtlasDrop { entry: 21218, quality: 3, icon: "INV_Misc_QirajiCrystal_04", chance: "10.64%" },
    AtlasDrop { entry: 21324, quality: 3, icon: "INV_Misc_QirajiCrystal_01", chance: "12.15%" },
    AtlasDrop { entry: 21323, quality: 3, icon: "INV_Misc_QirajiCrystal_03", chance: "11.62%" },
    AtlasDrop { entry: 21321, quality: 3, icon: "INV_Misc_QirajiCrystal_02", chance: "1.39%" },
];

const DROPS_AQENCHANTS: &[AtlasDrop] = &[
    AtlasDrop { entry: 20728, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
    AtlasDrop { entry: 20731, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
    AtlasDrop { entry: 20734, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
    AtlasDrop { entry: 20729, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
    AtlasDrop { entry: 20736, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
    AtlasDrop { entry: 20730, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
    AtlasDrop { entry: 20727, quality: 3, icon: "INV_Misc_Note_01", chance: "" },
];

const DROPS_AQOPENING: &[AtlasDrop] = &[
    AtlasDrop { entry: 21138, quality: 1, icon: "INV_Misc_Gem_Ruby_03", chance: "" },
    AtlasDrop { entry: 21529, quality: 4, icon: "INV_Jewelry_Necklace_17", chance: "" },
    AtlasDrop { entry: 21530, quality: 4, icon: "INV_Pants_Mail_04", chance: "" },
    AtlasDrop { entry: 21139, quality: 1, icon: "INV_Misc_Gem_Emerald_03", chance: "" },
    AtlasDrop { entry: 21531, quality: 4, icon: "INV_Jewelry_Necklace_22", chance: "" },
    AtlasDrop { entry: 21532, quality: 4, icon: "INV_Boots_08", chance: "" },
    AtlasDrop { entry: 21137, quality: 1, icon: "INV_Misc_Gem_Sapphire_03", chance: "" },
    AtlasDrop { entry: 21517, quality: 4, icon: "INV_Helmet_63", chance: "" },
    AtlasDrop { entry: 21527, quality: 4, icon: "INV_Chest_Cloth_31", chance: "" },
    AtlasDrop { entry: 21526, quality: 4, icon: "INV_Jewelry_Ring_35", chance: "" },
    AtlasDrop { entry: 21025, quality: 4, icon: "INV_Misc_Book_02", chance: "" },
    AtlasDrop { entry: 21175, quality: 1, icon: "INV_Hammer_25", chance: "" },
    AtlasDrop { entry: 21176, quality: 5, icon: "INV_Misc_QirajiCrystal_05", chance: "" },
    AtlasDrop { entry: 21523, quality: 4, icon: "INV_Weapon_Shortblade_29", chance: "" },
    AtlasDrop { entry: 21521, quality: 4, icon: "INV_Sword_51", chance: "" },
    AtlasDrop { entry: 21522, quality: 4, icon: "INV_Weapon_ShortBlade_25", chance: "" },
    AtlasDrop { entry: 21520, quality: 4, icon: "INV_Sword_49", chance: "" },
];

const DROPS_BFDAKUMAI: &[AtlasDrop] = &[
    AtlasDrop { entry: 6911, quality: 3, icon: "INV_Belt_25", chance: "29.01%" },
    AtlasDrop { entry: 6910, quality: 3, icon: "INV_Pants_14", chance: "29.72%" },
    AtlasDrop { entry: 6909, quality: 3, icon: "INV_Sword_42", chance: "14.46%" },
];

const DROPS_BFDBARONAQUANIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 16782, quality: 2, icon: "Spell_Shadow_Teleport", chance: "100%" },
    AtlasDrop { entry: 16886, quality: 3, icon: "INV_Sword_33", chance: "" },
    AtlasDrop { entry: 16887, quality: 3, icon: "INV_Wand_12", chance: "" },
];

const DROPS_BFDGELIHAST: &[AtlasDrop] = &[
    AtlasDrop { entry: 6906, quality: 3, icon: "INV_Gauntlets_10", chance: "38.24%" },
    AtlasDrop { entry: 6905, quality: 2, icon: "INV_Weapon_Halberd_06", chance: "42.29%" },
    AtlasDrop { entry: 1470, quality: 1, icon: "INV_Misc_Bag_05", chance: "14.13%" },
];

const DROPS_BFDGHAMOORA: &[AtlasDrop] = &[
    AtlasDrop { entry: 6907, quality: 3, icon: "INV_Shirt_06", chance: "30.59%" },
    AtlasDrop { entry: 6908, quality: 2, icon: "INV_Belt_24", chance: "45.81%" },
];

const DROPS_BFDLADYSAREVESS: &[AtlasDrop] = &[
    AtlasDrop { entry: 888, quality: 3, icon: "INV_Gauntlets_13", chance: "33.72%" },
    AtlasDrop { entry: 3078, quality: 2, icon: "INV_Weapon_Bow_04", chance: "16.87%" },
    AtlasDrop { entry: 11121, quality: 2, icon: "INV_Sword_36", chance: "33.10%" },
];

const DROPS_BFDOLDSERRAKIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 6901, quality: 3, icon: "INV_Misc_MonsterScales_03", chance: "36.14%" },
    AtlasDrop { entry: 6904, quality: 3, icon: "INV_Misc_MonsterFang_01", chance: "15.34%" },
    AtlasDrop { entry: 6902, quality: 2, icon: "INV_Bracer_08", chance: "29.24%" },
];

const DROPS_BFDTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 1486, quality: 3, icon: "INV_Shirt_02", chance: "0.02%" },
    AtlasDrop { entry: 3416, quality: 3, icon: "INV_Chest_Chain", chance: "0.01%" },
    AtlasDrop { entry: 1491, quality: 3, icon: "INV_Jewelry_Ring_14", chance: "0.01%" },
    AtlasDrop { entry: 3414, quality: 3, icon: "INV_Mace_08", chance: "0.01%" },
    AtlasDrop { entry: 1454, quality: 3, icon: "INV_Axe_21", chance: "0.01%" },
    AtlasDrop { entry: 1481, quality: 3, icon: "INV_Axe_13", chance: "0.01%" },
    AtlasDrop { entry: 2567, quality: 3, icon: "INV_Weapon_ShortBlade_15", chance: "0.02%" },
    AtlasDrop { entry: 3413, quality: 3, icon: "INV_Sword_29", chance: "0.01%" },
    AtlasDrop { entry: 3417, quality: 3, icon: "INV_Sword_13", chance: "0.01%" },
    AtlasDrop { entry: 3415, quality: 3, icon: "INV_Staff_32", chance: "0.02%" },
    AtlasDrop { entry: 2271, quality: 3, icon: "INV_Staff_31", chance: "0.02%" },
];

const DROPS_BFDTWILIGHTLORDKELRIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 1155, quality: 3, icon: "INV_Staff_06", chance: "45.59%" },
    AtlasDrop { entry: 6903, quality: 2, icon: "INV_Pants_02", chance: "31.90%" },
];

const DROPS_BRDANUBSHIAH: &[AtlasDrop] = &[
    AtlasDrop { entry: 11678, quality: 3, icon: "INV_Chest_Plate08", chance: "15.78%" },
    AtlasDrop { entry: 11677, quality: 3, icon: "INV_Misc_Cape_19", chance: "23.07%" },
    AtlasDrop { entry: 11675, quality: 3, icon: "INV_Boots_01", chance: "25.84%" },
    AtlasDrop { entry: 11731, quality: 3, icon: "INV_Boots_01", chance: "19.81%" },
];

const DROPS_BRDBSPLANS: &[AtlasDrop] = &[
    AtlasDrop { entry: 11614, quality: 2, icon: "INV_Scroll_06", chance: "13.38%" },
    AtlasDrop { entry: 11615, quality: 2, icon: "INV_Scroll_06", chance: "7.65%" },
];

const DROPS_BRDBAELGAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 11807, quality: 3, icon: "INV_Belt_11", chance: "13.59%" },
    AtlasDrop { entry: 11802, quality: 3, icon: "INV_Pants_04", chance: "26.75%" },
    AtlasDrop { entry: 11805, quality: 3, icon: "INV_Hammer_09", chance: "17.02%" },
    AtlasDrop { entry: 11803, quality: 3, icon: "INV_Hammer_09", chance: "27.47%" },
];

const DROPS_BRDEMPERORDAGRANTHAURISSAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 11684, quality: 4, icon: "Spell_Frost_FrostBrand", chance: "0.46%" },
    AtlasDrop { entry: 11933, quality: 3, icon: "INV_Misc_Gem_Sapphire_01", chance: "15.99%" },
    AtlasDrop { entry: 11930, quality: 3, icon: "INV_Misc_Cape_20", chance: "16.16%" },
    AtlasDrop { entry: 11924, quality: 3, icon: "INV_Chest_Cloth_16", chance: "15.18%" },
    AtlasDrop { entry: 22204, quality: 3, icon: "INV_Bracer_10", chance: "12.92%" },
    AtlasDrop { entry: 22207, quality: 3, icon: "INV_Belt_28", chance: "15.12%" },
    AtlasDrop { entry: 11934, quality: 3, icon: "INV_Jewelry_Ring_24", chance: "15.41%" },
    AtlasDrop { entry: 11815, quality: 1, icon: "INV_Jewelry_Talisman_01", chance: "10.43%" },
    AtlasDrop { entry: 11928, quality: 3, icon: "INV_Mace_13", chance: "12.86%" },
    AtlasDrop { entry: 11931, quality: 3, icon: "INV_Axe_22", chance: "15.76%" },
    AtlasDrop { entry: 11932, quality: 3, icon: "INV_Staff_30", chance: "15.01%" },
    AtlasDrop { entry: 12033, quality: 1, icon: "INV_Misc_Bag_17", chance: "2.87%" },
];

const DROPS_BRDEVISCERATOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 11685, quality: 3, icon: "INV_Shoulder_13", chance: "24.49%" },
    AtlasDrop { entry: 11679, quality: 3, icon: "INV_Bracer_13", chance: "25.13%" },
    AtlasDrop { entry: 11730, quality: 3, icon: "INV_Gauntlets_04", chance: "13.56%" },
    AtlasDrop { entry: 11686, quality: 3, icon: "INV_Belt_12", chance: "15.85%" },
];

const DROPS_BRDFINEOUSDARKVIRE: &[AtlasDrop] = &[
    AtlasDrop { entry: 11839, quality: 3, icon: "INV_Helmet_44", chance: "15.28%" },
    AtlasDrop { entry: 22223, quality: 3, icon: "INV_Helmet_20", chance: "19.73%" },
    AtlasDrop { entry: 11842, quality: 3, icon: "INV_Shoulder_15", chance: "20.83%" },
    AtlasDrop { entry: 11841, quality: 3, icon: "INV_Pants_09", chance: "21.25%" },
    AtlasDrop { entry: 11840, quality: 1, icon: "INV_Shirt_Black_01", chance: "5.87%" },
];

const DROPS_BRDFLAMELASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 11808, quality: 4, icon: "Spell_Fire_Fire", chance: "0.84%" },
    AtlasDrop { entry: 11812, quality: 3, icon: "INV_Misc_Cape_18", chance: "25.25%" },
    AtlasDrop { entry: 11814, quality: 3, icon: "INV_Gauntlets_04", chance: "27.88%" },
    AtlasDrop { entry: 11832, quality: 3, icon: "INV_Jewelry_Amulet_07", chance: "14.61%" },
    AtlasDrop { entry: 11809, quality: 3, icon: "INV_Spear_01", chance: "18.69%" },
    AtlasDrop { entry: 23320, quality: 3, icon: "INV_Misc_StoneTablet_11", chance: "8.71%" },
];

const DROPS_BRDFORGEWRIGHT: &[AtlasDrop] = &[
    AtlasDrop { entry: 11000, quality: 1, icon: "INV_Misc_Key_08", chance: "" },
];

const DROPS_BRDGENERALANGERFORGE: &[AtlasDrop] = &[
    AtlasDrop { entry: 11820, quality: 3, icon: "INV_Chest_Plate04", chance: "18.55%" },
    AtlasDrop { entry: 11821, quality: 3, icon: "INV_Pants_09", chance: "16.41%" },
    AtlasDrop { entry: 11810, quality: 3, icon: "INV_Jewelry_Amulet_01", chance: "12.97%" },
    AtlasDrop { entry: 11817, quality: 3, icon: "INV_Sword_25", chance: "14.72%" },
    AtlasDrop { entry: 11816, quality: 3, icon: "INV_Weapon_Halberd_06", chance: "16.41%" },
];

const DROPS_BRDGOLEMLORDARGELMACH: &[AtlasDrop] = &[
    AtlasDrop { entry: 11823, quality: 3, icon: "INV_Pants_13", chance: "25.73%" },
    AtlasDrop { entry: 11822, quality: 3, icon: "INV_Boots_05", chance: "26.73%" },
    AtlasDrop { entry: 11669, quality: 3, icon: "INV_Jewelry_Ring_05", chance: "22.92%" },
    AtlasDrop { entry: 11819, quality: 3, icon: "INV_Jewelry_Talisman_06", chance: "5.75%" },
];

const DROPS_BRDGOROSH: &[AtlasDrop] = &[
    AtlasDrop { entry: 11726, quality: 4, icon: "INV_Chest_Chain_15", chance: "15.34%" },
    AtlasDrop { entry: 22271, quality: 3, icon: "INV_Pants_Leather_21", chance: "23.24%" },
    AtlasDrop { entry: 22257, quality: 3, icon: "INV_Jewelry_Ring_36", chance: "26.28%" },
    AtlasDrop { entry: 22266, quality: 3, icon: "INV_Spear_01", chance: "17.98%" },
];

const DROPS_BRDGRIZZLE: &[AtlasDrop] = &[
    AtlasDrop { entry: 11610, quality: 3, icon: "INV_Scroll_03", chance: "69.76%" },
    AtlasDrop { entry: 11608, quality: 3, icon: "INV_Hammer_09", chance: "" },
    AtlasDrop { entry: 11722, quality: 3, icon: "INV_Shoulder_30", chance: "15.07%" },
    AtlasDrop { entry: 11703, quality: 3, icon: "INV_Belt_16", chance: "31.45%" },
    AtlasDrop { entry: 22270, quality: 3, icon: "INV_Boots_Plate_02", chance: "11.97%" },
    AtlasDrop { entry: 11702, quality: 3, icon: "INV_Axe_12", chance: "20.62%" },
];

const DROPS_BRDGUZZLER: &[AtlasDrop] = &[
    AtlasDrop { entry: 11735, quality: 3, icon: "INV_Helmet_46", chance: "8.11%" },
    AtlasDrop { entry: 18043, quality: 3, icon: "INV_Boots_08", chance: "23.87%" },
    AtlasDrop { entry: 22275, quality: 3, icon: "INV_Boots_08", chance: "23.87%" },
    AtlasDrop { entry: 18044, quality: 3, icon: "INV_Drink_04", chance: "31.02%" },
    AtlasDrop { entry: 22212, quality: 3, icon: "INV_Shoulder_16", chance: "26.04%" },
    AtlasDrop { entry: 11745, quality: 3, icon: "INV_Gauntlets_22", chance: "29.79%" },
    AtlasDrop { entry: 11744, quality: 3, icon: "INV_Gauntlets_11", chance: "28.48%" },
    AtlasDrop { entry: 18592, quality: 4, icon: "INV_Scroll_03", chance: "" },
    AtlasDrop { entry: 17193, quality: 4, icon: "INV_Hammer_Unique_Sulfuras", chance: "" },
    AtlasDrop { entry: 11612, quality: 3, icon: "INV_Scroll_03", chance: "22.20%" },
    AtlasDrop { entry: 2662, quality: 2, icon: "INV_Misc_Quiver_06", chance: "17.03%" },
    AtlasDrop { entry: 2663, quality: 2, icon: "INV_Misc_Ammo_Bullet_01", chance: "15.73%" },
    AtlasDrop { entry: 11742, quality: 2, icon: "INV_Misc_Bag_20", chance: "25.07%" },
    AtlasDrop { entry: 12793, quality: 3, icon: "INV_Chest_Leather_01", chance: "24.87%" },
    AtlasDrop { entry: 12791, quality: 3, icon: "INV_Drink_10", chance: "6.97%" },
    AtlasDrop { entry: 18653, quality: 2, icon: "INV_Scroll_06", chance: "14.31%" },
    AtlasDrop { entry: 13483, quality: 2, icon: "INV_Scroll_06", chance: "" },
    AtlasDrop { entry: 15759, quality: 1, icon: "INV_Scroll_03", chance: "" },
    AtlasDrop { entry: 11325, quality: 1, icon: "INV_Drink_04", chance: "" },
    AtlasDrop { entry: 11602, quality: 1, icon: "INV_Misc_Key_03", chance: "" },
];

const DROPS_BRDHEDRUM: &[AtlasDrop] = &[
    AtlasDrop { entry: 11729, quality: 3, icon: "INV_Helmet_01", chance: "10.08%" },
    AtlasDrop { entry: 11633, quality: 3, icon: "INV_Chest_Plate02", chance: "20.61%" },
    AtlasDrop { entry: 11634, quality: 3, icon: "INV_Gauntlets_12", chance: "24.02%" },
    AtlasDrop { entry: 11635, quality: 3, icon: "INV_Weapon_ShortBlade_10", chance: "17.26%" },
];

const DROPS_BRDHIGHINTERROGATORGERSTAHN: &[AtlasDrop] = &[
    AtlasDrop { entry: 11626, quality: 3, icon: "INV_Misc_Cape_18", chance: "15.98%" },
    AtlasDrop { entry: 11624, quality: 3, icon: "INV_Shoulder_25", chance: "22.45%" },
    AtlasDrop { entry: 22240, quality: 3, icon: "INV_Boots_Chain_04", chance: "16.81%" },
    AtlasDrop { entry: 11625, quality: 3, icon: "INV_Misc_Orb_03", chance: "23.14%" },
    AtlasDrop { entry: 11140, quality: 1, icon: "INV_Misc_Key_10", chance: "100%" },
];

const DROPS_BRDHOUNDMASTER: &[AtlasDrop] = &[
    AtlasDrop { entry: 11623, quality: 3, icon: "INV_Misc_Cape_20", chance: "32.09%" },
    AtlasDrop { entry: 11627, quality: 3, icon: "INV_Boots_01", chance: "32.09%" },
    AtlasDrop { entry: 11628, quality: 3, icon: "INV_Weapon_Bow_04", chance: "12.14%" },
    AtlasDrop { entry: 11629, quality: 3, icon: "INV_Weapon_Rifle_07", chance: "11.18%" },
];

const DROPS_BRDLORDINCENDIUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 11766, quality: 3, icon: "INV_Bracer_05", chance: "18.88%" },
    AtlasDrop { entry: 11764, quality: 3, icon: "INV_Bracer_02", chance: "18.33% " },
    AtlasDrop { entry: 11765, quality: 3, icon: "INV_Bracer_18", chance: "18.85%" },
    AtlasDrop { entry: 11767, quality: 3, icon: "INV_Bracer_18", chance: "19.24%" },
    AtlasDrop { entry: 19268, quality: 3, icon: "INV_Misc_Ticket_Tarot_Elemental_01", chance: "2.10%" },
    AtlasDrop { entry: 11768, quality: 2, icon: "INV_Bracer_10", chance: "1.30%" },
];

const DROPS_BRDLORDROCCOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 22234, quality: 3, icon: "INV_Shoulder_09", chance: "20.48%" },
    AtlasDrop { entry: 11632, quality: 3, icon: "INV_Shoulder_26", chance: "19.99%" },
    AtlasDrop { entry: 11631, quality: 3, icon: "INV_Shield_02", chance: "22.06%" },
    AtlasDrop { entry: 22397, quality: 3, icon: "INV_Relics_IdolofFerocity", chance: "19.58%" },
    AtlasDrop { entry: 11630, quality: 3, icon: "INV_Ammo_Bullet_02", chance: "16.82%" },
    AtlasDrop { entry: 11813, quality: 2, icon: "INV_Misc_Note_01", chance: "14.79%" },
    AtlasDrop { entry: 11811, quality: 3, icon: "INV_Misc_Gem_Bloodstone_01", chance: "" },
];

const DROPS_BRDLYCEUM: &[AtlasDrop] = &[
    AtlasDrop { entry: 11885, quality: 1, icon: "INV_Torch_Lit", chance: "100%" },
];

const DROPS_BRDMAGMUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 11746, quality: 3, icon: "INV_Helmet_23", chance: "20.46%" },
    AtlasDrop { entry: 11935, quality: 3, icon: "INV_Misc_Orb_05", chance: "21.26%" },
    AtlasDrop { entry: 22395, quality: 3, icon: "INV_Relics_TotemofRage", chance: "10.09%" },
    AtlasDrop { entry: 22400, quality: 3, icon: "INV_Relics_LibramofTruth", chance: "9.75%" },
    AtlasDrop { entry: 22208, quality: 3, icon: "INV_Hammer_10", chance: "22.79%" },
];

const DROPS_BRDOKTHOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 11665, quality: 3, icon: "INV_Gauntlets_15", chance: "28.16%" },
    AtlasDrop { entry: 11662, quality: 3, icon: "INV_Belt_29", chance: "23.77%" },
    AtlasDrop { entry: 11728, quality: 3, icon: "INV_Pants_03", chance: "13.48" },
    AtlasDrop { entry: 11824, quality: 3, icon: "INV_Jewelry_Ring_08", chance: "18.37%" },
];

const DROPS_BRDPANZOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 22245, quality: 3, icon: "INV_Boots_Cloth_05", chance: "22.06%" },
    AtlasDrop { entry: 11787, quality: 3, icon: "INV_Boots_Plate_01", chance: "19.96%" },
    AtlasDrop { entry: 11785, quality: 3, icon: "INV_Shield_06", chance: "21.22%" },
    AtlasDrop { entry: 11786, quality: 3, icon: "INV_Sword_47", chance: "20.38%" },
];

const DROPS_BRDPRINCESS: &[AtlasDrop] = &[
    AtlasDrop { entry: 12557, quality: 3, icon: "INV_Shoulder_25", chance: "12.11%" },
    AtlasDrop { entry: 12554, quality: 3, icon: "INV_Gauntlets_32", chance: "11.91%" },
    AtlasDrop { entry: 12556, quality: 3, icon: "INV_Boots_Wolf", chance: "10.26%" },
    AtlasDrop { entry: 12553, quality: 3, icon: "INV_Boots_02", chance: "11.05%" },
];

const DROPS_BRDPYROMANCERLOREGRAIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 11747, quality: 3, icon: "INV_Chest_Cloth_07", chance: "18.10%" },
    AtlasDrop { entry: 11749, quality: 3, icon: "INV_Pants_03", chance: "21.29%" },
    AtlasDrop { entry: 11748, quality: 3, icon: "INV_Staff_13", chance: "30.20%" },
    AtlasDrop { entry: 11750, quality: 3, icon: "INV_Staff_18", chance: "16.19%" },
    AtlasDrop { entry: 11207, quality: 2, icon: "INV_Misc_Note_01", chance: "15.76%" },
];

const DROPS_BRDPYRON: &[AtlasDrop] = &[
    AtlasDrop { entry: 14486, quality: 3, icon: "INV_Scroll_03", chance: "17.95%" },
];

const DROPS_BRDTHEVAULT: &[AtlasDrop] = &[
    AtlasDrop { entry: 11197, quality: 1, icon: "INV_Misc_Key_11", chance: "100%" },
    AtlasDrop { entry: 22256, quality: 3, icon: "INV_Gauntlets_17", chance: "4.49%" },
    AtlasDrop { entry: 22205, quality: 3, icon: "INV_Bracer_14", chance: "4.24%" },
    AtlasDrop { entry: 22255, quality: 3, icon: "INV_Jewelry_Ring_04", chance: "4.02%" },
    AtlasDrop { entry: 22254, quality: 3, icon: "INV_Wand_02", chance: "3.65%" },
    AtlasDrop { entry: 11945, quality: 2, icon: "INV_Jewelry_Ring_15", chance: "0.53%" },
    AtlasDrop { entry: 11946, quality: 2, icon: "INV_Jewelry_Necklace_02", chance: "0.41%" },
    AtlasDrop { entry: 11752, quality: 1, icon: "INV_Potion_69", chance: "44.48%" },
    AtlasDrop { entry: 11751, quality: 1, icon: "Spell_Fire_LavaSpawn", chance: "39.35%" },
    AtlasDrop { entry: 11753, quality: 1, icon: "Spell_Shadow_EvilEye", chance: "39.95%" },
];

const DROPS_BRDTHELDREN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22305, quality: 3, icon: "INV_Shoulder_05", chance: "30.39%" },
    AtlasDrop { entry: 22330, quality: 3, icon: "INV_Misc_Cape_16", chance: "19.73%" },
    AtlasDrop { entry: 22318, quality: 3, icon: "INV_Weapon_Bow_12", chance: "22.88%" },
    AtlasDrop { entry: 22317, quality: 3, icon: "INV_Gauntlets_11", chance: "26.15%" },
];

const DROPS_BRDTOMB: &[AtlasDrop] = &[
    AtlasDrop { entry: 11925, quality: 3, icon: "INV_Helmet_41", chance: "21.63%" },
    AtlasDrop { entry: 11926, quality: 3, icon: "INV_Chest_Chain_07", chance: "22.08%" },
    AtlasDrop { entry: 11929, quality: 3, icon: "INV_Pants_11", chance: "22.60%" },
    AtlasDrop { entry: 11927, quality: 3, icon: "INV_Pants_04", chance: "65.45%" },
    AtlasDrop { entry: 11920, quality: 3, icon: "INV_Axe_13", chance: "22.61%" },
    AtlasDrop { entry: 11923, quality: 3, icon: "INV_Hammer_07", chance: "21.29%" },
    AtlasDrop { entry: 11922, quality: 3, icon: "INV_Weapon_ShortBlade_15", chance: "22.05%" },
    AtlasDrop { entry: 11921, quality: 3, icon: "INV_Hammer_08", chance: "22.23%" },
];

const DROPS_BRDTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 12549, quality: 3, icon: "INV_Helmet_10", chance: "0.02%" },
    AtlasDrop { entry: 12552, quality: 3, icon: "INV_Misc_Cape_18", chance: "0.01%" },
    AtlasDrop { entry: 12551, quality: 3, icon: "INV_Misc_Cape_21", chance: "0.01%" },
    AtlasDrop { entry: 12542, quality: 3, icon: "INV_Chest_Cloth_40", chance: "0.02%" },
    AtlasDrop { entry: 12546, quality: 3, icon: "INV_Bracer_05", chance: "0.01%" },
    AtlasDrop { entry: 12550, quality: 3, icon: "INV_Bracer_17", chance: "0.02%" },
    AtlasDrop { entry: 12547, quality: 3, icon: "INV_Gauntlets_23", chance: "0.01%" },
    AtlasDrop { entry: 12555, quality: 3, icon: "INV_Boots_Plate_06", chance: "0.01%" },
    AtlasDrop { entry: 12527, quality: 3, icon: "INV_Axe_13", chance: "0.02%" },
    AtlasDrop { entry: 12531, quality: 3, icon: "INV_Weapon_ShortBlade_03", chance: "0.02%" },
    AtlasDrop { entry: 12535, quality: 3, icon: "INV_Sword_41", chance: "0.01%" },
    AtlasDrop { entry: 12528, quality: 3, icon: "INV_Hammer_07", chance: "0.02%" },
    AtlasDrop { entry: 12532, quality: 3, icon: "INV_Wand_07", chance: "0.01%" },
    AtlasDrop { entry: 15781, quality: 3, icon: "INV_Scroll_05", chance: "1.93%" },
    AtlasDrop { entry: 15770, quality: 3, icon: "INV_Scroll_03", chance: "1.88%" },
    AtlasDrop { entry: 11611, quality: 3, icon: "INV_Scroll_03", chance: "4.68%" },
    AtlasDrop { entry: 11614, quality: 2, icon: "INV_Scroll_06", chance: "13.38%" },
    AtlasDrop { entry: 11615, quality: 2, icon: "INV_Scroll_06", chance: "7.65%" },
    AtlasDrop { entry: 16048, quality: 2, icon: "INV_Scroll_06", chance: "1.98%" },
    AtlasDrop { entry: 16053, quality: 2, icon: "INV_Scroll_06", chance: "0.45%" },
    AtlasDrop { entry: 16049, quality: 2, icon: "INV_Scroll_06", chance: "1.02%" },
    AtlasDrop { entry: 18654, quality: 2, icon: "INV_Scroll_06", chance: "1.88%" },
    AtlasDrop { entry: 18661, quality: 2, icon: "INV_Scroll_06", chance: "2.00%" },
    AtlasDrop { entry: 18232, quality: 1, icon: "INV_Egg_05", chance: "" },
    AtlasDrop { entry: 11446, quality: 1, icon: "INV_Misc_Note_05", chance: "" },
];

const DROPS_BRDVEREK: &[AtlasDrop] = &[
    AtlasDrop { entry: 11755, quality: 3, icon: "INV_Misc_Bandage_14", chance: "12.79%" },
    AtlasDrop { entry: 22242, quality: 3, icon: "INV_Belt_18", chance: "13.16%" },
];

const DROPS_BRDWARDERSTILGISS: &[AtlasDrop] = &[
    AtlasDrop { entry: 11782, quality: 3, icon: "INV_Shoulder_02", chance: "18.38%" },
    AtlasDrop { entry: 22241, quality: 3, icon: "INV_Shoulder_07", chance: "18.38%" },
    AtlasDrop { entry: 11783, quality: 3, icon: "INV_Belt_33", chance: "20.50%" },
    AtlasDrop { entry: 11784, quality: 3, icon: "INV_Sword_23", chance: "21.54%" },
];

const DROPS_BWLCHROMAGGUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 16924, quality: 4, icon: "INV_Shoulder_02", chance: "17.83%" },
    AtlasDrop { entry: 16917, quality: 4, icon: "INV_Shoulder_32", chance: "18.09%" },
    AtlasDrop { entry: 16932, quality: 4, icon: "INV_Shoulder_19", chance: "16.26%" },
    AtlasDrop { entry: 16832, quality: 4, icon: "INV_Shoulder_23", chance: "17.03%" },
    AtlasDrop { entry: 16902, quality: 4, icon: "INV_Shoulder_07", chance: "14.63%" },
    AtlasDrop { entry: 16937, quality: 4, icon: "INV_Shoulder_10", chance: "16.20%" },
    AtlasDrop { entry: 16945, quality: 4, icon: "INV_Shoulder_33", chance: "6.73%" },
    AtlasDrop { entry: 16953, quality: 4, icon: "INV_Shoulder_37", chance: "10.97%" },
    AtlasDrop { entry: 16961, quality: 4, icon: "INV_Shoulder_34", chance: "16.83%" },
    AtlasDrop { entry: 19389, quality: 4, icon: "INV_Shoulder_08", chance: "16.89%" },
    AtlasDrop { entry: 19386, quality: 4, icon: "INV_Misc_Cape_01", chance: "18.93%" },
    AtlasDrop { entry: 19390, quality: 4, icon: "INV_Gauntlets_19", chance: "18.84%" },
    AtlasDrop { entry: 19388, quality: 4, icon: "INV_Belt_13", chance: "16.86%" },
    AtlasDrop { entry: 19393, quality: 4, icon: "INV_Belt_21", chance: "6.17%" },
    AtlasDrop { entry: 19392, quality: 4, icon: "INV_Belt_11", chance: "10.97%" },
    AtlasDrop { entry: 19385, quality: 4, icon: "INV_Pants_Cloth_19", chance: "16.27%" },
    AtlasDrop { entry: 19391, quality: 4, icon: "INV_Boots_Cloth_01", chance: "17.46%" },
    AtlasDrop { entry: 19387, quality: 4, icon: "INV_Boots_Plate_04", chance: "16.46%" },
    AtlasDrop { entry: 19361, quality: 4, icon: "INV_Weapon_Crossbow_09", chance: "7.51%" },
    AtlasDrop { entry: 19349, quality: 4, icon: "INV_Shield_17", chance: "8.04%" },
    AtlasDrop { entry: 19347, quality: 4, icon: "INV_Weapon_Shortblade_28", chance: "8.39%" },
    AtlasDrop { entry: 19352, quality: 4, icon: "INV_Sword_51", chance: "9.05%" },
];

const DROPS_BWLEBONROC: &[AtlasDrop] = &[
    AtlasDrop { entry: 16920, quality: 4, icon: "INV_Gauntlets_14", chance: "6.59%" },
    AtlasDrop { entry: 16913, quality: 4, icon: "INV_Gauntlets_14", chance: "6.44%" },
    AtlasDrop { entry: 16928, quality: 4, icon: "INV_Gauntlets_19", chance: "7.15%" },
    AtlasDrop { entry: 16907, quality: 4, icon: "INV_Gauntlets_21", chance: "7.07%" },
    AtlasDrop { entry: 16899, quality: 4, icon: "INV_Gauntlets_25", chance: "6.32%" },
    AtlasDrop { entry: 16940, quality: 4, icon: "INV_Gauntlets_10", chance: "6.91%" },
    AtlasDrop { entry: 16948, quality: 4, icon: "INV_Gauntlets_11", chance: "1.93%" },
    AtlasDrop { entry: 16956, quality: 4, icon: "INV_Gauntlets_29", chance: "4.45%" },
    AtlasDrop { entry: 16964, quality: 4, icon: "INV_Gauntlets_10", chance: "6.19%" },
    AtlasDrop { entry: 19345, quality: 4, icon: "Spell_Holy_BlessingOfProtection", chance: "16.47%" },
    AtlasDrop { entry: 19394, quality: 4, icon: "INV_Shoulder_23", chance: "5.68%" },
    AtlasDrop { entry: 19407, quality: 4, icon: "INV_Gauntlets_27", chance: "16.59%" },
    AtlasDrop { entry: 19396, quality: 4, icon: "INV_Belt_16", chance: "5.99%" },
    AtlasDrop { entry: 19405, quality: 4, icon: "INV_Chest_Leather_08", chance: "17.03%" },
    AtlasDrop { entry: 19368, quality: 4, icon: "INV_Weapon_Rifle_02", chance: "8.58%" },
    AtlasDrop { entry: 19353, quality: 4, icon: "INV_Axe_10", chance: "3.60%" },
    AtlasDrop { entry: 19355, quality: 4, icon: "INV_Staff_13", chance: "2.77%" },
    AtlasDrop { entry: 19403, quality: 4, icon: "INV_Jewelry_Ring_34", chance: "14.63%" },
    AtlasDrop { entry: 19397, quality: 4, icon: "INV_Jewelry_Ring_43", chance: "5.99%" },
    AtlasDrop { entry: 19406, quality: 4, icon: "INV_Misc_Bone_06", chance: "17.41%" },
    AtlasDrop { entry: 19395, quality: 4, icon: "INV_Misc_Gem_Topaz_02", chance: "5.62%" },
];

const DROPS_BWLFIREMAW: &[AtlasDrop] = &[
    AtlasDrop { entry: 16920, quality: 4, icon: "INV_Gauntlets_14", chance: "6.01%" },
    AtlasDrop { entry: 16913, quality: 4, icon: "INV_Gauntlets_14", chance: "7.37%" },
    AtlasDrop { entry: 16928, quality: 4, icon: "INV_Gauntlets_19", chance: "5.28%" },
    AtlasDrop { entry: 16907, quality: 4, icon: "INV_Gauntlets_21", chance: "6.84%" },
    AtlasDrop { entry: 16899, quality: 4, icon: "INV_Gauntlets_25", chance: "5.34%" },
    AtlasDrop { entry: 16940, quality: 4, icon: "INV_Gauntlets_10", chance: "6.13%" },
    AtlasDrop { entry: 16948, quality: 4, icon: "INV_Gauntlets_11", chance: "2.13%" },
    AtlasDrop { entry: 16956, quality: 4, icon: "INV_Gauntlets_29", chance: "3.58%" },
    AtlasDrop { entry: 16964, quality: 4, icon: "INV_Gauntlets_10", chance: "5.93%" },
    AtlasDrop { entry: 19344, quality: 4, icon: "INV_Misc_Gem_03", chance: "4.03%" },
    AtlasDrop { entry: 19343, quality: 4, icon: "INV_Scroll_08", chance: "9.17%" },
    AtlasDrop { entry: 19394, quality: 4, icon: "INV_Shoulder_23", chance: "6.76%" },
    AtlasDrop { entry: 19398, quality: 4, icon: "INV_Misc_Cape_18", chance: "15.39%" },
    AtlasDrop { entry: 19399, quality: 4, icon: "INV_Chest_Cloth_50", chance: "15.00%" },
    AtlasDrop { entry: 19400, quality: 4, icon: "INV_Belt_10", chance: "14.75%" },
    AtlasDrop { entry: 19396, quality: 4, icon: "INV_Belt_16", chance: "5.44%" },
    AtlasDrop { entry: 19401, quality: 4, icon: "INV_Pants_Mail_19", chance: "5.37%" },
    AtlasDrop { entry: 19402, quality: 4, icon: "INV_Pants_Plate_16", chance: "9.50%" },
    AtlasDrop { entry: 19365, quality: 4, icon: "INV_Weapon_ShortBlade_27", chance: "15.97%" },
    AtlasDrop { entry: 19353, quality: 4, icon: "INV_Axe_10", chance: "3.18%" },
    AtlasDrop { entry: 19355, quality: 4, icon: "INV_Staff_13", chance: "3.70%" },
    AtlasDrop { entry: 19397, quality: 4, icon: "INV_Jewelry_Ring_43", chance: "5.98%" },
    AtlasDrop { entry: 19395, quality: 4, icon: "INV_Misc_Gem_Topaz_02", chance: "5.30%" },
];

const DROPS_BWLFLAMEGOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 16920, quality: 4, icon: "INV_Gauntlets_14", chance: "6.47%" },
    AtlasDrop { entry: 16913, quality: 4, icon: "INV_Gauntlets_14", chance: "6.91%" },
    AtlasDrop { entry: 16928, quality: 4, icon: "INV_Gauntlets_19", chance: "6.65%" },
    AtlasDrop { entry: 16907, quality: 4, icon: "INV_Gauntlets_21", chance: "6.41%" },
    AtlasDrop { entry: 16899, quality: 4, icon: "INV_Gauntlets_25", chance: "5.66%" },
    AtlasDrop { entry: 16940, quality: 4, icon: "INV_Gauntlets_10", chance: "6.73%" },
    AtlasDrop { entry: 16948, quality: 4, icon: "INV_Gauntlets_11", chance: "2.72%" },
    AtlasDrop { entry: 16956, quality: 4, icon: "INV_Gauntlets_29", chance: "3.64%" },
    AtlasDrop { entry: 16964, quality: 4, icon: "INV_Gauntlets_10", chance: "6.63%" },
    AtlasDrop { entry: 19394, quality: 4, icon: "INV_Shoulder_23", chance: "5.95%" },
    AtlasDrop { entry: 19430, quality: 4, icon: "INV_Misc_Cape_16", chance: "17.50%" },
    AtlasDrop { entry: 19396, quality: 4, icon: "INV_Belt_16", chance: "6.41%" },
    AtlasDrop { entry: 19433, quality: 4, icon: "INV_Pants_Mail_17", chance: "18.73%" },
    AtlasDrop { entry: 19367, quality: 4, icon: "INV_Wand_11", chance: "9.06%" },
    AtlasDrop { entry: 19353, quality: 4, icon: "INV_Axe_10", chance: "3.79%" },
    AtlasDrop { entry: 19357, quality: 4, icon: "INV_Mace_05", chance: "9.07%" },
    AtlasDrop { entry: 19355, quality: 4, icon: "INV_Staff_13", chance: "2.66%" },
    AtlasDrop { entry: 19432, quality: 4, icon: "INV_Jewelry_Ring_37", chance: "18.69%" },
    AtlasDrop { entry: 19397, quality: 4, icon: "INV_Jewelry_Ring_43", chance: "6.25%" },
    AtlasDrop { entry: 19395, quality: 4, icon: "INV_Misc_Gem_Topaz_02", chance: "5.46%" },
    AtlasDrop { entry: 19431, quality: 4, icon: "INV_Misc_ArmorKit_10", chance: "17.02%" },
];

const DROPS_BWLLASHLAYER: &[AtlasDrop] = &[
    AtlasDrop { entry: 16919, quality: 4, icon: "INV_Boots_07", chance: "14.61%" },
    AtlasDrop { entry: 16912, quality: 4, icon: "INV_Boots_07", chance: "17.17%" },
    AtlasDrop { entry: 16927, quality: 4, icon: "INV_Boots_05", chance: "15.32%" },
    AtlasDrop { entry: 16906, quality: 4, icon: "INV_Boots_08", chance: "15.66%" },
    AtlasDrop { entry: 16898, quality: 4, icon: "INV_Boots_08", chance: "13.79%" },
    AtlasDrop { entry: 16941, quality: 4, icon: "INV_Boots_Plate_07", chance: "17.78%" },
    AtlasDrop { entry: 16949, quality: 4, icon: "INV_Boots_Plate_06", chance: "5.57%" },
    AtlasDrop { entry: 16957, quality: 4, icon: "INV_Boots_Plate_09", chance: "11.28%" },
    AtlasDrop { entry: 16965, quality: 4, icon: "INV_Boots_Plate_04", chance: "16.84%" },
    AtlasDrop { entry: 20383, quality: 4, icon: "Spell_Shadow_CurseOfTounges", chance: "100%" },
    AtlasDrop { entry: 19341, quality: 4, icon: "INV_Misc_Gem_Pearl_05", chance: "14.27%" },
    AtlasDrop { entry: 19342, quality: 4, icon: "INV_Misc_Idol_03", chance: "15.06%" },
    AtlasDrop { entry: 19373, quality: 4, icon: "INV_Shoulder_14", chance: "17.25%" },
    AtlasDrop { entry: 19374, quality: 4, icon: "INV_Bracer_07", chance: "15.03%" },
    AtlasDrop { entry: 19350, quality: 4, icon: "INV_Weapon_Bow_09", chance: "8.45%" },
    AtlasDrop { entry: 19351, quality: 4, icon: "INV_Sword_49", chance: "9.62%" },
];

const DROPS_BWLNEFARIAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 16923, quality: 4, icon: "INV_Chest_Cloth_03", chance: "14.83%" },
    AtlasDrop { entry: 16916, quality: 4, icon: "INV_Chest_Cloth_03", chance: "14.03%" },
    AtlasDrop { entry: 16931, quality: 4, icon: "INV_Chest_Leather_01", chance: "12.46%" },
    AtlasDrop { entry: 16905, quality: 4, icon: "INV_Chest_Cloth_07", chance: "14.21%" },
    AtlasDrop { entry: 16897, quality: 4, icon: "INV_Chest_Chain_16", chance: "11.89%" },
    AtlasDrop { entry: 16942, quality: 4, icon: "INV_Chest_Chain_03", chance: "13.30%" },
    AtlasDrop { entry: 16950, quality: 4, icon: "INV_Chest_Chain_11", chance: "5.65%" },
    AtlasDrop { entry: 16958, quality: 4, icon: "INV_Chest_Plate03", chance: "9.24%" },
    AtlasDrop { entry: 16966, quality: 4, icon: "INV_Chest_Plate16", chance: "15.06%" },
    AtlasDrop { entry: 19003, quality: 4, icon: "INV_Misc_Head_Dragon_Black", chance: "100%" },
    AtlasDrop { entry: 19383, quality: 4, icon: "INV_Jewelry_Necklace_18", chance: "" },
    AtlasDrop { entry: 19384, quality: 4, icon: "INV_Jewelry_Ring_41", chance: "" },
    AtlasDrop { entry: 19366, quality: 4, icon: "INV_Misc_Orb_03", chance: "" },
    AtlasDrop { entry: 19360, quality: 4, icon: "INV_Mace_06", chance: "6.98%" },
    AtlasDrop { entry: 19363, quality: 4, icon: "INV_Axe_12", chance: "7.00%" },
    AtlasDrop { entry: 19364, quality: 4, icon: "INV_Sword_50", chance: "7.21%" },
    AtlasDrop { entry: 19356, quality: 4, icon: "INV_Staff_06", chance: "7.27%" },
    AtlasDrop { entry: 19375, quality: 4, icon: "INV_Helmet_52", chance: "14.80%" },
    AtlasDrop { entry: 19377, quality: 4, icon: "INV_Jewelry_Necklace_17", chance: "14.33%" },
    AtlasDrop { entry: 19378, quality: 4, icon: "INV_Misc_Cape_20", chance: "14.95%" },
    AtlasDrop { entry: 19380, quality: 4, icon: "INV_Belt_18", chance: "16.82%" },
    AtlasDrop { entry: 19381, quality: 4, icon: "INV_Boots_Cloth_05", chance: "15.70%" },
    AtlasDrop { entry: 19376, quality: 4, icon: "INV_Jewelry_Ring_40", chance: "13.93%" },
    AtlasDrop { entry: 19382, quality: 4, icon: "INV_Jewelry_Ring_42", chance: "15.15%" },
    AtlasDrop { entry: 19379, quality: 4, icon: "INV_Stone_15", chance: "14.26%" },
    AtlasDrop { entry: 17962, quality: 2, icon: "INV_Misc_Bag_10_Blue", chance: "21.31%" },
];

const DROPS_BWLRAZORGORE: &[AtlasDrop] = &[
    AtlasDrop { entry: 16926, quality: 4, icon: "INV_Bracer_09", chance: "20.37%" },
    AtlasDrop { entry: 16918, quality: 4, icon: "INV_Bracer_09", chance: "20.41%" },
    AtlasDrop { entry: 16934, quality: 4, icon: "INV_Bracer_07", chance: "18.11%" },
    AtlasDrop { entry: 16911, quality: 4, icon: "INV_Bracer_02", chance: "20.69%" },
    AtlasDrop { entry: 16904, quality: 4, icon: "INV_Bracer_03", chance: "17.38%" },
    AtlasDrop { entry: 16935, quality: 4, icon: "INV_Bracer_17", chance: "19.13%" },
    AtlasDrop { entry: 16943, quality: 4, icon: "INV_Bracer_16", chance: "7.54%" },
    AtlasDrop { entry: 16951, quality: 4, icon: "INV_Bracer_18", chance: "13.61%" },
    AtlasDrop { entry: 16959, quality: 4, icon: "INV_Bracer_19", chance: "20.29%" },
    AtlasDrop { entry: 19336, quality: 4, icon: "Spell_Nature_WispSplode", chance: "17.33%" },
    AtlasDrop { entry: 19337, quality: 4, icon: "INV_Misc_Book_06", chance: "18.37%" },
    AtlasDrop { entry: 19370, quality: 4, icon: "INV_Shoulder_25", chance: "18.57%" },
    AtlasDrop { entry: 19369, quality: 4, icon: "INV_Gauntlets_06", chance: "17.52%" },
    AtlasDrop { entry: 19335, quality: 4, icon: "INV_Mace_06", chance: "10.44%" },
    AtlasDrop { entry: 19334, quality: 4, icon: "INV_Sword_50", chance: "9.76%" },
];

const DROPS_BWLTRASHMOBS: &[AtlasDrop] = &[
    AtlasDrop { entry: 19436, quality: 4, icon: "INV_Misc_Cape_11", chance: "2.53%" },
    AtlasDrop { entry: 19439, quality: 4, icon: "INV_Chest_Leather_03", chance: "4.62%" },
    AtlasDrop { entry: 19437, quality: 4, icon: "INV_Boots_Cloth_03", chance: "2.33%" },
    AtlasDrop { entry: 19438, quality: 4, icon: "INV_Boots_Cloth_16", chance: "4.42%" },
    AtlasDrop { entry: 19434, quality: 4, icon: "INV_Jewelry_Ring_24", chance: "1.57%" },
    AtlasDrop { entry: 19435, quality: 4, icon: "INV_Wand_06", chance: "1.61%" },
    AtlasDrop { entry: 19362, quality: 4, icon: "INV_Axe_15", chance: "1.67%" },
    AtlasDrop { entry: 19354, quality: 4, icon: "INV_Axe_21", chance: "5.96%" },
    AtlasDrop { entry: 19358, quality: 4, icon: "INV_Mace_05", chance: "2.30%" },
    AtlasDrop { entry: 18562, quality: 4, icon: "INV_Stone_SharpeningStone_01", chance: "4.75%" },
];

const DROPS_BWLVAELASTRASZ: &[AtlasDrop] = &[
    AtlasDrop { entry: 16925, quality: 4, icon: "INV_Belt_22", chance: "18.76%" },
    AtlasDrop { entry: 16818, quality: 4, icon: "INV_Belt_22", chance: "19.94%" },
    AtlasDrop { entry: 16933, quality: 4, icon: "INV_Belt_13", chance: "18.42%" },
    AtlasDrop { entry: 16910, quality: 4, icon: "INV_Belt_23", chance: "19.69%" },
    AtlasDrop { entry: 16903, quality: 4, icon: "INV_Belt_06", chance: "16.90%" },
    AtlasDrop { entry: 16936, quality: 4, icon: "INV_Belt_28", chance: "20.17%" },
    AtlasDrop { entry: 16944, quality: 4, icon: "INV_Belt_14", chance: "6.93%" },
    AtlasDrop { entry: 16952, quality: 4, icon: "INV_Belt_27", chance: "12.23%" },
    AtlasDrop { entry: 16960, quality: 4, icon: "INV_Belt_09", chance: "20.03%" },
    AtlasDrop { entry: 19339, quality: 4, icon: "Spell_Nature_WispHeal", chance: "18.96%" },
    AtlasDrop { entry: 19340, quality: 4, icon: "INV_Misc_Rune_06", chance: "17.66%" },
    AtlasDrop { entry: 19372, quality: 4, icon: "INV_Helmet_10", chance: "16.76%" },
    AtlasDrop { entry: 19371, quality: 4, icon: "INV_Jewelry_Necklace_12", chance: "18.56%" },
    AtlasDrop { entry: 19348, quality: 4, icon: "INV_Shield_20", chance: "8.57%" },
    AtlasDrop { entry: 19346, quality: 4, icon: "INV_Weapon_Shortblade_29", chance: "9.40%" },
];

const DROPS_DMBOOKS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18401, quality: 4, icon: "INV_Misc_Book_11", chance: "" },
    AtlasDrop { entry: 18362, quality: 3, icon: "INV_Misc_Book_08", chance: "" },
    AtlasDrop { entry: 18358, quality: 3, icon: "INV_Misc_Book_01", chance: "" },
    AtlasDrop { entry: 18360, quality: 3, icon: "INV_Misc_Book_05", chance: "" },
    AtlasDrop { entry: 18356, quality: 3, icon: "INV_Misc_Book_06", chance: "" },
    AtlasDrop { entry: 18364, quality: 3, icon: "INV_Misc_Book_10", chance: "" },
    AtlasDrop { entry: 18361, quality: 3, icon: "INV_Misc_Book_02", chance: "" },
    AtlasDrop { entry: 18363, quality: 3, icon: "INV_Misc_Book_04", chance: "" },
    AtlasDrop { entry: 18359, quality: 3, icon: "INV_Misc_Book_11", chance: "" },
    AtlasDrop { entry: 18357, quality: 3, icon: "INV_Misc_Book_07", chance: "" },
    AtlasDrop { entry: 18333, quality: 2, icon: "INV_Misc_Book_04", chance: "" },
    AtlasDrop { entry: 18334, quality: 2, icon: "INV_Misc_Book_11", chance: "" },
    AtlasDrop { entry: 18332, quality: 2, icon: "INV_Misc_Book_02", chance: "" },
    AtlasDrop { entry: 18348, quality: 4, icon: "INV_Sword_01", chance: "" },
    AtlasDrop { entry: 18469, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18468, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18467, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18465, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18470, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18473, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18471, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18472, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18466, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
];

const DROPS_DMCAPTAINGREENSKIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 5201, quality: 3, icon: "INV_Staff_13", chance: "34.10%" },
    AtlasDrop { entry: 10403, quality: 2, icon: "INV_Belt_26", chance: "23.26%" },
    AtlasDrop { entry: 5200, quality: 2, icon: "INV_Spear_07", chance: "25.39%" },
];

const DROPS_DMCOOKIE: &[AtlasDrop] = &[
    AtlasDrop { entry: 5198, quality: 3, icon: "INV_Staff_02", chance: "30.90%" },
    AtlasDrop { entry: 5197, quality: 2, icon: "INV_Fabric_Silk_02", chance: "49.62%" },
    AtlasDrop { entry: 8490, quality: 1, icon: "INV_Box_PetCarrier_01", chance: "12.38%" },
];

const DROPS_DMDEFIASGUNPOWDER: &[AtlasDrop] = &[
    AtlasDrop { entry: 5397, quality: 1, icon: "INV_Misc_Ammo_Gunpowder_01", chance: "100%" },
];

const DROPS_DMEALZZIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 18328, quality: 3, icon: "INV_Misc_Cape_17", chance: "15.36%" },
    AtlasDrop { entry: 18312, quality: 3, icon: "INV_Chest_Plate11", chance: "16.08%" },
    AtlasDrop { entry: 18309, quality: 3, icon: "INV_Gauntlets_20", chance: "14.05%" },
    AtlasDrop { entry: 18326, quality: 3, icon: "INV_Gauntlets_31", chance: "18.62%" },
    AtlasDrop { entry: 18327, quality: 3, icon: "INV_Belt_17", chance: "16.53%" },
    AtlasDrop { entry: 18318, quality: 3, icon: "INV_Boots_01", chance: "14.88%" },
    AtlasDrop { entry: 18321, quality: 3, icon: "INV_Mace_13", chance: "15.94%" },
    AtlasDrop { entry: 18310, quality: 3, icon: "INV_Sword_18", chance: "15.39%" },
    AtlasDrop { entry: 18314, quality: 3, icon: "INV_Jewelry_Ring_31", chance: "13.71%" },
    AtlasDrop { entry: 18315, quality: 3, icon: "INV_Jewelry_Ring_28", chance: "15.40%" },
];

const DROPS_DMEHYDRO: &[AtlasDrop] = &[
    AtlasDrop { entry: 18317, quality: 3, icon: "INV_Jewelry_Necklace_03", chance: "16.44%" },
    AtlasDrop { entry: 18322, quality: 3, icon: "INV_Boots_08", chance: "16.42%" },
    AtlasDrop { entry: 18324, quality: 3, icon: "INV_Axe_17", chance: "8.46%" },
    AtlasDrop { entry: 19268, quality: 3, icon: "INV_Misc_Ticket_Tarot_Elemental_01", chance: "2.10%" },
    AtlasDrop { entry: 18305, quality: 2, icon: "INV_Pants_04", chance: "22.75%" },
    AtlasDrop { entry: 18307, quality: 2, icon: "INV_Boots_05", chance: "21.33%" },
];

const DROPS_DMEISALIEN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22304, quality: 3, icon: "INV_Gauntlets_27", chance: "16.24%" },
    AtlasDrop { entry: 22472, quality: 3, icon: "INV_Boots_08", chance: "12.55%" },
    AtlasDrop { entry: 22401, quality: 3, icon: "INV_Relics_LibramofHope", chance: "14.76%" },
    AtlasDrop { entry: 22345, quality: 3, icon: "INV_Relics_TotemofRebirth", chance: "2.95%" },
    AtlasDrop { entry: 22315, quality: 3, icon: "INV_Hammer_02", chance: "13.65%" },
    AtlasDrop { entry: 22314, quality: 3, icon: "INV_Spear_06", chance: "15.50%" },
];

const DROPS_DMELETHTENDRIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18325, quality: 3, icon: "INV_Helmet_31", chance: "24.67%" },
    AtlasDrop { entry: 18311, quality: 3, icon: "INV_Staff_14", chance: "7.30%" },
    AtlasDrop { entry: 18301, quality: 2, icon: "INV_Wand_06", chance: "25.57%" },
    AtlasDrop { entry: 18302, quality: 2, icon: "INV_Jewelry_Ring_20", chance: "29.30%" },
];

const DROPS_DMEPIMGIB: &[AtlasDrop] = &[
    AtlasDrop { entry: 18354, quality: 3, icon: "INV_Jewelry_Amulet_05", chance: "18.68%" },
];

const DROPS_DMEPUSILLIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 18267, quality: 2, icon: "INV_Scroll_03", chance: "71.55%" },
    AtlasDrop { entry: 18249, quality: 1, icon: "INV_Misc_Key_10", chance: "100%" },
];

const DROPS_DMESHARD: &[AtlasDrop] = &[
    AtlasDrop { entry: 18501, quality: 1, icon: "INV_Enchant_ShardRadientSmall", chance: "" },
];

const DROPS_DMETRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18289, quality: 3, icon: "INV_Jewelry_Necklace_09", chance: "0.87%" },
    AtlasDrop { entry: 18296, quality: 3, icon: "INV_Bracer_06", chance: "0.59%" },
    AtlasDrop { entry: 18298, quality: 3, icon: "INV_Pants_11", chance: "0.62%" },
    AtlasDrop { entry: 18295, quality: 3, icon: "INV_Boots_06", chance: "1.26%" },
    AtlasDrop { entry: 18333, quality: 2, icon: "INV_Misc_Book_04", chance: "2.87%" },
    AtlasDrop { entry: 18334, quality: 2, icon: "INV_Misc_Book_11", chance: "3.16%" },
    AtlasDrop { entry: 18332, quality: 2, icon: "INV_Misc_Book_02", chance: "3.34%" },
    AtlasDrop { entry: 18255, quality: 1, icon: "INV_Misc_Food_55", chance: "0.24%" },
    AtlasDrop { entry: 18297, quality: 1, icon: "INV_Enchant_ShardGlimmeringSmall", chance: "87.81%" },
];

const DROPS_DMEZEVRIMTHORNHOOF: &[AtlasDrop] = &[
    AtlasDrop { entry: 18319, quality: 3, icon: "INV_Helmet_38", chance: "7.88%" },
    AtlasDrop { entry: 18313, quality: 3, icon: "INV_Helmet_19", chance: "17.87%" },
    AtlasDrop { entry: 18323, quality: 3, icon: "INV_Weapon_Bow_03", chance: "17.24%" },
    AtlasDrop { entry: 18308, quality: 2, icon: "INV_Helmet_51", chance: "23.73%" },
    AtlasDrop { entry: 18306, quality: 2, icon: "INV_Gauntlets_22", chance: "21.40%" },
];

const DROPS_DMGILNID: &[AtlasDrop] = &[
    AtlasDrop { entry: 1156, quality: 3, icon: "INV_Jewelry_Ring_09", chance: "35.02%" },
    AtlasDrop { entry: 5199, quality: 2, icon: "INV_Pants_02", chance: "51.37%" },
];

const DROPS_DMMINERJOHNSON: &[AtlasDrop] = &[
    AtlasDrop { entry: 5443, quality: 3, icon: "INV_Shield_02", chance: "37.21%" },
    AtlasDrop { entry: 5444, quality: 2, icon: "INV_Misc_Cape_11", chance: "54.88%" },
];

const DROPS_DMMRSMITE: &[AtlasDrop] = &[
    AtlasDrop { entry: 7230, quality: 3, icon: "INV_Hammer_09", chance: "17.27%" },
    AtlasDrop { entry: 5192, quality: 2, icon: "INV_Sword_24", chance: "34.96%" },
    AtlasDrop { entry: 5196, quality: 2, icon: "INV_Axe_22", chance: "33.95%" },
];

const DROPS_DMNCAPTAINKROMCRUSH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18503, quality: 3, icon: "INV_Chest_Chain_14", chance: "17.48%" },
    AtlasDrop { entry: 18505, quality: 3, icon: "INV_Belt_02", chance: "18.06%" },
    AtlasDrop { entry: 18507, quality: 3, icon: "INV_Boots_05", chance: "18.75%" },
    AtlasDrop { entry: 18502, quality: 3, icon: "INV_Weapon_Halberd_09", chance: "21.47%" },
];

const DROPS_DMNCHORUSH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18490, quality: 3, icon: "INV_Helmet_41", chance: "21.46%" },
    AtlasDrop { entry: 18483, quality: 3, icon: "INV_Wand_05", chance: "19.01%" },
    AtlasDrop { entry: 18485, quality: 3, icon: "INV_Shield_13", chance: "22.96%" },
    AtlasDrop { entry: 18484, quality: 3, icon: "INV_Weapon_ShortBlade_04", chance: "22.46%" },
];

const DROPS_DMNGUARDFENGUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18450, quality: 2, icon: "INV_Chest_Cloth_24", chance: "6.57%" },
    AtlasDrop { entry: 18458, quality: 2, icon: "INV_Bracer_03", chance: "7.12%" },
    AtlasDrop { entry: 18459, quality: 2, icon: "INV_Bracer_19", chance: "6.09%" },
    AtlasDrop { entry: 18451, quality: 2, icon: "INV_Belt_16", chance: "6.61%" },
    AtlasDrop { entry: 18462, quality: 2, icon: "INV_Gauntlets_13", chance: "7.54%" },
    AtlasDrop { entry: 18463, quality: 2, icon: "INV_Sword_04", chance: "7.38%" },
    AtlasDrop { entry: 18464, quality: 2, icon: "INV_Jewelry_Ring_06", chance: "6.52%" },
    AtlasDrop { entry: 18460, quality: 2, icon: "INV_Weapon_Rifle_07", chance: "5.86%" },
    AtlasDrop { entry: 18250, quality: 2, icon: "INV_Misc_Key_11", chance: "13.79%" },
    AtlasDrop { entry: 18266, quality: 1, icon: "INV_Misc_Key_02", chance: "100%" },
];

const DROPS_DMNGUARDMOLDAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 18494, quality: 3, icon: "INV_Shoulder_15", chance: "4.62%" },
    AtlasDrop { entry: 18493, quality: 3, icon: "INV_Shoulder_26", chance: "3.96%" },
    AtlasDrop { entry: 18496, quality: 3, icon: "INV_Misc_Cape_02", chance: "4.68%" },
    AtlasDrop { entry: 18497, quality: 3, icon: "INV_Bracer_13", chance: "4.14%" },
    AtlasDrop { entry: 18498, quality: 3, icon: "INV_Axe_11", chance: "4.94%" },
    AtlasDrop { entry: 18450, quality: 2, icon: "INV_Chest_Cloth_24", chance: "6.57%" },
    AtlasDrop { entry: 18458, quality: 2, icon: "INV_Bracer_03", chance: "7.12%" },
    AtlasDrop { entry: 18459, quality: 2, icon: "INV_Bracer_19", chance: "6.09%" },
    AtlasDrop { entry: 18451, quality: 2, icon: "INV_Belt_16", chance: "6.61%" },
    AtlasDrop { entry: 18462, quality: 2, icon: "INV_Gauntlets_13", chance: "7.54%" },
    AtlasDrop { entry: 18463, quality: 2, icon: "INV_Sword_04", chance: "7.38%" },
    AtlasDrop { entry: 18464, quality: 2, icon: "INV_Jewelry_Ring_06", chance: "6.52%" },
    AtlasDrop { entry: 18460, quality: 2, icon: "INV_Weapon_Rifle_07", chance: "5.86%" },
    AtlasDrop { entry: 18250, quality: 2, icon: "INV_Misc_Key_11", chance: "13.79%" },
    AtlasDrop { entry: 18268, quality: 1, icon: "INV_Misc_Key_04", chance: "100%" },
];

const DROPS_DMNGUARDSLIPKIK: &[AtlasDrop] = &[
    AtlasDrop { entry: 18494, quality: 3, icon: "INV_Shoulder_15", chance: "4.62%" },
    AtlasDrop { entry: 18493, quality: 3, icon: "INV_Shoulder_26", chance: "3.96%" },
    AtlasDrop { entry: 18496, quality: 3, icon: "INV_Misc_Cape_02", chance: "4.68%" },
    AtlasDrop { entry: 18497, quality: 3, icon: "INV_Bracer_13", chance: "4.14%" },
    AtlasDrop { entry: 18498, quality: 3, icon: "INV_Axe_11", chance: "4.94%" },
    AtlasDrop { entry: 18450, quality: 2, icon: "INV_Chest_Cloth_24", chance: "6.57%" },
    AtlasDrop { entry: 18458, quality: 2, icon: "INV_Bracer_03", chance: "7.12%" },
    AtlasDrop { entry: 18459, quality: 2, icon: "INV_Bracer_19", chance: "6.09%" },
    AtlasDrop { entry: 18451, quality: 2, icon: "INV_Belt_16", chance: "6.61%" },
    AtlasDrop { entry: 18462, quality: 2, icon: "INV_Gauntlets_13", chance: "7.54%" },
    AtlasDrop { entry: 18463, quality: 2, icon: "INV_Sword_04", chance: "7.38%" },
    AtlasDrop { entry: 18464, quality: 2, icon: "INV_Jewelry_Ring_06", chance: "6.52%" },
    AtlasDrop { entry: 18460, quality: 2, icon: "INV_Weapon_Rifle_07", chance: "5.86%" },
    AtlasDrop { entry: 18250, quality: 2, icon: "INV_Misc_Key_11", chance: "13.79%" },
];

const DROPS_DMNKINGGORDOK: &[AtlasDrop] = &[
    AtlasDrop { entry: 18526, quality: 3, icon: "INV_Crown_01", chance: "17.17%" },
    AtlasDrop { entry: 18525, quality: 3, icon: "INV_Bracer_12", chance: "19.15%" },
    AtlasDrop { entry: 18527, quality: 3, icon: "INV_Gauntlets_10", chance: "19.73%" },
    AtlasDrop { entry: 18524, quality: 3, icon: "INV_Pants_03", chance: "18.55%" },
    AtlasDrop { entry: 18521, quality: 3, icon: "INV_Boots_Plate_01", chance: "17.80%" },
    AtlasDrop { entry: 18522, quality: 3, icon: "INV_Jewelry_Ring_32", chance: "14.96%" },
    AtlasDrop { entry: 18523, quality: 3, icon: "INV_Misc_Orb_01", chance: "20.21%" },
    AtlasDrop { entry: 18520, quality: 3, icon: "INV_Sword_11", chance: "16.44%" },
    AtlasDrop { entry: 19258, quality: 3, icon: "INV_Misc_Ticket_Tarot_Warlord_01", chance: "1.84%" },
    AtlasDrop { entry: 18780, quality: 3, icon: "INV_Misc_Note_06", chance: "6.00%" },
    AtlasDrop { entry: 12727, quality: 3, icon: "INV_Scroll_05", chance: "" },
    AtlasDrop { entry: 12618, quality: 3, icon: "INV_Chest_Plate10", chance: "" },
];

const DROPS_DMNSTOMPERKREEG: &[AtlasDrop] = &[
    AtlasDrop { entry: 18425, quality: 2, icon: "INV_Drink_05", chance: "40.24%" },
    AtlasDrop { entry: 18269, quality: 2, icon: "INV_Drink_03", chance: "" },
    AtlasDrop { entry: 18284, quality: 2, icon: "INV_Drink_05", chance: "" },
    AtlasDrop { entry: 18287, quality: 1, icon: "INV_Drink_11", chance: "" },
    AtlasDrop { entry: 18288, quality: 1, icon: "INV_Cask_02", chance: "" },
    AtlasDrop { entry: 9260, quality: 1, icon: "INV_Drink_01", chance: "" },
];

const DROPS_DMNTRIBUTERUN: &[AtlasDrop] = &[
    AtlasDrop { entry: 18538, quality: 4, icon: "INV_Axe_10", chance: "0.52%" },
    AtlasDrop { entry: 18528, quality: 3, icon: "INV_Shoulder_26", chance: "11.06%" },
    AtlasDrop { entry: 18495, quality: 3, icon: "INV_Misc_Cape_21", chance: "2.96%" },
    AtlasDrop { entry: 18532, quality: 3, icon: "INV_Chest_Cloth_29", chance: "6.31%" },
    AtlasDrop { entry: 18530, quality: 3, icon: "INV_Chest_Chain_12", chance: "5.88%" },
    AtlasDrop { entry: 18533, quality: 3, icon: "INV_Bracer_14", chance: "3.05%" },
    AtlasDrop { entry: 18529, quality: 3, icon: "INV_Belt_18", chance: "10.94%" },
    AtlasDrop { entry: 18500, quality: 3, icon: "INV_Jewelry_Ring_13", chance: "10.69%" },
    AtlasDrop { entry: 18537, quality: 3, icon: "INV_Stone_02", chance: "3.48%" },
    AtlasDrop { entry: 18499, quality: 3, icon: "INV_Shield_10", chance: "5.34%" },
    AtlasDrop { entry: 18531, quality: 3, icon: "INV_Hammer_22", chance: "5.18%" },
    AtlasDrop { entry: 18534, quality: 3, icon: "INV_Staff_32", chance: "2.66%" },
    AtlasDrop { entry: 18479, quality: 2, icon: "INV_Helmet_11", chance: "11.32%" },
    AtlasDrop { entry: 18480, quality: 2, icon: "INV_Helmet_23", chance: "17.10%" },
    AtlasDrop { entry: 18478, quality: 2, icon: "INV_Chest_Leather_06", chance: "12.24%" },
    AtlasDrop { entry: 18475, quality: 2, icon: "INV_Belt_07", chance: "15.87%" },
    AtlasDrop { entry: 18477, quality: 2, icon: "INV_Pants_14", chance: "15.67%" },
    AtlasDrop { entry: 18476, quality: 2, icon: "INV_Boots_07", chance: "10.74%" },
    AtlasDrop { entry: 18482, quality: 2, icon: "INV_Weapon_Bow_05", chance: "15.10%" },
    AtlasDrop { entry: 18481, quality: 2, icon: "INV_Mace_05", chance: "10.34%" },
    AtlasDrop { entry: 18655, quality: 2, icon: "INV_Scroll_06", chance: "4.41%" },
];

const DROPS_DMNTHIMBLEJACK: &[AtlasDrop] = &[
    AtlasDrop { entry: 18414, quality: 4, icon: "INV_Scroll_04", chance: "1.00%" },
    AtlasDrop { entry: 18517, quality: 4, icon: "INV_Scroll_04", chance: "0.92%" },
    AtlasDrop { entry: 18518, quality: 4, icon: "INV_Scroll_04", chance: "1.29%" },
    AtlasDrop { entry: 18519, quality: 4, icon: "INV_Scroll_04", chance: "1.14%" },
    AtlasDrop { entry: 18415, quality: 3, icon: "INV_Scroll_05", chance: "9.62%" },
    AtlasDrop { entry: 18416, quality: 3, icon: "INV_Scroll_05", chance: "10.66%" },
    AtlasDrop { entry: 18417, quality: 3, icon: "INV_Scroll_05", chance: "10.28%" },
    AtlasDrop { entry: 18418, quality: 3, icon: "INV_Scroll_05", chance: "9.75%" },
    AtlasDrop { entry: 18514, quality: 3, icon: "INV_Scroll_05", chance: "10.90%" },
    AtlasDrop { entry: 18515, quality: 3, icon: "INV_Scroll_05", chance: "11.18%" },
    AtlasDrop { entry: 18516, quality: 3, icon: "INV_Scroll_05", chance: "10.26%" },
    AtlasDrop { entry: 18258, quality: 2, icon: "INV_Chest_Chain_14", chance: "" },
    AtlasDrop { entry: 18240, quality: 2, icon: "INV_Potion_08", chance: "31.05%" },
    AtlasDrop { entry: 18405, quality: 4, icon: "INV_Belt_31", chance: "" },
    AtlasDrop { entry: 18509, quality: 4, icon: "INV_Misc_Cape_02", chance: "" },
    AtlasDrop { entry: 18510, quality: 4, icon: "INV_Misc_Cape_01", chance: "" },
    AtlasDrop { entry: 18511, quality: 4, icon: "INV_Misc_Cape_20", chance: "" },
    AtlasDrop { entry: 18407, quality: 3, icon: "INV_Gauntlets_19", chance: "" },
    AtlasDrop { entry: 18408, quality: 3, icon: "INV_Gauntlets_19", chance: "" },
    AtlasDrop { entry: 18409, quality: 3, icon: "INV_Gauntlets_17", chance: "" },
    AtlasDrop { entry: 18413, quality: 3, icon: "INV_Misc_Cape_06", chance: "" },
    AtlasDrop { entry: 18504, quality: 3, icon: "INV_Belt_26", chance: "" },
    AtlasDrop { entry: 18506, quality: 3, icon: "INV_Boots_08", chance: "" },
    AtlasDrop { entry: 18508, quality: 3, icon: "INV_Bracer_05", chance: "" },
];

const DROPS_DMNTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18250, quality: 2, icon: "INV_Misc_Key_11", chance: "3.44%" },
    AtlasDrop { entry: 18333, quality: 2, icon: "INV_Misc_Book_04", chance: "2.87%" },
    AtlasDrop { entry: 18334, quality: 2, icon: "INV_Misc_Book_11", chance: "3.16%" },
    AtlasDrop { entry: 18332, quality: 2, icon: "INV_Misc_Book_02", chance: "3.34%" },
    AtlasDrop { entry: 18640, quality: 1, icon: "INV_Ammo_Bullet_02", chance: "1.95%" },
];

const DROPS_DMRHAHKZOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 872, quality: 2, icon: "INV_ThrowingAxe_01", chance: "3.13%" },
    AtlasDrop { entry: 5187, quality: 1, icon: "INV_Hammer_09", chance: "77.98%" },
];

const DROPS_DMSNEED: &[AtlasDrop] = &[
    AtlasDrop { entry: 5194, quality: 3, icon: "INV_ThrowingAxe_06", chance: "26.23%" },
    AtlasDrop { entry: 5195, quality: 2, icon: "INV_Gauntlets_23", chance: "62.38%" },
];

const DROPS_DMSNEEDSSHREDDER: &[AtlasDrop] = &[
    AtlasDrop { entry: 1937, quality: 2, icon: "INV_Sword_24", chance: "8.75%" },
    AtlasDrop { entry: 2169, quality: 1, icon: "INV_Weapon_ShortBlade_05", chance: "70.78%" },
];

const DROPS_DMTOME: &[AtlasDrop] = &[
    AtlasDrop { entry: 18401, quality: 4, icon: "INV_Misc_Book_11", chance: "0.01%" },
    AtlasDrop { entry: 18362, quality: 3, icon: "INV_Misc_Book_08", chance: "20.76%" },
    AtlasDrop { entry: 18358, quality: 3, icon: "INV_Misc_Book_01", chance: "21.05%" },
    AtlasDrop { entry: 18360, quality: 3, icon: "INV_Misc_Book_05", chance: "19.36%" },
    AtlasDrop { entry: 18356, quality: 3, icon: "INV_Misc_Book_06", chance: "20.93%" },
    AtlasDrop { entry: 18364, quality: 3, icon: "INV_Misc_Book_10", chance: "21.88%" },
    AtlasDrop { entry: 18361, quality: 3, icon: "INV_Misc_Book_02", chance: "22.12%" },
    AtlasDrop { entry: 18363, quality: 3, icon: "INV_Misc_Book_04", chance: "19.89%" },
    AtlasDrop { entry: 18359, quality: 3, icon: "INV_Misc_Book_11", chance: "20.33%" },
    AtlasDrop { entry: 18357, quality: 3, icon: "INV_Misc_Book_07", chance: "20.66%" },
    AtlasDrop { entry: 18348, quality: 4, icon: "INV_Sword_01", chance: "" },
    AtlasDrop { entry: 18469, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18468, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18467, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18465, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18470, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18473, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18471, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18472, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
    AtlasDrop { entry: 18466, quality: 3, icon: "INV_Jewelry_Talisman_10", chance: "" },
];

const DROPS_DMTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 8492, quality: 1, icon: "Spell_Nature_ForceOfNature", chance: "1.59%" },
];

const DROPS_DMVANCLEEF: &[AtlasDrop] = &[
    AtlasDrop { entry: 5193, quality: 3, icon: "INV_Misc_Cape_08", chance: "21.25%" },
    AtlasDrop { entry: 5202, quality: 3, icon: "INV_Shirt_08", chance: "22.86%" },
    AtlasDrop { entry: 10399, quality: 3, icon: "INV_Chest_Leather_08", chance: "14.77%" },
    AtlasDrop { entry: 5191, quality: 3, icon: "INV_Sword_24", chance: "14.17%" },
    AtlasDrop { entry: 2874, quality: 1, icon: "INV_Letter_15", chance: "" },
];

const DROPS_DMWHELNURATH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18757, quality: 3, icon: "INV_Shoulder_25", chance: "23.12%" },
    AtlasDrop { entry: 18754, quality: 3, icon: "INV_Bracer_15", chance: "19.24%" },
    AtlasDrop { entry: 18755, quality: 3, icon: "INV_Weapon_Rifle_03", chance: "21.92%" },
    AtlasDrop { entry: 18756, quality: 3, icon: "INV_Shield_17", chance: "19.77%" },
];

const DROPS_DMWILLYANNARAVENOAK: &[AtlasDrop] = &[
    AtlasDrop { entry: 18383, quality: 3, icon: "INV_Gauntlets_09", chance: "20.11%" },
    AtlasDrop { entry: 18386, quality: 3, icon: "INV_Pants_06", chance: "18.79%" },
    AtlasDrop { entry: 18349, quality: 2, icon: "INV_Gauntlets_12", chance: "23.94%" },
    AtlasDrop { entry: 18347, quality: 2, icon: "INV_Axe_11", chance: "22.44%" },
];

const DROPS_DMWIMMOLTHAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 18381, quality: 3, icon: "INV_Misc_Eye_01", chance: "17.78%" },
    AtlasDrop { entry: 18384, quality: 3, icon: "INV_Shoulder_17", chance: "14.71%" },
    AtlasDrop { entry: 18389, quality: 3, icon: "INV_Misc_Cape_01", chance: "14.35%" },
    AtlasDrop { entry: 18385, quality: 3, icon: "INV_Chest_Cloth_51", chance: "15.33%" },
    AtlasDrop { entry: 18394, quality: 3, icon: "INV_Bracer_05", chance: "17.51%" },
    AtlasDrop { entry: 18377, quality: 3, icon: "INV_Gauntlets_21", chance: "21.01%" },
    AtlasDrop { entry: 18391, quality: 3, icon: "INV_Belt_26", chance: "20.08%" },
    AtlasDrop { entry: 18379, quality: 3, icon: "INV_Boots_Plate_06", chance: "19.81%" },
    AtlasDrop { entry: 18370, quality: 3, icon: "INV_Misc_StoneTablet_04", chance: "6.30%" },
    AtlasDrop { entry: 18372, quality: 3, icon: "INV_Weapon_ShortBlade_18", chance: "6.99%" },
];

const DROPS_DMWMAGISTERKALENDRIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18374, quality: 3, icon: "INV_Shoulder_24", chance: "18.11%" },
    AtlasDrop { entry: 18397, quality: 3, icon: "INV_Jewelry_Necklace_07", chance: "17.46%" },
    AtlasDrop { entry: 18371, quality: 3, icon: "INV_Battery_02", chance: "7.45%" },
    AtlasDrop { entry: 18350, quality: 2, icon: "INV_Misc_Cape_18", chance: "21.44%" },
    AtlasDrop { entry: 18351, quality: 2, icon: "INV_Bracer_18", chance: "24.36%" },
    AtlasDrop { entry: 22309, quality: 2, icon: "INV_Scroll_06", chance: "22.01%" },
    AtlasDrop { entry: 22249, quality: 2, icon: "INV_Misc_Bag_BigBagofEnchantments", chance: "" },
];

const DROPS_DMWPRINCETORTHELDRIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 18382, quality: 3, icon: "INV_Misc_Cape_14", chance: "21.84%" },
    AtlasDrop { entry: 18373, quality: 3, icon: "INV_Chest_Leather_08", chance: "6.32%" },
    AtlasDrop { entry: 18375, quality: 3, icon: "INV_Bracer_07", chance: "15.62%" },
    AtlasDrop { entry: 18378, quality: 3, icon: "INV_Pants_03", chance: "21.20%" },
    AtlasDrop { entry: 18380, quality: 3, icon: "INV_Pants_04", chance: "15.87%" },
    AtlasDrop { entry: 18395, quality: 3, icon: "INV_Jewelry_Ring_11", chance: "14.55%" },
    AtlasDrop { entry: 18388, quality: 3, icon: "INV_Weapon_Crossbow_08", chance: "7.72%" },
    AtlasDrop { entry: 18396, quality: 3, icon: "INV_Weapon_ShortBlade_22", chance: "14.62%" },
    AtlasDrop { entry: 18376, quality: 3, icon: "INV_Mace_07", chance: "14.40%" },
    AtlasDrop { entry: 18392, quality: 3, icon: "INV_Weapon_ShortBlade_05", chance: "14.70%" },
];

const DROPS_DMWREVANCHION: &[AtlasDrop] = &[
    AtlasDrop { entry: 23127, quality: 3, icon: "INV_Misc_Cape_02", chance: "38.49%" },
    AtlasDrop { entry: 23129, quality: 3, icon: "INV_Bracer_13", chance: "39.61%" },
    AtlasDrop { entry: 23128, quality: 3, icon: "INV_Gauntlets_16", chance: "21.81%" },
];

const DROPS_DMWSHENDRALARPROVISIONER: &[AtlasDrop] = &[
    AtlasDrop { entry: 18487, quality: 1, icon: "INV_Scroll_03", chance: "" },
    AtlasDrop { entry: 18486, quality: 3, icon: "INV_Chest_Cloth_04", chance: "" },
];

const DROPS_DMWTENDRISWARPWOOD: &[AtlasDrop] = &[
    AtlasDrop { entry: 18393, quality: 3, icon: "INV_Belt_34", chance: "19.81%" },
    AtlasDrop { entry: 18390, quality: 3, icon: "INV_Pants_14", chance: "22.55%" },
    AtlasDrop { entry: 18352, quality: 2, icon: "INV_Shield_18", chance: "21.67%" },
    AtlasDrop { entry: 18353, quality: 2, icon: "INV_Staff_08", chance: "23.46%" },
];

const DROPS_DMWTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18340, quality: 3, icon: "INV_Jewelry_Talisman_14", chance: "0.58%" },
    AtlasDrop { entry: 18344, quality: 3, icon: "INV_Gauntlets_23", chance: "0.47%" },
    AtlasDrop { entry: 18338, quality: 3, icon: "INV_Wand_02", chance: "0.78%" },
    AtlasDrop { entry: 18333, quality: 2, icon: "INV_Misc_Book_04", chance: "2.87%" },
    AtlasDrop { entry: 18334, quality: 2, icon: "INV_Misc_Book_11", chance: "3.16%" },
    AtlasDrop { entry: 18332, quality: 2, icon: "INV_Misc_Book_02", chance: "3.34%" },
];

const DROPS_DMWTSUZEE: &[AtlasDrop] = &[
    AtlasDrop { entry: 18387, quality: 3, icon: "INV_Gauntlets_16", chance: "24.79%" },
    AtlasDrop { entry: 18346, quality: 2, icon: "INV_Pants_09", chance: "33.94%" },
    AtlasDrop { entry: 18345, quality: 2, icon: "INV_Jewelry_Ring_15", chance: "30.28%" },
];

const DROPS_GNCROWDPUMMELER960: &[AtlasDrop] = &[
    AtlasDrop { entry: 9449, quality: 3, icon: "INV_Mace_14", chance: "33.14%" },
    AtlasDrop { entry: 9450, quality: 2, icon: "INV_Boots_03", chance: "60.45%" },
];

const DROPS_GNDIAMBASSADOR: &[AtlasDrop] = &[
    AtlasDrop { entry: 9455, quality: 3, icon: "INV_Bracer_09", chance: "33.96%" },
    AtlasDrop { entry: 9456, quality: 3, icon: "INV_Weapon_Rifle_02", chance: "38.01%" },
    AtlasDrop { entry: 9457, quality: 3, icon: "INV_Mace_08", chance: "17.79%" },
];

const DROPS_GNELECTROCUTIONER6000: &[AtlasDrop] = &[
    AtlasDrop { entry: 9447, quality: 3, icon: "INV_Misc_Gear_04", chance: "28.44%" },
    AtlasDrop { entry: 9446, quality: 3, icon: "INV_Sword_30", chance: "13.19%" },
    AtlasDrop { entry: 9448, quality: 2, icon: "INV_Misc_Bandage_09", chance: "28.37%" },
    AtlasDrop { entry: 6893, quality: 1, icon: "INV_Misc_Key_06", chance: "" },
];

const DROPS_GNGRUBBIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 9445, quality: 3, icon: "INV_Gauntlets_17", chance: "9.22%" },
];

const DROPS_GNMEKGINEERTHERMAPLUGG: &[AtlasDrop] = &[
    AtlasDrop { entry: 9492, quality: 3, icon: "INV_Gizmo_01", chance: "7.65%" },
    AtlasDrop { entry: 9461, quality: 3, icon: "INV_Misc_Gear_01", chance: "28.49%" },
    AtlasDrop { entry: 9458, quality: 3, icon: "INV_Shield_10", chance: "28.61%" },
    AtlasDrop { entry: 9459, quality: 3, icon: "INV_Axe_03", chance: "18.05%" },
    AtlasDrop { entry: 4415, quality: 3, icon: "INV_Scroll_03", chance: "2.05%" },
    AtlasDrop { entry: 4393, quality: 2, icon: "INV_Helmet_44", chance: "" },
    AtlasDrop { entry: 4413, quality: 2, icon: "INV_Scroll_06", chance: "1.95%" },
    AtlasDrop { entry: 4388, quality: 1, icon: "INV_Misc_Spyglass_02", chance: "" },
    AtlasDrop { entry: 4411, quality: 2, icon: "INV_Scroll_03", chance: "2.13%" },
    AtlasDrop { entry: 4376, quality: 1, icon: "INV_Gizmo_01", chance: "" },
    AtlasDrop { entry: 7742, quality: 1, icon: "INV_Scroll_03", chance: "0.23%" },
    AtlasDrop { entry: 4397, quality: 1, icon: "INV_Gizmo_01", chance: "" },
];

const DROPS_GNPUNCHOGRAPHB: &[AtlasDrop] = &[
    AtlasDrop { entry: 9282, quality: 1, icon: "INV_Misc_PunchCards_Blue", chance: "" },
];

const DROPS_GNPUNCHOGRAPHC: &[AtlasDrop] = &[
    AtlasDrop { entry: 9281, quality: 1, icon: "INV_Misc_PunchCards_Red", chance: "" },
];

const DROPS_GNPUNCHOGRAPHD: &[AtlasDrop] = &[
    AtlasDrop { entry: 9316, quality: 1, icon: "INV_Misc_PunchCards_Prismatic", chance: "" },
];

const DROPS_GNTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 9508, quality: 3, icon: "INV_Shirt_14", chance: "0.02%" },
    AtlasDrop { entry: 9491, quality: 3, icon: "INV_Gauntlets_16", chance: "0.01%" },
    AtlasDrop { entry: 9509, quality: 3, icon: "INV_Pants_08", chance: "0.01%" },
    AtlasDrop { entry: 9510, quality: 3, icon: "INV_Boots_01", chance: "0.01%" },
    AtlasDrop { entry: 9487, quality: 3, icon: "INV_Weapon_Rifle_06", chance: "0.01%" },
    AtlasDrop { entry: 9485, quality: 3, icon: "INV_Axe_14", chance: "0.01%" },
    AtlasDrop { entry: 9488, quality: 3, icon: "INV_Hammer_08", chance: "0.02%" },
    AtlasDrop { entry: 9486, quality: 3, icon: "INV_Axe_21", chance: "0.02%" },
    AtlasDrop { entry: 9490, quality: 3, icon: "INV_Sword_37", chance: "0.01%" },
    AtlasDrop { entry: 10299, quality: 1, icon: "INV_Jewelry_Necklace_03", chance: "0.01" },
    AtlasDrop { entry: 10298, quality: 1, icon: "INV_Jewelry_Ring_10", chance: "0.01" },
    AtlasDrop { entry: 9327, quality: 2, icon: "INV_Ingot_04", chance: "4.11%" },
    AtlasDrop { entry: 7191, quality: 1, icon: "INV_Misc_Gear_03", chance: "3.89%" },
    AtlasDrop { entry: 9308, quality: 1, icon: "INV_Ammo_FireTar", chance: "49.20%" },
    AtlasDrop { entry: 9326, quality: 1, icon: "INV_Stone_04", chance: "11.84%" },
    AtlasDrop { entry: 9588, quality: 3, icon: "INV_Jewelry_Ring_03", chance: "" },
    AtlasDrop { entry: 9279, quality: 1, icon: "INV_Misc_PunchCards_White", chance: "5.26%" },
    AtlasDrop { entry: 9280, quality: 1, icon: "INV_Misc_PunchCards_Yellow", chance: "" },
    AtlasDrop { entry: 9282, quality: 1, icon: "INV_Misc_PunchCards_Blue", chance: "" },
    AtlasDrop { entry: 9281, quality: 1, icon: "INV_Misc_PunchCards_Red", chance: "" },
    AtlasDrop { entry: 9316, quality: 1, icon: "INV_Misc_PunchCards_Prismatic", chance: "" },
];

const DROPS_GNVISCOUSFALLOUT: &[AtlasDrop] = &[
    AtlasDrop { entry: 9454, quality: 3, icon: "INV_Boots_05", chance: "54.02%" },
    AtlasDrop { entry: 9453, quality: 3, icon: "INV_Weapon_ShortBlade_02", chance: "19.05%" },
    AtlasDrop { entry: 9452, quality: 3, icon: "INV_Staff_15", chance: "18.25%" },
];

const DROPS_LBRSBASHGUUD: &[AtlasDrop] = &[
    AtlasDrop { entry: 13203, quality: 3, icon: "INV_Misc_Cape_19", chance: "44.27%" },
    AtlasDrop { entry: 13198, quality: 3, icon: "INV_Gauntlets_11", chance: "28.35%" },
    AtlasDrop { entry: 13204, quality: 3, icon: "INV_Mace_15", chance: "40.54%" },
];

const DROPS_LBRSCRYSTALFANG: &[AtlasDrop] = &[
    AtlasDrop { entry: 13185, quality: 3, icon: "INV_Shoulder_02", chance: "28.10%" },
    AtlasDrop { entry: 13184, quality: 3, icon: "INV_Gauntlets_13", chance: "35.48%" },
    AtlasDrop { entry: 13218, quality: 3, icon: "INV_Weapon_ShortBlade_16", chance: "17.62%" },
];

const DROPS_LBRSDOOMHOWL: &[AtlasDrop] = &[
    AtlasDrop { entry: 13258, quality: 3, icon: "INV_Gauntlets_22", chance: "17.09%" },
    AtlasDrop { entry: 22232, quality: 3, icon: "INV_Belt_18", chance: "20.60%" },
    AtlasDrop { entry: 13259, quality: 3, icon: "INV_Boots_Plate_08", chance: "25.38%" },
    AtlasDrop { entry: 13178, quality: 3, icon: "INV_Jewelry_Ring_22", chance: "21.48%" },
    AtlasDrop { entry: 18784, quality: 3, icon: "INV_Misc_Note_04", chance: "10.30%" },
    AtlasDrop { entry: 12725, quality: 3, icon: "INV_Scroll_05", chance: "" },
    AtlasDrop { entry: 12620, quality: 3, icon: "INV_Helmet_02", chance: "" },
];

const DROPS_LBRSFELGUARD: &[AtlasDrop] = &[
    AtlasDrop { entry: 13181, quality: 3, icon: "INV_Gauntlets_15", chance: "14.47%" },
    AtlasDrop { entry: 13182, quality: 3, icon: "INV_Sword_36", chance: "11.63%" },
];

const DROPS_LBRSGRAYHOOF: &[AtlasDrop] = &[
    AtlasDrop { entry: 22306, quality: 3, icon: "INV_Belt_03", chance: "20.28%" },
    AtlasDrop { entry: 22325, quality: 3, icon: "INV_Belt_26", chance: "20.28%" },
    AtlasDrop { entry: 22319, quality: 3, icon: "INV_Misc_Book_07", chance: "20.81%" },
    AtlasDrop { entry: 22398, quality: 3, icon: "INV_Relics_IdolofRejuvenation", chance: "12.87%" },
    AtlasDrop { entry: 22322, quality: 3, icon: "INV_Mace_15", chance: "20.28%" },
];

const DROPS_LBRSGRIMAXE: &[AtlasDrop] = &[
    AtlasDrop { entry: 12637, quality: 3, icon: "INV_Gauntlets_26", chance: "26.44%" },
    AtlasDrop { entry: 12634, quality: 3, icon: "INV_Belt_13", chance: "31.73%" },
    AtlasDrop { entry: 12621, quality: 3, icon: "INV_Weapon_Halberd_11", chance: "27.64%" },
    AtlasDrop { entry: 12838, quality: 3, icon: "INV_Scroll_03", chance: "6.73%" },
    AtlasDrop { entry: 12784, quality: 3, icon: "INV_Axe_09", chance: "" },
];

const DROPS_LBRSHALYCON: &[AtlasDrop] = &[
    AtlasDrop { entry: 13212, quality: 3, icon: "INV_Belt_14", chance: "18.23%" },
    AtlasDrop { entry: 22313, quality: 3, icon: "INV_Bracer_13", chance: "18.16%" },
    AtlasDrop { entry: 13211, quality: 3, icon: "INV_Bracer_07", chance: "20.32%" },
    AtlasDrop { entry: 13210, quality: 3, icon: "INV_Boots_Wolf", chance: "9.88%" },
];

const DROPS_LBRSHUMANREMAINS: &[AtlasDrop] = &[
    AtlasDrop { entry: 12812, quality: 3, icon: "INV_Gauntlets_29", chance: "" },
];

const DROPS_LBRSOMOKK: &[AtlasDrop] = &[
    AtlasDrop { entry: 16670, quality: 3, icon: "INV_Boots_Wolf", chance: "9.35%" },
    AtlasDrop { entry: 13166, quality: 3, icon: "INV_Shoulder_23", chance: "7.25%" },
    AtlasDrop { entry: 13168, quality: 3, icon: "INV_Chest_Plate13", chance: "8.62%" },
    AtlasDrop { entry: 13170, quality: 3, icon: "INV_Pants_13", chance: "8.52%" },
    AtlasDrop { entry: 13169, quality: 3, icon: "INV_Pants_09", chance: "9.52%" },
    AtlasDrop { entry: 13167, quality: 3, icon: "INV_Hammer_04", chance: "10.64%" },
    AtlasDrop { entry: 12336, quality: 2, icon: "INV_Misc_Gem_Diamond_02", chance: "15.72%" },
    AtlasDrop { entry: 12534, quality: 1, icon: "INV_Misc_Head_Centaur_01", chance: "100.00%" },
];

const DROPS_LBRSPIKE: &[AtlasDrop] = &[
    AtlasDrop { entry: 12533, quality: 1, icon: "INV_Spear_01", chance: "100%" },
];

const DROPS_LBRSSLAVENER: &[AtlasDrop] = &[
    AtlasDrop { entry: 16718, quality: 3, icon: "INV_Shoulder_01", chance: "11.04%" },
    AtlasDrop { entry: 13208, quality: 3, icon: "INV_Bracer_07", chance: "18.02%" },
    AtlasDrop { entry: 13206, quality: 3, icon: "INV_Pants_06", chance: "17.46%" },
    AtlasDrop { entry: 13205, quality: 3, icon: "INV_Shield_14", chance: "16.93%" },
];

const DROPS_LBRSSMOLDERWEB: &[AtlasDrop] = &[
    AtlasDrop { entry: 16715, quality: 3, icon: "INV_Boots_08", chance: "13.03%" },
    AtlasDrop { entry: 13244, quality: 3, icon: "INV_Gauntlets_29", chance: "25.06%" },
    AtlasDrop { entry: 13213, quality: 3, icon: "INV_Misc_Gem_Pearl_01", chance: "24.97%" },
    AtlasDrop { entry: 13183, quality: 3, icon: "INV_Wand_10", chance: "12.49%" },
];

const DROPS_LBRSSPIRESTONEBATTLELORD: &[AtlasDrop] = &[
    AtlasDrop { entry: 13284, quality: 3, icon: "INV_Boots_01", chance: "48.68%" },
    AtlasDrop { entry: 13285, quality: 3, icon: "INV_Weapon_Halberd_11", chance: "34.87%" },
];

const DROPS_LBRSSPIRESTONEBUTCHER: &[AtlasDrop] = &[
    AtlasDrop { entry: 12608, quality: 3, icon: "INV_Misc_Cape_18", chance: "54.31%" },
    AtlasDrop { entry: 13286, quality: 3, icon: "INV_Pick_05", chance: "35.78%" },
];

const DROPS_LBRSSPIRESTONELORDMAGUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 13282, quality: 3, icon: "INV_Boots_05", chance: "31.87%" },
    AtlasDrop { entry: 13283, quality: 3, icon: "Spell_Holy_InnerFire", chance: "32.18%" },
    AtlasDrop { entry: 13261, quality: 3, icon: "INV_Wand_09", chance: "35.06%" },
];

const DROPS_LBRSTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 14513, quality: 4, icon: "INV_Scroll_03", chance: "10.12%" },
    AtlasDrop { entry: 14152, quality: 4, icon: "INV_Chest_Cloth_38", chance: "" },
    AtlasDrop { entry: 16696, quality: 3, icon: "INV_Belt_10", chance: "" },
    AtlasDrop { entry: 16685, quality: 3, icon: "INV_Belt_08", chance: "" },
    AtlasDrop { entry: 16683, quality: 3, icon: "INV_Jewelry_Ring_23", chance: "" },
    AtlasDrop { entry: 16703, quality: 3, icon: "INV_Bracer_13", chance: "" },
    AtlasDrop { entry: 16713, quality: 3, icon: "INV_Belt_03", chance: "" },
    AtlasDrop { entry: 16716, quality: 3, icon: "INV_Belt_15", chance: "" },
    AtlasDrop { entry: 16680, quality: 3, icon: "INV_Belt_28", chance: "" },
    AtlasDrop { entry: 16673, quality: 3, icon: "INV_Belt_16", chance: "" },
    AtlasDrop { entry: 16736, quality: 3, icon: "INV_Belt_34", chance: "" },
    AtlasDrop { entry: 16735, quality: 3, icon: "INV_Bracer_18", chance: "" },
    AtlasDrop { entry: 15749, quality: 2, icon: "INV_Scroll_06", chance: "2.04%" },
    AtlasDrop { entry: 15775, quality: 2, icon: "INV_Scroll_06", chance: "10.56%" },
    AtlasDrop { entry: 13494, quality: 2, icon: "INV_Scroll_06", chance: "4.69%" },
    AtlasDrop { entry: 16250, quality: 2, icon: "INV_Misc_Note_01", chance: "1.04%" },
    AtlasDrop { entry: 16244, quality: 2, icon: "INV_Misc_Note_01", chance: "4.16%" },
    AtlasDrop { entry: 9214, quality: 2, icon: "INV_Misc_Book_06", chance: "4.33%" },
    AtlasDrop { entry: 12219, quality: 1, icon: "Racial_Dwarf_FindTreasure", chance: "10%" },
    AtlasDrop { entry: 12586, quality: 1, icon: "INV_Misc_Organ_02", chance: "83.58%" },
];

const DROPS_LBRSVOONE: &[AtlasDrop] = &[
    AtlasDrop { entry: 16676, quality: 3, icon: "INV_Gauntlets_10", chance: "9.15%" },
    AtlasDrop { entry: 13177, quality: 3, icon: "INV_Jewelry_Amulet_04", chance: "15.40%" },
    AtlasDrop { entry: 13179, quality: 3, icon: "INV_Bracer_09", chance: "16.12%" },
    AtlasDrop { entry: 22231, quality: 3, icon: "INV_Boots_Cloth_02", chance: "15.40%" },
    AtlasDrop { entry: 13173, quality: 3, icon: "INV_ThrowingAxe_06", chance: "79.85%" },
    AtlasDrop { entry: 12582, quality: 3, icon: "INV_Weapon_ShortBlade_12", chance: "8.08%" },
    AtlasDrop { entry: 12335, quality: 2, icon: "INV_Misc_Gem_Opal_01", chance: "21.43%" },
];

const DROPS_LBRSVOSH: &[AtlasDrop] = &[
    AtlasDrop { entry: 16712, quality: 3, icon: "INV_Gauntlets_24", chance: "11.89%" },
    AtlasDrop { entry: 13257, quality: 3, icon: "INV_Shoulder_07", chance: "16.84%" },
    AtlasDrop { entry: 12626, quality: 3, icon: "INV_Bracer_07", chance: "18.74%" },
    AtlasDrop { entry: 13255, quality: 3, icon: "INV_Gauntlets_30", chance: "18.08%" },
    AtlasDrop { entry: 12653, quality: 3, icon: "INV_Weapon_Bow_08", chance: "7.99%" },
    AtlasDrop { entry: 12651, quality: 3, icon: "INV_Weapon_Crossbow_04", chance: "8.56%" },
    AtlasDrop { entry: 12654, quality: 3, icon: "Ability_Hunter_CriticalShot", chance: "23.06%" },
];

const DROPS_LBRSWYRMTHALAK: &[AtlasDrop] = &[
    AtlasDrop { entry: 13143, quality: 4, icon: "INV_Jewelry_Ring_17", chance: "1.11%" },
    AtlasDrop { entry: 16679, quality: 3, icon: "INV_Shoulder_10", chance: "9.89%" },
    AtlasDrop { entry: 13162, quality: 3, icon: "INV_Gauntlets_29", chance: "12.14%" },
    AtlasDrop { entry: 13164, quality: 3, icon: "INV_Misc_Gem_Bloodstone_01", chance: "0.73%" },
    AtlasDrop { entry: 22321, quality: 3, icon: "INV_Misc_Gem_Bloodstone_01", chance: "13.87%" },
    AtlasDrop { entry: 13163, quality: 3, icon: "INV_Sword_18", chance: "14.12%" },
    AtlasDrop { entry: 13148, quality: 3, icon: "INV_Spear_05", chance: "0.76%" },
    AtlasDrop { entry: 13161, quality: 3, icon: "INV_Staff_29", chance: "10.40%" },
    AtlasDrop { entry: 12337, quality: 2, icon: "INV_Misc_Gem_Bloodstone_01", chance: "29.15%" },
    AtlasDrop { entry: 12780, quality: 1, icon: "INV_Letter_17", chance: "100%" },
    AtlasDrop { entry: 13966, quality: 3, icon: "INV_Jewelry_Talisman_09", chance: "" },
    AtlasDrop { entry: 13968, quality: 3, icon: "INV_Jewelry_Talisman_08", chance: "" },
    AtlasDrop { entry: 13965, quality: 3, icon: "INV_Misc_ArmorKit_09", chance: "" },
];

const DROPS_LBRSZIGRIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 13253, quality: 3, icon: "INV_Gauntlets_14", chance: "14.22%" },
    AtlasDrop { entry: 13252, quality: 3, icon: "INV_Belt_10", chance: "15.48%" },
    AtlasDrop { entry: 12835, quality: 3, icon: "INV_Scroll_03", chance: "8.37%" },
    AtlasDrop { entry: 12798, quality: 3, icon: "INV_Axe_12", chance: "" },
];

const DROPS_MCGARR: &[AtlasDrop] = &[
    AtlasDrop { entry: 16813, quality: 4, icon: "INV_Helmet_34", chance: "11.36%" },
    AtlasDrop { entry: 16795, quality: 4, icon: "INV_Helmet_53", chance: "11.31%" },
    AtlasDrop { entry: 16808, quality: 4, icon: "INV_Helmet_08", chance: "10.62%" },
    AtlasDrop { entry: 16821, quality: 4, icon: "INV_Helmet_41", chance: "10.38%" },
    AtlasDrop { entry: 16834, quality: 4, icon: "INV_Helmet_09", chance: "11.51%" },
    AtlasDrop { entry: 16846, quality: 4, icon: "INV_Helmet_05", chance: "11.57%" },
    AtlasDrop { entry: 16842, quality: 4, icon: "INV_Helmet_09", chance: "3.91%" },
    AtlasDrop { entry: 16854, quality: 4, icon: "INV_Helmet_05", chance: "7.23%" },
    AtlasDrop { entry: 16866, quality: 4, icon: "INV_Helmet_09", chance: "11.39%" },
    AtlasDrop { entry: 18564, quality: 5, icon: "Spell_Ice_Lament", chance: "3.74%" },
    AtlasDrop { entry: 19019, quality: 5, icon: "INV_Sword_39", chance: "" },
    AtlasDrop { entry: 18829, quality: 4, icon: "INV_Shoulder_04", chance: "1.68%" },
    AtlasDrop { entry: 18823, quality: 4, icon: "INV_Gauntlets_23", chance: "5.23%" },
    AtlasDrop { entry: 19143, quality: 4, icon: "INV_Gauntlets_26", chance: "3.84%" },
    AtlasDrop { entry: 19136, quality: 4, icon: "INV_Belt_11", chance: "4.80%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "2.82%" },
    AtlasDrop { entry: 19144, quality: 4, icon: "INV_Boots_Chain_05", chance: "1.48%" },
    AtlasDrop { entry: 18824, quality: 4, icon: "INV_Boots_Plate_08", chance: "3.05%" },
    AtlasDrop { entry: 18821, quality: 4, icon: "INV_Jewelry_Ring_07", chance: "4.48%" },
    AtlasDrop { entry: 18820, quality: 4, icon: "INV_Misc_StoneTablet_11", chance: "4.13%" },
    AtlasDrop { entry: 19142, quality: 4, icon: "INV_Misc_Book_09", chance: "3.69%" },
    AtlasDrop { entry: 17066, quality: 4, icon: "INV_Shield_10", chance: "11.85%" },
    AtlasDrop { entry: 17071, quality: 4, icon: "INV_Weapon_ShortBlade_18", chance: "11.21%" },
    AtlasDrop { entry: 17105, quality: 4, icon: "INV_Hammer_05", chance: "12.67%" },
    AtlasDrop { entry: 18832, quality: 4, icon: "INV_Sword_15", chance: "13.27%" },
    AtlasDrop { entry: 18822, quality: 4, icon: "INV_Sword_28", chance: "4.09%" },
];

const DROPS_MCGEDDON: &[AtlasDrop] = &[
    AtlasDrop { entry: 16797, quality: 4, icon: "INV_Shoulder_02", chance: "19.92%" },
    AtlasDrop { entry: 16807, quality: 4, icon: "INV_Shoulder_23", chance: "19.78%" },
    AtlasDrop { entry: 16836, quality: 4, icon: "INV_Shoulder_07", chance: "19.52%" },
    AtlasDrop { entry: 16844, quality: 4, icon: "INV_Shoulder_29", chance: "7.29%" },
    AtlasDrop { entry: 16856, quality: 4, icon: "INV_Shoulder_20", chance: "12.62%" },
    AtlasDrop { entry: 18563, quality: 5, icon: "Spell_Ice_Lament", chance: "3.78%" },
    AtlasDrop { entry: 19019, quality: 5, icon: "INV_Sword_39", chance: "" },
    AtlasDrop { entry: 18829, quality: 4, icon: "INV_Shoulder_04", chance: "1.04%" },
    AtlasDrop { entry: 18823, quality: 4, icon: "INV_Gauntlets_23", chance: "3.04%" },
    AtlasDrop { entry: 19143, quality: 4, icon: "INV_Gauntlets_26", chance: "2.61%" },
    AtlasDrop { entry: 19136, quality: 4, icon: "INV_Belt_11", chance: "2.44%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "1.77%" },
    AtlasDrop { entry: 19144, quality: 4, icon: "INV_Boots_Chain_05", chance: "1.00%" },
    AtlasDrop { entry: 18824, quality: 4, icon: "INV_Boots_Plate_08", chance: "1.48%" },
    AtlasDrop { entry: 18821, quality: 4, icon: "INV_Jewelry_Ring_07", chance: "2.61%" },
    AtlasDrop { entry: 17110, quality: 4, icon: "INV_Jewelry_Ring_21", chance: "21.93%" },
    AtlasDrop { entry: 18820, quality: 4, icon: "INV_Misc_StoneTablet_11", chance: "2.68%" },
    AtlasDrop { entry: 19142, quality: 4, icon: "INV_Misc_Book_09", chance: "2.59%" },
    AtlasDrop { entry: 18822, quality: 4, icon: "INV_Sword_28", chance: "2.70%" },
];

const DROPS_MCGEHENNAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 16812, quality: 4, icon: "INV_Gauntlets_14", chance: "18.65%" },
    AtlasDrop { entry: 16826, quality: 4, icon: "INV_Gauntlets_21", chance: "19.47%" },
    AtlasDrop { entry: 16849, quality: 4, icon: "INV_Boots_Chain_13", chance: "14.54%" },
    AtlasDrop { entry: 16839, quality: 4, icon: "INV_Gauntlets_11", chance: "7.38%" },
    AtlasDrop { entry: 16860, quality: 4, icon: "INV_Gauntlets_29", chance: "11.77%" },
    AtlasDrop { entry: 16862, quality: 4, icon: "INV_Boots_Plate_04", chance: "14.48%" },
    AtlasDrop { entry: 18870, quality: 4, icon: "INV_Helmet_18", chance: "1.77%" },
    AtlasDrop { entry: 19145, quality: 4, icon: "INV_Chest_Cloth_18", chance: "3.83%" },
    AtlasDrop { entry: 19146, quality: 4, icon: "INV_Bracer_04", chance: "3.53%" },
    AtlasDrop { entry: 18872, quality: 4, icon: "INV_Pants_08", chance: "3.37%" },
    AtlasDrop { entry: 18875, quality: 4, icon: "INV_Pants_12", chance: "3.57%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "3.48%" },
    AtlasDrop { entry: 18879, quality: 4, icon: "INV_Jewelry_Ring_14", chance: "3.78%" },
    AtlasDrop { entry: 19147, quality: 4, icon: "INV_Jewelry_Ring_38", chance: "3.78%" },
    AtlasDrop { entry: 17077, quality: 4, icon: "INV_Staff_13", chance: "3.34%" },
    AtlasDrop { entry: 18878, quality: 4, icon: "INV_Weapon_ShortBlade_07", chance: "3.79%" },
];

const DROPS_MCGOLEMAGG: &[AtlasDrop] = &[
    AtlasDrop { entry: 16815, quality: 4, icon: "INV_Chest_Cloth_03", chance: "15.65%" },
    AtlasDrop { entry: 16798, quality: 4, icon: "INV_Chest_Cloth_03", chance: "16.51%" },
    AtlasDrop { entry: 16809, quality: 4, icon: "INV_Chest_Cloth_09", chance: "15.66%" },
    AtlasDrop { entry: 16820, quality: 4, icon: "INV_Chest_Cloth_07", chance: "16.76%" },
    AtlasDrop { entry: 16833, quality: 4, icon: "INV_Chest_Cloth_06", chance: "15.21%" },
    AtlasDrop { entry: 16845, quality: 4, icon: "INV_Chest_Chain_03", chance: "15.83%" },
    AtlasDrop { entry: 16841, quality: 4, icon: "INV_Chest_Chain_11", chance: "6.08%" },
    AtlasDrop { entry: 16853, quality: 4, icon: "INV_Chest_Plate03", chance: "9.53%" },
    AtlasDrop { entry: 16865, quality: 4, icon: "INV_Chest_Plate16", chance: "15.28%" },
    AtlasDrop { entry: 17203, quality: 4, icon: "Spell_Fire_SealOfFire", chance: "11.98%" },
    AtlasDrop { entry: 17182, quality: 5, icon: "INV_Hammer_Unique_Sulfuras", chance: "" },
    AtlasDrop { entry: 18829, quality: 4, icon: "INV_Shoulder_04", chance: "1.20%" },
    AtlasDrop { entry: 18823, quality: 4, icon: "INV_Gauntlets_23", chance: "2.65%" },
    AtlasDrop { entry: 19143, quality: 4, icon: "INV_Gauntlets_26", chance: "2.17%" },
    AtlasDrop { entry: 19136, quality: 4, icon: "INV_Belt_11", chance: "2.18%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "1.44%" },
    AtlasDrop { entry: 19144, quality: 4, icon: "INV_Boots_Chain_05", chance: "1.00%" },
    AtlasDrop { entry: 18824, quality: 4, icon: "INV_Boots_Plate_08", chance: "1.69%" },
    AtlasDrop { entry: 18821, quality: 4, icon: "INV_Jewelry_Ring_07", chance: "2.26%" },
    AtlasDrop { entry: 18820, quality: 4, icon: "INV_Misc_StoneTablet_11", chance: "2.91%" },
    AtlasDrop { entry: 19142, quality: 4, icon: "INV_Misc_Book_09", chance: "2.46%" },
    AtlasDrop { entry: 17072, quality: 4, icon: "INV_Weapon_Rifle_09", chance: "17.83%" },
    AtlasDrop { entry: 17103, quality: 4, icon: "INV_Sword_39", chance: "17.59%" },
    AtlasDrop { entry: 18822, quality: 4, icon: "INV_Sword_28", chance: "2.89%" },
    AtlasDrop { entry: 18842, quality: 4, icon: "INV_Staff_13", chance: "18.95%" },
];

const DROPS_MCLUCIFRON: &[AtlasDrop] = &[
    AtlasDrop { entry: 16800, quality: 4, icon: "INV_Boots_07", chance: "12.06%" },
    AtlasDrop { entry: 16805, quality: 4, icon: "INV_Gauntlets_19", chance: "14.89%" },
    AtlasDrop { entry: 16829, quality: 4, icon: "INV_Boots_08", chance: "10.72%" },
    AtlasDrop { entry: 16837, quality: 4, icon: "INV_Boots_Plate_06", chance: "4.16%" },
    AtlasDrop { entry: 16859, quality: 4, icon: "INV_Boots_Plate_09", chance: "7.20%" },
    AtlasDrop { entry: 16863, quality: 4, icon: "INV_Gauntlets_10", chance: "16.40%" },
    AtlasDrop { entry: 18870, quality: 4, icon: "INV_Helmet_18", chance: "1.09%" },
    AtlasDrop { entry: 17109, quality: 4, icon: "INV_Jewelry_Necklace_10", chance: "12.61%" },
    AtlasDrop { entry: 19145, quality: 4, icon: "INV_Chest_Cloth_18", chance: "1.84%" },
    AtlasDrop { entry: 19146, quality: 4, icon: "INV_Bracer_04", chance: "1.95%" },
    AtlasDrop { entry: 18872, quality: 4, icon: "INV_Pants_08", chance: "1.93%" },
    AtlasDrop { entry: 18875, quality: 4, icon: "INV_Pants_12", chance: "2.00%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "2.15%" },
    AtlasDrop { entry: 18879, quality: 4, icon: "INV_Jewelry_Ring_14", chance: "2.04%" },
    AtlasDrop { entry: 19147, quality: 4, icon: "INV_Jewelry_Ring_38", chance: "2.23%" },
    AtlasDrop { entry: 17077, quality: 4, icon: "INV_Staff_13", chance: "1.60%" },
    AtlasDrop { entry: 18878, quality: 4, icon: "INV_Weapon_ShortBlade_07", chance: "2.23%" },
    AtlasDrop { entry: 16665, quality: 2, icon: "INV_Misc_Book_11", chance: "100%" },
];

const DROPS_MCMAGMADAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 16814, quality: 4, icon: "INV_Pants_08", chance: "14.33%" },
    AtlasDrop { entry: 16796, quality: 4, icon: "INV_Pants_08", chance: "14.57%" },
    AtlasDrop { entry: 16810, quality: 4, icon: "INV_Pants_Cloth_14", chance: "13.75%" },
    AtlasDrop { entry: 16822, quality: 4, icon: "INV_Pants_06", chance: "13.83%" },
    AtlasDrop { entry: 16835, quality: 4, icon: "INV_Pants_06", chance: "12.90%" },
    AtlasDrop { entry: 16847, quality: 4, icon: "INV_Pants_Mail_03", chance: "13.28%" },
    AtlasDrop { entry: 16843, quality: 4, icon: "INV_Pants_03", chance: "4.73%" },
    AtlasDrop { entry: 16855, quality: 4, icon: "INV_Pants_04", chance: "8.54%" },
    AtlasDrop { entry: 16867, quality: 4, icon: "INV_Pants_04", chance: "13.97%" },
    AtlasDrop { entry: 17065, quality: 4, icon: "INV_Jewelry_Amulet_03", chance: "14.05%" },
    AtlasDrop { entry: 18829, quality: 4, icon: "INV_Shoulder_04", chance: "2.10%" },
    AtlasDrop { entry: 18823, quality: 4, icon: "INV_Gauntlets_23", chance: "6.18%" },
    AtlasDrop { entry: 19143, quality: 4, icon: "INV_Gauntlets_26", chance: "5.48%" },
    AtlasDrop { entry: 19136, quality: 4, icon: "INV_Belt_11", chance: "4.79%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "3.98%" },
    AtlasDrop { entry: 19144, quality: 4, icon: "INV_Boots_Chain_05", chance: "1.86%" },
    AtlasDrop { entry: 18824, quality: 4, icon: "INV_Boots_Plate_08", chance: "3.22%" },
    AtlasDrop { entry: 18821, quality: 4, icon: "INV_Jewelry_Ring_07", chance: "5.79%" },
    AtlasDrop { entry: 18820, quality: 4, icon: "INV_Misc_StoneTablet_11", chance: "5.55%" },
    AtlasDrop { entry: 19142, quality: 4, icon: "INV_Misc_Book_09", chance: "5.42%" },
    AtlasDrop { entry: 17069, quality: 4, icon: "INV_Weapon_Bow_08", chance: "16.37%" },
    AtlasDrop { entry: 18203, quality: 4, icon: "INV_Misc_MonsterClaw_04", chance: "17.82%" },
    AtlasDrop { entry: 17073, quality: 4, icon: "INV_Hammer_04", chance: "16.75%" },
    AtlasDrop { entry: 18822, quality: 4, icon: "INV_Sword_28", chance: "5.68%" },
];

const DROPS_MCMAJORDOMO: &[AtlasDrop] = &[
    AtlasDrop { entry: 19139, quality: 4, icon: "INV_Shoulder_23", chance: "15.87%" },
    AtlasDrop { entry: 18810, quality: 4, icon: "INV_Shoulder_18", chance: "16.91%" },
    AtlasDrop { entry: 18811, quality: 4, icon: "INV_Misc_Cape_18", chance: "15.12%" },
    AtlasDrop { entry: 18808, quality: 4, icon: "INV_Gauntlets_03", chance: "15.36%" },
    AtlasDrop { entry: 18809, quality: 4, icon: "INV_Belt_12", chance: "15.93%" },
    AtlasDrop { entry: 18812, quality: 4, icon: "INV_Bracer_02", chance: "18.04%" },
    AtlasDrop { entry: 18806, quality: 4, icon: "INV_Boots_Plate_09", chance: "16.53%" },
    AtlasDrop { entry: 19140, quality: 4, icon: "INV_Jewelry_Ring_39", chance: "15.10%" },
    AtlasDrop { entry: 18805, quality: 4, icon: "INV_Weapon_ShortBlade_11", chance: "16.06%" },
    AtlasDrop { entry: 18803, quality: 4, icon: "INV_Gizmo_02", chance: "12.43%" },
    AtlasDrop { entry: 18703, quality: 4, icon: "Spell_Nature_ResistNature", chance: "35.25%" },
    AtlasDrop { entry: 18714, quality: 4, icon: "INV_Misc_Quiver_03", chance: "" },
    AtlasDrop { entry: 18713, quality: 4, icon: "INV_Weapon_Bow_01", chance: "" },
    AtlasDrop { entry: 18715, quality: 4, icon: "INV_Staff_21", chance: "" },
    AtlasDrop { entry: 18646, quality: 4, icon: "Spell_Holy_MindSooth", chance: "28.30%" },
    AtlasDrop { entry: 18608, quality: 4, icon: "INV_Staff_30", chance: "" },
    AtlasDrop { entry: 18609, quality: 4, icon: "INV_Staff_12", chance: "" },
];

const DROPS_MCRANDOMBOSSDROPS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18264, quality: 3, icon: "INV_Scroll_05", chance: "1.02%" },
    AtlasDrop { entry: 18262, quality: 2, icon: "INV_Stone_02", chance: "" },
    AtlasDrop { entry: 18292, quality: 3, icon: "INV_Scroll_05", chance: "0.96%" },
    AtlasDrop { entry: 18282, quality: 4, icon: "INV_Weapon_Rifle_05", chance: "" },
    AtlasDrop { entry: 18291, quality: 3, icon: "INV_Scroll_05", chance: "0.92%" },
    AtlasDrop { entry: 18168, quality: 4, icon: "Spell_Arcane_PortalDarnassus", chance: "" },
    AtlasDrop { entry: 18290, quality: 3, icon: "INV_Scroll_05", chance: "0.11%" },
    AtlasDrop { entry: 18283, quality: 3, icon: "INV_Misc_Spyglass_02", chance: "" },
    AtlasDrop { entry: 18259, quality: 3, icon: "INV_Misc_Note_01", chance: "0.85%" },
    AtlasDrop { entry: 18252, quality: 3, icon: "INV_Scroll_05", chance: "0.85%" },
    AtlasDrop { entry: 18251, quality: 3, icon: "INV_Misc_ArmorKit_05", chance: "" },
    AtlasDrop { entry: 18265, quality: 3, icon: "INV_Scroll_05", chance: "0.72%" },
    AtlasDrop { entry: 18263, quality: 4, icon: "INV_Bracer_09", chance: "" },
    AtlasDrop { entry: 21371, quality: 3, icon: "INV_Scroll_05", chance: "0.33%" },
    AtlasDrop { entry: 21342, quality: 4, icon: "INV_Misc_Bag_CoreFelclothBag", chance: "" },
    AtlasDrop { entry: 18257, quality: 3, icon: "INV_Scroll_05", chance: "0.76%" },
    AtlasDrop { entry: 18253, quality: 1, icon: "INV_Potion_47", chance: "" },
    AtlasDrop { entry: 18260, quality: 3, icon: "INV_Misc_Note_01", chance: "0.75%" },
];

const DROPS_MCRAGNAROS: &[AtlasDrop] = &[
    AtlasDrop { entry: 16922, quality: 4, icon: "INV_Pants_08", chance: "17.30%" },
    AtlasDrop { entry: 16915, quality: 4, icon: "INV_Pants_08", chance: "17.37%" },
    AtlasDrop { entry: 16930, quality: 4, icon: "INV_Pants_07", chance: "16.87%" },
    AtlasDrop { entry: 16909, quality: 4, icon: "INV_Pants_06", chance: "17.18%" },
    AtlasDrop { entry: 16901, quality: 4, icon: "INV_Pants_06", chance: "15.49%" },
    AtlasDrop { entry: 16938, quality: 4, icon: "INV_Pants_03", chance: "16.02%" },
    AtlasDrop { entry: 16946, quality: 4, icon: "INV_Pants_03", chance: "5.97%	" },
    AtlasDrop { entry: 16954, quality: 4, icon: "INV_Pants_04", chance: "10.81%" },
    AtlasDrop { entry: 16962, quality: 4, icon: "INV_Pants_04", chance: "17.23%" },
    AtlasDrop { entry: 17204, quality: 5, icon: "INV_Misc_Gem_Pearl_05", chance: "3.42%" },
    AtlasDrop { entry: 17182, quality: 5, icon: "INV_Hammer_Unique_Sulfuras", chance: "" },
    AtlasDrop { entry: 19017, quality: 5, icon: "Spell_Fire_SelfDestruct", chance: "100%" },
    AtlasDrop { entry: 19019, quality: 5, icon: "INV_Sword_39", chance: "" },
    AtlasDrop { entry: 18817, quality: 4, icon: "INV_Crown_02", chance: "16.75%" },
    AtlasDrop { entry: 18814, quality: 4, icon: "INV_Jewelry_Amulet_05", chance: "16.08%" },
    AtlasDrop { entry: 17102, quality: 4, icon: "INV_Misc_Cape_17", chance: "14.31%" },
    AtlasDrop { entry: 17107, quality: 4, icon: "INV_Misc_Cape_08", chance: "15.32%" },
    AtlasDrop { entry: 19137, quality: 4, icon: "INV_Belt_29", chance: "13.18%" },
    AtlasDrop { entry: 17063, quality: 4, icon: "INV_Jewelry_Ring_15", chance: "14.81%" },
    AtlasDrop { entry: 19138, quality: 4, icon: "INV_Jewelry_Ring_36", chance: "15.64%" },
    AtlasDrop { entry: 18815, quality: 4, icon: "Spell_Fire_Fire", chance: "17.80%" },
    AtlasDrop { entry: 17082, quality: 4, icon: "INV_Misc_Orb_05", chance: "4.65%" },
    AtlasDrop { entry: 17106, quality: 4, icon: "INV_Shield_08", chance: "13.88%" },
    AtlasDrop { entry: 18816, quality: 4, icon: "INV_Sword_48", chance: "15.90%" },
    AtlasDrop { entry: 17104, quality: 4, icon: "INV_Axe_09", chance: "4.63%" },
    AtlasDrop { entry: 17076, quality: 4, icon: "INV_Sword_12", chance: "5.12%" },
];

const DROPS_MCSHAZZRAH: &[AtlasDrop] = &[
    AtlasDrop { entry: 16811, quality: 4, icon: "INV_Boots_07", chance: "14.90%" },
    AtlasDrop { entry: 16801, quality: 4, icon: "INV_Gauntlets_14", chance: "19.59%" },
    AtlasDrop { entry: 16803, quality: 4, icon: "INV_Boots_Cloth_05", chance: "15.28%" },
    AtlasDrop { entry: 16824, quality: 4, icon: "INV_Boots_08", chance: "15.58%" },
    AtlasDrop { entry: 16831, quality: 4, icon: "INV_Gauntlets_07", chance: "19.53%" },
    AtlasDrop { entry: 16852, quality: 4, icon: "INV_Gauntlets_10", chance: "18.58%" },
    AtlasDrop { entry: 18870, quality: 4, icon: "INV_Helmet_18", chance: "0.78%" },
    AtlasDrop { entry: 19145, quality: 4, icon: "INV_Chest_Cloth_18", chance: "1.97%" },
    AtlasDrop { entry: 19146, quality: 4, icon: "INV_Bracer_04", chance: "1.85%" },
    AtlasDrop { entry: 18872, quality: 4, icon: "INV_Pants_08", chance: "1.84%" },
    AtlasDrop { entry: 18875, quality: 4, icon: "INV_Pants_12", chance: "1.81%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "2.22%" },
    AtlasDrop { entry: 18879, quality: 4, icon: "INV_Jewelry_Ring_14", chance: "1.72%" },
    AtlasDrop { entry: 19147, quality: 4, icon: "INV_Jewelry_Ring_38", chance: "1.99%" },
    AtlasDrop { entry: 17077, quality: 4, icon: "INV_Staff_13", chance: "3.32%" },
    AtlasDrop { entry: 18878, quality: 4, icon: "INV_Weapon_ShortBlade_07", chance: "2.27%" },
];

const DROPS_MCSULFURON: &[AtlasDrop] = &[
    AtlasDrop { entry: 16816, quality: 4, icon: "INV_Shoulder_02", chance: "21.06%" },
    AtlasDrop { entry: 16823, quality: 4, icon: "INV_Shoulder_25", chance: "20.66%" },
    AtlasDrop { entry: 16848, quality: 4, icon: "INV_Shoulder_10", chance: "19.64%" },
    AtlasDrop { entry: 16868, quality: 4, icon: "INV_Shoulder_15", chance: "21.14%" },
    AtlasDrop { entry: 18870, quality: 4, icon: "INV_Helmet_18", chance: "1.26%" },
    AtlasDrop { entry: 19145, quality: 4, icon: "INV_Chest_Cloth_18", chance: "2.80%" },
    AtlasDrop { entry: 19146, quality: 4, icon: "INV_Bracer_04", chance: "2.70%" },
    AtlasDrop { entry: 18872, quality: 4, icon: "INV_Pants_08", chance: "2.54%" },
    AtlasDrop { entry: 18875, quality: 4, icon: "INV_Pants_12", chance: "2.58%" },
    AtlasDrop { entry: 18861, quality: 4, icon: "INV_Pants_04", chance: "2.54%" },
    AtlasDrop { entry: 18879, quality: 4, icon: "INV_Jewelry_Ring_14", chance: "2.32%" },
    AtlasDrop { entry: 19147, quality: 4, icon: "INV_Jewelry_Ring_38", chance: "2.39%" },
    AtlasDrop { entry: 17077, quality: 4, icon: "INV_Staff_13", chance: "2.26%" },
    AtlasDrop { entry: 18878, quality: 4, icon: "INV_Weapon_ShortBlade_07", chance: "2.53%" },
    AtlasDrop { entry: 17074, quality: 4, icon: "INV_Spear_08", chance: "23.50%" },
    AtlasDrop { entry: 17223, quality: 4, icon: "INV_Spear_08", chance: "" },
];

const DROPS_MCTRASHMOBS: &[AtlasDrop] = &[
    AtlasDrop { entry: 16817, quality: 4, icon: "INV_Belt_22", chance: "0.18%" },
    AtlasDrop { entry: 16802, quality: 4, icon: "INV_Belt_30", chance: "0.16%" },
    AtlasDrop { entry: 16806, quality: 4, icon: "INV_Belt_13", chance: "0.19%" },
    AtlasDrop { entry: 16827, quality: 4, icon: "INV_Belt_23", chance: "0.15%" },
    AtlasDrop { entry: 16828, quality: 4, icon: "INV_Belt_06", chance: "0.16%" },
    AtlasDrop { entry: 16851, quality: 4, icon: "INV_Belt_28", chance: "0.17%" },
    AtlasDrop { entry: 16838, quality: 4, icon: "INV_Belt_14", chance: "0.07%" },
    AtlasDrop { entry: 16858, quality: 4, icon: "INV_Belt_27", chance: "0.10%" },
    AtlasDrop { entry: 16864, quality: 4, icon: "INV_Belt_09", chance: "0.16%" },
    AtlasDrop { entry: 17011, quality: 3, icon: "Spell_Nature_Earthquake", chance: "21.29%" },
    AtlasDrop { entry: 17010, quality: 3, icon: "Spell_Fire_FlameBolt", chance: "43.98%" },
    AtlasDrop { entry: 11382, quality: 2, icon: "INV_Misc_Gem_Bloodstone_03", chance: "8.85%" },
    AtlasDrop { entry: 17012, quality: 1, icon: "INV_Ammo_FireTar", chance: "" },
    AtlasDrop { entry: 16819, quality: 4, icon: "INV_Bracer_09", chance: "0.16%" },
    AtlasDrop { entry: 16799, quality: 4, icon: "INV_Belt_29", chance: "0.16%" },
    AtlasDrop { entry: 16804, quality: 4, icon: "INV_Bracer_07", chance: "0.16%" },
    AtlasDrop { entry: 16825, quality: 4, icon: "INV_Bracer_02", chance: "0.17%" },
    AtlasDrop { entry: 16830, quality: 4, icon: "INV_Bracer_03", chance: "0.17%" },
    AtlasDrop { entry: 16850, quality: 4, icon: "INV_Bracer_17", chance: "0.18%" },
    AtlasDrop { entry: 16840, quality: 4, icon: "INV_Bracer_16", chance: "0.06%" },
    AtlasDrop { entry: 16857, quality: 4, icon: "INV_Bracer_18", chance: "0.11%" },
    AtlasDrop { entry: 16861, quality: 4, icon: "INV_Bracer_19", chance: "0.16%" },
];

const DROPS_MARACELEBRAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 17740, quality: 3, icon: "INV_Helmet_12", chance: "28.59%" },
    AtlasDrop { entry: 17739, quality: 3, icon: "INV_Misc_Cape_17", chance: "30.32%" },
    AtlasDrop { entry: 17738, quality: 3, icon: "Ability_Whirlwind", chance: "28.22%" },
];

const DROPS_MARAKHANMARAUDOS: &[AtlasDrop] = &[
    AtlasDrop { entry: 17764, quality: 1, icon: "INV_Misc_Gem_Sapphire_02", chance: "100%" },
];

const DROPS_MARAKHANVENG: &[AtlasDrop] = &[
    AtlasDrop { entry: 17765, quality: 1, icon: "INV_Misc_Gem_Opal_01", chance: "100%" },
];

const DROPS_MARALANDSLIDE: &[AtlasDrop] = &[
    AtlasDrop { entry: 17734, quality: 3, icon: "INV_Helmet_20", chance: "20.87%" },
    AtlasDrop { entry: 17736, quality: 3, icon: "INV_Gauntlets_28", chance: "23.09%" },
    AtlasDrop { entry: 17737, quality: 3, icon: "INV_Misc_Orb_01", chance: "19.99%" },
    AtlasDrop { entry: 17943, quality: 3, icon: "INV_Hammer_17", chance: "16.58%" },
];

const DROPS_MARALORDVYLETONGUE: &[AtlasDrop] = &[
    AtlasDrop { entry: 17755, quality: 3, icon: "INV_Belt_24", chance: "25.71%" },
    AtlasDrop { entry: 17754, quality: 3, icon: "INV_Pants_Wolf", chance: "28.09%" },
    AtlasDrop { entry: 17752, quality: 3, icon: "INV_Weapon_ShortBlade_09", chance: "23.14%" },
];

const DROPS_MARAMESHLOK: &[AtlasDrop] = &[
    AtlasDrop { entry: 17767, quality: 3, icon: "INV_Helmet_17", chance: "28.32%" },
    AtlasDrop { entry: 17741, quality: 3, icon: "INV_Chest_Cloth_15", chance: "30.34%" },
    AtlasDrop { entry: 17742, quality: 3, icon: "INV_Chest_Leather_08", chance: "31.37%" },
];

const DROPS_MARANOXXION: &[AtlasDrop] = &[
    AtlasDrop { entry: 17746, quality: 3, icon: "INV_Bracer_06", chance: "32.50%" },
    AtlasDrop { entry: 17744, quality: 3, icon: "INV_Misc_Gem_Pearl_06", chance: "30.35%" },
    AtlasDrop { entry: 17745, quality: 3, icon: "INV_Wand_04", chance: "17.53%" },
];

const DROPS_MARAPRINCESSTHERADRAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 17780, quality: 4, icon: "INV_Sword_09", chance: "3.94%" },
    AtlasDrop { entry: 17715, quality: 3, icon: "INV_Crown_01", chance: "13.47%" },
    AtlasDrop { entry: 17707, quality: 3, icon: "INV_Stone_01", chance: "15.30%" },
    AtlasDrop { entry: 17714, quality: 3, icon: "INV_Bracer_14", chance: "20.06%" },
    AtlasDrop { entry: 17711, quality: 3, icon: "INV_Pants_04", chance: "14.96%" },
    AtlasDrop { entry: 17713, quality: 3, icon: "INV_Jewelry_Ring_17", chance: "18.92%" },
    AtlasDrop { entry: 17710, quality: 3, icon: "INV_Weapon_ShortBlade_14", chance: "14.24%" },
    AtlasDrop { entry: 17766, quality: 3, icon: "INV_Hammer_10", chance: "16.44%" },
];

const DROPS_MARARAZORLASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 17749, quality: 3, icon: "INV_Shoulder_06", chance: "22.09%" },
    AtlasDrop { entry: 17748, quality: 3, icon: "INV_Boots_05", chance: "20.60%" },
    AtlasDrop { entry: 17750, quality: 2, icon: "INV_Belt_25", chance: "22.93%" },
    AtlasDrop { entry: 17751, quality: 2, icon: "INV_Pants_05", chance: "21.65%" },
];

const DROPS_MARAROTGRIP: &[AtlasDrop] = &[
    AtlasDrop { entry: 17732, quality: 3, icon: "INV_Shoulder_05", chance: "25.73%" },
    AtlasDrop { entry: 17728, quality: 3, icon: "INV_Boots_05", chance: "26.20%" },
    AtlasDrop { entry: 17730, quality: 3, icon: "INV_Axe_04", chance: "19.21%" },
];

const DROPS_MARATINKERERGIZLOCK: &[AtlasDrop] = &[
    AtlasDrop { entry: 17718, quality: 3, icon: "INV_Shield_10", chance: "30.61%" },
    AtlasDrop { entry: 17717, quality: 3, icon: "INV_Weapon_Rifle_05", chance: "27.23%" },
    AtlasDrop { entry: 17719, quality: 3, icon: "INV_Sword_14", chance: "27.44%" },
];

const DROPS_NAXANUBREKHAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22369, quality: 4, icon: "INV_Misc_Desecrated_ClothBracer", chance: "28.57%" },
    AtlasDrop { entry: 22362, quality: 4, icon: "INV_Misc_Desecrated_MailBracer", chance: "31.30%" },
    AtlasDrop { entry: 22355, quality: 4, icon: "INV_Misc_Desecrated_PlateBracer", chance: "29.53%" },
    AtlasDrop { entry: 22935, quality: 4, icon: "INV_Jewelry_Amulet_04", chance: "13.32%" },
    AtlasDrop { entry: 22938, quality: 4, icon: "INV_Misc_Cape_Naxxramas_02", chance: "20.39%" },
    AtlasDrop { entry: 22936, quality: 4, icon: "INV_Bracer_17", chance: "16.85%" },
    AtlasDrop { entry: 22939, quality: 4, icon: "INV_Jewelry_Ring_50Naxxramas", chance: "16.85%" },
    AtlasDrop { entry: 22937, quality: 4, icon: "INV_Offhand_Naxxramas_D_01", chance: "15.09%" },
];

const DROPS_NAXGLUTH: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22983, quality: 4, icon: "INV_Shoulder_05", chance: "" },
    AtlasDrop { entry: 22981, quality: 4, icon: "INV_Jewelry_Necklace_27Naxxramas", chance: "" },
    AtlasDrop { entry: 22994, quality: 4, icon: "INV_Offhand_Stratholme_A_02", chance: "" },
    AtlasDrop { entry: 23075, quality: 4, icon: "INV_Armor_Shield_Naxxramas_D_01", chance: "" },
    AtlasDrop { entry: 22813, quality: 4, icon: "INV_Sword_46", chance: "" },
    AtlasDrop { entry: 22368, quality: 4, icon: "INV_Misc_Desecrated_ClothShoulder", chance: "" },
    AtlasDrop { entry: 22369, quality: 4, icon: "INV_Misc_Desecrated_ClothBracer", chance: "" },
    AtlasDrop { entry: 22370, quality: 4, icon: "INV_Misc_Desecrated_ClothBelt", chance: "" },
    AtlasDrop { entry: 22372, quality: 4, icon: "INV_Misc_Desecrated_ClothBoots", chance: "" },
    AtlasDrop { entry: 22361, quality: 4, icon: "INV_Misc_Desecrated_MailShoulder", chance: "" },
    AtlasDrop { entry: 22362, quality: 4, icon: "INV_Misc_Desecrated_MailBracer", chance: "" },
    AtlasDrop { entry: 22363, quality: 4, icon: "INV_Misc_Desecrated_MailBelt", chance: "" },
    AtlasDrop { entry: 22365, quality: 4, icon: "INV_Misc_Desecrated_MailBoots", chance: "" },
    AtlasDrop { entry: 22354, quality: 4, icon: "INV_Misc_Desecrated_PlateShoulder", chance: "" },
    AtlasDrop { entry: 22355, quality: 4, icon: "INV_Misc_Desecrated_PlateBracer", chance: "" },
    AtlasDrop { entry: 22356, quality: 4, icon: "INV_Misc_Desecrated_PlateBelt", chance: "" },
    AtlasDrop { entry: 22358, quality: 4, icon: "INV_Misc_Desecrated_PlateBoots", chance: "" },
];

const DROPS_NAXGOTHIKTHEHARVESTER: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22372, quality: 4, icon: "INV_Misc_Desecrated_ClothBoots", chance: "" },
    AtlasDrop { entry: 22365, quality: 4, icon: "INV_Misc_Desecrated_MailBoots", chance: "" },
    AtlasDrop { entry: 22358, quality: 4, icon: "INV_Misc_Desecrated_PlateBoots", chance: "" },
    AtlasDrop { entry: 23032, quality: 4, icon: "INV_Helmet_53", chance: "" },
    AtlasDrop { entry: 23020, quality: 4, icon: "INV_Helmet_04", chance: "" },
    AtlasDrop { entry: 23023, quality: 4, icon: "INV_Jewelry_Necklace_29Naxxramas", chance: "" },
    AtlasDrop { entry: 23021, quality: 4, icon: "INV_Bracer_07", chance: "" },
    AtlasDrop { entry: 23073, quality: 4, icon: "INV_Boots_08", chance: "" },
];

const DROPS_NAXGRANDWIDOWFAERLINA: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22369, quality: 4, icon: "INV_Misc_Desecrated_ClothBracer", chance: "25.22%" },
    AtlasDrop { entry: 22362, quality: 4, icon: "INV_Misc_Desecrated_MailBracer", chance: "24.59%" },
    AtlasDrop { entry: 22355, quality: 4, icon: "INV_Misc_Desecrated_PlateBracer", chance: "35.74%" },
    AtlasDrop { entry: 22943, quality: 4, icon: "INV_Jewelry_Necklace_29Naxxramas", chance: "17.49%" },
    AtlasDrop { entry: 22941, quality: 4, icon: "INV_Shoulder_07", chance: "14.96%" },
    AtlasDrop { entry: 22940, quality: 4, icon: "INV_Shoulder_16", chance: "21.55%" },
    AtlasDrop { entry: 22942, quality: 4, icon: "INV_Mace_29", chance: "21.67%" },
    AtlasDrop { entry: 22806, quality: 4, icon: "INV_Sword_60", chance: "14.45%" },
];

const DROPS_NAXGROBBULUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22368, quality: 4, icon: "INV_Misc_Desecrated_ClothShoulder", chance: "" },
    AtlasDrop { entry: 22361, quality: 4, icon: "INV_Misc_Desecrated_MailShoulder", chance: "" },
    AtlasDrop { entry: 22354, quality: 4, icon: "INV_Misc_Desecrated_PlateShoulder", chance: "" },
    AtlasDrop { entry: 22968, quality: 4, icon: "INV_Shoulder_14", chance: "" },
    AtlasDrop { entry: 22967, quality: 4, icon: "INV_Shoulder_14", chance: "" },
    AtlasDrop { entry: 22810, quality: 4, icon: "INV_Weapon_Rifle_11", chance: "" },
    AtlasDrop { entry: 22803, quality: 4, icon: "INV_knife_1h_stratholme_d_02", chance: "" },
    AtlasDrop { entry: 22988, quality: 4, icon: "INV_Mace_1H_Stratholme_D_02", chance: "" },
];

const DROPS_NAXHEIGANTHEUNCLEAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22370, quality: 4, icon: "INV_Misc_Desecrated_ClothBelt", chance: "" },
    AtlasDrop { entry: 22363, quality: 4, icon: "INV_Misc_Desecrated_MailBelt", chance: "" },
    AtlasDrop { entry: 22356, quality: 4, icon: "INV_Misc_Desecrated_PlateBelt", chance: "" },
    AtlasDrop { entry: 23035, quality: 4, icon: "INV_Helmet_50", chance: "" },
    AtlasDrop { entry: 23033, quality: 4, icon: "INV_Helmet_20", chance: "" },
    AtlasDrop { entry: 23019, quality: 4, icon: "INV_Helmet_06", chance: "" },
    AtlasDrop { entry: 23036, quality: 4, icon: "INV_Jewelry_Necklace_30Naxxramas", chance: "" },
    AtlasDrop { entry: 23068, quality: 4, icon: "INV_Pants_Plate_20", chance: "" },
];

const DROPS_NAXINSTRUCTORRAZUVIOUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22372, quality: 4, icon: "INV_Misc_Desecrated_ClothBoots", chance: "27.64%" },
    AtlasDrop { entry: 22365, quality: 4, icon: "INV_Misc_Desecrated_MailBoots", chance: "31.10%" },
    AtlasDrop { entry: 22358, quality: 4, icon: "INV_Misc_Desecrated_PlateBoots", chance: "26.02%" },
    AtlasDrop { entry: 23017, quality: 4, icon: "INV_Misc_Cape_Naxxramas_01", chance: "19.31%" },
    AtlasDrop { entry: 23219, quality: 4, icon: "INV_Belt_13", chance: "8.74%" },
    AtlasDrop { entry: 23018, quality: 4, icon: "INV_Jewelry_Ring_50Naxxramas", chance: "19.31%" },
    AtlasDrop { entry: 23004, quality: 4, icon: "INV_Relics_IdolofHealth", chance: "17.68%" },
    AtlasDrop { entry: 23009, quality: 4, icon: "INV_Wand_1H_Stratholme_D_01", chance: "12.80%" },
    AtlasDrop { entry: 23014, quality: 4, icon: "INV_Sword_07", chance: "9.35%" },
];

const DROPS_NAXKELTHUZARD: &[AtlasDrop] = &[
    AtlasDrop { entry: 23057, quality: 4, icon: "INV_Jewelry_Necklace_29Naxxramas", chance: "" },
    AtlasDrop { entry: 23053, quality: 4, icon: "INV_Jewelry_Necklace_28Naxxramas", chance: "" },
    AtlasDrop { entry: 22812, quality: 4, icon: "INV_Weapon_Crossbow_12", chance: "" },
    AtlasDrop { entry: 22821, quality: 4, icon: "INV_Wand_1H_Stratholme_D_02", chance: "" },
    AtlasDrop { entry: 22819, quality: 4, icon: "INV_Shield_28", chance: "" },
    AtlasDrop { entry: 22802, quality: 4, icon: "INV_Weapon_Shortblade_37", chance: "" },
    AtlasDrop { entry: 23056, quality: 4, icon: "INV_Mace_27", chance: "" },
    AtlasDrop { entry: 23054, quality: 4, icon: "INV_Sword_61", chance: "" },
    AtlasDrop { entry: 23577, quality: 4, icon: "INV_Sword_62", chance: "" },
    AtlasDrop { entry: 22798, quality: 4, icon: "INV_Mace_25", chance: "" },
    AtlasDrop { entry: 22799, quality: 4, icon: "INV_Staff_15", chance: "" },
    AtlasDrop { entry: 22520, quality: 4, icon: "INV_Misc_Urn_01", chance: "100%" },
    AtlasDrop { entry: 23207, quality: 4, icon: "INV_Misc_Token_ArgentDawn3", chance: "" },
    AtlasDrop { entry: 23206, quality: 4, icon: "INV_Misc_Token_ArgentDawn2", chance: "" },
    AtlasDrop { entry: 23061, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23062, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23063, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23060, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23064, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23067, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23065, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23066, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 23059, quality: 4, icon: "INV_Jewelry_Ring_51Naxxramas", chance: "" },
    AtlasDrop { entry: 22733, quality: 5, icon: "INV_Misc_AhnQirajTrinket_04", chance: "100%" },
    AtlasDrop { entry: 22631, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
    AtlasDrop { entry: 22589, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
    AtlasDrop { entry: 22630, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
    AtlasDrop { entry: 22632, quality: 5, icon: "INV_Staff_Medivh", chance: "" },
];

const DROPS_NAXLOATHEB: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22366, quality: 4, icon: "INV_Misc_Desecrated_ClothPants", chance: "" },
    AtlasDrop { entry: 22359, quality: 4, icon: "INV_Misc_Desecrated_MailPants", chance: "" },
    AtlasDrop { entry: 22352, quality: 4, icon: "INV_Misc_Desecrated_PlatePants", chance: "" },
    AtlasDrop { entry: 23038, quality: 4, icon: "INV_Jewelry_Ring_48Naxxramas", chance: "" },
    AtlasDrop { entry: 23037, quality: 4, icon: "INV_Jewelry_Ring_52Naxxramas", chance: "" },
    AtlasDrop { entry: 23042, quality: 4, icon: "INV_Trinket_Naxxramas05", chance: "" },
    AtlasDrop { entry: 23039, quality: 4, icon: "INV_Weapon_Halberd_04", chance: "" },
    AtlasDrop { entry: 22800, quality: 4, icon: "INV_Staff_13", chance: "" },
];

const DROPS_NAXMAEXXNA: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22371, quality: 4, icon: "INV_Misc_Desecrated_ClothGlove", chance: "44.26%" },
    AtlasDrop { entry: 22364, quality: 4, icon: "INV_Misc_Desecrated_MailGlove", chance: "49.03%" },
    AtlasDrop { entry: 22357, quality: 4, icon: "INV_Misc_Desecrated_PlateGloves", chance: "90.80%" },
    AtlasDrop { entry: 22947, quality: 4, icon: "INV_Jewelry_Necklace_28Naxxramas", chance: "31.88%" },
    AtlasDrop { entry: 23220, quality: 4, icon: "INV_Chest_Cloth_46", chance: "11.34%" },
    AtlasDrop { entry: 22954, quality: 4, icon: "INV_Trinket_Naxxramas04", chance: "11.62%" },
    AtlasDrop { entry: 22807, quality: 4, icon: "INV_Sword_11", chance: "14.25%" },
    AtlasDrop { entry: 22804, quality: 4, icon: "INV_knife_1h_stratholme_d_01", chance: "18.05%" },
];

const DROPS_NAXNOTHTHEPLAGUEBRINGER: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22370, quality: 4, icon: "INV_Misc_Desecrated_ClothBelt", chance: "26.23%" },
    AtlasDrop { entry: 22363, quality: 4, icon: "INV_Misc_Desecrated_MailBelt", chance: "32.67%" },
    AtlasDrop { entry: 22356, quality: 4, icon: "INV_Misc_Desecrated_PlateBelt", chance: "29.66%" },
    AtlasDrop { entry: 23030, quality: 4, icon: "INV_Misc_Cape_Naxxramas_01", chance: "13.33%" },
    AtlasDrop { entry: 23031, quality: 4, icon: "INV_Jewelry_Ring_53Naxxramas", chance: "12.90%" },
    AtlasDrop { entry: 23028, quality: 4, icon: "INV_Jewelry_Ring_35", chance: "13.59%" },
    AtlasDrop { entry: 23029, quality: 4, icon: "INV_Offhand_Naxxramas_04", chance: "11.09%" },
    AtlasDrop { entry: 23006, quality: 4, icon: "INV_Relics_LibramofGrace", chance: "14.36%" },
    AtlasDrop { entry: 23005, quality: 4, icon: "INV_Relics_TotemofLife", chance: "3.01%" },
    AtlasDrop { entry: 22816, quality: 4, icon: "INV_Axe_08", chance: "15.99%" },
];

const DROPS_NAXOMARION: &[AtlasDrop] = &[
    AtlasDrop { entry: 22719, quality: 1, icon: "INV_Misc_Book_09", chance: "" },
];

const DROPS_NAXPATCHWERK: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22368, quality: 4, icon: "INV_Misc_Desecrated_ClothShoulder", chance: "21.33%" },
    AtlasDrop { entry: 22361, quality: 4, icon: "INV_Misc_Desecrated_MailShoulder", chance: "36.65%" },
    AtlasDrop { entry: 22354, quality: 4, icon: "INV_Misc_Desecrated_PlateShoulder", chance: "28.78%" },
    AtlasDrop { entry: 22960, quality: 4, icon: "INV_Misc_Cape_Naxxramas_02", chance: "12.84%" },
    AtlasDrop { entry: 22961, quality: 4, icon: "INV_Jewelry_Ring_49Naxxramas", chance: "22.15%" },
    AtlasDrop { entry: 22820, quality: 4, icon: "INV_Wand_1H_Stratholme_D_01", chance: "23.19%" },
    AtlasDrop { entry: 22818, quality: 4, icon: "INV_Shield_27", chance: "15.53%" },
    AtlasDrop { entry: 22815, quality: 4, icon: "INV_Axe_22", chance: "16.15%" },
];

const DROPS_NAXSAPPHIRON: &[AtlasDrop] = &[
    AtlasDrop { entry: 23050, quality: 4, icon: "INV_Misc_Cape_Naxxramas_03", chance: "" },
    AtlasDrop { entry: 23045, quality: 4, icon: "INV_Misc_Cape_Naxxramas_03", chance: "" },
    AtlasDrop { entry: 23040, quality: 4, icon: "INV_Trinket_Naxxramas05", chance: "" },
    AtlasDrop { entry: 23047, quality: 4, icon: "INV_Trinket_Naxxramas01", chance: "" },
    AtlasDrop { entry: 23041, quality: 4, icon: "INV_Trinket_Naxxramas03", chance: "" },
    AtlasDrop { entry: 23046, quality: 4, icon: "INV_Trinket_Naxxramas06", chance: "" },
    AtlasDrop { entry: 23049, quality: 4, icon: "INV_Offhand_Naxxramas_03", chance: "" },
    AtlasDrop { entry: 23048, quality: 4, icon: "INV_Offhand_Naxxramas_02", chance: "" },
    AtlasDrop { entry: 23043, quality: 4, icon: "INV_Shield_26", chance: "" },
    AtlasDrop { entry: 23242, quality: 4, icon: "INV_Weapon_Hand_03", chance: "" },
    AtlasDrop { entry: 23549, quality: 4, icon: "Spell_Shadow_AntiShadow", chance: "" },
    AtlasDrop { entry: 23548, quality: 4, icon: "Spell_Shadow_DeathPact", chance: "" },
    AtlasDrop { entry: 23545, quality: 4, icon: "Spell_Shadow_DarkRitual", chance: "" },
    AtlasDrop { entry: 23547, quality: 4, icon: "Spell_Shadow_DeadofNight", chance: "" },
];

const DROPS_NAXTHADDIUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22367, quality: 4, icon: "INV_Misc_Desecrated_ClothHelm", chance: "" },
    AtlasDrop { entry: 22360, quality: 4, icon: "INV_Misc_Desecrated_MailHelm", chance: "" },
    AtlasDrop { entry: 22353, quality: 4, icon: "INV_Misc_Desecrated_PlateHelm", chance: "" },
    AtlasDrop { entry: 23000, quality: 4, icon: "INV_Chest_Chain_15", chance: "" },
    AtlasDrop { entry: 23070, quality: 4, icon: "INV_Pants_08", chance: "" },
    AtlasDrop { entry: 23001, quality: 4, icon: "INV_Trinket_Naxxramas02", chance: "" },
    AtlasDrop { entry: 22808, quality: 4, icon: "INV_Mace_1H_Stratholme_D_01", chance: "" },
    AtlasDrop { entry: 22801, quality: 4, icon: "INV_Staff_31", chance: "" },
];

const DROPS_NAXTHEFOURHORSEMEN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22726, quality: 5, icon: "INV_Qiraj_JewelBlessed", chance: "11.39%" },
    AtlasDrop { entry: 22727, quality: 5, icon: "INV_Staff_20", chance: "" },
    AtlasDrop { entry: 22351, quality: 4, icon: "INV_Misc_Desecrated_ClothChest", chance: "" },
    AtlasDrop { entry: 22350, quality: 4, icon: "INV_Misc_Desecrated_MailChest", chance: "" },
    AtlasDrop { entry: 22349, quality: 4, icon: "INV_Misc_Desecrated_PlateChest", chance: "" },
    AtlasDrop { entry: 23071, quality: 4, icon: "INV_Pants_Leather_09", chance: "" },
    AtlasDrop { entry: 23025, quality: 4, icon: "INV_Jewelry_Ring_48Naxxramas", chance: "" },
    AtlasDrop { entry: 23027, quality: 4, icon: "INV_Trinket_Naxxramas01", chance: "" },
    AtlasDrop { entry: 22811, quality: 4, icon: "INV_Weapon_Bow_13", chance: "" },
    AtlasDrop { entry: 22809, quality: 4, icon: "INV_Mace_26", chance: "" },
    AtlasDrop { entry: 22691, quality: 4, icon: "INV_Sword_2H_AshbringerCorrupt", chance: "" },
];

const DROPS_NAXTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 23664, quality: 4, icon: "INV_Shoulder_01", chance: "" },
    AtlasDrop { entry: 23667, quality: 4, icon: "INV_Shoulder_22", chance: "" },
    AtlasDrop { entry: 23069, quality: 4, icon: "INV_Chest_Cloth_46", chance: "" },
    AtlasDrop { entry: 23226, quality: 4, icon: "INV_Chest_Leather_02", chance: "" },
    AtlasDrop { entry: 23663, quality: 4, icon: "INV_Belt_32", chance: "" },
    AtlasDrop { entry: 23666, quality: 4, icon: "INV_Belt_27", chance: "" },
    AtlasDrop { entry: 23665, quality: 4, icon: "INV_Pants_Mail_14", chance: "" },
    AtlasDrop { entry: 23668, quality: 4, icon: "INV_Pants_04", chance: "" },
    AtlasDrop { entry: 23237, quality: 4, icon: "INV_Jewelry_Ring_48Naxxramas", chance: "" },
    AtlasDrop { entry: 23238, quality: 4, icon: "INV_Armor_Shield_Naxxramas_D_02", chance: "" },
    AtlasDrop { entry: 23044, quality: 4, icon: "INV_knife_1h_stratholme_d_03", chance: "" },
    AtlasDrop { entry: 23221, quality: 4, icon: "INV_Mace_28", chance: "" },
    AtlasDrop { entry: 22376, quality: 3, icon: "INV_Misc_WartornScrap_Cloth", chance: "" },
    AtlasDrop { entry: 22373, quality: 3, icon: "INV_Misc_WartornScrap_Leather", chance: "" },
    AtlasDrop { entry: 22374, quality: 3, icon: "INV_Misc_WartornScrap_Chain", chance: "" },
    AtlasDrop { entry: 22375, quality: 3, icon: "INV_Misc_WartornScrap_Plate", chance: "" },
    AtlasDrop { entry: 23055, quality: 1, icon: "INV_Scroll_02", chance: "" },
    AtlasDrop { entry: 22682, quality: 3, icon: "INV_Misc_Rune_09", chance: "" },
];

const DROPS_ONYXIA: &[AtlasDrop] = &[
    AtlasDrop { entry: 16921, quality: 4, icon: "INV_Helmet_24", chance: "13.39%" },
    AtlasDrop { entry: 16914, quality: 4, icon: "INV_Helmet_70", chance: "14.09%" },
    AtlasDrop { entry: 16929, quality: 4, icon: "INV_Helmet_08", chance: "13.54%" },
    AtlasDrop { entry: 16908, quality: 4, icon: "INV_Helmet_41", chance: "13.21%" },
    AtlasDrop { entry: 16900, quality: 4, icon: "INV_Helmet_09", chance: "13.08%" },
    AtlasDrop { entry: 16939, quality: 4, icon: "INV_Helmet_05", chance: "13.91%" },
    AtlasDrop { entry: 16947, quality: 4, icon: "INV_Helmet_69", chance: "4.86%" },
    AtlasDrop { entry: 16955, quality: 4, icon: "INV_Helmet_74", chance: "8.64%" },
    AtlasDrop { entry: 16963, quality: 4, icon: "INV_Helmet_71", chance: "13.65%" },
    AtlasDrop { entry: 18423, quality: 4, icon: "INV_Misc_Head_Dragon_01", chance: "100%" },
    AtlasDrop { entry: 18404, quality: 4, icon: "INV_Jewelry_Necklace_09", chance: "" },
    AtlasDrop { entry: 18403, quality: 4, icon: "INV_Jewelry_Ring_27", chance: "" },
    AtlasDrop { entry: 18406, quality: 4, icon: "Spell_Shadow_LifeDrain", chance: "" },
    AtlasDrop { entry: 15138, quality: 3, icon: "INV_Misc_Cape_05", chance: "" },
    AtlasDrop { entry: 18705, quality: 4, icon: "Spell_Holy_DispelMagic", chance: "	24.53%" },
    AtlasDrop { entry: 18713, quality: 4, icon: "INV_Weapon_Bow_01", chance: "" },
    AtlasDrop { entry: 18205, quality: 4, icon: "INV_Belt_12", chance: "14.88%" },
    AtlasDrop { entry: 17078, quality: 4, icon: "INV_Misc_Cape_16", chance: "15.28%" },
    AtlasDrop { entry: 18813, quality: 4, icon: "INV_Jewelry_Ring_13", chance: "16.28%" },
    AtlasDrop { entry: 17064, quality: 4, icon: "INV_Misc_MonsterScales_15", chance: "4.08%" },
    AtlasDrop { entry: 17067, quality: 4, icon: "INV_Misc_Book_07", chance: "16.07%" },
    AtlasDrop { entry: 17068, quality: 4, icon: "INV_Axe_09", chance: "4.31%" },
    AtlasDrop { entry: 17075, quality: 4, icon: "INV_Sword_18", chance: "4.00%" },
    AtlasDrop { entry: 17966, quality: 2, icon: "INV_Misc_Bag_22", chance: "100%" },
    AtlasDrop { entry: 17962, quality: 2, icon: "INV_Misc_Bag_10_Blue", chance: "20.50%" },
    AtlasDrop { entry: 15410, quality: 3, icon: "INV_Misc_MonsterScales_07", chance: "" },
];

const DROPS_RFCJERGOSH: &[AtlasDrop] = &[
    AtlasDrop { entry: 14150, quality: 2, icon: "INV_Chest_Cloth_24", chance: "36.40%" },
    AtlasDrop { entry: 14147, quality: 2, icon: "INV_Bracer_07", chance: "34.35%" },
    AtlasDrop { entry: 14151, quality: 2, icon: "INV_Weapon_ShortBlade_25", chance: "17.10%" },
];

const DROPS_RFCTARAGAMAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 14149, quality: 2, icon: "INV_Misc_Cape_18", chance: "31.59%" },
    AtlasDrop { entry: 14148, quality: 2, icon: "INV_Bracer_13", chance: "33.91%" },
    AtlasDrop { entry: 14145, quality: 2, icon: "INV_Weapon_ShortBlade_12", chance: "15.98%" },
];

const DROPS_RFDAMNENNAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 10763, quality: 3, icon: "INV_Helmet_13", chance: "28.66%" },
    AtlasDrop { entry: 10762, quality: 3, icon: "INV_Chest_Cloth_17", chance: "29.52%" },
    AtlasDrop { entry: 10764, quality: 3, icon: "INV_Chest_Plate12", chance: "24.24%" },
    AtlasDrop { entry: 10761, quality: 3, icon: "INV_Sword_34", chance: "13.89%" },
    AtlasDrop { entry: 10765, quality: 2, icon: "INV_Gauntlets_09", chance: "" },
];

const DROPS_RFDGLUTTON: &[AtlasDrop] = &[
    AtlasDrop { entry: 10774, quality: 3, icon: "INV_Shoulder_28", chance: "42.15%" },
    AtlasDrop { entry: 10772, quality: 2, icon: "INV_Axe_23", chance: "44.22%" },
];

const DROPS_RFDHENRYSTERN: &[AtlasDrop] = &[
    AtlasDrop { entry: 3826, quality: 1, icon: "INV_Potion_79", chance: "" },
    AtlasDrop { entry: 10841, quality: 1, icon: "INV_Drink_15", chance: "" },
];

const DROPS_RFDLADYF: &[AtlasDrop] = &[
    AtlasDrop { entry: 23178, quality: 3, icon: "INV_Misc_Cape_17", chance: "61.24%" },
    AtlasDrop { entry: 23177, quality: 3, icon: "INV_Wand_12", chance: "38.17%" },
];

const DROPS_RFDMORDRESHFIREEYE: &[AtlasDrop] = &[
    AtlasDrop { entry: 10769, quality: 3, icon: "INV_Misc_Orb_03", chance: "29.11%" },
    AtlasDrop { entry: 10771, quality: 3, icon: "INV_Belt_24", chance: "27.92%" },
    AtlasDrop { entry: 10770, quality: 3, icon: "INV_Misc_Bone_ElfSkull_01", chance: "29.59%" },
];

const DROPS_RFDPLAGUEMAW: &[AtlasDrop] = &[
    AtlasDrop { entry: 10766, quality: 3, icon: "INV_Wand_03", chance: "29.98%" },
    AtlasDrop { entry: 10760, quality: 2, icon: "INV_Gauntlets_23", chance: "58.15%" },
];

const DROPS_RFDRAGGLESNOUT: &[AtlasDrop] = &[
    AtlasDrop { entry: 10768, quality: 3, icon: "INV_Belt_11", chance: "31.40%" },
    AtlasDrop { entry: 10767, quality: 3, icon: "INV_Shield_17", chance: "35.14%" },
    AtlasDrop { entry: 10758, quality: 3, icon: "INV_Sword_45", chance: "18.51%" },
];

const DROPS_RFDTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 10574, quality: 3, icon: "INV_Misc_Cape_04", chance: "0.01%" },
    AtlasDrop { entry: 10581, quality: 3, icon: "INV_Chest_Leather_08", chance: "0.02%" },
    AtlasDrop { entry: 10583, quality: 3, icon: "INV_Chest_Leather_08", chance: "0.01%" },
    AtlasDrop { entry: 10584, quality: 3, icon: "INV_Gauntlets_11", chance: "0.02%" },
    AtlasDrop { entry: 10578, quality: 3, icon: "INV_Boots_01", chance: "0.01%" },
    AtlasDrop { entry: 10582, quality: 3, icon: "INV_Boots_08", chance: "0.02%" },
    AtlasDrop { entry: 10572, quality: 3, icon: "INV_Wand_01", chance: "0.01%" },
    AtlasDrop { entry: 10567, quality: 3, icon: "INV_Weapon_Bow_01", chance: "0.02%" },
    AtlasDrop { entry: 10571, quality: 3, icon: "INV_Misc_Bone_10", chance: "0.01%" },
    AtlasDrop { entry: 10570, quality: 3, icon: "INV_Axe_04", chance: "0.01%" },
    AtlasDrop { entry: 10573, quality: 3, icon: "INV_Sword_41", chance: "0.01%" },
];

const DROPS_RFDTUTENKASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 10776, quality: 3, icon: "INV_Misc_Cape_17", chance: "28.64%" },
    AtlasDrop { entry: 10775, quality: 3, icon: "INV_Chest_Plate08", chance: "24.87%" },
    AtlasDrop { entry: 10777, quality: 3, icon: "INV_Gauntlets_32", chance: "28.95%" },
];

const DROPS_RFKAGATHELOS: &[AtlasDrop] = &[
    AtlasDrop { entry: 6691, quality: 3, icon: "INV_Misc_Bone_06", chance: "24.85%" },
    AtlasDrop { entry: 6690, quality: 2, icon: "INV_Pants_14", chance: "49.21%" },
];

const DROPS_RFKAGGEM: &[AtlasDrop] = &[
    AtlasDrop { entry: 6681, quality: 1, icon: "INV_Weapon_ShortBlade_10", chance: "86.19%" },
];

const DROPS_RFKBLINDHUNTER: &[AtlasDrop] = &[
    AtlasDrop { entry: 6695, quality: 3, icon: "INV_Jewelry_Necklace_04", chance: "22.24%" },
    AtlasDrop { entry: 6697, quality: 3, icon: "INV_Shoulder_05", chance: "27.65%" },
    AtlasDrop { entry: 6696, quality: 3, icon: "INV_Weapon_Bow_12", chance: "25.12%" },
];

const DROPS_RFKCHARLGARAZORFLANK: &[AtlasDrop] = &[
    AtlasDrop { entry: 6693, quality: 3, icon: "INV_Misc_Bone_05", chance: "32.15%" },
    AtlasDrop { entry: 6694, quality: 3, icon: "INV_Shield_02", chance: "30.24%" },
    AtlasDrop { entry: 6692, quality: 3, icon: "INV_Axe_18", chance: "15.43%" },
    AtlasDrop { entry: 17008, quality: 1, icon: "INV_Scroll_03", chance: "100%" },
    AtlasDrop { entry: 17043, quality: 2, icon: "INV_Chest_Cloth_06", chance: "" },
    AtlasDrop { entry: 17042, quality: 2, icon: "INV_Weapon_Rifle_01", chance: "" },
    AtlasDrop { entry: 17039, quality: 2, icon: "INV_Misc_Bone_DwarfSkull_01", chance: "" },
];

const DROPS_RFKDEATHSPEAKERJARGBA: &[AtlasDrop] = &[
    AtlasDrop { entry: 2816, quality: 3, icon: "INV_Mace_07", chance: "7.72%" },
    AtlasDrop { entry: 6685, quality: 2, icon: "INV_Shoulder_09", chance: "40.42%" },
    AtlasDrop { entry: 6682, quality: 2, icon: "INV_Chest_Cloth_20", chance: "40.52%" },
];

const DROPS_RFKEARTHCALLERHALMGAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 6689, quality: 3, icon: "INV_Staff_01", chance: "42.66%" },
    AtlasDrop { entry: 6688, quality: 2, icon: "INV_Helmet_17", chance: "43.75%" },
];

const DROPS_RFKOVERLORDRAMTUSK: &[AtlasDrop] = &[
    AtlasDrop { entry: 6687, quality: 3, icon: "INV_Weapon_Halbard_01", chance: "27.79%" },
    AtlasDrop { entry: 6686, quality: 2, icon: "INV_Helmet_09", chance: "57.14%" },
];

const DROPS_RFKRAZORFENSPEARHIDE: &[AtlasDrop] = &[
    AtlasDrop { entry: 6679, quality: 2, icon: "INV_Spear_05", chance: "43%" },
];

const DROPS_RFKTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 2264, quality: 3, icon: "INV_Shoulder_08", chance: "0.02%" },
    AtlasDrop { entry: 1488, quality: 3, icon: "INV_Chest_Chain", chance: "0.01%" },
    AtlasDrop { entry: 4438, quality: 3, icon: "INV_Bracer_03", chance: "0.01%" },
    AtlasDrop { entry: 1978, quality: 3, icon: "INV_Gauntlets_04", chance: "0.02%" },
    AtlasDrop { entry: 2039, quality: 3, icon: "INV_Jewelry_Ring_02", chance: "0.02%" },
    AtlasDrop { entry: 1727, quality: 3, icon: "INV_Sword_26", chance: "0.02%" },
    AtlasDrop { entry: 776, quality: 3, icon: "INV_Weapon_ShortBlade_02", chance: "0.01%" },
    AtlasDrop { entry: 1976, quality: 3, icon: "INV_Hammer_16", chance: "0.02%" },
    AtlasDrop { entry: 1975, quality: 3, icon: "INV_Sword_25", chance: "0.02%" },
    AtlasDrop { entry: 2549, quality: 3, icon: "INV_Staff_25", chance: "0.02%" },
];

const DROPS_SCHOLOBLOOD: &[AtlasDrop] = &[
    AtlasDrop { entry: 13523, quality: 1, icon: "INV_Potion_24", chance: "100%" },
];

const DROPS_SCHOLODARKMASTERGANDLING: &[AtlasDrop] = &[
    AtlasDrop { entry: 13937, quality: 4, icon: "INV_Jewelry_Talisman_12", chance: "1.11%" },
    AtlasDrop { entry: 14514, quality: 4, icon: "INV_Scroll_03", chance: "6.71%" },
    AtlasDrop { entry: 14153, quality: 4, icon: "INV_Chest_Cloth_51", chance: "" },
    AtlasDrop { entry: 16693, quality: 3, icon: "INV_Crown_01", chance: "7.89%" },
    AtlasDrop { entry: 16686, quality: 3, icon: "INV_Crown_02", chance: "8.60%" },
    AtlasDrop { entry: 16698, quality: 3, icon: "INV_Helmet_29", chance: "8.78%" },
    AtlasDrop { entry: 16707, quality: 3, icon: "INV_Helmet_41", chance: "6.65%" },
    AtlasDrop { entry: 16720, quality: 3, icon: "INV_Helmet_27", chance: "7.09%" },
    AtlasDrop { entry: 16677, quality: 3, icon: "INV_Helmet_24", chance: "7.00%" },
    AtlasDrop { entry: 16667, quality: 3, icon: "INV_Helmet_04", chance: "2.86%" },
    AtlasDrop { entry: 16727, quality: 3, icon: "INV_Helmet_08", chance: "5.32%" },
    AtlasDrop { entry: 16731, quality: 3, icon: "INV_Helmet_02", chance: "6.54%" },
    AtlasDrop { entry: 13944, quality: 3, icon: "INV_Chest_Chain_17", chance: "8.96%" },
    AtlasDrop { entry: 13951, quality: 3, icon: "INV_Bracer_18", chance: "10.38%" },
    AtlasDrop { entry: 13950, quality: 3, icon: "INV_Belt_09", chance: "0.24%" },
    AtlasDrop { entry: 13398, quality: 3, icon: "INV_Boots_08", chance: "10.75%" },
    AtlasDrop { entry: 22433, quality: 3, icon: "INV_Jewelry_Ring_16", chance: "7.72%" },
    AtlasDrop { entry: 13938, quality: 3, icon: "INV_Misc_Bone_TaurenSkull_01", chance: "8.80% " },
    AtlasDrop { entry: 13953, quality: 3, icon: "INV_Sword_41", chance: "9.68%" },
    AtlasDrop { entry: 13964, quality: 3, icon: "INV_Weapon_ShortBlade_25", chance: "9.82%" },
    AtlasDrop { entry: 19276, quality: 3, icon: "INV_Misc_Ticket_Tarot_Portal_01", chance: "2.20%" },
    AtlasDrop { entry: 13501, quality: 2, icon: "INV_Scroll_06", chance: "8.64%" },
];

const DROPS_SCHOLODEATHKNIGHT: &[AtlasDrop] = &[
    AtlasDrop { entry: 18760, quality: 3, icon: "INV_Jewelry_Ring_09", chance: "24.75%" },
    AtlasDrop { entry: 18761, quality: 3, icon: "INV_Wand_12", chance: "17.17%" },
    AtlasDrop { entry: 18758, quality: 3, icon: "INV_Weapon_ShortBlade_18", chance: "15.72%" },
    AtlasDrop { entry: 18759, quality: 3, icon: "INV_Axe_18", chance: "24.75%" },
];

const DROPS_SCHOLODOCTORTHEOLENKRASTINOV: &[AtlasDrop] = &[
    AtlasDrop { entry: 16684, quality: 3, icon: "INV_Gauntlets_17", chance: "9.75%" },
    AtlasDrop { entry: 14617, quality: 1, icon: "INV_Shirt_Red_01", chance: "2.07%" },
    AtlasDrop { entry: 18681, quality: 3, icon: "INV_Shoulder_05", chance: "1.81%" },
    AtlasDrop { entry: 14633, quality: 3, icon: "INV_Shoulder_02", chance: "1.12%" },
    AtlasDrop { entry: 14626, quality: 3, icon: "INV_Chest_Cloth_43", chance: "1.27%" },
    AtlasDrop { entry: 14637, quality: 3, icon: "INV_Chest_Leather_03", chance: "1.51%" },
    AtlasDrop { entry: 14611, quality: 3, icon: "INV_Chest_Leather_05", chance: "0.54%" },
    AtlasDrop { entry: 14624, quality: 3, icon: "INV_Chest_Chain_15", chance: "0.45%" },
    AtlasDrop { entry: 14629, quality: 3, icon: "INV_Bracer_07", chance: "1.03%" },
    AtlasDrop { entry: 14640, quality: 3, icon: "INV_Gauntlets_15", chance: "0.82%" },
    AtlasDrop { entry: 14615, quality: 3, icon: "INV_Gauntlets_26", chance: "0.09%" },
    AtlasDrop { entry: 14622, quality: 3, icon: "INV_Gauntlets_28", chance: "0.45%" },
    AtlasDrop { entry: 14636, quality: 3, icon: "INV_Belt_16", chance: "0.60%" },
    AtlasDrop { entry: 14614, quality: 3, icon: "INV_Belt_23", chance: "0.60%" },
    AtlasDrop { entry: 14620, quality: 3, icon: "INV_Belt_12", chance: "0.67%" },
    AtlasDrop { entry: 14632, quality: 3, icon: "INV_Pants_08", chance: "0.85%" },
    AtlasDrop { entry: 14638, quality: 3, icon: "INV_Pants_07", chance: "1.09%" },
    AtlasDrop { entry: 18682, quality: 3, icon: "INV_Pants_02", chance: "1.00%" },
    AtlasDrop { entry: 14612, quality: 3, icon: "INV_Pants_06", chance: "0.42%" },
    AtlasDrop { entry: 14623, quality: 3, icon: "INV_Pants_04", chance: "1.12%" },
    AtlasDrop { entry: 14631, quality: 3, icon: "INV_Boots_05", chance: "0.88%" },
    AtlasDrop { entry: 14641, quality: 3, icon: "INV_Boots_05", chance: "0.67%" },
    AtlasDrop { entry: 14616, quality: 3, icon: "INV_Boots_01", chance: "0.36%" },
    AtlasDrop { entry: 14621, quality: 3, icon: "INV_Boots_01", chance: "0.57%" },
    AtlasDrop { entry: 18684, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.85%" },
    AtlasDrop { entry: 23201, quality: 3, icon: "INV_Relics_LibramofHope", chance: "1.76%" },
    AtlasDrop { entry: 23200, quality: 3, icon: "INV_Relics_TotemofLife", chance: "1.76%" },
    AtlasDrop { entry: 18680, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.91%" },
    AtlasDrop { entry: 18683, quality: 3, icon: "INV_Hammer_13", chance: "1.39%" },
];

const DROPS_SCHOLOINSTRUCTORMALICIA: &[AtlasDrop] = &[
    AtlasDrop { entry: 16710, quality: 3, icon: "INV_Bracer_07", chance: "3.51%" },
    AtlasDrop { entry: 18681, quality: 3, icon: "INV_Shoulder_05", chance: "1.81%" },
    AtlasDrop { entry: 14633, quality: 3, icon: "INV_Shoulder_02", chance: "1.12%" },
    AtlasDrop { entry: 14626, quality: 3, icon: "INV_Chest_Cloth_43", chance: "1.27%" },
    AtlasDrop { entry: 14637, quality: 3, icon: "INV_Chest_Leather_03", chance: "1.51%" },
    AtlasDrop { entry: 14611, quality: 3, icon: "INV_Chest_Leather_05", chance: "0.54%" },
    AtlasDrop { entry: 14624, quality: 3, icon: "INV_Chest_Chain_15", chance: "0.45%" },
    AtlasDrop { entry: 14629, quality: 3, icon: "INV_Bracer_07", chance: "1.03%" },
    AtlasDrop { entry: 14640, quality: 3, icon: "INV_Gauntlets_15", chance: "0.82%" },
    AtlasDrop { entry: 14615, quality: 3, icon: "INV_Gauntlets_26", chance: "0.09%" },
    AtlasDrop { entry: 14622, quality: 3, icon: "INV_Gauntlets_28", chance: "0.45%" },
    AtlasDrop { entry: 14636, quality: 3, icon: "INV_Belt_16", chance: "0.60%" },
    AtlasDrop { entry: 14614, quality: 3, icon: "INV_Belt_23", chance: "0.60%" },
    AtlasDrop { entry: 14620, quality: 3, icon: "INV_Belt_12", chance: "0.67%" },
    AtlasDrop { entry: 14632, quality: 3, icon: "INV_Pants_08", chance: "0.85%" },
    AtlasDrop { entry: 14638, quality: 3, icon: "INV_Pants_07", chance: "1.09%" },
    AtlasDrop { entry: 18682, quality: 3, icon: "INV_Pants_02", chance: "1.00%" },
    AtlasDrop { entry: 14612, quality: 3, icon: "INV_Pants_06", chance: "0.42%" },
    AtlasDrop { entry: 14623, quality: 3, icon: "INV_Pants_04", chance: "1.12%" },
    AtlasDrop { entry: 14631, quality: 3, icon: "INV_Boots_05", chance: "0.88%" },
    AtlasDrop { entry: 14641, quality: 3, icon: "INV_Boots_05", chance: "0.67%" },
    AtlasDrop { entry: 14616, quality: 3, icon: "INV_Boots_01", chance: "0.36%" },
    AtlasDrop { entry: 14621, quality: 3, icon: "INV_Boots_01", chance: "0.57%" },
    AtlasDrop { entry: 18684, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.85%" },
    AtlasDrop { entry: 23201, quality: 3, icon: "INV_Relics_LibramofHope", chance: "1.76%" },
    AtlasDrop { entry: 23200, quality: 3, icon: "INV_Relics_TotemofLife", chance: "1.76%" },
    AtlasDrop { entry: 18680, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.91%" },
    AtlasDrop { entry: 18683, quality: 3, icon: "INV_Hammer_13", chance: "1.39%" },
];

const DROPS_SCHOLOJANDICEBAROV: &[AtlasDrop] = &[
    AtlasDrop { entry: 16701, quality: 3, icon: "INV_Misc_Bone_TaurenSkull_01", chance: "12.20%" },
    AtlasDrop { entry: 14548, quality: 3, icon: "INV_Shoulder_11", chance: "10.06%" },
    AtlasDrop { entry: 18689, quality: 3, icon: "INV_Misc_Cape_20", chance: "7.52%" },
    AtlasDrop { entry: 14543, quality: 3, icon: "INV_Gauntlets_15", chance: "0.26%" },
    AtlasDrop { entry: 14545, quality: 3, icon: "INV_Pants_11", chance: "8.81%" },
    AtlasDrop { entry: 18690, quality: 3, icon: "INV_Pants_04", chance: "8.59%" },
    AtlasDrop { entry: 14541, quality: 3, icon: "INV_Sword_03", chance: "8.27%" },
    AtlasDrop { entry: 22394, quality: 3, icon: "INV_Staff_29", chance: "8.67%" },
    AtlasDrop { entry: 13523, quality: 1, icon: "INV_Potion_24", chance: "100%" },
];

const DROPS_SCHOLOKIRTONOSTHEHERALD: &[AtlasDrop] = &[
    AtlasDrop { entry: 16734, quality: 3, icon: "INV_Boots_Plate_03", chance: "11.12%" },
    AtlasDrop { entry: 13960, quality: 3, icon: "INV_Misc_Orb_03", chance: "16.36%" },
    AtlasDrop { entry: 13955, quality: 3, icon: "INV_Shoulder_25", chance: "14.73%" },
    AtlasDrop { entry: 13969, quality: 3, icon: "INV_Bracer_16", chance: "16.25%" },
    AtlasDrop { entry: 13957, quality: 3, icon: "INV_Gauntlets_09", chance: "14.40%" },
    AtlasDrop { entry: 13956, quality: 3, icon: "INV_Belt_12", chance: "15.31%" },
    AtlasDrop { entry: 13967, quality: 3, icon: "INV_Boots_Plate_04", chance: "14.87%" },
    AtlasDrop { entry: 14024, quality: 3, icon: "INV_Weapon_ShortBlade_16", chance: "15.55%" },
    AtlasDrop { entry: 13983, quality: 3, icon: "INV_Weapon_Halberd_09", chance: "12.78%" },
];

const DROPS_SCHOLOKORMOK: &[AtlasDrop] = &[
    AtlasDrop { entry: 22303, quality: 3, icon: "INV_Pants_08", chance: "23.33%" },
    AtlasDrop { entry: 22326, quality: 3, icon: "INV_Jewelry_Ring_19", chance: "16.67%" },
    AtlasDrop { entry: 22331, quality: 3, icon: "INV_Jewelry_Ring_33", chance: "15.42%" },
    AtlasDrop { entry: 22332, quality: 3, icon: "INV_Sword_25", chance: "25.42%" },
    AtlasDrop { entry: 22333, quality: 3, icon: "INV_Hammer_04", chance: "12.50%" },
];

const DROPS_SCHOLOLADYILLUCIABAROV: &[AtlasDrop] = &[
    AtlasDrop { entry: 18681, quality: 3, icon: "INV_Shoulder_05", chance: "1.81%" },
    AtlasDrop { entry: 14633, quality: 3, icon: "INV_Shoulder_02", chance: "1.12%" },
    AtlasDrop { entry: 14626, quality: 3, icon: "INV_Chest_Cloth_43", chance: "1.27%" },
    AtlasDrop { entry: 14637, quality: 3, icon: "INV_Chest_Leather_03", chance: "1.51%" },
    AtlasDrop { entry: 14611, quality: 3, icon: "INV_Chest_Leather_05", chance: "0.54%" },
    AtlasDrop { entry: 14624, quality: 3, icon: "INV_Chest_Chain_15", chance: "0.45%" },
    AtlasDrop { entry: 14629, quality: 3, icon: "INV_Bracer_07", chance: "1.03%" },
    AtlasDrop { entry: 14640, quality: 3, icon: "INV_Gauntlets_15", chance: "0.82%" },
    AtlasDrop { entry: 14615, quality: 3, icon: "INV_Gauntlets_26", chance: "0.09%" },
    AtlasDrop { entry: 14622, quality: 3, icon: "INV_Gauntlets_28", chance: "0.45%" },
    AtlasDrop { entry: 14636, quality: 3, icon: "INV_Belt_16", chance: "0.60%" },
    AtlasDrop { entry: 14614, quality: 3, icon: "INV_Belt_23", chance: "0.60%" },
    AtlasDrop { entry: 14620, quality: 3, icon: "INV_Belt_12", chance: "0.67%" },
    AtlasDrop { entry: 14632, quality: 3, icon: "INV_Pants_08", chance: "0.85%" },
    AtlasDrop { entry: 14638, quality: 3, icon: "INV_Pants_07", chance: "1.09%" },
    AtlasDrop { entry: 18682, quality: 3, icon: "INV_Pants_02", chance: "1.00%" },
    AtlasDrop { entry: 14612, quality: 3, icon: "INV_Pants_06", chance: "0.42%" },
    AtlasDrop { entry: 14623, quality: 3, icon: "INV_Pants_04", chance: "1.12%" },
    AtlasDrop { entry: 14631, quality: 3, icon: "INV_Boots_05", chance: "0.88%" },
    AtlasDrop { entry: 14641, quality: 3, icon: "INV_Boots_05", chance: "0.67%" },
    AtlasDrop { entry: 14616, quality: 3, icon: "INV_Boots_01", chance: "0.36%" },
    AtlasDrop { entry: 14621, quality: 3, icon: "INV_Boots_01", chance: "0.57%" },
    AtlasDrop { entry: 18684, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.85%" },
    AtlasDrop { entry: 23201, quality: 3, icon: "INV_Relics_LibramofHope", chance: "1.76%" },
    AtlasDrop { entry: 23200, quality: 3, icon: "INV_Relics_TotemofLife", chance: "1.76%" },
    AtlasDrop { entry: 18680, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.91%" },
    AtlasDrop { entry: 18683, quality: 3, icon: "INV_Hammer_13", chance: "1.39%" },
];

const DROPS_SCHOLOLORDALEXEIBAROV: &[AtlasDrop] = &[
    AtlasDrop { entry: 16722, quality: 3, icon: "INV_Bracer_14", chance: "3.37%" },
    AtlasDrop { entry: 18681, quality: 3, icon: "INV_Shoulder_05", chance: "1.81%" },
    AtlasDrop { entry: 14633, quality: 3, icon: "INV_Shoulder_02", chance: "1.12%" },
    AtlasDrop { entry: 14626, quality: 3, icon: "INV_Chest_Cloth_43", chance: "1.27%" },
    AtlasDrop { entry: 14637, quality: 3, icon: "INV_Chest_Leather_03", chance: "1.51%" },
    AtlasDrop { entry: 14611, quality: 3, icon: "INV_Chest_Leather_05", chance: "0.54%" },
    AtlasDrop { entry: 14624, quality: 3, icon: "INV_Chest_Chain_15", chance: "0.45%" },
    AtlasDrop { entry: 14629, quality: 3, icon: "INV_Bracer_07", chance: "1.03%" },
    AtlasDrop { entry: 14640, quality: 3, icon: "INV_Gauntlets_15", chance: "0.82%" },
    AtlasDrop { entry: 14615, quality: 3, icon: "INV_Gauntlets_26", chance: "0.09%" },
    AtlasDrop { entry: 14622, quality: 3, icon: "INV_Gauntlets_28", chance: "0.45%" },
    AtlasDrop { entry: 14636, quality: 3, icon: "INV_Belt_16", chance: "0.60%" },
    AtlasDrop { entry: 14614, quality: 3, icon: "INV_Belt_23", chance: "0.60%" },
    AtlasDrop { entry: 14620, quality: 3, icon: "INV_Belt_12", chance: "0.67%" },
    AtlasDrop { entry: 14632, quality: 3, icon: "INV_Pants_08", chance: "0.85%" },
    AtlasDrop { entry: 14638, quality: 3, icon: "INV_Pants_07", chance: "1.09%" },
    AtlasDrop { entry: 18682, quality: 3, icon: "INV_Pants_02", chance: "1.00%" },
    AtlasDrop { entry: 14612, quality: 3, icon: "INV_Pants_06", chance: "0.42%" },
    AtlasDrop { entry: 14623, quality: 3, icon: "INV_Pants_04", chance: "1.12%" },
    AtlasDrop { entry: 14631, quality: 3, icon: "INV_Boots_05", chance: "0.88%" },
    AtlasDrop { entry: 14641, quality: 3, icon: "INV_Boots_05", chance: "0.67%" },
    AtlasDrop { entry: 14616, quality: 3, icon: "INV_Boots_01", chance: "0.36%" },
    AtlasDrop { entry: 14621, quality: 3, icon: "INV_Boots_01", chance: "0.57%" },
    AtlasDrop { entry: 18684, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.85%" },
    AtlasDrop { entry: 23201, quality: 3, icon: "INV_Relics_LibramofHope", chance: "1.76%" },
    AtlasDrop { entry: 23200, quality: 3, icon: "INV_Relics_TotemofLife", chance: "1.76%" },
    AtlasDrop { entry: 18680, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.91%" },
    AtlasDrop { entry: 18683, quality: 3, icon: "INV_Hammer_13", chance: "1.39%" },
];

const DROPS_SCHOLOLORDBLACKWOOD: &[AtlasDrop] = &[
    AtlasDrop { entry: 23132, quality: 3, icon: "INV_Sword_05", chance: "12.83%" },
    AtlasDrop { entry: 23156, quality: 3, icon: "INV_Misc_Bone_10", chance: "45.21%" },
    AtlasDrop { entry: 23139, quality: 3, icon: "INV_Shield_02", chance: "38.75%" },
];

const DROPS_SCHOLOLOREKEEPERPOLKELT: &[AtlasDrop] = &[
    AtlasDrop { entry: 16705, quality: 3, icon: "INV_Gauntlets_32", chance: "14.54%" },
    AtlasDrop { entry: 18681, quality: 3, icon: "INV_Shoulder_05", chance: "1.81%" },
    AtlasDrop { entry: 14633, quality: 3, icon: "INV_Shoulder_02", chance: "1.12%" },
    AtlasDrop { entry: 14626, quality: 3, icon: "INV_Chest_Cloth_43", chance: "1.27%" },
    AtlasDrop { entry: 14637, quality: 3, icon: "INV_Chest_Leather_03", chance: "1.51%" },
    AtlasDrop { entry: 14611, quality: 3, icon: "INV_Chest_Leather_05", chance: "0.54%" },
    AtlasDrop { entry: 14624, quality: 3, icon: "INV_Chest_Chain_15", chance: "0.45%" },
    AtlasDrop { entry: 14629, quality: 3, icon: "INV_Bracer_07", chance: "1.03%" },
    AtlasDrop { entry: 14640, quality: 3, icon: "INV_Gauntlets_15", chance: "0.82%" },
    AtlasDrop { entry: 14615, quality: 3, icon: "INV_Gauntlets_26", chance: "0.09%" },
    AtlasDrop { entry: 14622, quality: 3, icon: "INV_Gauntlets_28", chance: "0.45%" },
    AtlasDrop { entry: 14636, quality: 3, icon: "INV_Belt_16", chance: "0.60%" },
    AtlasDrop { entry: 14614, quality: 3, icon: "INV_Belt_23", chance: "0.60%" },
    AtlasDrop { entry: 14620, quality: 3, icon: "INV_Belt_12", chance: "0.67%" },
    AtlasDrop { entry: 14632, quality: 3, icon: "INV_Pants_08", chance: "0.85%" },
    AtlasDrop { entry: 14638, quality: 3, icon: "INV_Pants_07", chance: "1.09%" },
    AtlasDrop { entry: 18682, quality: 3, icon: "INV_Pants_02", chance: "1.00%" },
    AtlasDrop { entry: 14612, quality: 3, icon: "INV_Pants_06", chance: "0.42%" },
    AtlasDrop { entry: 14623, quality: 3, icon: "INV_Pants_04", chance: "1.12%" },
    AtlasDrop { entry: 14631, quality: 3, icon: "INV_Boots_05", chance: "0.88%" },
    AtlasDrop { entry: 14641, quality: 3, icon: "INV_Boots_05", chance: "0.67%" },
    AtlasDrop { entry: 14616, quality: 3, icon: "INV_Boots_01", chance: "0.36%" },
    AtlasDrop { entry: 14621, quality: 3, icon: "INV_Boots_01", chance: "0.57%" },
    AtlasDrop { entry: 18684, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.85%" },
    AtlasDrop { entry: 23201, quality: 3, icon: "INV_Relics_LibramofHope", chance: "1.76%" },
    AtlasDrop { entry: 23200, quality: 3, icon: "INV_Relics_TotemofLife", chance: "1.76%" },
    AtlasDrop { entry: 18680, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.91%" },
    AtlasDrop { entry: 18683, quality: 3, icon: "INV_Hammer_13", chance: "1.39%" },
];

const DROPS_SCHOLOMARDUK: &[AtlasDrop] = &[
    AtlasDrop { entry: 18692, quality: 3, icon: "INV_Boots_Plate_08", chance: "6.29%" },
    AtlasDrop { entry: 14576, quality: 3, icon: "INV_Sword_15", chance: "6.55%" },
];

const DROPS_SCHOLORASFROSTWHISPER: &[AtlasDrop] = &[
    AtlasDrop { entry: 13314, quality: 4, icon: "INV_Chest_Cloth_12", chance: "1.07%" },
    AtlasDrop { entry: 16689, quality: 3, icon: "INV_Shoulder_23", chance: "11.93%" },
    AtlasDrop { entry: 14503, quality: 3, icon: "INV_Shoulder_25", chance: "11.73%" },
    AtlasDrop { entry: 14340, quality: 3, icon: "INV_Chest_Cloth_46", chance: "12.55%" },
    AtlasDrop { entry: 18693, quality: 3, icon: "INV_Gauntlets_16", chance: "12.38%" },
    AtlasDrop { entry: 14525, quality: 3, icon: "INV_Gauntlets_29", chance: "11.45%" },
    AtlasDrop { entry: 14502, quality: 3, icon: "INV_Belt_10", chance: "11.20%" },
    AtlasDrop { entry: 14522, quality: 3, icon: "INV_Pants_04", chance: "13.01%" },
    AtlasDrop { entry: 18694, quality: 3, icon: "INV_Boots_01", chance: "14.63%" },
    AtlasDrop { entry: 18695, quality: 3, icon: "INV_Misc_Book_06", chance: "10.86%" },
    AtlasDrop { entry: 18696, quality: 3, icon: "INV_Shield_02", chance: "13.04%" },
    AtlasDrop { entry: 13952, quality: 3, icon: "INV_Axe_03", chance: "9.74%" },
    AtlasDrop { entry: 14487, quality: 3, icon: "INV_Hammer_13", chance: "11.92%" },
    AtlasDrop { entry: 13521, quality: 2, icon: "INV_Scroll_06", chance: "2.92%" },
];

const DROPS_SCHOLORATTLEGORE: &[AtlasDrop] = &[
    AtlasDrop { entry: 16711, quality: 3, icon: "INV_Boots_08", chance: "14.32%" },
    AtlasDrop { entry: 14539, quality: 3, icon: "INV_Helmet_14", chance: "10.89%" },
    AtlasDrop { entry: 14538, quality: 3, icon: "INV_Shoulder_02", chance: "11.32%" },
    AtlasDrop { entry: 18686, quality: 3, icon: "INV_Shoulder_03", chance: "9.04%" },
    AtlasDrop { entry: 14537, quality: 3, icon: "INV_Boots_Plate_09", chance: "10.22%" },
    AtlasDrop { entry: 14528, quality: 3, icon: "INV_Shield_02", chance: "9.16%" },
    AtlasDrop { entry: 14531, quality: 3, icon: "INV_Hammer_13", chance: "9.55%" },
    AtlasDrop { entry: 18782, quality: 3, icon: "INV_Misc_Note_03", chance: "5.71%" },
    AtlasDrop { entry: 12726, quality: 3, icon: "INV_Scroll_05", chance: "" },
    AtlasDrop { entry: 12619, quality: 3, icon: "INV_Pants_04", chance: "" },
    AtlasDrop { entry: 13873, quality: 1, icon: "INV_Misc_Key_14", chance: "100%" },
];

const DROPS_SCHOLOTHERAVENIAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 16716, quality: 3, icon: "INV_Belt_15", chance: "2.60%" },
    AtlasDrop { entry: 18681, quality: 3, icon: "INV_Shoulder_05", chance: "1.81%" },
    AtlasDrop { entry: 14633, quality: 3, icon: "INV_Shoulder_02", chance: "1.12%" },
    AtlasDrop { entry: 14626, quality: 3, icon: "INV_Chest_Cloth_43", chance: "1.27%" },
    AtlasDrop { entry: 14637, quality: 3, icon: "INV_Chest_Leather_03", chance: "1.51%" },
    AtlasDrop { entry: 14611, quality: 3, icon: "INV_Chest_Leather_05", chance: "0.54%" },
    AtlasDrop { entry: 14624, quality: 3, icon: "INV_Chest_Chain_15", chance: "0.45%" },
    AtlasDrop { entry: 14629, quality: 3, icon: "INV_Bracer_07", chance: "1.03%" },
    AtlasDrop { entry: 14640, quality: 3, icon: "INV_Gauntlets_15", chance: "0.82%" },
    AtlasDrop { entry: 14615, quality: 3, icon: "INV_Gauntlets_26", chance: "0.09%" },
    AtlasDrop { entry: 14622, quality: 3, icon: "INV_Gauntlets_28", chance: "0.45%" },
    AtlasDrop { entry: 14636, quality: 3, icon: "INV_Belt_16", chance: "0.60%" },
    AtlasDrop { entry: 14614, quality: 3, icon: "INV_Belt_23", chance: "0.60%" },
    AtlasDrop { entry: 14620, quality: 3, icon: "INV_Belt_12", chance: "0.67%" },
    AtlasDrop { entry: 14632, quality: 3, icon: "INV_Pants_08", chance: "0.85%" },
    AtlasDrop { entry: 14638, quality: 3, icon: "INV_Pants_07", chance: "1.09%" },
    AtlasDrop { entry: 18682, quality: 3, icon: "INV_Pants_02", chance: "1.00%" },
    AtlasDrop { entry: 14612, quality: 3, icon: "INV_Pants_06", chance: "0.42%" },
    AtlasDrop { entry: 14623, quality: 3, icon: "INV_Pants_04", chance: "1.12%" },
    AtlasDrop { entry: 14631, quality: 3, icon: "INV_Boots_05", chance: "0.88%" },
    AtlasDrop { entry: 14641, quality: 3, icon: "INV_Boots_05", chance: "0.67%" },
    AtlasDrop { entry: 14616, quality: 3, icon: "INV_Boots_01", chance: "0.36%" },
    AtlasDrop { entry: 14621, quality: 3, icon: "INV_Boots_01", chance: "0.57%" },
    AtlasDrop { entry: 18684, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.85%" },
    AtlasDrop { entry: 23201, quality: 3, icon: "INV_Relics_LibramofHope", chance: "1.76%" },
    AtlasDrop { entry: 23200, quality: 3, icon: "INV_Relics_TotemofLife", chance: "1.76%" },
    AtlasDrop { entry: 18680, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.91%" },
    AtlasDrop { entry: 18683, quality: 3, icon: "INV_Hammer_13", chance: "1.39%" },
];

const DROPS_SCHOLOTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 16685, quality: 3, icon: "INV_Belt_08", chance: "0.22%" },
    AtlasDrop { entry: 16702, quality: 3, icon: "INV_Belt_12", chance: "0.90%" },
    AtlasDrop { entry: 16710, quality: 3, icon: "INV_Bracer_07", chance: "1.53%" },
    AtlasDrop { entry: 16714, quality: 3, icon: "INV_Bracer_09", chance: "1.36%" },
    AtlasDrop { entry: 16716, quality: 3, icon: "INV_Belt_15", chance: "1.84%" },
    AtlasDrop { entry: 16671, quality: 3, icon: "INV_Bracer_02", chance: "1.90%" },
    AtlasDrop { entry: 16722, quality: 3, icon: "INV_Bracer_14", chance: "2.72%" },
    AtlasDrop { entry: 12843, quality: 2, icon: "INV_Jewelry_Talisman_12", chance: "" },
    AtlasDrop { entry: 12841, quality: 1, icon: "INV_Jewelry_Talisman_13", chance: "" },
    AtlasDrop { entry: 12840, quality: 1, icon: "INV_Jewelry_Talisman_14", chance: "" },
    AtlasDrop { entry: 20520, quality: 2, icon: "Spell_Shadow_SealOfKings", chance: "16.78%" },
    AtlasDrop { entry: 12753, quality: 2, icon: "INV_Misc_ShadowEgg", chance: "17.31%" },
    AtlasDrop { entry: 18698, quality: 3, icon: "INV_Helmet_41", chance: "0.01%" },
    AtlasDrop { entry: 18699, quality: 3, icon: "INV_Shoulder_27", chance: "0.01%" },
    AtlasDrop { entry: 14536, quality: 3, icon: "INV_Chest_Chain_14", chance: "0.01%" },
    AtlasDrop { entry: 18700, quality: 3, icon: "INV_Bracer_07", chance: "0.01%" },
    AtlasDrop { entry: 18702, quality: 3, icon: "INV_Belt_28", chance: "0.01%" },
    AtlasDrop { entry: 18697, quality: 3, icon: "INV_Boots_Fabric_01", chance: "0.01%" },
    AtlasDrop { entry: 18701, quality: 3, icon: "INV_Jewelry_Ring_24", chance: "0.01%" },
    AtlasDrop { entry: 16254, quality: 3, icon: "INV_Misc_Note_01", chance: "0.93%" },
    AtlasDrop { entry: 16255, quality: 2, icon: "INV_Misc_Note_01", chance: "0.88%" },
    AtlasDrop { entry: 15773, quality: 2, icon: "INV_Scroll_06", chance: "3.03%" },
    AtlasDrop { entry: 15776, quality: 2, icon: "INV_Scroll_06", chance: "1.62%" },
    AtlasDrop { entry: 13920, quality: 1, icon: "INV_Misc_MonsterScales_17", chance: "5.72%" },
];

const DROPS_SCHOLOVECTUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18691, quality: 3, icon: "INV_Jewelry_Necklace_06", chance: "6.16%" },
    AtlasDrop { entry: 14577, quality: 3, icon: "INV_Pants_08", chance: "5.24%" },
];

const DROPS_SFKARCHMAGEARUGAL: &[AtlasDrop] = &[
    AtlasDrop { entry: 6324, quality: 3, icon: "INV_Chest_Cloth_31", chance: "30.50%" },
    AtlasDrop { entry: 6392, quality: 3, icon: "INV_Belt_10", chance: "30.51%" },
    AtlasDrop { entry: 6220, quality: 3, icon: "INV_Weapon_ShortBlade_25", chance: "15.78%" },
];

const DROPS_SFKARUGALSVOIDWALKER: &[AtlasDrop] = &[
    AtlasDrop { entry: 5943, quality: 2, icon: "INV_Bracer_03", chance: "3%" },
];

const DROPS_SFKBOOKOFUR: &[AtlasDrop] = &[
    AtlasDrop { entry: 6283, quality: 1, icon: "INV_Misc_Book_08", chance: "" },
];

const DROPS_SFKDEATHSWORNCAPTAIN: &[AtlasDrop] = &[
    AtlasDrop { entry: 6642, quality: 3, icon: "INV_Chest_Chain_05", chance: "30.49%" },
    AtlasDrop { entry: 6641, quality: 2, icon: "INV_Sword_17", chance: "58.60%" },
];

const DROPS_SFKFELSTEED: &[AtlasDrop] = &[
    AtlasDrop { entry: 6341, quality: 2, icon: "INV_Misc_Lantern_01", chance: "5.48%" },
    AtlasDrop { entry: 932, quality: 1, icon: "INV_Misc_Bag_08", chance: "16.46%" },
];

const DROPS_SFKFENRUSTHEDEVOURER: &[AtlasDrop] = &[
    AtlasDrop { entry: 6340, quality: 2, icon: "INV_Misc_Pelt_Wolf_02", chance: "58.02%" },
    AtlasDrop { entry: 3230, quality: 2, icon: "INV_Bracer_07", chance: "14.76%" },
];

const DROPS_SFKJORDANSHAMMER: &[AtlasDrop] = &[
    AtlasDrop { entry: 6895, quality: 1, icon: "INV_Hammer_09", chance: "" },
];

const DROPS_SFKODOTHEBLINDWATCHER: &[AtlasDrop] = &[
    AtlasDrop { entry: 6318, quality: 3, icon: "INV_Staff_27", chance: "29.97%" },
    AtlasDrop { entry: 6319, quality: 2, icon: "INV_Belt_03", chance: "57.15%" },
];

const DROPS_SFKRAZORCLAWTHEBUTCHER: &[AtlasDrop] = &[
    AtlasDrop { entry: 1292, quality: 3, icon: "INV_Axe_23", chance: "8.70%" },
    AtlasDrop { entry: 6226, quality: 2, icon: "INV_Chest_Cloth_24", chance: "39.47%" },
    AtlasDrop { entry: 6633, quality: 2, icon: "INV_Sword_16", chance: "39.53%" },
];

const DROPS_SFKRETHILGORE: &[AtlasDrop] = &[
    AtlasDrop { entry: 5254, quality: 1, icon: "INV_Shoulder_08", chance: "84.73%" },
];

const DROPS_SFKSEVER: &[AtlasDrop] = &[
    AtlasDrop { entry: 23173, quality: 3, icon: "INV_Pants_06", chance: "76.87%" },
    AtlasDrop { entry: 23171, quality: 3, icon: "INV_Axe_03", chance: "22.94%" },
];

const DROPS_SFKSILVERLAINE: &[AtlasDrop] = &[
    AtlasDrop { entry: 6321, quality: 3, icon: "INV_Belt_29", chance: "18.91%" },
    AtlasDrop { entry: 6323, quality: 2, icon: "INV_Mace_02", chance: "37.93%" },
];

const DROPS_SFKSPRINGVALE: &[AtlasDrop] = &[
    AtlasDrop { entry: 6320, quality: 3, icon: "INV_Shield_03", chance: "27.71%" },
    AtlasDrop { entry: 3191, quality: 2, icon: "INV_Axe_06", chance: "31.73%" },
];

const DROPS_SFKTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 2292, quality: 3, icon: "INV_Chest_Cloth_36", chance: "0.01%" },
    AtlasDrop { entry: 1489, quality: 3, icon: "INV_Chest_Leather_08", chance: "0.01%" },
    AtlasDrop { entry: 1974, quality: 3, icon: "INV_Bracer_07", chance: "0.02%" },
    AtlasDrop { entry: 2807, quality: 3, icon: "INV_Axe_24", chance: "0.01%" },
    AtlasDrop { entry: 1482, quality: 3, icon: "INV_Sword_13", chance: "0.01%" },
    AtlasDrop { entry: 1935, quality: 3, icon: "INV_Weapon_ShortBlade_24", chance: "0.01%" },
    AtlasDrop { entry: 1483, quality: 3, icon: "INV_Hammer_08", chance: "0.02%" },
    AtlasDrop { entry: 1318, quality: 3, icon: "INV_ThrowingAxe_06", chance: "0.01%" },
    AtlasDrop { entry: 3194, quality: 3, icon: "INV_Mace_01", chance: "0.02%" },
    AtlasDrop { entry: 2205, quality: 3, icon: "INV_Sword_41", chance: "0.01%" },
    AtlasDrop { entry: 1484, quality: 3, icon: "INV_Wand_04", chance: "0.01%" },
];

const DROPS_SFKWOLFMASTERNANDOS: &[AtlasDrop] = &[
    AtlasDrop { entry: 3748, quality: 3, icon: "INV_Shoulder_05", chance: "48.55%" },
    AtlasDrop { entry: 6314, quality: 2, icon: "INV_Misc_Cape_10", chance: "33.25%" },
];

const DROPS_SMATRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 5819, quality: 3, icon: "INV_Helmet_03", chance: "0.01%" },
    AtlasDrop { entry: 7755, quality: 3, icon: "INV_Shoulder_13", chance: "0.01%" },
    AtlasDrop { entry: 7727, quality: 3, icon: "INV_Shoulder_23", chance: "0.01%" },
    AtlasDrop { entry: 7728, quality: 3, icon: "INV_Chest_Cloth_25", chance: "0.01%" },
    AtlasDrop { entry: 7759, quality: 3, icon: "INV_Chest_Chain_11", chance: "0.01%" },
    AtlasDrop { entry: 7754, quality: 3, icon: "INV_Boots_05", chance: "0.01%" },
    AtlasDrop { entry: 10332, quality: 3, icon: "INV_Boots_02", chance: "0.1%" },
    AtlasDrop { entry: 1992, quality: 3, icon: "INV_Misc_Bone_OrcSkull_01", chance: "0.01%" },
    AtlasDrop { entry: 2262, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.01%" },
    AtlasDrop { entry: 7787, quality: 3, icon: "INV_Shield_02", chance: "0.01%" },
    AtlasDrop { entry: 7729, quality: 3, icon: "INV_Weapon_Rifle_06", chance: "0.01%" },
    AtlasDrop { entry: 7761, quality: 3, icon: "INV_Axe_06", chance: "0.01%" },
    AtlasDrop { entry: 7752, quality: 3, icon: "INV_Hammer_17", chance: "0.01%" },
    AtlasDrop { entry: 8226, quality: 3, icon: "INV_Sword_18", chance: "0.01%" },
    AtlasDrop { entry: 7786, quality: 3, icon: "INV_Axe_14", chance: "0.01%" },
    AtlasDrop { entry: 5756, quality: 3, icon: "INV_Weapon_ShortBlade_24", chance: "0.01%" },
    AtlasDrop { entry: 7736, quality: 3, icon: "INV_Mace_11", chance: "0.01%" },
    AtlasDrop { entry: 8225, quality: 3, icon: "INV_Sword_30", chance: "0.01%" },
    AtlasDrop { entry: 7753, quality: 3, icon: "INV_Axe_10", chance: "0.01%" },
    AtlasDrop { entry: 7730, quality: 3, icon: "INV_Hammer_04", chance: "0.01%" },
    AtlasDrop { entry: 7757, quality: 3, icon: "INV_Wand_07", chance: "0.01%" },
    AtlasDrop { entry: 10333, quality: 2, icon: "INV_Bracer_03", chance: "1.6%" },
    AtlasDrop { entry: 10329, quality: 2, icon: "INV_Belt_06", chance: "1.6%" },
    AtlasDrop { entry: 23192, quality: 1, icon: "INV_Misc_Cape_18", chance: "1.6%" },
];

const DROPS_SMAZSHIR: &[AtlasDrop] = &[
    AtlasDrop { entry: 7709, quality: 3, icon: "INV_Pants_07", chance: "31.19%" },
    AtlasDrop { entry: 7708, quality: 3, icon: "INV_Wand_04", chance: "30.72%" },
    AtlasDrop { entry: 7731, quality: 3, icon: "INV_Jewelry_Necklace_06", chance: "32.71%" },
];

const DROPS_SMBLOODMAGETHALNOS: &[AtlasDrop] = &[
    AtlasDrop { entry: 7685, quality: 3, icon: "INV_Misc_Orb_02", chance: "47.07%" },
    AtlasDrop { entry: 7684, quality: 2, icon: "INV_Shoulder_05", chance: "48.46%" },
];

const DROPS_SMCTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 5819, quality: 3, icon: "INV_Helmet_03", chance: "0.01%" },
    AtlasDrop { entry: 7755, quality: 3, icon: "INV_Shoulder_13", chance: "0.01%" },
    AtlasDrop { entry: 7727, quality: 3, icon: "INV_Shoulder_23", chance: "0.01%" },
    AtlasDrop { entry: 7728, quality: 3, icon: "INV_Chest_Cloth_25", chance: "0.01%" },
    AtlasDrop { entry: 7759, quality: 3, icon: "INV_Chest_Chain_11", chance: "0.01%" },
    AtlasDrop { entry: 7760, quality: 3, icon: "INV_Pants_06", chance: "0.01%" },
    AtlasDrop { entry: 7754, quality: 3, icon: "INV_Boots_05", chance: "0.01%" },
    AtlasDrop { entry: 10332, quality: 3, icon: "INV_Boots_02", chance: "0.1%" },
    AtlasDrop { entry: 1992, quality: 3, icon: "INV_Misc_Bone_OrcSkull_01", chance: "0.01%" },
    AtlasDrop { entry: 2262, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.01%" },
    AtlasDrop { entry: 7787, quality: 3, icon: "INV_Shield_02", chance: "0.01%" },
    AtlasDrop { entry: 7729, quality: 3, icon: "INV_Weapon_Rifle_06", chance: "0.01%" },
    AtlasDrop { entry: 7761, quality: 3, icon: "INV_Axe_06", chance: "0.01%" },
    AtlasDrop { entry: 7752, quality: 3, icon: "INV_Hammer_17", chance: "0.01%" },
    AtlasDrop { entry: 8226, quality: 3, icon: "INV_Sword_18", chance: "0.01%" },
    AtlasDrop { entry: 7786, quality: 3, icon: "INV_Axe_14", chance: "0.01%" },
    AtlasDrop { entry: 5756, quality: 3, icon: "INV_Weapon_ShortBlade_24", chance: "0.01%" },
    AtlasDrop { entry: 7736, quality: 3, icon: "INV_Mace_11", chance: "0.01%" },
    AtlasDrop { entry: 8225, quality: 3, icon: "INV_Sword_30", chance: "0.01%" },
    AtlasDrop { entry: 7753, quality: 3, icon: "INV_Axe_10", chance: "0.01%" },
    AtlasDrop { entry: 7730, quality: 3, icon: "INV_Hammer_04", chance: "0.01%" },
    AtlasDrop { entry: 7758, quality: 3, icon: "INV_Spear_08", chance: "0.01%" },
    AtlasDrop { entry: 7757, quality: 3, icon: "INV_Wand_07", chance: "0.01%" },
    AtlasDrop { entry: 10328, quality: 3, icon: "INV_Chest_Chain_07", chance: "0.3%" },
    AtlasDrop { entry: 10331, quality: 2, icon: "INV_Gauntlets_19", chance: "1.7%" },
    AtlasDrop { entry: 10329, quality: 2, icon: "INV_Belt_06", chance: "1.6%" },
];

const DROPS_SMDOAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 7714, quality: 3, icon: "INV_Weapon_ShortBlade_07", chance: "39.91%" },
    AtlasDrop { entry: 7713, quality: 3, icon: "INV_Wand_04", chance: "38.44%" },
    AtlasDrop { entry: 7712, quality: 2, icon: "INV_Shoulder_05", chance: "41.96%" },
    AtlasDrop { entry: 7711, quality: 2, icon: "INV_Chest_Cloth_25", chance: "42.86%" },
];

const DROPS_SMDOANSBOX: &[AtlasDrop] = &[
    AtlasDrop { entry: 7146, quality: 2, icon: "INV_Misc_Key_01", chance: "" },
];

const DROPS_SMFAIRBANKS: &[AtlasDrop] = &[
    AtlasDrop { entry: 19507, quality: 2, icon: "INV_Shoulder_27", chance: "15.94%" },
    AtlasDrop { entry: 19508, quality: 2, icon: "INV_Bracer_11", chance: "16.17%" },
    AtlasDrop { entry: 19509, quality: 2, icon: "INV_Boots_Chain_02", chance: "17.24%" },
];

const DROPS_SMFALLENCHAMPION: &[AtlasDrop] = &[
    AtlasDrop { entry: 7691, quality: 3, icon: "INV_Helmet_28", chance: "38.58%" },
    AtlasDrop { entry: 7690, quality: 3, icon: "INV_Gauntlets_32", chance: "37.83%" },
    AtlasDrop { entry: 7689, quality: 3, icon: "INV_Sword_12", chance: "19.15%" },
];

const DROPS_SMGTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 5819, quality: 3, icon: "INV_Helmet_03", chance: "0.01%" },
    AtlasDrop { entry: 7727, quality: 3, icon: "INV_Shoulder_23", chance: "0.01%" },
    AtlasDrop { entry: 7728, quality: 3, icon: "INV_Chest_Cloth_25", chance: "0.01%" },
    AtlasDrop { entry: 7754, quality: 3, icon: "INV_Boots_05", chance: "0.01%" },
    AtlasDrop { entry: 10332, quality: 3, icon: "INV_Boots_02", chance: "0.1%" },
    AtlasDrop { entry: 2262, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.01%" },
    AtlasDrop { entry: 7787, quality: 3, icon: "INV_Shield_02", chance: "0.01%" },
    AtlasDrop { entry: 7729, quality: 3, icon: "INV_Weapon_Rifle_06", chance: "0.01%" },
    AtlasDrop { entry: 7761, quality: 3, icon: "INV_Axe_06", chance: "0.01%" },
    AtlasDrop { entry: 7752, quality: 3, icon: "INV_Hammer_17", chance: "0.01%" },
    AtlasDrop { entry: 8226, quality: 3, icon: "INV_Sword_18", chance: "0.01%" },
    AtlasDrop { entry: 7786, quality: 3, icon: "INV_Axe_14", chance: "0.01%" },
    AtlasDrop { entry: 7753, quality: 3, icon: "INV_Axe_10", chance: "0.01%" },
    AtlasDrop { entry: 7730, quality: 3, icon: "INV_Hammer_04", chance: "0.01%" },
];

const DROPS_SMHEROD: &[AtlasDrop] = &[
    AtlasDrop { entry: 7719, quality: 3, icon: "INV_Helmet_25", chance: "30.62%" },
    AtlasDrop { entry: 7718, quality: 3, icon: "INV_Shoulder_01", chance: "30.82%" },
    AtlasDrop { entry: 10330, quality: 3, icon: "INV_Pants_03", chance: "12.75%" },
    AtlasDrop { entry: 7717, quality: 3, icon: "INV_Weapon_Halberd_05", chance: "12.86%" },
];

const DROPS_SMHOUNDMASTERLOKSEY: &[AtlasDrop] = &[
    AtlasDrop { entry: 7710, quality: 3, icon: "INV_Staff_18", chance: "13.96%" },
    AtlasDrop { entry: 7756, quality: 2, icon: "INV_Gauntlets_07", chance: "53.66%" },
    AtlasDrop { entry: 3456, quality: 2, icon: "Ability_Hunter_BeastCall", chance: "21.33%" },
];

const DROPS_SMIRONSPINE: &[AtlasDrop] = &[
    AtlasDrop { entry: 7688, quality: 3, icon: "INV_Chest_Plate15", chance: "32.91%" },
    AtlasDrop { entry: 7687, quality: 3, icon: "INV_Hammer_19", chance: "20.34%" },
    AtlasDrop { entry: 7686, quality: 3, icon: "INV_Jewelry_Ring_04", chance: "40.08%" },
];

const DROPS_SMLTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 5819, quality: 3, icon: "INV_Helmet_03", chance: "0.01%" },
    AtlasDrop { entry: 7755, quality: 3, icon: "INV_Shoulder_13", chance: "0.01%" },
    AtlasDrop { entry: 7727, quality: 3, icon: "INV_Shoulder_23", chance: "0.01%" },
    AtlasDrop { entry: 7728, quality: 3, icon: "INV_Chest_Cloth_25", chance: "0.01%" },
    AtlasDrop { entry: 7759, quality: 3, icon: "INV_Chest_Chain_11", chance: "0.01%" },
    AtlasDrop { entry: 7760, quality: 3, icon: "INV_Pants_06", chance: "0.01%" },
    AtlasDrop { entry: 7754, quality: 3, icon: "INV_Boots_05", chance: "0.01%" },
    AtlasDrop { entry: 10332, quality: 3, icon: "INV_Boots_02", chance: "0.1%" },
    AtlasDrop { entry: 1992, quality: 3, icon: "INV_Misc_Bone_OrcSkull_01", chance: "0.01%" },
    AtlasDrop { entry: 2262, quality: 3, icon: "INV_Jewelry_Ring_15", chance: "0.01%" },
    AtlasDrop { entry: 7787, quality: 3, icon: "INV_Shield_02", chance: "0.01%" },
    AtlasDrop { entry: 7729, quality: 3, icon: "INV_Weapon_Rifle_06", chance: "0.01%" },
    AtlasDrop { entry: 7761, quality: 3, icon: "INV_Axe_06", chance: "0.01%" },
    AtlasDrop { entry: 7752, quality: 3, icon: "INV_Hammer_17", chance: "0.01%" },
    AtlasDrop { entry: 8226, quality: 3, icon: "INV_Sword_18", chance: "0.01%" },
    AtlasDrop { entry: 7786, quality: 3, icon: "INV_Axe_14", chance: "0.01%" },
    AtlasDrop { entry: 5756, quality: 3, icon: "INV_Weapon_ShortBlade_24", chance: "0.01%" },
    AtlasDrop { entry: 7736, quality: 3, icon: "INV_Mace_11", chance: "0.01%" },
    AtlasDrop { entry: 8225, quality: 3, icon: "INV_Sword_30", chance: "0.01%" },
    AtlasDrop { entry: 7753, quality: 3, icon: "INV_Axe_10", chance: "0.01%" },
    AtlasDrop { entry: 7730, quality: 3, icon: "INV_Hammer_04", chance: "0.01%" },
    AtlasDrop { entry: 7758, quality: 3, icon: "INV_Spear_08", chance: "0.01%" },
    AtlasDrop { entry: 7757, quality: 3, icon: "INV_Wand_07", chance: "0.01%" },
];

const DROPS_SMMOGRAINE: &[AtlasDrop] = &[
    AtlasDrop { entry: 7724, quality: 3, icon: "INV_Gauntlets_19", chance: "17.49%" },
    AtlasDrop { entry: 10330, quality: 3, icon: "INV_Pants_03", chance: "12.95%" },
    AtlasDrop { entry: 7726, quality: 3, icon: "INV_Shield_05", chance: "38.37%" },
    AtlasDrop { entry: 7723, quality: 3, icon: "INV_Mace_13", chance: "17.13%" },
];

const DROPS_SMSCORN: &[AtlasDrop] = &[
    AtlasDrop { entry: 23169, quality: 3, icon: "INV_Jewelry_Necklace_03", chance: "27.49%" },
    AtlasDrop { entry: 23170, quality: 3, icon: "INV_Gauntlets_11", chance: "56.15%" },
    AtlasDrop { entry: 23168, quality: 3, icon: "INV_Weapon_ShortBlade_07", chance: "16.36%" },
];

const DROPS_SMVISHAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 7682, quality: 3, icon: "INV_Spear_01", chance: "5.56%" },
    AtlasDrop { entry: 7683, quality: 1, icon: "INV_Gauntlets_11", chance: "66.1%" },
];

const DROPS_SMWHITEMANE: &[AtlasDrop] = &[
    AtlasDrop { entry: 7720, quality: 3, icon: "INV_Helmet_12", chance: "34.01%" },
    AtlasDrop { entry: 7722, quality: 3, icon: "INV_Jewelry_Amulet_01", chance: "33.23%" },
    AtlasDrop { entry: 7721, quality: 3, icon: "INV_Hammer_02", chance: "18.32%" },
];

const DROPS_STATALALARION: &[AtlasDrop] = &[
    AtlasDrop { entry: 10800, quality: 3, icon: "INV_Bracer_08", chance: "31.73%" },
    AtlasDrop { entry: 10798, quality: 3, icon: "INV_Belt_15", chance: "30.53%" },
    AtlasDrop { entry: 10799, quality: 3, icon: "INV_Spear_06", chance: "17.98%" },
];

const DROPS_STAVATAROFHAKKAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 12462, quality: 4, icon: "INV_Chest_Cloth_42", chance: "1.85%" },
    AtlasDrop { entry: 10843, quality: 3, icon: "INV_Misc_Cape_05", chance: "31.12%" },
    AtlasDrop { entry: 10845, quality: 3, icon: "INV_Chest_Plate08", chance: "30.44%" },
    AtlasDrop { entry: 10842, quality: 3, icon: "INV_Pants_14", chance: "33.22%" },
    AtlasDrop { entry: 10846, quality: 3, icon: "INV_Boots_01", chance: "32.44%" },
    AtlasDrop { entry: 10838, quality: 3, icon: "INV_Mace_11", chance: "16.37%" },
    AtlasDrop { entry: 10844, quality: 3, icon: "INV_Staff_32", chance: "16.02%" },
];

const DROPS_STBALCONYMINIBOSSES: &[AtlasDrop] = &[
    AtlasDrop { entry: 10783, quality: 3, icon: "INV_Shoulder_18", chance: "3.12%" },
    AtlasDrop { entry: 10784, quality: 3, icon: "INV_Chest_Chain_05", chance: "2.12%" },
    AtlasDrop { entry: 10787, quality: 3, icon: "INV_Bracer_18", chance: "5.25%" },
    AtlasDrop { entry: 10788, quality: 2, icon: "INV_Belt_15", chance: "7.17%" },
    AtlasDrop { entry: 10785, quality: 2, icon: "INV_Pants_07", chance: "4.42%" },
    AtlasDrop { entry: 10786, quality: 2, icon: "INV_Boots_01", chance: "6.15%" },
    AtlasDrop { entry: 20606, quality: 1, icon: "INV_Feather_14", chance: "" },
    AtlasDrop { entry: 20607, quality: 1, icon: "INV_Feather_13", chance: "" },
    AtlasDrop { entry: 20608, quality: 1, icon: "INV_Feather_12", chance: "" },
];

const DROPS_STDREAMSCYTHE: &[AtlasDrop] = &[
    AtlasDrop { entry: 12465, quality: 3, icon: "INV_Misc_Cape_05", chance: "4.48%" },
    AtlasDrop { entry: 12466, quality: 3, icon: "INV_Belt_11", chance: "4.46%" },
    AtlasDrop { entry: 12464, quality: 3, icon: "INV_Gauntlets_19", chance: "5.00%" },
    AtlasDrop { entry: 10797, quality: 3, icon: "INV_Sword_09", chance: "4.50%" },
    AtlasDrop { entry: 12463, quality: 3, icon: "INV_Sword_19", chance: "4.58%" },
    AtlasDrop { entry: 12243, quality: 3, icon: "INV_Weapon_Halberd_04", chance: "4.56%" },
    AtlasDrop { entry: 10795, quality: 3, icon: "INV_Jewelry_Ring_04", chance: "4.18%" },
    AtlasDrop { entry: 10796, quality: 3, icon: "INV_Misc_Orb_03", chance: "4.92%" },
];

const DROPS_STERANIKUS: &[AtlasDrop] = &[
    AtlasDrop { entry: 10847, quality: 4, icon: "INV_Sword_38", chance: "2.18%" },
    AtlasDrop { entry: 10833, quality: 3, icon: "INV_Helmet_25", chance: "25.66%" },
    AtlasDrop { entry: 10829, quality: 3, icon: "INV_Jewelry_Amulet_04", chance: "27.02%" },
    AtlasDrop { entry: 10836, quality: 3, icon: "INV_Wand_04", chance: "21.54%" },
    AtlasDrop { entry: 10835, quality: 3, icon: "INV_Shield_04", chance: "19.17%" },
    AtlasDrop { entry: 10837, quality: 3, icon: "INV_Axe_07", chance: "10.05%" },
    AtlasDrop { entry: 10828, quality: 3, icon: "INV_Weapon_ShortBlade_16", chance: "10.91%" },
    AtlasDrop { entry: 10454, quality: 2, icon: "INV_Stone_03", chance: "100%" },
    AtlasDrop { entry: 10455, quality: 2, icon: "INV_Stone_03", chance: "" },
];

const DROPS_STHAZZAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 12465, quality: 3, icon: "INV_Misc_Cape_05", chance: "4.48%" },
    AtlasDrop { entry: 12466, quality: 3, icon: "INV_Belt_11", chance: "4.46%" },
    AtlasDrop { entry: 12464, quality: 3, icon: "INV_Gauntlets_19", chance: "5.00%" },
    AtlasDrop { entry: 10797, quality: 3, icon: "INV_Sword_09", chance: "4.50%" },
    AtlasDrop { entry: 12463, quality: 3, icon: "INV_Sword_19", chance: "4.58%" },
    AtlasDrop { entry: 12243, quality: 3, icon: "INV_Weapon_Halberd_04", chance: "4.56%" },
    AtlasDrop { entry: 10795, quality: 3, icon: "INV_Jewelry_Ring_04", chance: "4.18%" },
    AtlasDrop { entry: 10796, quality: 3, icon: "INV_Misc_Orb_03", chance: "4.92%" },
];

const DROPS_STJAMMALAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 10806, quality: 3, icon: "INV_Chest_Cloth_38", chance: "24.13%" },
    AtlasDrop { entry: 10808, quality: 3, icon: "INV_Gauntlets_17", chance: "26.74%" },
    AtlasDrop { entry: 10807, quality: 3, icon: "INV_Pants_11", chance: "23.00%" },
];

const DROPS_STMORPHAZ: &[AtlasDrop] = &[
    AtlasDrop { entry: 12465, quality: 3, icon: "INV_Misc_Cape_05", chance: "4.29%" },
    AtlasDrop { entry: 12466, quality: 3, icon: "INV_Belt_11", chance: "4.12%" },
    AtlasDrop { entry: 12464, quality: 3, icon: "INV_Gauntlets_19", chance: "4.21%" },
    AtlasDrop { entry: 10797, quality: 3, icon: "INV_Sword_09", chance: "4.24%" },
    AtlasDrop { entry: 12463, quality: 3, icon: "INV_Sword_19", chance: "4.35%" },
    AtlasDrop { entry: 12243, quality: 3, icon: "INV_Weapon_Halberd_04", chance: "4.09%" },
    AtlasDrop { entry: 10795, quality: 3, icon: "INV_Jewelry_Ring_04", chance: "4.18%" },
    AtlasDrop { entry: 10796, quality: 3, icon: "INV_Misc_Orb_03", chance: "4.18%" },
];

const DROPS_STOGOM: &[AtlasDrop] = &[
    AtlasDrop { entry: 10805, quality: 2, icon: "INV_Axe_12", chance: "28.27%" },
    AtlasDrop { entry: 10803, quality: 2, icon: "INV_Sword_38", chance: "28.21%" },
    AtlasDrop { entry: 10804, quality: 2, icon: "INV_Hammer_11", chance: "30.03%" },
];

const DROPS_STRATARCHIVISTGALFORD: &[AtlasDrop] = &[
    AtlasDrop { entry: 16692, quality: 3, icon: "INV_Gauntlets_14", chance: "12.46%" },
    AtlasDrop { entry: 13386, quality: 3, icon: "INV_Misc_Cape_19", chance: "18.45%" },
    AtlasDrop { entry: 13387, quality: 3, icon: "INV_Belt_21", chance: "18.24%" },
    AtlasDrop { entry: 18716, quality: 3, icon: "INV_Boots_08", chance: "16.30%" },
    AtlasDrop { entry: 13385, quality: 3, icon: "INV_Misc_Book_05", chance: "9.87%" },
    AtlasDrop { entry: 12811, quality: 2, icon: "INV_Misc_Gem_Pearl_03", chance: "45.41%" },
    AtlasDrop { entry: 22897, quality: 1, icon: "INV_Misc_Book_07", chance: "4.86%" },
];

const DROPS_STRATATIESH: &[AtlasDrop] = &[
    AtlasDrop { entry: 22736, quality: 5, icon: "INV_Sword_61", chance: "100%" },
];

const DROPS_STRATBSPLANSCORRUPTION: &[AtlasDrop] = &[
    AtlasDrop { entry: 12830, quality: 1, icon: "INV_Scroll_03", chance: "11.57%" },
    AtlasDrop { entry: 12782, quality: 3, icon: "INV_Sword_07", chance: "" },
];

const DROPS_STRATBSPLANSSERENITY: &[AtlasDrop] = &[
    AtlasDrop { entry: 12827, quality: 2, icon: "INV_Scroll_06", chance: "34.25%" },
    AtlasDrop { entry: 12781, quality: 3, icon: "INV_Mace_02", chance: "" },
];

const DROPS_STRATBALNAZZAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 13353, quality: 4, icon: "INV_Misc_Book_06", chance: "1.37%" },
    AtlasDrop { entry: 14512, quality: 4, icon: "INV_Scroll_03", chance: "3.02%" },
    AtlasDrop { entry: 14154, quality: 4, icon: "INV_Chest_Cloth_31", chance: "" },
    AtlasDrop { entry: 16725, quality: 3, icon: "INV_Boots_Plate_03", chance: "11.11%" },
    AtlasDrop { entry: 13359, quality: 3, icon: "INV_Helmet_03", chance: "13.94%" },
    AtlasDrop { entry: 18718, quality: 3, icon: "INV_Helmet_10", chance: "10.16%" },
    AtlasDrop { entry: 12103, quality: 3, icon: "INV_Jewelry_Talisman_08", chance: "12.48%" },
    AtlasDrop { entry: 18720, quality: 3, icon: "INV_Shoulder_23", chance: "10.54%" },
    AtlasDrop { entry: 13358, quality: 3, icon: "INV_Shoulder_24", chance: "11.58%" },
    AtlasDrop { entry: 13369, quality: 3, icon: "INV_Boots_05", chance: "14.84%" },
    AtlasDrop { entry: 13360, quality: 3, icon: "INV_Weapon_ShortBlade_15", chance: "13.66%" },
    AtlasDrop { entry: 18717, quality: 3, icon: "INV_Hammer_06", chance: "11.91%" },
    AtlasDrop { entry: 13348, quality: 3, icon: "INV_Sword_14", chance: "13.94%" },
    AtlasDrop { entry: 13520, quality: 2, icon: "INV_Scroll_06", chance: "1.94%" },
    AtlasDrop { entry: 13250, quality: 1, icon: "Spell_Shadow_Possession", chance: "" },
];

const DROPS_STRATBALZAPHON: &[AtlasDrop] = &[
    AtlasDrop { entry: 23125, quality: 3, icon: "INV_Belt_18", chance: "19.89%" },
    AtlasDrop { entry: 23126, quality: 3, icon: "INV_Belt_13", chance: "27.38%" },
    AtlasDrop { entry: 23124, quality: 3, icon: "INV_Staff_07", chance: "24.74%" },
];

const DROPS_STRATBARONRIVENDARE: &[AtlasDrop] = &[
    AtlasDrop { entry: 13335, quality: 4, icon: "Ability_Mount_Undeadhorse", chance: "0.10%" },
    AtlasDrop { entry: 13505, quality: 4, icon: "INV_Sword_17", chance: "0.27%" },
    AtlasDrop { entry: 22411, quality: 3, icon: "INV_Helmet_01", chance: "3.80%" },
    AtlasDrop { entry: 22412, quality: 3, icon: "INV_Shoulder_02", chance: "4.16%" },
    AtlasDrop { entry: 13340, quality: 3, icon: "INV_Misc_Cape_20", chance: "8.75%" },
    AtlasDrop { entry: 13346, quality: 3, icon: "INV_Chest_Cloth_08", chance: "11.51%" },
    AtlasDrop { entry: 22409, quality: 3, icon: "INV_Chest_Leather_08", chance: "4.59%" },
    AtlasDrop { entry: 13344, quality: 3, icon: "INV_Gauntlets_31", chance: "10.85%" },
    AtlasDrop { entry: 22410, quality: 3, icon: "INV_Gauntlets_11", chance: "4.98%" },
    AtlasDrop { entry: 13345, quality: 3, icon: "INV_Jewelry_Ring_16", chance: "9.50%" },
    AtlasDrop { entry: 22408, quality: 3, icon: "INV_Wand_07", chance: "3.39%" },
    AtlasDrop { entry: 13349, quality: 3, icon: "INV_Mace_07", chance: "9.30%" },
    AtlasDrop { entry: 13368, quality: 3, icon: "INV_Weapon_ShortBlade_12", chance: "4.32%" },
    AtlasDrop { entry: 13361, quality: 3, icon: "INV_Sword_12", chance: "4.25%" },
    AtlasDrop { entry: 16694, quality: 3, icon: "INV_Pants_08", chance: "7.42%" },
    AtlasDrop { entry: 16687, quality: 3, icon: "INV_Pants_06", chance: "6.79%" },
    AtlasDrop { entry: 16699, quality: 3, icon: "INV_Pants_08", chance: "7.31%" },
    AtlasDrop { entry: 16709, quality: 3, icon: "INV_Pants_02", chance: "7.76%" },
    AtlasDrop { entry: 16719, quality: 3, icon: "INV_Pants_08", chance: "6.58%" },
    AtlasDrop { entry: 16678, quality: 3, icon: "INV_Pants_03", chance: "6.16%" },
    AtlasDrop { entry: 16668, quality: 3, icon: "INV_Pants_03", chance: "3.02%" },
    AtlasDrop { entry: 16728, quality: 3, icon: "INV_Pants_04", chance: "4.20%" },
    AtlasDrop { entry: 16732, quality: 3, icon: "INV_Pants_04", chance: "5.74%" },
];

const DROPS_STRATBARONESSANASTARI: &[AtlasDrop] = &[
    AtlasDrop { entry: 16704, quality: 3, icon: "INV_Boots_05", chance: "13.16%" },
    AtlasDrop { entry: 18728, quality: 3, icon: "INV_Jewelry_Necklace_11", chance: "11.92%" },
    AtlasDrop { entry: 18730, quality: 3, icon: "INV_Gauntlets_16", chance: "13.54%" },
    AtlasDrop { entry: 18729, quality: 3, icon: "INV_Weapon_Bow_12", chance: "15.59%" },
    AtlasDrop { entry: 13534, quality: 3, icon: "INV_Weapon_ShortBlade_18", chance: "13.42%" },
    AtlasDrop { entry: 13538, quality: 2, icon: "INV_Shoulder_13", chance: "9.75%" },
    AtlasDrop { entry: 13535, quality: 2, icon: "INV_Chest_Cloth_47", chance: "9.84%" },
    AtlasDrop { entry: 13537, quality: 2, icon: "INV_Bracer_07", chance: "9.71%" },
    AtlasDrop { entry: 13539, quality: 2, icon: "INV_Gauntlets_29", chance: "8.27%" },
    AtlasDrop { entry: 13514, quality: 2, icon: "Spell_Shadow_Possession", chance: "7.73%" },
];

const DROPS_STRATBLACKGUARDSWORDSMITH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18783, quality: 3, icon: "INV_Misc_Note_04", chance: "23.5%" },
    AtlasDrop { entry: 12725, quality: 3, icon: "INV_Scroll_05", chance: "" },
    AtlasDrop { entry: 12620, quality: 3, icon: "INV_Helmet_02", chance: "" },
    AtlasDrop { entry: 12825, quality: 2, icon: "INV_Scroll_06", chance: "" },
    AtlasDrop { entry: 12777, quality: 3, icon: "INV_Sword_30", chance: "" },
];

const DROPS_STRATCANNONMASTERWILLEY: &[AtlasDrop] = &[
    AtlasDrop { entry: 16708, quality: 3, icon: "INV_Shoulder_07", chance: "10.68%" },
    AtlasDrop { entry: 22407, quality: 3, icon: "INV_Helmet_41", chance: "13.61%" },
    AtlasDrop { entry: 22403, quality: 3, icon: "INV_Jewelry_Necklace_10", chance: "14.27%" },
    AtlasDrop { entry: 22405, quality: 3, icon: "INV_Shoulder_02", chance: "16.03%" },
    AtlasDrop { entry: 18721, quality: 3, icon: "INV_Belt_18", chance: "12.39%" },
    AtlasDrop { entry: 13381, quality: 3, icon: "INV_Boots_Plate_09", chance: "12.86%" },
    AtlasDrop { entry: 13382, quality: 3, icon: "INV_Misc_Bomb_04", chance: "12.28%" },
    AtlasDrop { entry: 13380, quality: 3, icon: "INV_Weapon_Rifle_07", chance: "10.71%" },
    AtlasDrop { entry: 13377, quality: 3, icon: "INV_Ammo_Bullet_02", chance: "66.61%" },
    AtlasDrop { entry: 22404, quality: 3, icon: "INV_Weapon_ShortBlade_16", chance: "6.26%" },
    AtlasDrop { entry: 22406, quality: 3, icon: "INV_Staff_23", chance: "7.04%" },
    AtlasDrop { entry: 12839, quality: 3, icon: "INV_Scroll_03", chance: "4.98%" },
    AtlasDrop { entry: 12783, quality: 3, icon: "INV_Sword_17", chance: "" },
];

const DROPS_STRATCRIMSONHAMMERSMITH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18781, quality: 3, icon: "INV_Misc_Note_03", chance: "41.6%" },
    AtlasDrop { entry: 12726, quality: 3, icon: "INV_Scroll_05", chance: "" },
    AtlasDrop { entry: 12619, quality: 3, icon: "INV_Pants_04", chance: "" },
    AtlasDrop { entry: 12824, quality: 2, icon: "INV_Scroll_06", chance: "" },
    AtlasDrop { entry: 12776, quality: 3, icon: "INV_Hammer_05", chance: "" },
];

const DROPS_STRATFRASSIABI: &[AtlasDrop] = &[
    AtlasDrop { entry: 13171, quality: 2, icon: "Spell_Fire_SearingTotem", chance: "" },
];

const DROPS_STRATHEARTHSINGERFORRESTEN: &[AtlasDrop] = &[
    AtlasDrop { entry: 16682, quality: 3, icon: "INV_Boots_02", chance: "10.86%" },
    AtlasDrop { entry: 13378, quality: 3, icon: "INV_Chest_Cloth_38", chance: "15.31%" },
    AtlasDrop { entry: 13384, quality: 3, icon: "INV_Belt_30", chance: "19.21%" },
    AtlasDrop { entry: 13383, quality: 3, icon: "INV_Pants_14", chance: "18.42%" },
    AtlasDrop { entry: 13379, quality: 3, icon: "INV_Misc_Flute_01", chance: "15.13%" },
];

const DROPS_STRATMAGISTRATEBARTHILAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 18727, quality: 3, icon: "INV_Helmet_51", chance: "13.82%" },
    AtlasDrop { entry: 13376, quality: 3, icon: "INV_Misc_Cape_14", chance: "12.44%" },
    AtlasDrop { entry: 18726, quality: 3, icon: "INV_Bracer_11", chance: "12.87%" },
    AtlasDrop { entry: 18722, quality: 3, icon: "INV_Gauntlets_13", chance: "15.34%" },
    AtlasDrop { entry: 23198, quality: 3, icon: "INV_Relics_IdolofFerocity", chance: "2.37%" },
    AtlasDrop { entry: 18725, quality: 3, icon: "INV_Spear_07", chance: "14.22%" },
    AtlasDrop { entry: 12382, quality: 2, icon: "INV_Misc_Key_13", chance: "100%" },
];

const DROPS_STRATMALEKITHEPALLID: &[AtlasDrop] = &[
    AtlasDrop { entry: 16691, quality: 3, icon: "INV_Boots_05", chance: "13.64%" },
    AtlasDrop { entry: 18734, quality: 3, icon: "INV_Misc_Cape_11", chance: "13.42%" },
    AtlasDrop { entry: 18735, quality: 3, icon: "INV_Boots_03", chance: "15.03%" },
    AtlasDrop { entry: 13524, quality: 3, icon: "INV_Misc_Bone_HumanSkull_01", chance: "13.42%" },
    AtlasDrop { entry: 18737, quality: 3, icon: "INV_Axe_11", chance: "14.23%" },
    AtlasDrop { entry: 13528, quality: 2, icon: "INV_Bracer_16", chance: "9.49%" },
    AtlasDrop { entry: 13525, quality: 2, icon: "INV_Gauntlets_15", chance: "9.15%" },
    AtlasDrop { entry: 13526, quality: 2, icon: "INV_Belt_09", chance: "9.57%" },
    AtlasDrop { entry: 13527, quality: 2, icon: "INV_Boots_Plate_09", chance: "9.39%" },
    AtlasDrop { entry: 13509, quality: 2, icon: "INV_Misc_Rune_03", chance: "6.95%" },
    AtlasDrop { entry: 12833, quality: 3, icon: "INV_Scroll_03", chance: "5.86%" },
    AtlasDrop { entry: 12796, quality: 3, icon: "INV_Hammer_09", chance: "" },
];

const DROPS_STRATMALORSSTRONGBOX: &[AtlasDrop] = &[
    AtlasDrop { entry: 12845, quality: 1, icon: "INV_Jewelry_Necklace_08", chance: "100%" },
];

const DROPS_STRATNERUBENKAN: &[AtlasDrop] = &[
    AtlasDrop { entry: 16675, quality: 3, icon: "INV_Boots_Plate_07", chance: "13.62%" },
    AtlasDrop { entry: 18740, quality: 3, icon: "INV_Belt_13", chance: "14.72%" },
    AtlasDrop { entry: 18739, quality: 3, icon: "INV_Pants_04", chance: "12.19%" },
    AtlasDrop { entry: 18738, quality: 3, icon: "INV_Weapon_Crossbow_04", chance: "14.17%" },
    AtlasDrop { entry: 13529, quality: 3, icon: "INV_Shield_02", chance: "12.62%" },
    AtlasDrop { entry: 13533, quality: 2, icon: "INV_Shoulder_18", chance: "8.11%" },
    AtlasDrop { entry: 13532, quality: 2, icon: "INV_Gauntlets_31", chance: "9.69%" },
    AtlasDrop { entry: 13531, quality: 2, icon: "INV_Pants_09", chance: "10.17%" },
    AtlasDrop { entry: 13530, quality: 2, icon: "INV_Boots_05", chance: "8.49%" },
    AtlasDrop { entry: 13508, quality: 2, icon: "INV_Misc_Eye_01", chance: "7.39%" },
];

const DROPS_STRATPOSTMASTER: &[AtlasDrop] = &[
    AtlasDrop { entry: 13390, quality: 3, icon: "INV_Misc_Bandage_15", chance: "18.58%" },
    AtlasDrop { entry: 13388, quality: 3, icon: "INV_Chest_Leather_10", chance: "17.24%" },
    AtlasDrop { entry: 13389, quality: 3, icon: "INV_Pants_06", chance: "21.04%" },
    AtlasDrop { entry: 13391, quality: 3, icon: "INV_Boots_02", chance: "20.61%" },
    AtlasDrop { entry: 13392, quality: 3, icon: "INV_Jewelry_Ring_23", chance: "17.29%" },
    AtlasDrop { entry: 13393, quality: 3, icon: "INV_Mace_01", chance: "18.33%" },
];

const DROPS_STRATRAMSTEINTHEGORGER: &[AtlasDrop] = &[
    AtlasDrop { entry: 16737, quality: 3, icon: "INV_Gauntlets_26", chance: "9.58%" },
    AtlasDrop { entry: 18723, quality: 3, icon: "INV_Jewelry_Necklace_01", chance: "7.54%" },
    AtlasDrop { entry: 13374, quality: 3, icon: "INV_Shoulder_02", chance: "9.87%" },
    AtlasDrop { entry: 13373, quality: 3, icon: "INV_Misc_Bone_04", chance: "8.15%" },
    AtlasDrop { entry: 13515, quality: 3, icon: "INV_Misc_Gear_06", chance: "8.09%" },
    AtlasDrop { entry: 13375, quality: 3, icon: "INV_Shield_19", chance: "9.17%" },
    AtlasDrop { entry: 13372, quality: 3, icon: "INV_Staff_08", chance: "8.63%" },
];

const DROPS_STRATSKULL: &[AtlasDrop] = &[
    AtlasDrop { entry: 13395, quality: 3, icon: "INV_Gauntlets_27", chance: "36.52%" },
    AtlasDrop { entry: 13394, quality: 3, icon: "INV_Chest_Chain_15", chance: "24.16%" },
    AtlasDrop { entry: 13396, quality: 3, icon: "INV_Misc_Bone_ElfSkull_01", chance: "16.85%" },
];

const DROPS_STRATSOTHOSJARIEN: &[AtlasDrop] = &[
    AtlasDrop { entry: 22327, quality: 3, icon: "INV_Jewelry_Necklace_08", chance: "14.03%" },
    AtlasDrop { entry: 22301, quality: 3, icon: "INV_Chest_Cloth_48", chance: "19.00%" },
    AtlasDrop { entry: 22328, quality: 3, icon: "INV_Pants_04", chance: "21.27%" },
    AtlasDrop { entry: 22334, quality: 3, icon: "INV_Jewelry_Ring_05", chance: "17.19%" },
    AtlasDrop { entry: 22329, quality: 3, icon: "INV_Wand_07", chance: "28.51%" },
];

const DROPS_STRATSTONESPINE: &[AtlasDrop] = &[
    AtlasDrop { entry: 13397, quality: 3, icon: "INV_Misc_Cape_19", chance: "23.44%" },
    AtlasDrop { entry: 13954, quality: 3, icon: "INV_Boots_08", chance: "25.36%" },
    AtlasDrop { entry: 13399, quality: 3, icon: "INV_Gauntlets_11", chance: "26.16%" },
];

const DROPS_STRATSTRATHOLMECOURIER: &[AtlasDrop] = &[
    AtlasDrop { entry: 13303, quality: 1, icon: "INV_Misc_Key_03", chance: "43.46%" },
    AtlasDrop { entry: 13305, quality: 1, icon: "INV_Misc_Key_03", chance: "36.87%" },
    AtlasDrop { entry: 13304, quality: 1, icon: "INV_Misc_Key_03", chance: "45.19%" },
    AtlasDrop { entry: 13307, quality: 1, icon: "INV_Misc_Key_03", chance: "42.88%" },
    AtlasDrop { entry: 13306, quality: 1, icon: "INV_Misc_Key_03", chance: "37.69%" },
    AtlasDrop { entry: 13302, quality: 1, icon: "INV_Misc_Key_03", chance: "35.58%" },
];

const DROPS_STRATTHEUNFORGIVEN: &[AtlasDrop] = &[
    AtlasDrop { entry: 16717, quality: 3, icon: "INV_Gauntlets_17", chance: "12.61%" },
    AtlasDrop { entry: 13404, quality: 3, icon: "INV_Misc_Bandana_01", chance: "14.96%" },
    AtlasDrop { entry: 13405, quality: 3, icon: "INV_Shoulder_25", chance: "12.10%" },
    AtlasDrop { entry: 13409, quality: 3, icon: "INV_Bracer_13", chance: "14.62%" },
    AtlasDrop { entry: 13408, quality: 3, icon: "INV_Weapon_Halberd_05", chance: "19.33%" },
];

const DROPS_STRATTIMMYTHECRUEL: &[AtlasDrop] = &[
    AtlasDrop { entry: 16724, quality: 3, icon: "INV_Gauntlets_19", chance: "10.42%" },
    AtlasDrop { entry: 13400, quality: 3, icon: "INV_Bracer_17", chance: "14.02%" },
    AtlasDrop { entry: 13403, quality: 3, icon: "INV_Belt_02", chance: "16.48%" },
    AtlasDrop { entry: 13402, quality: 3, icon: "INV_Boots_01", chance: "16.74%" },
    AtlasDrop { entry: 13401, quality: 3, icon: "INV_Misc_Bone_ElfSkull_01", chance: "16.87%" },
];

const DROPS_STRATTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 16697, quality: 3, icon: "INV_Belt_31", chance: "1.15%" },
    AtlasDrop { entry: 16685, quality: 3, icon: "INV_Belt_08", chance: "0.80%" },
    AtlasDrop { entry: 16702, quality: 3, icon: "INV_Belt_12", chance: "0.90%" },
    AtlasDrop { entry: 16710, quality: 3, icon: "INV_Bracer_07", chance: "1.47%" },
    AtlasDrop { entry: 16714, quality: 3, icon: "INV_Bracer_09", chance: "1.49%" },
    AtlasDrop { entry: 16681, quality: 3, icon: "INV_Bracer_17", chance: "1.64%" },
    AtlasDrop { entry: 16671, quality: 3, icon: "INV_Bracer_02", chance: "1.90%" },
    AtlasDrop { entry: 16723, quality: 3, icon: "INV_Belt_11", chance: "1.83%" },
    AtlasDrop { entry: 16736, quality: 3, icon: "INV_Belt_34", chance: "2.02%" },
    AtlasDrop { entry: 12811, quality: 2, icon: "INV_Misc_Gem_Pearl_03", chance: "5.09%" },
    AtlasDrop { entry: 12735, quality: 2, icon: "INV_Misc_Pelt_Boar_Ruin_03", chance: "17.5%" },
    AtlasDrop { entry: 12843, quality: 2, icon: "INV_Jewelry_Talisman_12", chance: "" },
    AtlasDrop { entry: 12841, quality: 1, icon: "INV_Jewelry_Talisman_13", chance: "" },
    AtlasDrop { entry: 12840, quality: 1, icon: "INV_Jewelry_Talisman_14", chance: "" },
    AtlasDrop { entry: 18742, quality: 3, icon: "INV_Shoulder_14", chance: "0.01%" },
    AtlasDrop { entry: 18743, quality: 3, icon: "INV_Misc_Cape_18", chance: "0.01%" },
    AtlasDrop { entry: 17061, quality: 3, icon: "INV_Misc_Cape_20", chance: "0.01%" },
    AtlasDrop { entry: 18741, quality: 3, icon: "INV_Bracer_17", chance: "0.01%" },
    AtlasDrop { entry: 18744, quality: 3, icon: "INV_Gauntlets_18", chance: "0.01%" },
    AtlasDrop { entry: 18745, quality: 3, icon: "INV_Pants_01", chance: "0.01%" },
    AtlasDrop { entry: 18736, quality: 3, icon: "INV_Pants_12", chance: "0.01%" },
    AtlasDrop { entry: 16249, quality: 2, icon: "INV_Misc_Note_01", chance: "1.19%" },
    AtlasDrop { entry: 16248, quality: 2, icon: "INV_Misc_Note_01", chance: "0.36%" },
    AtlasDrop { entry: 14495, quality: 2, icon: "INV_Scroll_06", chance: "2.13%" },
    AtlasDrop { entry: 15777, quality: 2, icon: "INV_Scroll_06", chance: "1.00%" },
    AtlasDrop { entry: 15768, quality: 2, icon: "INV_Scroll_06", chance: "0.85%" },
    AtlasDrop { entry: 18658, quality: 2, icon: "INV_Scroll_06", chance: "1.82%" },
    AtlasDrop { entry: 16052, quality: 2, icon: "INV_Scroll_06", chance: "1.99%" },
];

const DROPS_STSPAWNOFHAKKAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 10801, quality: 3, icon: "INV_Boots_07", chance: "42.33%" },
    AtlasDrop { entry: 10802, quality: 2, icon: "INV_Misc_Cape_02", chance: "25.6%" },
];

const DROPS_STTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 10630, quality: 3, icon: "INV_Crown_01", chance: "0.01%" },
    AtlasDrop { entry: 10632, quality: 3, icon: "INV_Jewelry_Ring_03", chance: "0.01%" },
    AtlasDrop { entry: 10631, quality: 3, icon: "INV_Gauntlets_11", chance: "0.01%" },
    AtlasDrop { entry: 10633, quality: 3, icon: "INV_Pants_04", chance: "0.01%" },
    AtlasDrop { entry: 10629, quality: 3, icon: "INV_Boots_05", chance: "0.01%" },
    AtlasDrop { entry: 10634, quality: 3, icon: "INV_Jewelry_Ring_10", chance: "0.02%" },
    AtlasDrop { entry: 10624, quality: 3, icon: "INV_Weapon_Bow_08", chance: "0.02%" },
    AtlasDrop { entry: 10623, quality: 3, icon: "INV_Axe_07", chance: "0.01%" },
    AtlasDrop { entry: 10625, quality: 3, icon: "INV_Sword_41", chance: "0.01%" },
    AtlasDrop { entry: 10626, quality: 3, icon: "INV_Hammer_06", chance: "0.01%" },
    AtlasDrop { entry: 10628, quality: 3, icon: "INV_Sword_31", chance: "0.01%" },
    AtlasDrop { entry: 10627, quality: 3, icon: "INV_Staff_28", chance: "0.02%" },
    AtlasDrop { entry: 10782, quality: 2, icon: "INV_Helmet_38", chance: "0.15%" },
    AtlasDrop { entry: 10781, quality: 2, icon: "INV_Chest_Leather_02", chance: "0.14%" },
    AtlasDrop { entry: 10780, quality: 2, icon: "INV_Jewelry_Ring_05", chance: "0.16%" },
    AtlasDrop { entry: 16216, quality: 2, icon: "INV_Misc_Note_01", chance: "1.45%" },
    AtlasDrop { entry: 15733, quality: 3, icon: "INV_Scroll_03", chance: "3.80%" },
    AtlasDrop { entry: 15046, quality: 3, icon: "INV_Pants_05", chance: "" },
];

const DROPS_STWEAVER: &[AtlasDrop] = &[
    AtlasDrop { entry: 12465, quality: 3, icon: "INV_Misc_Cape_05", chance: "4.48%" },
    AtlasDrop { entry: 12466, quality: 3, icon: "INV_Belt_11", chance: "4.46%" },
    AtlasDrop { entry: 12464, quality: 3, icon: "INV_Gauntlets_19", chance: "5.00%" },
    AtlasDrop { entry: 10797, quality: 3, icon: "INV_Sword_09", chance: "4.50%" },
    AtlasDrop { entry: 12463, quality: 3, icon: "INV_Sword_19", chance: "4.58%" },
    AtlasDrop { entry: 12243, quality: 3, icon: "INV_Weapon_Halberd_04", chance: "4.56%" },
    AtlasDrop { entry: 10795, quality: 3, icon: "INV_Jewelry_Ring_04", chance: "4.18%" },
    AtlasDrop { entry: 10796, quality: 3, icon: "INV_Misc_Orb_03", chance: "4.92%" },
];

const DROPS_SWSTBRUEGALIRONKNUCKLE: &[AtlasDrop] = &[
    AtlasDrop { entry: 3228, quality: 3, icon: "INV_Bracer_02", chance: "54.73%" },
    AtlasDrop { entry: 2941, quality: 3, icon: "INV_Weapon_ShortBlade_18", chance: "16.05%" },
    AtlasDrop { entry: 2942, quality: 3, icon: "INV_Gauntlets_04", chance: "18.18%" },
];

const DROPS_SWSTKAMDEEPFURY: &[AtlasDrop] = &[
    AtlasDrop { entry: 2280, quality: 2, icon: "INV_Staff_06", chance: "0.62%" },
];

const DROPS_SWSTTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 1076, quality: 2, icon: "INV_Jewelry_Ring_02", chance: "1.1%" },
];

const DROPS_UBRSANVILCRACK: &[AtlasDrop] = &[
    AtlasDrop { entry: 13502, quality: 3, icon: "INV_Belt_23", chance: "15.78%" },
    AtlasDrop { entry: 13498, quality: 3, icon: "INV_Pants_04", chance: "20.63%" },
    AtlasDrop { entry: 18047, quality: 3, icon: "INV_Boots_02", chance: "18.05%" },
    AtlasDrop { entry: 18048, quality: 3, icon: "INV_Hammer_06", chance: "17.26%" },
    AtlasDrop { entry: 12834, quality: 3, icon: "INV_Scroll_03", chance: "4.75%" },
    AtlasDrop { entry: 12790, quality: 3, icon: "INV_Sword_39", chance: "" },
    AtlasDrop { entry: 12837, quality: 3, icon: "INV_Scroll_03", chance: "4.80%" },
    AtlasDrop { entry: 12794, quality: 3, icon: "INV_Hammer_04", chance: "" },
    AtlasDrop { entry: 18779, quality: 3, icon: "INV_Misc_Note_06", chance: "17.08%" },
    AtlasDrop { entry: 12727, quality: 3, icon: "INV_Scroll_05", chance: "" },
    AtlasDrop { entry: 12618, quality: 3, icon: "INV_Chest_Plate10", chance: "" },
    AtlasDrop { entry: 12806, quality: 3, icon: "INV_Chest_Plate04", chance: "" },
    AtlasDrop { entry: 12696, quality: 3, icon: "INV_Scroll_03", chance: "" },
    AtlasDrop { entry: 12628, quality: 3, icon: "INV_Chest_Plate06", chance: "" },
];

const DROPS_UBRSBEAST: &[AtlasDrop] = &[
    AtlasDrop { entry: 12731, quality: 4, icon: "INV_Misc_MonsterScales_15", chance: "0.77%" },
    AtlasDrop { entry: 16729, quality: 3, icon: "INV_Shoulder_10", chance: "13.62%" },
    AtlasDrop { entry: 12967, quality: 3, icon: "INV_Misc_Cape_05", chance: "18.30%" },
    AtlasDrop { entry: 12968, quality: 3, icon: "INV_Misc_Cape_18", chance: "14.47%" },
    AtlasDrop { entry: 12966, quality: 3, icon: "INV_Bracer_07", chance: "16.06%" },
    AtlasDrop { entry: 12965, quality: 3, icon: "INV_Pants_06", chance: "13.16%" },
    AtlasDrop { entry: 12963, quality: 3, icon: "INV_Pants_06", chance: "12.74%" },
    AtlasDrop { entry: 12964, quality: 3, icon: "INV_Pants_04", chance: "18.16%" },
    AtlasDrop { entry: 22311, quality: 3, icon: "INV_Boots_Cloth_05", chance: "12.31%" },
    AtlasDrop { entry: 12709, quality: 3, icon: "INV_Sword_33", chance: "6.95%" },
    AtlasDrop { entry: 12969, quality: 3, icon: "INV_Hammer_17", chance: "11.49%" },
    AtlasDrop { entry: 24101, quality: 3, icon: "INV_Misc_Book_02", chance: "1.44%" },
    AtlasDrop { entry: 19227, quality: 3, icon: "INV_Misc_Ticket_Tarot_Beasts_01", chance: "4.53%" },
];

const DROPS_UBRSDRAKKISATH: &[AtlasDrop] = &[
    AtlasDrop { entry: 12592, quality: 4, icon: "INV_Sword_29", chance: "1.08%" },
    AtlasDrop { entry: 22267, quality: 3, icon: "INV_Helmet_62", chance: "15.50%" },
    AtlasDrop { entry: 13141, quality: 3, icon: "INV_Jewelry_Necklace_09", chance: "16.83%" },
    AtlasDrop { entry: 22269, quality: 3, icon: "INV_Misc_Cape_20", chance: "10.61%" },
    AtlasDrop { entry: 13142, quality: 3, icon: "INV_Belt_33", chance: "16.40%" },
    AtlasDrop { entry: 13098, quality: 3, icon: "INV_Jewelry_Ring_18", chance: "13.51%" },
    AtlasDrop { entry: 22268, quality: 3, icon: "INV_Jewelry_Talisman_09", chance: "4.13%" },
    AtlasDrop { entry: 22253, quality: 3, icon: "INV_Misc_Book_06", chance: "16.05%" },
    AtlasDrop { entry: 12602, quality: 3, icon: "INV_Shield_20", chance: "14.52%" },
    AtlasDrop { entry: 15730, quality: 3, icon: "INV_Scroll_03", chance: "3.58%" },
    AtlasDrop { entry: 15047, quality: 3, icon: "INV_Chest_Chain_06", chance: "" },
    AtlasDrop { entry: 13519, quality: 2, icon: "INV_Scroll_06", chance: "1.72%" },
    AtlasDrop { entry: 16690, quality: 3, icon: "INV_Chest_Cloth_11", chance: "6.20%" },
    AtlasDrop { entry: 16688, quality: 3, icon: "INV_Chest_Cloth_25", chance: "7.24%" },
    AtlasDrop { entry: 16700, quality: 3, icon: "INV_Chest_Cloth_49", chance: "8.04%" },
    AtlasDrop { entry: 16721, quality: 3, icon: "INV_Chest_Leather_07", chance: "6.09%" },
    AtlasDrop { entry: 16706, quality: 3, icon: "INV_Chest_Plate06", chance: "7.36%" },
    AtlasDrop { entry: 16674, quality: 3, icon: "INV_Chest_Chain_03", chance: "6.81%" },
    AtlasDrop { entry: 16666, quality: 3, icon: "INV_Chest_Chain_11", chance: "3.03%" },
    AtlasDrop { entry: 16726, quality: 3, icon: "INV_Chest_Plate03", chance: "3.76%" },
    AtlasDrop { entry: 16730, quality: 3, icon: "INV_Chest_Plate03", chance: "5.83%" },
];

const DROPS_UBRSEMBERSEER: &[AtlasDrop] = &[
    AtlasDrop { entry: 16672, quality: 3, icon: "INV_Gauntlets_11", chance: "14.23%" },
    AtlasDrop { entry: 12929, quality: 3, icon: "INV_Jewelry_Necklace_05", chance: "15.89%" },
    AtlasDrop { entry: 12927, quality: 3, icon: "INV_Shoulder_10", chance: "17.47%" },
    AtlasDrop { entry: 12905, quality: 3, icon: "INV_Chest_Cloth_16", chance: "15.20%" },
    AtlasDrop { entry: 12926, quality: 3, icon: "Spell_Holy_InnerFire", chance: "18.52%" },
    AtlasDrop { entry: 23320, quality: 3, icon: "INV_Misc_StoneTablet_11", chance: "8.23%" },
];

const DROPS_UBRSFLAME: &[AtlasDrop] = &[
    AtlasDrop { entry: 13371, quality: 2, icon: "INV_Misc_Orb_05", chance: "100%" },
];

const DROPS_UBRSGYTH: &[AtlasDrop] = &[
    AtlasDrop { entry: 12871, quality: 4, icon: "INV_Shield_21", chance: "2.64%" },
    AtlasDrop { entry: 16669, quality: 3, icon: "INV_Shoulder_29", chance: "14.77%" },
    AtlasDrop { entry: 22225, quality: 3, icon: "INV_Helmet_27", chance: "11.85%" },
    AtlasDrop { entry: 12960, quality: 3, icon: "INV_Helmet_24", chance: "15.24%" },
    AtlasDrop { entry: 12953, quality: 3, icon: "INV_Helmet_39", chance: "15.99%" },
    AtlasDrop { entry: 12952, quality: 3, icon: "INV_Helmet_23", chance: "12.43%" },
    AtlasDrop { entry: 13522, quality: 2, icon: "INV_Scroll_06", chance: "2.95%" },
];

const DROPS_UBRSREND: &[AtlasDrop] = &[
    AtlasDrop { entry: 12590, quality: 4, icon: "INV_Weapon_ShortBlade_25", chance: "1.06%" },
    AtlasDrop { entry: 16733, quality: 3, icon: "INV_Shoulder_30", chance: "13.39%" },
    AtlasDrop { entry: 12587, quality: 3, icon: "INV_Helmet_46", chance: "14.50%" },
    AtlasDrop { entry: 12588, quality: 3, icon: "INV_Shoulder_11", chance: "0.85%" },
    AtlasDrop { entry: 12936, quality: 3, icon: "INV_Bracer_17", chance: "16.96%" },
    AtlasDrop { entry: 18104, quality: 3, icon: "INV_Belt_03", chance: "15.30%" },
    AtlasDrop { entry: 12935, quality: 3, icon: "INV_Pants_04", chance: "15.05%" },
    AtlasDrop { entry: 18102, quality: 3, icon: "INV_Boots_05", chance: "14.35%" },
    AtlasDrop { entry: 22247, quality: 3, icon: "INV_Boots_Cloth_03", chance: "12.71%" },
    AtlasDrop { entry: 18103, quality: 3, icon: "INV_Jewelry_Ring_16", chance: "15.38%" },
    AtlasDrop { entry: 12940, quality: 3, icon: "INV_Sword_43", chance: "6.79%" },
    AtlasDrop { entry: 12939, quality: 3, icon: "INV_Sword_40", chance: "7.61%" },
    AtlasDrop { entry: 12583, quality: 3, icon: "INV_Weapon_Halberd_04", chance: "7.44%" },
];

const DROPS_UBRSRUNEWATCHER: &[AtlasDrop] = &[
    AtlasDrop { entry: 12604, quality: 3, icon: "INV_Crown_02", chance: "28.64%" },
    AtlasDrop { entry: 12930, quality: 3, icon: "INV_Misc_Root_02", chance: "26.36%" },
    AtlasDrop { entry: 12605, quality: 3, icon: "INV_Misc_Bone_ElfSkull_01", chance: "32.95%" },
];

const DROPS_UBRSSOLAKAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 16695, quality: 3, icon: "INV_Shoulder_02", chance: "12.84%" },
    AtlasDrop { entry: 12609, quality: 3, icon: "INV_Chest_Cloth_17", chance: "15.82%" },
    AtlasDrop { entry: 12603, quality: 3, icon: "INV_Chest_Plate06", chance: "15.06%" },
    AtlasDrop { entry: 12589, quality: 3, icon: "INV_Belt_11", chance: "12.84%" },
    AtlasDrop { entry: 12606, quality: 3, icon: "INV_Belt_10", chance: "14.04%" },
    AtlasDrop { entry: 18657, quality: 2, icon: "INV_Scroll_06", chance: "7.38%" },
    AtlasDrop { entry: 18638, quality: 3, icon: "INV_Misc_EngGizmos_04", chance: "" },
];

const DROPS_UBRSTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 24102, quality: 3, icon: "INV_Misc_Book_14", chance: "0.94%" },
    AtlasDrop { entry: 13260, quality: 3, icon: "INV_Boots_01", chance: "0.01%" },
    AtlasDrop { entry: 16696, quality: 3, icon: "INV_Belt_10", chance: "" },
    AtlasDrop { entry: 16683, quality: 3, icon: "INV_Jewelry_Ring_23", chance: "" },
    AtlasDrop { entry: 16703, quality: 3, icon: "INV_Bracer_13", chance: "" },
    AtlasDrop { entry: 16713, quality: 3, icon: "INV_Belt_03", chance: "" },
    AtlasDrop { entry: 16681, quality: 3, icon: "INV_Bracer_17", chance: "" },
    AtlasDrop { entry: 16680, quality: 3, icon: "INV_Belt_28", chance: "" },
    AtlasDrop { entry: 16673, quality: 3, icon: "INV_Belt_16", chance: "" },
    AtlasDrop { entry: 16735, quality: 3, icon: "INV_Bracer_18", chance: "" },
    AtlasDrop { entry: 16247, quality: 2, icon: "INV_Misc_Note_01", chance: "1.54%" },
];

const DROPS_UBRSVALTHALAK: &[AtlasDrop] = &[
    AtlasDrop { entry: 22302, quality: 3, icon: "INV_Helmet_30", chance: "27.72%" },
    AtlasDrop { entry: 22340, quality: 3, icon: "INV_Jewelry_Necklace_04", chance: "17.66%" },
    AtlasDrop { entry: 22337, quality: 3, icon: "INV_Misc_Cape_19", chance: "23.37%" },
    AtlasDrop { entry: 22343, quality: 3, icon: "INV_Gauntlets_11", chance: "20.11%" },
    AtlasDrop { entry: 22342, quality: 3, icon: "INV_Pants_09", chance: "23.10%" },
    AtlasDrop { entry: 22339, quality: 3, icon: "INV_Jewelry_Ring_35", chance: "15.49%" },
    AtlasDrop { entry: 22336, quality: 3, icon: "INV_Shield_02", chance: "17.66%" },
    AtlasDrop { entry: 22335, quality: 3, icon: "INV_Staff_07", chance: "14.67%" },
];

const DROPS_ULDANCIENTSTONEKEEPER: &[AtlasDrop] = &[
    AtlasDrop { entry: 9410, quality: 3, icon: "INV_Gauntlets_12", chance: "41.61%" },
    AtlasDrop { entry: 9411, quality: 2, icon: "INV_Shoulder_02", chance: "43.41%" },
];

const DROPS_ULDARCHAEDAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 11118, quality: 3, icon: "INV_Stone_15", chance: "51.99%" },
    AtlasDrop { entry: 9413, quality: 3, icon: "INV_Hammer_12", chance: "10.94%" },
    AtlasDrop { entry: 9418, quality: 3, icon: "INV_Sword_47", chance: "10.48%" },
];

const DROPS_ULDBAELOG: &[AtlasDrop] = &[
    AtlasDrop { entry: 9401, quality: 3, icon: "INV_Sword_24", chance: "8.89%" },
    AtlasDrop { entry: 9399, quality: 2, icon: "INV_Ammo_Arrow_01", chance: "78.62%" },
    AtlasDrop { entry: 9400, quality: 1, icon: "INV_Weapon_Bow_11", chance: "46.52%" },
];

const DROPS_ULDBAELOGSCHEST: &[AtlasDrop] = &[
    AtlasDrop { entry: 7740, quality: 1, icon: "INV_Jewelry_Amulet_01", chance: "" },
];

const DROPS_ULDERIC: &[AtlasDrop] = &[
    AtlasDrop { entry: 9394, quality: 3, icon: "INV_Helmet_25", chance: "4.05%" },
    AtlasDrop { entry: 9398, quality: 2, icon: "INV_Boots_02", chance: "45.09%" },
    AtlasDrop { entry: 2459, quality: 1, icon: "INV_Potion_95", chance: "" },
];

const DROPS_ULDGALGANNFIREHAMMER: &[AtlasDrop] = &[
    AtlasDrop { entry: 11310, quality: 3, icon: "INV_Shoulder_05", chance: "17.35%" },
    AtlasDrop { entry: 9412, quality: 3, icon: "INV_Weapon_Rifle_07", chance: "17.10%" },
    AtlasDrop { entry: 11311, quality: 2, icon: "INV_Misc_Cape_08", chance: "36.52%" },
    AtlasDrop { entry: 9419, quality: 2, icon: "INV_Hammer_17", chance: "18.10%" },
];

const DROPS_ULDGRIMLOK: &[AtlasDrop] = &[
    AtlasDrop { entry: 9415, quality: 3, icon: "INV_Shirt_05", chance: "36.51%" },
    AtlasDrop { entry: 9416, quality: 3, icon: "INV_Spear_08", chance: "15.05%" },
    AtlasDrop { entry: 9414, quality: 2, icon: "INV_Pants_06", chance: "29.78%" },
];

const DROPS_ULDIRONAYA: &[AtlasDrop] = &[
    AtlasDrop { entry: 9409, quality: 3, icon: "INV_Bracer_19", chance: "32.71%" },
    AtlasDrop { entry: 9407, quality: 3, icon: "INV_Pants_01", chance: "31.02%" },
    AtlasDrop { entry: 9408, quality: 3, icon: "INV_Staff_28", chance: "17.37%" },
];

const DROPS_ULDOLAF: &[AtlasDrop] = &[
    AtlasDrop { entry: 9404, quality: 3, icon: "INV_Shield_02", chance: "11.33%" },
    AtlasDrop { entry: 9403, quality: 1, icon: "INV_Shield_07", chance: "69.85%" },
    AtlasDrop { entry: 1177, quality: 1, icon: "INV_Potion_12", chance: "76.54%" },
];

const DROPS_ULDREVELOSH: &[AtlasDrop] = &[
    AtlasDrop { entry: 9389, quality: 2, icon: "INV_Shoulder_25", chance: "18.77%" },
    AtlasDrop { entry: 9388, quality: 2, icon: "INV_Bracer_16", chance: "19.84%" },
    AtlasDrop { entry: 9390, quality: 2, icon: "INV_Gauntlets_17", chance: "20.08%" },
    AtlasDrop { entry: 9387, quality: 2, icon: "INV_Boots_Plate_06", chance: "20.53%" },
    AtlasDrop { entry: 7741, quality: 1, icon: "INV_Staff_Goldfeathered_01", chance: "" },
];

const DROPS_ULDSHADOWFORGECACHE: &[AtlasDrop] = &[
    AtlasDrop { entry: 7669, quality: 1, icon: "INV_Misc_Gem_Ruby_01", chance: "" },
];

const DROPS_ULDTABLETOFWILL: &[AtlasDrop] = &[
    AtlasDrop { entry: 5824, quality: 1, icon: "INV_Misc_Rune_01", chance: "" },
];

const DROPS_ULDTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 9431, quality: 3, icon: "INV_Helmet_28", chance: "0.01%" },
    AtlasDrop { entry: 9429, quality: 3, icon: "INV_Helmet_15", chance: "0.01%" },
    AtlasDrop { entry: 9420, quality: 3, icon: "INV_Helmet_15", chance: "0.01%" },
    AtlasDrop { entry: 9430, quality: 3, icon: "INV_Shoulder_18", chance: "0.01%" },
    AtlasDrop { entry: 9397, quality: 3, icon: "INV_Misc_Cape_18", chance: "0.01%" },
    AtlasDrop { entry: 9406, quality: 3, icon: "INV_Chest_Leather_08", chance: "0.01%" },
    AtlasDrop { entry: 9428, quality: 3, icon: "INV_Bracer_06", chance: "0.01%" },
    AtlasDrop { entry: 9432, quality: 3, icon: "INV_Bracer_14", chance: "0.01%" },
    AtlasDrop { entry: 9396, quality: 3, icon: "INV_Pants_10", chance: "0.01%" },
    AtlasDrop { entry: 9393, quality: 3, icon: "INV_Misc_Lantern_01", chance: "0.01%" },
    AtlasDrop { entry: 7666, quality: 2, icon: "INV_Jewelry_Necklace_02", chance: "" },
    AtlasDrop { entry: 7673, quality: 3, icon: "INV_Jewelry_Necklace_02", chance: "" },
    AtlasDrop { entry: 9381, quality: 3, icon: "INV_Staff_17", chance: "0.01%" },
    AtlasDrop { entry: 9426, quality: 3, icon: "INV_Weapon_Bow_01", chance: "0.01%" },
    AtlasDrop { entry: 9422, quality: 3, icon: "INV_Musket_02", chance: "0.01%" },
    AtlasDrop { entry: 9465, quality: 3, icon: "INV_Pick_01", chance: "0.01%" },
    AtlasDrop { entry: 9384, quality: 3, icon: "INV_Weapon_ShortBlade_18", chance: "0.01%" },
    AtlasDrop { entry: 9386, quality: 3, icon: "INV_Torch_Lit", chance: "0.01%" },
    AtlasDrop { entry: 9427, quality: 3, icon: "INV_Misc_Bone_01", chance: "0.01%" },
    AtlasDrop { entry: 9392, quality: 3, icon: "INV_Sword_26", chance: "0.01%" },
    AtlasDrop { entry: 9424, quality: 3, icon: "INV_Sword_42", chance: "0.01%" },
    AtlasDrop { entry: 9383, quality: 3, icon: "INV_Axe_14", chance: "0.01%" },
    AtlasDrop { entry: 9425, quality: 3, icon: "INV_Weapon_Halberd_08", chance: "0.01%" },
    AtlasDrop { entry: 9423, quality: 3, icon: "INV_Hammer_07", chance: "0.01%" },
    AtlasDrop { entry: 9391, quality: 3, icon: "INV_Misc_Shovel_02", chance: "0.01%" },
];

const DROPS_VANILLAKEYS: &[AtlasDrop] = &[
    AtlasDrop { entry: 16309, quality: 3, icon: "INV_Jewelry_Talisman_11", chance: "" },
    AtlasDrop { entry: 12344, quality: 3, icon: "INV_Jewelry_Ring_01", chance: "" },
    AtlasDrop { entry: 17191, quality: 3, icon: "INV_Staff_16", chance: "" },
    AtlasDrop { entry: 7146, quality: 2, icon: "INV_Misc_Key_01", chance: "" },
    AtlasDrop { entry: 12382, quality: 2, icon: "INV_Misc_Key_13", chance: "" },
    AtlasDrop { entry: 6893, quality: 1, icon: "INV_Misc_Key_06", chance: "" },
    AtlasDrop { entry: 11000, quality: 1, icon: "INV_Misc_Key_08", chance: "" },
    AtlasDrop { entry: 11140, quality: 1, icon: "INV_Misc_Key_10", chance: "" },
    AtlasDrop { entry: 18249, quality: 1, icon: "INV_Misc_Key_10", chance: "" },
    AtlasDrop { entry: 13704, quality: 1, icon: "INV_Misc_Key_11", chance: "" },
    AtlasDrop { entry: 11197, quality: 1, icon: "INV_Misc_Key_11", chance: "" },
    AtlasDrop { entry: 18266, quality: 1, icon: "INV_Misc_Key_02", chance: "" },
    AtlasDrop { entry: 18268, quality: 1, icon: "INV_Misc_Key_04", chance: "" },
    AtlasDrop { entry: 13873, quality: 1, icon: "INV_Misc_Key_14", chance: "" },
    AtlasDrop { entry: 19931, quality: 3, icon: "INV_Poison_MindNumbing", chance: "" },
    AtlasDrop { entry: 18250, quality: 2, icon: "INV_Misc_Key_11", chance: "" },
    AtlasDrop { entry: 9240, quality: 2, icon: "INV_Hammer_19", chance: "" },
    AtlasDrop { entry: 17333, quality: 1, icon: "INV_Potion_76", chance: "" },
    AtlasDrop { entry: 22754, quality: 1, icon: "INV_Potion_83", chance: "" },
    AtlasDrop { entry: 13523, quality: 1, icon: "INV_Potion_24", chance: "" },
    AtlasDrop { entry: 18746, quality: 1, icon: "INV_Misc_EngGizmos_08", chance: "" },
    AtlasDrop { entry: 18663, quality: 1, icon: "INV_Misc_Urn_01", chance: "" },
    AtlasDrop { entry: 19974, quality: 1, icon: "INV_Cask_01", chance: "" },
    AtlasDrop { entry: 7733, quality: 1, icon: "INV_Staff_01", chance: "" },
    AtlasDrop { entry: 10818, quality: 1, icon: "INV_Scroll_02", chance: "" },
    AtlasDrop { entry: 22057, quality: 1, icon: "INV_Misc_EngGizmos_23", chance: "" },
    AtlasDrop { entry: 21986, quality: 1, icon: "INV_BRD_Banner", chance: "" },
];

const DROPS_WCKRESH: &[AtlasDrop] = &[
    AtlasDrop { entry: 13245, quality: 3, icon: "INV_Shield_18", chance: "9.17%" },
    AtlasDrop { entry: 6447, quality: 1, icon: "INV_Shield_21", chance: "63.66%" },
];

const DROPS_WCLADYANACONDRA: &[AtlasDrop] = &[
    AtlasDrop { entry: 10412, quality: 2, icon: "INV_Belt_30", chance: "8.63%" },
    AtlasDrop { entry: 5404, quality: 1, icon: "INV_Shoulder_08", chance: "58.61%" },
    AtlasDrop { entry: 6446, quality: 1, icon: "INV_Misc_Bag_12", chance: "6.61%" },
];

const DROPS_WCLORDCOBRAHN: &[AtlasDrop] = &[
    AtlasDrop { entry: 6460, quality: 3, icon: "INV_Belt_03", chance: "16.20%" },
    AtlasDrop { entry: 10410, quality: 3, icon: "INV_Pants_11", chance: "16.03%" },
    AtlasDrop { entry: 6465, quality: 2, icon: "INV_Chest_Cloth_36", chance: "51.73%" },
];

const DROPS_WCLORDPYTHAS: &[AtlasDrop] = &[
    AtlasDrop { entry: 6472, quality: 3, icon: "INV_Wand_10", chance: "28.24%" },
    AtlasDrop { entry: 6473, quality: 2, icon: "INV_Shirt_16", chance: "52.06%" },
];

const DROPS_WCLORDSERPENTIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 6469, quality: 3, icon: "INV_Weapon_Bow_10", chance: "16.63%" },
    AtlasDrop { entry: 5970, quality: 2, icon: "INV_Gauntlets_19", chance: "20.96%" },
    AtlasDrop { entry: 10411, quality: 2, icon: "INV_Boots_04", chance: "19.07%" },
    AtlasDrop { entry: 6459, quality: 2, icon: "INV_Boots_01", chance: "24.39%" },
];

const DROPS_WCSKUM: &[AtlasDrop] = &[
    AtlasDrop { entry: 6449, quality: 3, icon: "INV_Chest_Cloth_15", chance: "38.24%" },
    AtlasDrop { entry: 6448, quality: 2, icon: "INV_Weapon_ShortBlade_10", chance: "39.24%" },
];

const DROPS_WCTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 10413, quality: 2, icon: "INV_Gauntlets_18", chance: "1.20%" },
];

const DROPS_ZFANTUSUL: &[AtlasDrop] = &[
    AtlasDrop { entry: 9640, quality: 3, icon: "INV_Gauntlets_26", chance: "31.30%" },
    AtlasDrop { entry: 9641, quality: 3, icon: "INV_Jewelry_Necklace_02", chance: "30.80%" },
    AtlasDrop { entry: 9639, quality: 3, icon: "INV_Mace_11", chance: "15.47%" },
    AtlasDrop { entry: 9379, quality: 3, icon: "INV_Sword_45", chance: "2.10%" },
    AtlasDrop { entry: 9372, quality: 4, icon: "INV_Sword_40", chance: "" },
];

const DROPS_ZFCHIEFUKORZSANDSCALP: &[AtlasDrop] = &[
    AtlasDrop { entry: 9479, quality: 3, icon: "Ability_Mount_WhiteDireWolf", chance: "8.97%" },
    AtlasDrop { entry: 9476, quality: 3, icon: "INV_Shoulder_01", chance: "28.17%" },
    AtlasDrop { entry: 9478, quality: 3, icon: "INV_Axe_07", chance: "19.78%" },
    AtlasDrop { entry: 9477, quality: 3, icon: "INV_Staff_Goldfeathered_01", chance: "22.33%" },
    AtlasDrop { entry: 11086, quality: 3, icon: "INV_Sword_43", chance: "1.72%" },
    AtlasDrop { entry: 9372, quality: 4, icon: "INV_Sword_40", chance: "" },
];

const DROPS_ZFDUSTWRAITH: &[AtlasDrop] = &[
    AtlasDrop { entry: 12471, quality: 3, icon: "INV_Staff_21", chance: "17.71%" },
];

const DROPS_ZFGAHZRILLA: &[AtlasDrop] = &[
    AtlasDrop { entry: 9469, quality: 3, icon: "INV_Chest_Chain_06", chance: "36.76%" },
    AtlasDrop { entry: 9467, quality: 2, icon: "INV_Misc_MonsterFang_01", chance: "36.83%" },
];

const DROPS_ZFHYDROMANCERVELRATHA: &[AtlasDrop] = &[
    AtlasDrop { entry: 9234, quality: 1, icon: "INV_Jewelry_Amulet_05", chance: "100%" },
    AtlasDrop { entry: 10661, quality: 1, icon: "INV_Misc_Rune_08", chance: "100%" },
];

const DROPS_ZFNEKRUMGUTCHEWER: &[AtlasDrop] = &[
    AtlasDrop { entry: 9471, quality: 1, icon: "INV_Jewelry_Amulet_01", chance: "100%" },
];

const DROPS_ZFSANDFURY: &[AtlasDrop] = &[
    AtlasDrop { entry: 8444, quality: 1, icon: "INV_Misc_Key_02", chance: "" },
];

const DROPS_ZFSERGEANTBLY: &[AtlasDrop] = &[
    AtlasDrop { entry: 8548, quality: 1, icon: "INV_Wand_08", chance: "100%" },
];

const DROPS_ZFSEZZZIZ: &[AtlasDrop] = &[
    AtlasDrop { entry: 9470, quality: 3, icon: "INV_Banner_01", chance: "18.69%" },
    AtlasDrop { entry: 9473, quality: 3, icon: "INV_Chest_Leather_05", chance: "21.12%" },
    AtlasDrop { entry: 9474, quality: 3, icon: "INV_Pants_05", chance: "20.95%" },
    AtlasDrop { entry: 9475, quality: 3, icon: "INV_Spear_01", chance: "20.06%" },
];

const DROPS_ZFTHEKATHEMARTYR: &[AtlasDrop] = &[
    AtlasDrop { entry: 10660, quality: 1, icon: "INV_Misc_Rune_04", chance: "100%" },
];

const DROPS_ZFTRASH: &[AtlasDrop] = &[
    AtlasDrop { entry: 9512, quality: 3, icon: "INV_Misc_Cape_05", chance: "0.02%" },
    AtlasDrop { entry: 9484, quality: 3, icon: "INV_Pants_08", chance: "0.01%" },
    AtlasDrop { entry: 862, quality: 3, icon: "INV_Belt_34", chance: "0.02%" },
    AtlasDrop { entry: 6440, quality: 3, icon: "INV_Belt_30", chance: "0.01%" },
    AtlasDrop { entry: 9483, quality: 3, icon: "INV_Torch_Lit", chance: "0.01%" },
    AtlasDrop { entry: 2040, quality: 3, icon: "INV_Shield_16", chance: "0.02%" },
    AtlasDrop { entry: 5616, quality: 3, icon: "INV_Sword_31", chance: "0.01%" },
    AtlasDrop { entry: 9511, quality: 3, icon: "INV_Sword_40", chance: "0.01%" },
    AtlasDrop { entry: 9481, quality: 3, icon: "INV_Axe_03", chance: "0.01%" },
    AtlasDrop { entry: 9480, quality: 3, icon: "INV_Spear_05", chance: "0.01%" },
    AtlasDrop { entry: 9482, quality: 3, icon: "INV_Staff_31", chance: "0.01%" },
    AtlasDrop { entry: 9243, quality: 2, icon: "INV_Misc_Organ_01", chance: "0.54%" },
];

const DROPS_ZFWITCHDOCTORZUMRAH: &[AtlasDrop] = &[
    AtlasDrop { entry: 18083, quality: 3, icon: "INV_Gauntlets_09", chance: "24.97%" },
    AtlasDrop { entry: 18082, quality: 3, icon: "INV_Staff_10", chance: "11.98%" },
];

const DROPS_ZFZERILLIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 12470, quality: 3, icon: "INV_Bracer_04", chance: "15.55%" },
];

const DROPS_ZGARLOKK: &[AtlasDrop] = &[
    AtlasDrop { entry: 19721, quality: 4, icon: "INV_Shoulder_19", chance: "15.49%" },
    AtlasDrop { entry: 19724, quality: 4, icon: "INV_Chest_Chain_12", chance: "2.41%" },
    AtlasDrop { entry: 19723, quality: 4, icon: "INV_Shirt_07", chance: "2.60%" },
    AtlasDrop { entry: 19722, quality: 4, icon: "INV_Banner_01", chance: "2.75%" },
    AtlasDrop { entry: 19717, quality: 4, icon: "INV_Bracer_18", chance: "6.65%" },
    AtlasDrop { entry: 19716, quality: 4, icon: "INV_Bracer_05", chance: "6.94%" },
    AtlasDrop { entry: 19718, quality: 4, icon: "INV_Bracer_14", chance: "6.21%" },
    AtlasDrop { entry: 19719, quality: 4, icon: "INV_Belt_12", chance: "13.17%" },
    AtlasDrop { entry: 19720, quality: 4, icon: "INV_Belt_07", chance: "12.52%" },
    AtlasDrop { entry: 19910, quality: 4, icon: "INV_Weapon_Hand_01", chance: "3.62%" },
    AtlasDrop { entry: 19909, quality: 4, icon: "INV_Staff_35", chance: "5.14%" },
    AtlasDrop { entry: 19913, quality: 3, icon: "INV_Boots_Plate_06", chance: "13.29%" },
    AtlasDrop { entry: 19912, quality: 3, icon: "INV_Jewelry_Ring_39", chance: "13.95%" },
    AtlasDrop { entry: 19922, quality: 3, icon: "INV_Misc_Bone_DwarfSkull_01", chance: "13.66%" },
    AtlasDrop { entry: 19914, quality: 3, icon: "INV_Misc_Bag_14", chance: "14.03%" },
];

const DROPS_ZGGAHZRANKA: &[AtlasDrop] = &[
    AtlasDrop { entry: 19945, quality: 4, icon: "INV_Helmet_46", chance: "8,82%" },
    AtlasDrop { entry: 19944, quality: 4, icon: "INV_Fishingpole_02", chance: "2.39%" },
    AtlasDrop { entry: 19947, quality: 3, icon: "INV_Gizmo_09", chance: "28.20%" },
    AtlasDrop { entry: 19946, quality: 3, icon: "INV_Spear_04", chance: "29.22%" },
    AtlasDrop { entry: 22739, quality: 3, icon: "INV_Misc_Book_07", chance: "" },
];

const DROPS_ZGHAKKAR: &[AtlasDrop] = &[
    AtlasDrop { entry: 19857, quality: 4, icon: "INV_Misc_Cape_22", chance: "11.65%" },
    AtlasDrop { entry: 20257, quality: 4, icon: "INV_Gauntlets_30", chance: "4.11%" },
    AtlasDrop { entry: 20264, quality: 4, icon: "INV_Gauntlets_10", chance: "7.37%" },
    AtlasDrop { entry: 19855, quality: 4, icon: "INV_Pants_Plate_21", chance: "10.52%" },
    AtlasDrop { entry: 19876, quality: 4, icon: "INV_Jewelry_Necklace_19", chance: "10.11%" },
    AtlasDrop { entry: 19856, quality: 4, icon: "INV_Jewelry_Necklace_22", chance: "12.02%" },
    AtlasDrop { entry: 19861, quality: 4, icon: "INV_Wand_09", chance: "7.24%" },
    AtlasDrop { entry: 19853, quality: 4, icon: "INV_Weapon_Rifle_10", chance: "6.12%" },
    AtlasDrop { entry: 19862, quality: 4, icon: "INV_Shield_12", chance: "9.99%" },
    AtlasDrop { entry: 19864, quality: 4, icon: "INV_Sword_18", chance: "7.69%" },
    AtlasDrop { entry: 19865, quality: 4, icon: "INV_Sword_55", chance: "3.67%" },
    AtlasDrop { entry: 19852, quality: 4, icon: "INV_Axe_35", chance: "6.62%" },
    AtlasDrop { entry: 19859, quality: 4, icon: "INV_Weapon_Shortblade_30", chance: "7.33%" },
    AtlasDrop { entry: 19854, quality: 4, icon: "INV_Sword_55", chance: "6.78%" },
    AtlasDrop { entry: 19802, quality: 4, icon: "INV_Misc_Gem_Bloodstone_02", chance: "100.00%" },
    AtlasDrop { entry: 19950, quality: 4, icon: "INV_Jewelry_Necklace_13", chance: "" },
    AtlasDrop { entry: 19949, quality: 4, icon: "INV_Jewelry_Necklace_13", chance: "" },
    AtlasDrop { entry: 19948, quality: 4, icon: "INV_Jewelry_Necklace_13", chance: "" },
];

const DROPS_ZGJINDO: &[AtlasDrop] = &[
    AtlasDrop { entry: 19721, quality: 4, icon: "INV_Shoulder_19", chance: "7.30%" },
    AtlasDrop { entry: 19724, quality: 4, icon: "INV_Chest_Chain_12", chance: "12.09%" },
    AtlasDrop { entry: 19723, quality: 4, icon: "INV_Shirt_07", chance: "13.56%" },
    AtlasDrop { entry: 19722, quality: 4, icon: "INV_Banner_01", chance: "13.48%" },
    AtlasDrop { entry: 19717, quality: 4, icon: "INV_Bracer_18", chance: "2.70%" },
    AtlasDrop { entry: 19716, quality: 4, icon: "INV_Bracer_05", chance: "2.85%" },
    AtlasDrop { entry: 19718, quality: 4, icon: "INV_Bracer_14", chance: "2.36%" },
    AtlasDrop { entry: 19719, quality: 4, icon: "INV_Belt_12", chance: "6.37%" },
    AtlasDrop { entry: 19720, quality: 4, icon: "INV_Belt_07", chance: "6.10%" },
    AtlasDrop { entry: 22637, quality: 3, icon: "INV_ZulGurubTrinket", chance: "100%" },
    AtlasDrop { entry: 19885, quality: 4, icon: "INV_Jewelry_Ring_45", chance: "6.82%" },
    AtlasDrop { entry: 19891, quality: 4, icon: "INV_Misc_Bag_10_Black", chance: "7.70%" },
    AtlasDrop { entry: 19890, quality: 4, icon: "INV_Mace_17", chance: "8.08%" },
    AtlasDrop { entry: 19884, quality: 4, icon: "INV_Staff_33", chance: "8.36%" },
    AtlasDrop { entry: 19886, quality: 3, icon: "INV_Mask_02", chance: "12.11%" },
    AtlasDrop { entry: 19875, quality: 3, icon: "INV_Helmet_39", chance: "13.73%" },
    AtlasDrop { entry: 19888, quality: 3, icon: "INV_Misc_Cape_21", chance: "12.72%" },
    AtlasDrop { entry: 19929, quality: 3, icon: "INV_Gauntlets_16", chance: "11.75%" },
    AtlasDrop { entry: 19894, quality: 3, icon: "INV_Gauntlets_14", chance: "12.93%" },
    AtlasDrop { entry: 19889, quality: 3, icon: "INV_Pants_Leather_09", chance: "11.97%" },
    AtlasDrop { entry: 19887, quality: 3, icon: "INV_Pants_Mail_09", chance: "11.11%" },
    AtlasDrop { entry: 19892, quality: 3, icon: "INV_Boots_Chain_13", chance: "12.28%" },
];

const DROPS_ZGMARLI: &[AtlasDrop] = &[
    AtlasDrop { entry: 19721, quality: 4, icon: "INV_Shoulder_19", chance: "13.64%" },
    AtlasDrop { entry: 19724, quality: 4, icon: "INV_Chest_Chain_12", chance: "2.30%" },
    AtlasDrop { entry: 19723, quality: 4, icon: "INV_Shirt_07", chance: "2.55%" },
    AtlasDrop { entry: 19722, quality: 4, icon: "INV_Banner_01", chance: "2.56%" },
    AtlasDrop { entry: 19717, quality: 4, icon: "INV_Bracer_18", chance: "6.31%" },
    AtlasDrop { entry: 19716, quality: 4, icon: "INV_Bracer_05", chance: "6.49%" },
    AtlasDrop { entry: 19718, quality: 4, icon: "INV_Bracer_14", chance: "6.55%" },
    AtlasDrop { entry: 19719, quality: 4, icon: "INV_Belt_12", chance: "13.69%" },
    AtlasDrop { entry: 19720, quality: 4, icon: "INV_Belt_07", chance: "13.69%" },
    AtlasDrop { entry: 20032, quality: 4, icon: "INV_Chest_Cloth_25", chance: "4.46%" },
    AtlasDrop { entry: 19927, quality: 4, icon: "INV_Wand_06", chance: "4.35%" },
    AtlasDrop { entry: 19871, quality: 3, icon: "INV_Jewelry_Necklace_21", chance: "11.36%" },
    AtlasDrop { entry: 19919, quality: 3, icon: "INV_Boots_Chain_04", chance: "11.89%" },
    AtlasDrop { entry: 19925, quality: 3, icon: "INV_Jewelry_Ring_44", chance: "6.99%" },
    AtlasDrop { entry: 19930, quality: 3, icon: "INV_ZulGurubTrinket", chance: "12.09%" },
];

const DROPS_ZGTHEKAL: &[AtlasDrop] = &[
    AtlasDrop { entry: 19721, quality: 4, icon: "INV_Shoulder_19", chance: "13.74%" },
    AtlasDrop { entry: 19724, quality: 4, icon: "INV_Chest_Chain_12", chance: "2.19%" },
    AtlasDrop { entry: 19723, quality: 4, icon: "INV_Shirt_07", chance: "3.06%" },
    AtlasDrop { entry: 19722, quality: 4, icon: "INV_Banner_01", chance: "3.18%" },
    AtlasDrop { entry: 19717, quality: 4, icon: "INV_Bracer_18", chance: "6.45%" },
    AtlasDrop { entry: 19716, quality: 4, icon: "INV_Bracer_05", chance: "6.60%" },
    AtlasDrop { entry: 19718, quality: 4, icon: "INV_Bracer_14", chance: "6.56%" },
    AtlasDrop { entry: 19719, quality: 4, icon: "INV_Belt_12", chance: "12.95%" },
    AtlasDrop { entry: 19720, quality: 4, icon: "INV_Belt_07", chance: "14.95%" },
    AtlasDrop { entry: 19902, quality: 4, icon: "Ability_Mount_JungleTiger", chance: "0.70%" },
    AtlasDrop { entry: 19897, quality: 4, icon: "INV_Boots_Cloth_09", chance: "5.83%" },
    AtlasDrop { entry: 19896, quality: 4, icon: "INV_Weapon_Hand_01", chance: "4.23%" },
    AtlasDrop { entry: 19899, quality: 3, icon: "INV_Pants_Cloth_14", chance: "13.41%" },
    AtlasDrop { entry: 20260, quality: 3, icon: "INV_Pants_Mail_06", chance: "4.30%" },
    AtlasDrop { entry: 20266, quality: 3, icon: "INV_Pants_Plate_04", chance: "	8.69%" },
    AtlasDrop { entry: 19898, quality: 3, icon: "INV_Jewelry_Ring_44", chance: "13.65%" },
    AtlasDrop { entry: 19901, quality: 3, icon: "INV_Sword_35", chance: "13.36%" },
];

const DROPS_ZGTRASH1: &[AtlasDrop] = &[
    AtlasDrop { entry: 20263, quality: 3, icon: "INV_Helmet_25", chance: "" },
    AtlasDrop { entry: 20259, quality: 3, icon: "INV_Gauntlets_25", chance: "" },
    AtlasDrop { entry: 20261, quality: 3, icon: "INV_Belt_26", chance: "" },
    AtlasDrop { entry: 19921, quality: 3, icon: "INV_Axe_08", chance: "" },
    AtlasDrop { entry: 19908, quality: 3, icon: "INV_Mace_08", chance: "" },
    AtlasDrop { entry: 20258, quality: 3, icon: "INV_Staff_34", chance: "" },
    AtlasDrop { entry: 19727, quality: 3, icon: "INV_Weapon_Shortblade_29", chance: "0.02%" },
    AtlasDrop { entry: 19726, quality: 2, icon: "INV_Misc_Herb_09", chance: "" },
    AtlasDrop { entry: 19774, quality: 2, icon: "INV_Misc_Gem_01", chance: "" },
    AtlasDrop { entry: 19767, quality: 1, icon: "INV_Misc_Pelt_01", chance: "" },
    AtlasDrop { entry: 19768, quality: 1, icon: "INV_Misc_Pelt_04", chance: "" },
    AtlasDrop { entry: 19820, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19818, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19819, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19814, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19821, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19816, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19817, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19815, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
    AtlasDrop { entry: 19813, quality: 2, icon: "INV_Misc_Idol_02", chance: "0.01%" },
];

const DROPS_ZGVENOXIS: &[AtlasDrop] = &[
    AtlasDrop { entry: 19721, quality: 4, icon: "INV_Shoulder_19", chance: "5.67%" },
    AtlasDrop { entry: 19724, quality: 4, icon: "INV_Chest_Chain_12", chance: "2.00%" },
    AtlasDrop { entry: 19723, quality: 4, icon: "INV_Shirt_07", chance: "2.02%" },
    AtlasDrop { entry: 19722, quality: 4, icon: "INV_Banner_01", chance: "2.18%" },
    AtlasDrop { entry: 19717, quality: 4, icon: "INV_Bracer_18", chance: "10.18%" },
    AtlasDrop { entry: 19716, quality: 4, icon: "INV_Bracer_05", chance: "11.01%" },
    AtlasDrop { entry: 19718, quality: 4, icon: "INV_Bracer_14", chance: "10.55%" },
    AtlasDrop { entry: 19719, quality: 4, icon: "INV_Belt_12", chance: "5.52%" },
    AtlasDrop { entry: 19720, quality: 4, icon: "INV_Belt_07", chance: "5.93%" },
    AtlasDrop { entry: 19904, quality: 4, icon: "INV_Chest_Plate08", chance: "3.70%" },
    AtlasDrop { entry: 19903, quality: 4, icon: "INV_Weapon_Shortblade_31", chance: "3.68%" },
    AtlasDrop { entry: 19907, quality: 3, icon: "INV_Misc_Cape_10", chance: "12.09%" },
    AtlasDrop { entry: 19906, quality: 3, icon: "INV_Boots_Chain_04", chance: "11.36%" },
    AtlasDrop { entry: 19905, quality: 3, icon: "INV_Jewelry_Ring_46", chance: "6.99%" },
    AtlasDrop { entry: 19900, quality: 3, icon: "INV_Axe_34", chance: "11.89%" },
];

/// Loot table for `atlas_key` + legend line index (0-based, same order as AtlasMap.lines).
pub fn loot_for_line(atlas_key: &str, line_idx: usize) -> Option<&'static [AtlasDrop]> {
    match atlas_key {
        "RagefireChasm" => match line_idx {
            2 => Some(DROPS_RFCTARAGAMAN),
            3 => Some(DROPS_RFCJERGOSH),
            _ => None,
        },
        "WailingCaverns" => match line_idx {
            3 => Some(DROPS_WCLORDCOBRAHN),
            4 => Some(DROPS_WCLADYANACONDRA),
            5 => Some(DROPS_WCKRESH),
            6 => Some(DROPS_WCLORDPYTHAS),
            7 => Some(DROPS_WCSKUM),
            8 => Some(DROPS_WCLORDSERPENTIS),
            14 => Some(DROPS_WCTRASH),
            _ => None,
        },
        "TheDeadmines" => match line_idx {
            2 => Some(DROPS_DMRHAHKZOR),
            3 => Some(DROPS_DMMINERJOHNSON),
            4 => Some(DROPS_DMSNEED),
            5 => Some(DROPS_DMSNEEDSSHREDDER),
            6 => Some(DROPS_DMGILNID),
            7 => Some(DROPS_DMDEFIASGUNPOWDER),
            8 => Some(DROPS_DMMRSMITE),
            9 => Some(DROPS_DMCOOKIE),
            10 => Some(DROPS_DMCAPTAINGREENSKIN),
            11 => Some(DROPS_DMVANCLEEF),
            13 => Some(DROPS_DMTRASH),
            _ => None,
        },
        "ShadowfangKeep" => match line_idx {
            1 => Some(DROPS_SFKRETHILGORE),
            5 => Some(DROPS_SFKFELSTEED),
            6 => Some(DROPS_SFKJORDANSHAMMER),
            7 => Some(DROPS_SFKRAZORCLAWTHEBUTCHER),
            8 => Some(DROPS_SFKSILVERLAINE),
            9 => Some(DROPS_SFKSPRINGVALE),
            10 => Some(DROPS_SFKSEVER),
            11 => Some(DROPS_SFKODOTHEBLINDWATCHER),
            12 => Some(DROPS_SFKDEATHSWORNCAPTAIN),
            13 => Some(DROPS_SFKFENRUSTHEDEVOURER),
            14 => Some(DROPS_SFKARUGALSVOIDWALKER),
            15 => Some(DROPS_SFKBOOKOFUR),
            16 => Some(DROPS_SFKWOLFMASTERNANDOS),
            17 => Some(DROPS_SFKARCHMAGEARUGAL),
            19 => Some(DROPS_SFKTRASH),
            _ => None,
        },
        "BlackfathomDeeps" => match line_idx {
            1 => Some(DROPS_BFDGHAMOORA),
            3 => Some(DROPS_BFDLADYSAREVESS),
            5 => Some(DROPS_BFDGELIHAST),
            9 => Some(DROPS_BFDBARONAQUANIS),
            10 => Some(DROPS_BFDTWILIGHTLORDKELRIS),
            11 => Some(DROPS_BFDOLDSERRAKIS),
            12 => Some(DROPS_BFDAKUMAI),
            16 => Some(DROPS_BFDTRASH),
            _ => None,
        },
        "TheStockade" => match line_idx {
            2 => Some(DROPS_SWSTKAMDEEPFURY),
            6 => Some(DROPS_SWSTBRUEGALIRONKNUCKLE),
            8 => Some(DROPS_SWSTTRASH),
            _ => None,
        },
        "SMGraveyard" => match line_idx {
            1 => Some(DROPS_SMVISHAS),
            3 => Some(DROPS_SMSCORN),
            4 => Some(DROPS_SMBLOODMAGETHALNOS),
            5 => Some(DROPS_SMIRONSPINE),
            6 => Some(DROPS_SMAZSHIR),
            7 => Some(DROPS_SMFALLENCHAMPION),
            9 => Some(DROPS_SMGTRASH),
            _ => None,
        },
        "Gnomeregan" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            4 => Some(DROPS_GNGRUBBIS),
            12 => Some(DROPS_GNPUNCHOGRAPHB),
            13 => Some(DROPS_GNVISCOUSFALLOUT),
            14 => Some(DROPS_GNELECTROCUTIONER6000),
            15 => Some(DROPS_GNPUNCHOGRAPHC),
            16 => Some(DROPS_GNCROWDPUMMELER960),
            17 => Some(DROPS_GNPUNCHOGRAPHD),
            18 => Some(DROPS_GNDIAMBASSADOR),
            19 => Some(DROPS_GNMEKGINEERTHERMAPLUGG),
            21 => Some(DROPS_GNTRASH),
            _ => None,
        },
        "RazorfenKraul" => match line_idx {
            2 => Some(DROPS_RFKAGGEM),
            3 => Some(DROPS_RFKDEATHSPEAKERJARGBA),
            4 => Some(DROPS_RFKOVERLORDRAMTUSK),
            5 => Some(DROPS_RFKRAZORFENSPEARHIDE),
            6 => Some(DROPS_RFKAGATHELOS),
            7 => Some(DROPS_RFKBLINDHUNTER),
            8 => Some(DROPS_RFKCHARLGARAZORFLANK),
            11 => Some(DROPS_RFKEARTHCALLERHALMGAR),
            13 => Some(DROPS_RFKTRASH),
            _ => None,
        },
        "SMLibrary" => match line_idx {
            1 => Some(DROPS_SMHOUNDMASTERLOKSEY),
            2 => Some(DROPS_SMDOAN),
            3 => Some(DROPS_SMDOANSBOX),
            5 => Some(DROPS_SMLTRASH),
            _ => None,
        },
        "SMArmory" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_SMHEROD),
            4 => Some(DROPS_SMATRASH),
            _ => None,
        },
        "SMCathedral" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_SMFAIRBANKS),
            3 => Some(DROPS_SMMOGRAINE),
            4 => Some(DROPS_SMWHITEMANE),
            6 => Some(DROPS_SMCTRASH),
            _ => None,
        },
        "RazorfenDowns" => match line_idx {
            1 => Some(DROPS_RFDTUTENKASH),
            2 => Some(DROPS_RFDHENRYSTERN),
            5 => Some(DROPS_RFDLADYF),
            6 => Some(DROPS_RFDMORDRESHFIREEYE),
            7 => Some(DROPS_RFDGLUTTON),
            8 => Some(DROPS_RFDRAGGLESNOUT),
            9 => Some(DROPS_RFDAMNENNAR),
            10 => Some(DROPS_RFDPLAGUEMAW),
            12 => Some(DROPS_RFDTRASH),
            _ => None,
        },
        "Uldaman" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            3 => Some(DROPS_ULDBAELOG),
            4 => Some(DROPS_ULDERIC),
            5 => Some(DROPS_ULDOLAF),
            6 => Some(DROPS_ULDBAELOGSCHEST),
            9 => Some(DROPS_ULDREVELOSH),
            10 => Some(DROPS_ULDIRONAYA),
            13 => Some(DROPS_ULDANCIENTSTONEKEEPER),
            14 => Some(DROPS_ULDGALGANNFIREHAMMER),
            15 => Some(DROPS_ULDTABLETOFWILL),
            16 => Some(DROPS_ULDSHADOWFORGECACHE),
            17 => Some(DROPS_ULDGRIMLOK),
            18 => Some(DROPS_ULDARCHAEDAS),
            22 => Some(DROPS_ULDTRASH),
            _ => None,
        },
        "ZulFarrak" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_ZFANTUSUL),
            3 => Some(DROPS_ZFTHEKATHEMARTYR),
            4 => Some(DROPS_ZFWITCHDOCTORZUMRAH),
            6 => Some(DROPS_ZFNEKRUMGUTCHEWER),
            7 => Some(DROPS_ZFSEZZZIZ),
            8 => Some(DROPS_ZFDUSTWRAITH),
            9 => Some(DROPS_ZFSERGEANTBLY),
            14 => Some(DROPS_ZFSANDFURY),
            15 => Some(DROPS_ZFHYDROMANCERVELRATHA),
            16 => Some(DROPS_ZFGAHZRILLA),
            18 => Some(DROPS_ZFCHIEFUKORZSANDSCALP),
            20 => Some(DROPS_ZFZERILLIS),
            23 => Some(DROPS_ZFTRASH),
            _ => None,
        },
        "Maraudon" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            4 => Some(DROPS_MARAKHANVENG),
            5 => Some(DROPS_MARANOXXION),
            6 => Some(DROPS_MARARAZORLASH),
            7 => Some(DROPS_MARAKHANMARAUDOS),
            8 => Some(DROPS_MARALORDVYLETONGUE),
            9 => Some(DROPS_MARAMESHLOK),
            10 => Some(DROPS_MARACELEBRAS),
            11 => Some(DROPS_MARALANDSLIDE),
            12 => Some(DROPS_MARATINKERERGIZLOCK),
            13 => Some(DROPS_MARAROTGRIP),
            14 => Some(DROPS_MARAPRINCESSTHERADRAS),
            _ => None,
        },
        "TheSunkenTemple" => match line_idx {
            1 => Some(DROPS_VANILLAKEYS),
            4 => Some(DROPS_STBALCONYMINIBOSSES),
            12 => Some(DROPS_STATALALARION),
            13 => Some(DROPS_STSPAWNOFHAKKAR),
            14 => Some(DROPS_STAVATAROFHAKKAR),
            15 => Some(DROPS_STJAMMALAN),
            16 => Some(DROPS_STOGOM),
            18 => Some(DROPS_STDREAMSCYTHE),
            19 => Some(DROPS_STWEAVER),
            20 => Some(DROPS_STMORPHAZ),
            21 => Some(DROPS_STHAZZAS),
            22 => Some(DROPS_STERANIKUS),
            27 => Some(DROPS_STTRASH),
            _ => None,
        },
        "BlackrockDepths" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            1 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_VANILLAKEYS),
            4 => Some(DROPS_BRDLORDROCCOR),
            8 => Some(DROPS_BRDHIGHINTERROGATORGERSTAHN),
            10 => Some(DROPS_BRDANUBSHIAH),
            11 => Some(DROPS_BRDEVISCERATOR),
            12 => Some(DROPS_BRDGOROSH),
            13 => Some(DROPS_BRDGRIZZLE),
            14 => Some(DROPS_BRDHEDRUM),
            15 => Some(DROPS_BRDOKTHOR),
            16 => Some(DROPS_BRDTHELDREN),
            26 => Some(DROPS_BRDHOUNDMASTER),
            29 => Some(DROPS_BRDFORGEWRIGHT),
            30 => Some(DROPS_BRDPYROMANCERLOREGRAIN),
            31 => Some(DROPS_BRDTHEVAULT),
            32 => Some(DROPS_BRDWARDERSTILGISS),
            33 => Some(DROPS_BRDVEREK),
            35 => Some(DROPS_BRDFINEOUSDARKVIRE),
            36 => Some(DROPS_BRDLORDINCENDIUS),
            38 => Some(DROPS_BRDBAELGAR),
            40 => Some(DROPS_BRDGENERALANGERFORGE),
            41 => Some(DROPS_BRDGOLEMLORDARGELMACH),
            44 => Some(DROPS_BRDGUZZLER),
            52 => Some(DROPS_BRDFLAMELASH),
            53 => Some(DROPS_BRDPANZOR),
            56 => Some(DROPS_BRDTOMB),
            57 => Some(DROPS_BRDLYCEUM),
            58 => Some(DROPS_BRDMAGMUS),
            59 => Some(DROPS_BRDEMPERORDAGRANTHAURISSAN),
            60 => Some(DROPS_BRDPRINCESS),
            61 => Some(DROPS_BRDPRINCESS),
            65 => Some(DROPS_BRDPYRON),
            66 => Some(DROPS_BRDBSPLANS),
            68 => Some(DROPS_BRDTRASH),
            _ => None,
        },
        "BlackrockSpireLower" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            7 => Some(DROPS_LBRSPIKE),
            8 => Some(DROPS_LBRSSPIRESTONEBUTCHER),
            9 => Some(DROPS_LBRSOMOKK),
            10 => Some(DROPS_LBRSSPIRESTONEBATTLELORD),
            11 => Some(DROPS_LBRSSPIRESTONELORDMAGUS),
            12 => Some(DROPS_LBRSVOSH),
            15 => Some(DROPS_LBRSVOONE),
            16 => Some(DROPS_LBRSGRAYHOOF),
            20 => Some(DROPS_LBRSHUMANREMAINS),
            21 => Some(DROPS_LBRSGRIMAXE),
            22 => Some(DROPS_LBRSSMOLDERWEB),
            23 => Some(DROPS_LBRSCRYSTALFANG),
            25 => Some(DROPS_LBRSDOOMHOWL),
            26 => Some(DROPS_LBRSZIGRIS),
            27 => Some(DROPS_LBRSHALYCON),
            28 => Some(DROPS_LBRSSLAVENER),
            29 => Some(DROPS_LBRSBASHGUUD),
            30 => Some(DROPS_LBRSWYRMTHALAK),
            31 => Some(DROPS_LBRSFELGUARD),
            33 => Some(DROPS_LBRSTRASH),
            _ => None,
        },
        "DireMaulEast" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            6 => Some(DROPS_DMEPUSILLIN),
            7 => Some(DROPS_DMEZEVRIMTHORNHOOF),
            8 => Some(DROPS_DMEHYDRO),
            9 => Some(DROPS_DMELETHTENDRIS),
            10 => Some(DROPS_DMEPIMGIB),
            12 => Some(DROPS_DMEALZZIN),
            13 => Some(DROPS_DMEISALIEN),
            14 => Some(DROPS_DMESHARD),
            15 => Some(DROPS_DMTOME),
            17 => Some(DROPS_DMETRASH),
            18 => Some(DROPS_DMBOOKS),
            _ => None,
        },
        "DireMaulWest" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            1 => Some(DROPS_VANILLAKEYS),
            6 => Some(DROPS_DMWTENDRISWARPWOOD),
            8 => Some(DROPS_DMWILLYANNARAVENOAK),
            10 => Some(DROPS_DMWMAGISTERKALENDRIS),
            11 => Some(DROPS_DMWTSUZEE),
            12 => Some(DROPS_DMWIMMOLTHAR),
            13 => Some(DROPS_DMWHELNURATH),
            14 => Some(DROPS_DMWPRINCETORTHELDRIN),
            16 => Some(DROPS_DMWREVANCHION),
            23 => Some(DROPS_DMWSHENDRALARPROVISIONER),
            25 => Some(DROPS_DMTOME),
            27 => Some(DROPS_DMWTRASH),
            28 => Some(DROPS_DMBOOKS),
            _ => None,
        },
        "DireMaulNorth" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            1 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_VANILLAKEYS),
            6 => Some(DROPS_DMNGUARDMOLDAR),
            7 => Some(DROPS_DMNSTOMPERKREEG),
            8 => Some(DROPS_DMNGUARDFENGUS),
            9 => Some(DROPS_DMNTHIMBLEJACK),
            10 => Some(DROPS_DMNGUARDSLIPKIK),
            11 => Some(DROPS_DMNCAPTAINKROMCRUSH),
            12 => Some(DROPS_DMNKINGGORDOK),
            13 => Some(DROPS_DMNCHORUSH),
            14 => Some(DROPS_DMNTRIBUTERUN),
            21 => Some(DROPS_DMWSHENDRALARPROVISIONER),
            23 => Some(DROPS_DMTOME),
            25 => Some(DROPS_DMNTRASH),
            26 => Some(DROPS_DMBOOKS),
            _ => None,
        },
        "Scholomance" => match line_idx {
            1 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_VANILLAKEYS),
            3 => Some(DROPS_SCHOLOBLOOD),
            4 => Some(DROPS_VANILLAKEYS),
            5 => Some(DROPS_VANILLAKEYS),
            9 => Some(DROPS_SCHOLOBLOOD),
            11 => Some(DROPS_SCHOLOKIRTONOSTHEHERALD),
            12 => Some(DROPS_SCHOLOJANDICEBAROV),
            15 => Some(DROPS_SCHOLOLORDBLACKWOOD),
            16 => Some(DROPS_SCHOLORATTLEGORE),
            17 => Some(DROPS_SCHOLODEATHKNIGHT),
            18 => Some(DROPS_SCHOLOMARDUK),
            19 => Some(DROPS_SCHOLOVECTUS),
            20 => Some(DROPS_SCHOLORASFROSTWHISPER),
            22 => Some(DROPS_SCHOLOKORMOK),
            23 => Some(DROPS_SCHOLOINSTRUCTORMALICIA),
            24 => Some(DROPS_SCHOLODOCTORTHEOLENKRASTINOV),
            25 => Some(DROPS_SCHOLOLOREKEEPERPOLKELT),
            26 => Some(DROPS_SCHOLOTHERAVENIAN),
            27 => Some(DROPS_SCHOLOLORDALEXEIBAROV),
            29 => Some(DROPS_SCHOLOLADYILLUCIABAROV),
            30 => Some(DROPS_SCHOLODARKMASTERGANDLING),
            35 => Some(DROPS_SCHOLOTRASH),
            _ => None,
        },
        "Stratholme" => match line_idx {
            1 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_VANILLAKEYS),
            3 => Some(DROPS_STRATSTRATHOLMECOURIER),
            4 => Some(DROPS_VANILLAKEYS),
            7 => Some(DROPS_STRATSKULL),
            8 => Some(DROPS_STRATSTRATHOLMECOURIER),
            9 => Some(DROPS_STRATFRASSIABI),
            10 => Some(DROPS_STRATATIESH),
            11 => Some(DROPS_STRATBALZAPHON),
            12 => Some(DROPS_STRATHEARTHSINGERFORRESTEN),
            13 => Some(DROPS_STRATTHEUNFORGIVEN),
            15 => Some(DROPS_STRATTIMMYTHECRUEL),
            17 => Some(DROPS_STRATMALORSSTRONGBOX),
            18 => Some(DROPS_STRATCRIMSONHAMMERSMITH),
            19 => Some(DROPS_STRATBSPLANSSERENITY),
            20 => Some(DROPS_STRATCANNONMASTERWILLEY),
            21 => Some(DROPS_STRATARCHIVISTGALFORD),
            23 => Some(DROPS_STRATBALNAZZAR),
            24 => Some(DROPS_STRATSOTHOSJARIEN),
            25 => Some(DROPS_STRATMAGISTRATEBARTHILAS),
            27 => Some(DROPS_STRATSTONESPINE),
            28 => Some(DROPS_STRATBARONESSANASTARI),
            29 => Some(DROPS_STRATBLACKGUARDSWORDSMITH),
            30 => Some(DROPS_STRATBSPLANSCORRUPTION),
            31 => Some(DROPS_STRATNERUBENKAN),
            32 => Some(DROPS_STRATMALEKITHEPALLID),
            33 => Some(DROPS_STRATRAMSTEINTHEGORGER),
            34 => Some(DROPS_STRATBARONRIVENDARE),
            42 => Some(DROPS_STRATPOSTMASTER),
            44 => Some(DROPS_STRATTRASH),
            _ => None,
        },
        "BlackrockSpireUpper" => match line_idx {
            0 => Some(DROPS_VANILLAKEYS),
            1 => Some(DROPS_VANILLAKEYS),
            5 => Some(DROPS_UBRSEMBERSEER),
            6 => Some(DROPS_UBRSSOLAKAR),
            7 => Some(DROPS_UBRSFLAME),
            10 => Some(DROPS_UBRSRUNEWATCHER),
            11 => Some(DROPS_UBRSANVILCRACK),
            12 => Some(DROPS_UBRSREND),
            13 => Some(DROPS_UBRSGYTH),
            15 => Some(DROPS_UBRSBEAST),
            16 => Some(DROPS_UBRSVALTHALAK),
            18 => Some(DROPS_UBRSDRAKKISATH),
            22 => Some(DROPS_UBRSTRASH),
            _ => None,
        },
        "ZulGurub" => match line_idx {
            1 => Some(DROPS_VANILLAKEYS),
            2 => Some(DROPS_VANILLAKEYS),
            5 => Some(DROPS_ZGVENOXIS),
            7 => Some(DROPS_ZGMARLI),
            15 => Some(DROPS_ZGGAHZRANKA),
            16 => Some(DROPS_ZGTHEKAL),
            19 => Some(DROPS_ZGARLOKK),
            20 => Some(DROPS_ZGJINDO),
            21 => Some(DROPS_ZGHAKKAR),
            25 => Some(DROPS_ZGTRASH1),
            _ => None,
        },
        "TheRuinsofAhnQiraj" => match line_idx {
            2 => Some(DROPS_AQ20KURINNAXX),
            3 => Some(DROPS_AQ20ANDOROV),
            5 => Some(DROPS_AQ20RAJAXX),
            6 => Some(DROPS_AQ20CAPTAIN),
            7 => Some(DROPS_AQ20CAPTAIN),
            8 => Some(DROPS_AQ20CAPTAIN),
            9 => Some(DROPS_AQ20CAPTAIN),
            10 => Some(DROPS_AQ20CAPTAIN),
            11 => Some(DROPS_AQ20CAPTAIN),
            12 => Some(DROPS_AQ20CAPTAIN),
            13 => Some(DROPS_AQ20MOAM),
            14 => Some(DROPS_AQ20BURU),
            15 => Some(DROPS_AQ20AYAMISS),
            16 => Some(DROPS_AQ20OSSIRIAN),
            19 => Some(DROPS_AQ20TRASH),
            20 => Some(DROPS_AQ20CLASSBOOKS),
            21 => Some(DROPS_AQENCHANTS),
            _ => None,
        },
        "OnyxiasLair" => match line_idx {
            1 => Some(DROPS_VANILLAKEYS),
            5 => Some(DROPS_ONYXIA),
            _ => None,
        },
        "MoltenCore" => match line_idx {
            2 => Some(DROPS_VANILLAKEYS),
            3 => Some(DROPS_VANILLAKEYS),
            5 => Some(DROPS_MCLUCIFRON),
            6 => Some(DROPS_MCMAGMADAR),
            7 => Some(DROPS_MCGEHENNAS),
            8 => Some(DROPS_MCGARR),
            9 => Some(DROPS_MCSHAZZRAH),
            10 => Some(DROPS_MCGEDDON),
            11 => Some(DROPS_MCGOLEMAGG),
            12 => Some(DROPS_MCSULFURON),
            13 => Some(DROPS_MCMAJORDOMO),
            14 => Some(DROPS_MCRAGNAROS),
            16 => Some(DROPS_MCTRASHMOBS),
            17 => Some(DROPS_MCRANDOMBOSSDROPS),
            _ => None,
        },
        "BlackwingLair" => match line_idx {
            4 => Some(DROPS_BWLRAZORGORE),
            5 => Some(DROPS_BWLVAELASTRASZ),
            6 => Some(DROPS_BWLLASHLAYER),
            7 => Some(DROPS_BWLFIREMAW),
            9 => Some(DROPS_BWLEBONROC),
            10 => Some(DROPS_BWLFLAMEGOR),
            11 => Some(DROPS_BWLCHROMAGGUS),
            12 => Some(DROPS_BWLNEFARIAN),
            16 => Some(DROPS_BWLTRASHMOBS),
            _ => None,
        },
        "TheTempleofAhnQiraj" => match line_idx {
            14 => Some(DROPS_AQ40OURO),
            15 => Some(DROPS_AQ40CTHUN),
            23 => Some(DROPS_AQ40TRASH1),
            24 => Some(DROPS_AQENCHANTS),
            26 => Some(DROPS_AQOPENING),
            _ => None,
        },
        "Naxxramas" => match line_idx {
            6 => Some(DROPS_NAXPATCHWERK),
            7 => Some(DROPS_NAXGROBBULUS),
            8 => Some(DROPS_NAXGLUTH),
            9 => Some(DROPS_NAXTHADDIUS),
            11 => Some(DROPS_NAXANUBREKHAN),
            12 => Some(DROPS_NAXGRANDWIDOWFAERLINA),
            13 => Some(DROPS_NAXMAEXXNA),
            15 => Some(DROPS_NAXNOTHTHEPLAGUEBRINGER),
            16 => Some(DROPS_NAXHEIGANTHEUNCLEAN),
            17 => Some(DROPS_NAXLOATHEB),
            19 => Some(DROPS_NAXINSTRUCTORRAZUVIOUS),
            20 => Some(DROPS_NAXGOTHIKTHEHARVESTER),
            21 => Some(DROPS_NAXTHEFOURHORSEMEN),
            26 => Some(DROPS_NAXOMARION),
            29 => Some(DROPS_NAXSAPPHIRON),
            30 => Some(DROPS_NAXKELTHUZARD),
            32 => Some(DROPS_NAXTRASH),
            _ => None,
        },
        _ => None,
    }
}

