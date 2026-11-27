//! Baked achievement catalog (from tools/achievements/bake-client-data.py).
//! Do not edit by hand — regenerate from gen-achievements.build().

#[derive(Clone, Copy, Debug)]
pub struct AchCat { pub id: u32, pub zh: &'static str }

/// Left-rail categories; id 0 is the overview pane.
pub const ACH_CATS: &[AchCat] = &[
    AchCat { id: 0, zh: "总览" },
    AchCat { id: 1, zh: "综合" },
    AchCat { id: 3, zh: "探索" },
    AchCat { id: 4, zh: "地下城与副本" },
    AchCat { id: 5, zh: "轶事" },
    AchCat { id: 6, zh: "旅程" },
];

#[derive(Clone, Copy, Debug)]
pub struct AchCrit { pub id: u32, pub value: u32, pub zh: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct AchRow {
    pub id: u32,
    pub category: u32,
    pub points: u32,
    pub zh: &'static str,
    pub dzh: &'static str,
    pub icon: &'static str,
    pub criteria: &'static [AchCrit],
}

static CRIT_1001: &[AchCrit] = &[
    AchCrit { id: 100101, value: 10, zh: "达到10级" },
];

static CRIT_1002: &[AchCrit] = &[
    AchCrit { id: 100201, value: 20, zh: "达到20级" },
];

static CRIT_1003: &[AchCrit] = &[
    AchCrit { id: 100301, value: 30, zh: "达到30级" },
];

static CRIT_1004: &[AchCrit] = &[
    AchCrit { id: 100401, value: 40, zh: "达到40级" },
];

static CRIT_1005: &[AchCrit] = &[
    AchCrit { id: 100501, value: 50, zh: "达到50级" },
];

static CRIT_1006: &[AchCrit] = &[
    AchCrit { id: 100601, value: 60, zh: "达到60级" },
];

static CRIT_30036: &[AchCrit] = &[
    AchCrit { id: 3003601, value: 1, zh: "冰风岗" },
    AchCrit { id: 3003602, value: 1, zh: "考兰之匕" },
    AchCrit { id: 3003603, value: 1, zh: "破碎岭城堡" },
    AchCrit { id: 3003604, value: 1, zh: "达拉然" },
    AchCrit { id: 3003605, value: 1, zh: "达伦德农场" },
    AchCrit { id: 3003606, value: 1, zh: "绞刑场" },
    AchCrit { id: 3003607, value: 1, zh: "加文高地" },
    AchCrit { id: 3003608, value: 1, zh: "无草洞" },
    AchCrit { id: 3003609, value: 1, zh: "洛丹米尔收容所" },
    AchCrit { id: 3003610, value: 1, zh: "雾气湖岸" },
    AchCrit { id: 3003611, value: 1, zh: "奥特兰克废墟" },
    AchCrit { id: 3003612, value: 1, zh: "索菲亚高地" },
    AchCrit { id: 3003613, value: 1, zh: "斯坦恩布莱德" },
    AchCrit { id: 3003614, value: 1, zh: "山头营地" },
    AchCrit { id: 3003615, value: 1, zh: "高地" },
];

static CRIT_30045: &[AchCrit] = &[
    AchCrit { id: 3004501, value: 1, zh: "博德戈尔" },
    AchCrit { id: 3004502, value: 1, zh: "石拳大厅" },
    AchCrit { id: 3004503, value: 1, zh: "东部禁锢法阵" },
    AchCrit { id: 3004504, value: 1, zh: "内禁锢法阵" },
    AchCrit { id: 3004505, value: 1, zh: "外禁锢法阵" },
    AchCrit { id: 3004506, value: 1, zh: "西部禁锢法阵" },
    AchCrit { id: 3004507, value: 1, zh: "达比雷农场" },
    AchCrit { id: 3004508, value: 1, zh: "法迪尔海湾" },
    AchCrit { id: 3004509, value: 1, zh: "格沙克农场" },
    AchCrit { id: 3004510, value: 1, zh: "落锤镇" },
    AchCrit { id: 3004511, value: 1, zh: "诺斯弗德农场" },
    AchCrit { id: 3004512, value: 1, zh: "避难谷地" },
    AchCrit { id: 3004513, value: 1, zh: "激流堡" },
    AchCrit { id: 3004514, value: 1, zh: "萨多尔大桥" },
    AchCrit { id: 3004515, value: 1, zh: "索拉丁之墙" },
    AchCrit { id: 3004516, value: 1, zh: "枯木村" },
];

static CRIT_30003: &[AchCrit] = &[
    AchCrit { id: 3000301, value: 1, zh: "埃格蒙德的营地" },
    AchCrit { id: 3000302, value: 1, zh: "苦痛堡垒" },
    AchCrit { id: 3000303, value: 1, zh: "圣者之陵" },
    AchCrit { id: 3000304, value: 1, zh: "博夫营地" },
    AchCrit { id: 3000305, value: 1, zh: "卡格营地" },
    AchCrit { id: 3000306, value: 1, zh: "柯什营地" },
    AchCrit { id: 3000307, value: 1, zh: "尘风峡谷" },
    AchCrit { id: 3000308, value: 1, zh: "铁趾挖掘场" },
    AchCrit { id: 3000309, value: 1, zh: "卡加斯" },
    AchCrit { id: 3000310, value: 1, zh: "莱瑟罗峡谷" },
    AchCrit { id: 3000311, value: 1, zh: "雾气平原" },
    AchCrit { id: 3000312, value: 1, zh: "漫尘盆地" },
    AchCrit { id: 3000313, value: 1, zh: "造物者遗迹" },
    AchCrit { id: 3000314, value: 1, zh: "巨牙谷" },
];

static CRIT_30004: &[AchCrit] = &[
    AchCrit { id: 3000401, value: 1, zh: "风暴祭坛" },
    AchCrit { id: 3000402, value: 1, zh: "巨槌要塞" },
    AchCrit { id: 3000403, value: 1, zh: "巨槌岗哨" },
    AchCrit { id: 3000404, value: 1, zh: "要塞军械库" },
    AchCrit { id: 3000405, value: 1, zh: "守望堡" },
    AchCrit { id: 3000406, value: 1, zh: "污染者高地" },
    AchCrit { id: 3000407, value: 1, zh: "盘蛇谷" },
    AchCrit { id: 3000408, value: 1, zh: "黑暗之门" },
    AchCrit { id: 3000409, value: 1, zh: "腐烂之痕" },
];

static CRIT_30046: &[AchCrit] = &[
    AchCrit { id: 3004601, value: 1, zh: "风暴祭坛" },
    AchCrit { id: 3004602, value: 1, zh: "黑石山" },
    AchCrit { id: 3004603, value: 1, zh: "黑石小径" },
    AchCrit { id: 3004604, value: 1, zh: "黑石要塞" },
    AchCrit { id: 3004605, value: 1, zh: "德拉考达尔" },
    AchCrit { id: 3004606, value: 1, zh: "巨槌石" },
    AchCrit { id: 3004607, value: 1, zh: "摩根的岗哨" },
    AchCrit { id: 3004608, value: 1, zh: "索瑞森废墟" },
    AchCrit { id: 3004609, value: 1, zh: "龙翼小径" },
    AchCrit { id: 3004610, value: 1, zh: "灰烬之柱" },
];

static CRIT_30041: &[AchCrit] = &[
    AchCrit { id: 3004101, value: 1, zh: "死者十字" },
    AchCrit { id: 3004102, value: 1, zh: "卡拉赞" },
    AchCrit { id: 3004103, value: 1, zh: "罪恶谷" },
];

static CRIT_30001: &[AchCrit] = &[
    AchCrit { id: 3000101, value: 1, zh: "冻石农场" },
    AchCrit { id: 3000102, value: 1, zh: "烈酒村" },
    AchCrit { id: 3000103, value: 1, zh: "寒风峡谷" },
    AchCrit { id: 3000104, value: 1, zh: "寒脊山小径" },
    AchCrit { id: 3000105, value: 1, zh: "寒脊山谷" },
    AchCrit { id: 3000106, value: 1, zh: "霜鬃巨魔要塞" },
    AchCrit { id: 3000107, value: 1, zh: "铁炉堡大门" },
    AchCrit { id: 3000108, value: 1, zh: "诺莫瑞根" },
    AchCrit { id: 3000109, value: 1, zh: "古博拉采掘场" },
    AchCrit { id: 3000110, value: 1, zh: "盔枕湖" },
    AchCrit { id: 3000111, value: 1, zh: "涌冰湖" },
    AchCrit { id: 3000112, value: 1, zh: "卡拉诺斯" },
    AchCrit { id: 3000113, value: 1, zh: "雾松避难所" },
    AchCrit { id: 3000114, value: 1, zh: "北门哨岗" },
    AchCrit { id: 3000115, value: 1, zh: "闪光岭" },
    AchCrit { id: 3000116, value: 1, zh: "南门哨岗" },
    AchCrit { id: 3000117, value: 1, zh: "灰色洞穴" },
    AchCrit { id: 3000118, value: 1, zh: "冻土岭" },
];

static CRIT_30010: &[AchCrit] = &[
    AchCrit { id: 3001001, value: 1, zh: "腐草农场" },
    AchCrit { id: 3001002, value: 1, zh: "阳光树林" },
    AchCrit { id: 3001003, value: 1, zh: "夜色镇" },
    AchCrit { id: 3001004, value: 1, zh: "密斯特曼托庄园" },
    AchCrit { id: 3001005, value: 1, zh: "乌鸦岭" },
    AchCrit { id: 3001006, value: 1, zh: "乌鸦岭墓地" },
    AchCrit { id: 3001007, value: 1, zh: "暗色河滩" },
    AchCrit { id: 3001008, value: 1, zh: "寂静河岸" },
    AchCrit { id: 3001009, value: 1, zh: "烂果园" },
    AchCrit { id: 3001010, value: 1, zh: "约根农场" },
    AchCrit { id: 3001011, value: 1, zh: "静谧花园墓场" },
    AchCrit { id: 3001012, value: 1, zh: "黎明森林" },
    AchCrit { id: 3001013, value: 1, zh: "沃古尔食人魔山" },
];

static CRIT_30139: &[AchCrit] = &[
    AchCrit { id: 3013901, value: 1, zh: "黑木湖" },
    AchCrit { id: 3013902, value: 1, zh: "考林路口" },
    AchCrit { id: 3013903, value: 1, zh: "皇冠哨塔" },
    AchCrit { id: 3013904, value: 1, zh: "达隆郡" },
    AchCrit { id: 3013905, value: 1, zh: "东墙哨塔" },
    AchCrit { id: 3013906, value: 1, zh: "米雷达尔湖" },
    AchCrit { id: 3013907, value: 1, zh: "圣光之愿礼拜堂" },
    AchCrit { id: 3013908, value: 1, zh: "北谷" },
    AchCrit { id: 3013909, value: 1, zh: "北地哨塔" },
    AchCrit { id: 3013910, value: 1, zh: "瘟疫之痕" },
    AchCrit { id: 3013911, value: 1, zh: "病木林" },
    AchCrit { id: 3013912, value: 1, zh: "奎尔林斯小屋" },
    AchCrit { id: 3013913, value: 1, zh: "斯坦索姆" },
    AchCrit { id: 3013914, value: 1, zh: "恐惧谷" },
    AchCrit { id: 3013915, value: 1, zh: "蘑菇谷" },
    AchCrit { id: 3013916, value: 1, zh: "魔刃之痕" },
    AchCrit { id: 3013917, value: 1, zh: "玛瑞斯农场" },
    AchCrit { id: 3013918, value: 1, zh: "剧毒林地" },
    AchCrit { id: 3013919, value: 1, zh: "墓室" },
    AchCrit { id: 3013920, value: 1, zh: "索多里尔河" },
    AchCrit { id: 3013921, value: 1, zh: "提尔之手" },
    AchCrit { id: 3013922, value: 1, zh: "祖玛沙尔" },
];

static CRIT_30012: &[AchCrit] = &[
    AchCrit { id: 3001201, value: 1, zh: "布莱克威尔南瓜田" },
    AchCrit { id: 3001202, value: 1, zh: "水晶湖" },
    AchCrit { id: 3001203, value: 1, zh: "东谷伐木场" },
    AchCrit { id: 3001204, value: 1, zh: "法戈第矿洞" },
    AchCrit { id: 3001205, value: 1, zh: "林边空地" },
    AchCrit { id: 3001206, value: 1, zh: "闪金镇" },
    AchCrit { id: 3001207, value: 1, zh: "杰罗德码头" },
    AchCrit { id: 3001208, value: 1, zh: "北郡山谷" },
    AchCrit { id: 3001209, value: 1, zh: "山巅之塔" },
    AchCrit { id: 3001210, value: 1, zh: "石碑湖" },
    AchCrit { id: 3001211, value: 1, zh: "暴风城" },
    AchCrit { id: 3001212, value: 1, zh: "阿祖拉之塔" },
];

static CRIT_30267: &[AchCrit] = &[
    AchCrit { id: 3026701, value: 1, zh: "碧玉矿洞" },
    AchCrit { id: 3026702, value: 1, zh: "达隆山" },
    AchCrit { id: 3026703, value: 1, zh: "丹加洛克" },
    AchCrit { id: 3026704, value: 1, zh: "敦霍尔德城堡" },
    AchCrit { id: 3026705, value: 1, zh: "东部海滩" },
    AchCrit { id: 3026706, value: 1, zh: "希尔斯布莱德农场" },
    AchCrit { id: 3026707, value: 1, zh: "奈杉德哨岗" },
    AchCrit { id: 3026708, value: 1, zh: "赎罪岛" },
    AchCrit { id: 3026709, value: 1, zh: "南点哨塔" },
    AchCrit { id: 3026710, value: 1, zh: "南海镇" },
    AchCrit { id: 3026711, value: 1, zh: "塔伦米尔" },
    AchCrit { id: 3026712, value: 1, zh: "西部海岸" },
];

static CRIT_30038: &[AchCrit] = &[
    AchCrit { id: 3003801, value: 1, zh: "灰爪山" },
    AchCrit { id: 3003802, value: 1, zh: "铁环挖掘场" },
    AchCrit { id: 3003803, value: 1, zh: "莫格罗什要塞" },
    AchCrit { id: 3003804, value: 1, zh: "北门小径" },
    AchCrit { id: 3003805, value: 1, zh: "银泉矿洞" },
    AchCrit { id: 3003806, value: 1, zh: "碎石怪之谷" },
    AchCrit { id: 3003807, value: 1, zh: "巨石水坝" },
    AchCrit { id: 3003808, value: 1, zh: "旅行者营地" },
    AchCrit { id: 3003809, value: 1, zh: "洛克湖" },
    AchCrit { id: 3003810, value: 1, zh: "塞尔萨玛" },
    AchCrit { id: 3003811, value: 1, zh: "国王谷" },
];

static CRIT_30044: &[AchCrit] = &[
    AchCrit { id: 3004401, value: 1, zh: "奥瑟尔伐木场" },
    AchCrit { id: 3004402, value: 1, zh: "加拉德尔山谷" },
    AchCrit { id: 3004403, value: 1, zh: "止水湖" },
    AchCrit { id: 3004404, value: 1, zh: "湖边大道" },
    AchCrit { id: 3004405, value: 1, zh: "湖畔镇" },
    AchCrit { id: 3004406, value: 1, zh: "赤脊峡谷" },
    AchCrit { id: 3004407, value: 1, zh: "撕裂者营地" },
    AchCrit { id: 3004408, value: 1, zh: "撕裂者山谷" },
    AchCrit { id: 3004409, value: 1, zh: "石堡" },
    AchCrit { id: 3004410, value: 1, zh: "石堡瀑布" },
    AchCrit { id: 3004411, value: 1, zh: "三角路口" },
];

static CRIT_30051: &[AchCrit] = &[
    AchCrit { id: 3005101, value: 1, zh: "黑炭谷" },
    AchCrit { id: 3005102, value: 1, zh: "尘火谷" },
    AchCrit { id: 3005103, value: 1, zh: "观火岭" },
    AchCrit { id: 3005104, value: 1, zh: "煤渣挖掘场" },
    AchCrit { id: 3005105, value: 1, zh: "制皮匠营地" },
    AchCrit { id: 3005106, value: 1, zh: "大熔炉" },
    AchCrit { id: 3005107, value: 1, zh: "灰烬之海" },
];

static CRIT_30130: &[AchCrit] = &[
    AchCrit { id: 3013001, value: 1, zh: "安伯米尔" },
    AchCrit { id: 3013002, value: 1, zh: "博伦的巢穴" },
    AchCrit { id: 3013003, value: 1, zh: "埃利姆矿洞" },
    AchCrit { id: 3013004, value: 1, zh: "芬里斯岛" },
    AchCrit { id: 3013005, value: 1, zh: "玛尔丁果园" },
    AchCrit { id: 3013006, value: 1, zh: "北流谷" },
    AchCrit { id: 3013007, value: 1, zh: "奥森农场" },
    AchCrit { id: 3013008, value: 1, zh: "焚木村" },
    AchCrit { id: 3013009, value: 1, zh: "影牙城堡" },
    AchCrit { id: 3013010, value: 1, zh: "亡者农场" },
    AchCrit { id: 3013011, value: 1, zh: "破旧渡口" },
    AchCrit { id: 3013012, value: 1, zh: "格雷迈恩之墙" },
    AchCrit { id: 3013013, value: 1, zh: "瑟伯切尔" },
    AchCrit { id: 3013014, value: 1, zh: "闪光湖岸" },
    AchCrit { id: 3013015, value: 1, zh: "粘丝洞" },
];

static CRIT_30033: &[AchCrit] = &[
    AchCrit { id: 3003301, value: 1, zh: "巴拉尔废墟" },
    AchCrit { id: 3003302, value: 1, zh: "巴里亚曼废墟" },
    AchCrit { id: 3003303, value: 1, zh: "血帆营地" },
    AchCrit { id: 3003304, value: 1, zh: "藏宝海湾" },
    AchCrit { id: 3003305, value: 1, zh: "水晶矿洞" },
    AchCrit { id: 3003306, value: 1, zh: "格罗姆高营地" },
    AchCrit { id: 3003307, value: 1, zh: "古拉巴什竞技场" },
    AchCrit { id: 3003308, value: 1, zh: "哈圭罗岛" },
    AchCrit { id: 3003309, value: 1, zh: "卡莱废墟" },
    AchCrit { id: 3003310, value: 1, zh: "库尔森的营地" },
    AchCrit { id: 3003311, value: 1, zh: "纳菲瑞提湖" },
    AchCrit { id: 3003312, value: 1, zh: "薄雾谷" },
    AchCrit { id: 3003313, value: 1, zh: "米扎废墟" },
    AchCrit { id: 3003314, value: 1, zh: "莫什奥格食人魔山" },
    AchCrit { id: 3003315, value: 1, zh: "纳克迈尼圣泉" },
    AchCrit { id: 3003316, value: 1, zh: "奈辛瓦里远征队营地" },
    AchCrit { id: 3003317, value: 1, zh: "反抗军营地" },
    AchCrit { id: 3003318, value: 1, zh: "阿博拉兹废墟" },
    AchCrit { id: 3003319, value: 1, zh: "朱布瓦尔废墟" },
    AchCrit { id: 3003320, value: 1, zh: "祖昆达废墟" },
    AchCrit { id: 3003321, value: 1, zh: "祖玛维废墟" },
    AchCrit { id: 3003322, value: 1, zh: "暗礁海" },
    AchCrit { id: 3003323, value: 1, zh: "风险投资公司营地" },
    AchCrit { id: 3003324, value: 1, zh: "蛮荒海岸" },
    AchCrit { id: 3003325, value: 1, zh: "赞塔加废墟" },
    AchCrit { id: 3003326, value: 1, zh: "祖尔格拉布" },
    AchCrit { id: 3003327, value: 1, zh: "祖丹亚废墟" },
];

static CRIT_30008: &[AchCrit] = &[
    AchCrit { id: 3000801, value: 1, zh: "农田避难所" },
    AchCrit { id: 3000802, value: 1, zh: "伊萨里奥斯的洞穴" },
    AchCrit { id: 3000803, value: 1, zh: "芦苇海滩" },
    AchCrit { id: 3000804, value: 1, zh: "迷雾谷" },
    AchCrit { id: 3000805, value: 1, zh: "泪水之池" },
    AchCrit { id: 3000806, value: 1, zh: "忧伤湿地" },
    AchCrit { id: 3000807, value: 1, zh: "断矛路口" },
    AchCrit { id: 3000808, value: 1, zh: "雄鹿沼泽" },
    AchCrit { id: 3000809, value: 1, zh: "斯通纳德" },
    AchCrit { id: 3000810, value: 1, zh: "避难营" },
    AchCrit { id: 3000811, value: 1, zh: "流沙泥潭" },
];

static CRIT_30047: &[AchCrit] = &[
    AchCrit { id: 3004701, value: 1, zh: "鹰巢山" },
    AchCrit { id: 3004702, value: 1, zh: "亚戈瓦萨" },
    AchCrit { id: 3004703, value: 1, zh: "西利瓦萨" },
    AchCrit { id: 3004704, value: 1, zh: "辛萨罗" },
    AchCrit { id: 3004705, value: 1, zh: "毒雾峡谷" },
    AchCrit { id: 3004706, value: 1, zh: "奎尔丹尼小屋" },
    AchCrit { id: 3004707, value: 1, zh: "瑟拉丹" },
    AchCrit { id: 3004708, value: 1, zh: "沙德拉洛" },
    AchCrit { id: 3004709, value: 1, zh: "沙尔瓦萨" },
    AchCrit { id: 3004710, value: 1, zh: "隐匿石" },
    AchCrit { id: 3004711, value: 1, zh: "祖尔祭坛" },
    AchCrit { id: 3004712, value: 1, zh: "爬虫废墟" },
    AchCrit { id: 3004713, value: 1, zh: "望海崖" },
    AchCrit { id: 3004714, value: 1, zh: "瓦罗温湖" },
];

static CRIT_30085: &[AchCrit] = &[
    AchCrit { id: 3008501, value: 1, zh: "阿加曼德磨坊" },
    AchCrit { id: 3008502, value: 1, zh: "巴尼尔农场" },
    AchCrit { id: 3008503, value: 1, zh: "澈水湖" },
    AchCrit { id: 3008504, value: 1, zh: "布瑞尔" },
    AchCrit { id: 3008505, value: 1, zh: "炉灰庄园" },
    AchCrit { id: 3008506, value: 1, zh: "十字军前哨" },
    AchCrit { id: 3008507, value: 1, zh: "丧钟镇" },
    AchCrit { id: 3008508, value: 1, zh: "加伦鬼屋" },
    AchCrit { id: 3008509, value: 1, zh: "噩梦谷" },
    AchCrit { id: 3008510, value: 1, zh: "血色十字军哨岗" },
    AchCrit { id: 3008511, value: 1, zh: "索利丹农场" },
    AchCrit { id: 3008512, value: 1, zh: "静水池" },
    AchCrit { id: 3008513, value: 1, zh: "亡灵壁垒" },
    AchCrit { id: 3008514, value: 1, zh: "幽暗城" },
    AchCrit { id: 3008515, value: 1, zh: "毒蛛峡谷" },
    AchCrit { id: 3008516, value: 1, zh: "耳语花园" },
];

static CRIT_30028: &[AchCrit] = &[
    AchCrit { id: 3002801, value: 1, zh: "凯尔达隆" },
    AchCrit { id: 3002802, value: 1, zh: "达尔松之泪" },
    AchCrit { id: 3002803, value: 1, zh: "达隆米尔湖" },
    AchCrit { id: 3002804, value: 1, zh: "费尔斯通农场" },
    AchCrit { id: 3002805, value: 1, zh: "盖罗恩农场" },
    AchCrit { id: 3002806, value: 1, zh: "壁炉谷" },
    AchCrit { id: 3002807, value: 1, zh: "北山伐木场" },
    AchCrit { id: 3002808, value: 1, zh: "安多哈尔废墟" },
    AchCrit { id: 3002809, value: 1, zh: "悔恨岭" },
    AchCrit { id: 3002810, value: 1, zh: "亡灵壁垒" },
    AchCrit { id: 3002811, value: 1, zh: "哭泣之洞" },
    AchCrit { id: 3002812, value: 1, zh: "嚎哭鬼屋" },
    AchCrit { id: 3002813, value: 1, zh: "索多里尔河" },
];

static CRIT_30040: &[AchCrit] = &[
    AchCrit { id: 3004001, value: 1, zh: "阿历克斯顿农场" },
    AchCrit { id: 3004002, value: 1, zh: "迪蒙特荒野" },
    AchCrit { id: 3004003, value: 1, zh: "法布隆南瓜农场" },
    AchCrit { id: 3004004, value: 1, zh: "金海岸矿洞" },
    AchCrit { id: 3004005, value: 1, zh: "詹戈洛德矿洞" },
    AchCrit { id: 3004006, value: 1, zh: "月溪镇" },
    AchCrit { id: 3004007, value: 1, zh: "萨丁农场" },
    AchCrit { id: 3004008, value: 1, zh: "哨兵岭" },
    AchCrit { id: 3004009, value: 1, zh: "匕首岭" },
    AchCrit { id: 3004010, value: 1, zh: "死亡农地" },
    AchCrit { id: 3004011, value: 1, zh: "尘埃平原" },
    AchCrit { id: 3004012, value: 1, zh: "贾森农场" },
    AchCrit { id: 3004013, value: 1, zh: "摩尔森农场" },
    AchCrit { id: 3004014, value: 1, zh: "西部荒野灯塔" },
];

static CRIT_30011: &[AchCrit] = &[
    AchCrit { id: 3001101, value: 1, zh: "怒牙营地" },
    AchCrit { id: 3001102, value: 1, zh: "黑水沼泽" },
    AchCrit { id: 3001103, value: 1, zh: "蓝腮沼泽" },
    AchCrit { id: 3001104, value: 1, zh: "恶铁岭" },
    AchCrit { id: 3001105, value: 1, zh: "龙喉大门" },
    AchCrit { id: 3001106, value: 1, zh: "丹莫德" },
    AchCrit { id: 3001107, value: 1, zh: "铁须之墓" },
    AchCrit { id: 3001108, value: 1, zh: "米奈希尔港" },
    AchCrit { id: 3001109, value: 1, zh: "藓皮沼泽" },
    AchCrit { id: 3001110, value: 1, zh: "恐龙岭" },
    AchCrit { id: 3001111, value: 1, zh: "盐沫沼泽" },
    AchCrit { id: 3001112, value: 1, zh: "日落沼泽" },
    AchCrit { id: 3001113, value: 1, zh: "绿带草地" },
    AchCrit { id: 3001114, value: 1, zh: "瑟根石" },
    AchCrit { id: 3001115, value: 1, zh: "维尔加挖掘场" },
];

static CRIT_30331: &[AchCrit] = &[
    AchCrit { id: 3033101, value: 1, zh: "阿斯特兰纳" },
    AchCrit { id: 3033102, value: 1, zh: "大树荫" },
    AchCrit { id: 3033103, value: 1, zh: "坠星湖" },
    AchCrit { id: 3033104, value: 1, zh: "冥火岭" },
    AchCrit { id: 3033105, value: 1, zh: "火痕神殿" },
    AchCrit { id: 3033106, value: 1, zh: "伊瑞斯湖" },
    AchCrit { id: 3033107, value: 1, zh: "法拉希姆湖" },
    AchCrit { id: 3033108, value: 1, zh: "迈斯特拉岗哨" },
    AchCrit { id: 3033109, value: 1, zh: "密斯特拉湖" },
    AchCrit { id: 3033110, value: 1, zh: "夜道谷" },
    AchCrit { id: 3033111, value: 1, zh: "林中树居" },
    AchCrit { id: 3033112, value: 1, zh: "萨提纳尔" },
    AchCrit { id: 3033113, value: 1, zh: "狼嚎谷" },
    AchCrit { id: 3033114, value: 1, zh: "星尘废墟" },
    AchCrit { id: 3033115, value: 1, zh: "艾森娜神殿" },
    AchCrit { id: 3033116, value: 1, zh: "佐拉姆海岸" },
    AchCrit { id: 3033117, value: 1, zh: "蓟皮村" },
    AchCrit { id: 3033118, value: 1, zh: "战歌伐木营地" },
];

static CRIT_30016: &[AchCrit] = &[
    AchCrit { id: 3001601, value: 1, zh: "风暴海湾" },
    AchCrit { id: 3001602, value: 1, zh: "痛苦海岸" },
    AchCrit { id: 3001603, value: 1, zh: "凄凉山" },
    AchCrit { id: 3001604, value: 1, zh: "哈达尔营地" },
    AchCrit { id: 3001605, value: 1, zh: "锯齿暗礁" },
    AchCrit { id: 3001606, value: 1, zh: "门纳尔湖" },
    AchCrit { id: 3001607, value: 1, zh: "雷加什营地" },
    AchCrit { id: 3001608, value: 1, zh: "拉文凯斯雕像" },
    AchCrit { id: 3001609, value: 1, zh: "埃达拉斯废墟" },
    AchCrit { id: 3001610, value: 1, zh: "影歌神殿" },
    AchCrit { id: 3001611, value: 1, zh: "南山海滩" },
    AchCrit { id: 3001612, value: 1, zh: "亚考兰神殿" },
    AchCrit { id: 3001613, value: 1, zh: "萨拉斯营地" },
    AchCrit { id: 3001614, value: 1, zh: "废墟海岸" },
    AchCrit { id: 3001615, value: 1, zh: "破碎海岸" },
    AchCrit { id: 3001616, value: 1, zh: "木喉要塞" },
    AchCrit { id: 3001617, value: 1, zh: "埃达拉之塔" },
    AchCrit { id: 3001618, value: 1, zh: "乌索兰" },
    AchCrit { id: 3001619, value: 1, zh: "瓦罗莫克" },
];

static CRIT_30148: &[AchCrit] = &[
    AchCrit { id: 3014801, value: 1, zh: "亚米萨兰" },
    AchCrit { id: 3014802, value: 1, zh: "奥伯丁" },
    AchCrit { id: 3014803, value: 1, zh: "巴莎兰" },
    AchCrit { id: 3014804, value: 1, zh: "壁泉河" },
    AchCrit { id: 3014805, value: 1, zh: "古树之林" },
    AchCrit { id: 3014806, value: 1, zh: "雷姆塔维尔挖掘场" },
    AchCrit { id: 3014807, value: 1, zh: "玛塞斯特拉废墟" },
    AchCrit { id: 3014808, value: 1, zh: "主宰之剑" },
    AchCrit { id: 3014809, value: 1, zh: "奥萨拉克斯之塔" },
];

static CRIT_30405: &[AchCrit] = &[
    AchCrit { id: 3040501, value: 1, zh: "艾瑟雷索" },
    AchCrit { id: 3040502, value: 1, zh: "吉尔吉斯村" },
    AchCrit { id: 3040503, value: 1, zh: "科多兽坟场" },
    AchCrit { id: 3040504, value: 1, zh: "科尔卡村" },
    AchCrit { id: 3040505, value: 1, zh: "考米克小屋" },
    AchCrit { id: 3040506, value: 1, zh: "玛格拉姆村" },
    AchCrit { id: 3040507, value: 1, zh: "玛诺洛克集会所" },
    AchCrit { id: 3040508, value: 1, zh: "尼耶尔前哨站" },
    AchCrit { id: 3040509, value: 1, zh: "拉纳加尔岛" },
    AchCrit { id: 3040510, value: 1, zh: "萨格隆" },
    AchCrit { id: 3040511, value: 1, zh: "破影峡谷" },
    AchCrit { id: 3040512, value: 1, zh: "葬影村" },
    AchCrit { id: 3040513, value: 1, zh: "塔迪萨兰" },
    AchCrit { id: 3040514, value: 1, zh: "雷斧堡垒" },
    AchCrit { id: 3040515, value: 1, zh: "长矛谷" },
];

static CRIT_30014: &[AchCrit] = &[
    AchCrit { id: 3001401, value: 1, zh: "枯水谷" },
    AchCrit { id: 3001402, value: 1, zh: "回音群岛" },
    AchCrit { id: 3001403, value: 1, zh: "科卡尔峭壁" },
    AchCrit { id: 3001404, value: 1, zh: "奥格瑞玛" },
    AchCrit { id: 3001405, value: 1, zh: "剃刀岭" },
    AchCrit { id: 3001406, value: 1, zh: "钢鬃营地" },
    AchCrit { id: 3001407, value: 1, zh: "森金村" },
    AchCrit { id: 3001408, value: 1, zh: "骷髅石" },
    AchCrit { id: 3001409, value: 1, zh: "雷霆山" },
    AchCrit { id: 3001410, value: 1, zh: "提拉加德城堡" },
    AchCrit { id: 3001411, value: 1, zh: "试炼谷" },
];

static CRIT_30015: &[AchCrit] = &[
    AchCrit { id: 3001501, value: 1, zh: "奥卡兹岛" },
    AchCrit { id: 3001502, value: 1, zh: "蕨墙村" },
    AchCrit { id: 3001503, value: 1, zh: "火焰洞穴" },
    AchCrit { id: 3001504, value: 1, zh: "泥潭沼泽" },
    AchCrit { id: 3001505, value: 1, zh: "塞拉摩岛" },
    AchCrit { id: 3001506, value: 1, zh: "女巫岭" },
    AchCrit { id: 3001507, value: 1, zh: "巨龙沼泽" },
];

static CRIT_30361: &[AchCrit] = &[
    AchCrit { id: 3036101, value: 1, zh: "血毒瀑布" },
    AchCrit { id: 3036102, value: 1, zh: "死木村" },
    AchCrit { id: 3036103, value: 1, zh: "翡翠圣地" },
    AchCrit { id: 3036104, value: 1, zh: "魔爪村" },
    AchCrit { id: 3036105, value: 1, zh: "铁木森林" },
    AchCrit { id: 3036106, value: 1, zh: "碧火谷" },
    AchCrit { id: 3036107, value: 1, zh: "碧火小径" },
    AchCrit { id: 3036108, value: 1, zh: "加德纳尔" },
    AchCrit { id: 3036109, value: 1, zh: "摩罗萨兰" },
    AchCrit { id: 3036110, value: 1, zh: "克斯特拉斯废墟" },
    AchCrit { id: 3036111, value: 1, zh: "碎痕谷" },
    AchCrit { id: 3036112, value: 1, zh: "刺枝林地" },
];

static CRIT_30357: &[AchCrit] = &[
    AchCrit { id: 3035701, value: 1, zh: "莫沙彻营地" },
    AchCrit { id: 3035702, value: 1, zh: "厄运之槌" },
    AchCrit { id: 3035703, value: 1, zh: "梦境之树" },
    AchCrit { id: 3035704, value: 1, zh: "深痕谷" },
    AchCrit { id: 3035705, value: 1, zh: "乱羽高地" },
    AchCrit { id: 3035706, value: 1, zh: "戈杜尼前哨站" },
    AchCrit { id: 3035707, value: 1, zh: "恐怖图腾营地" },
    AchCrit { id: 3035708, value: 1, zh: "恐怖之岛" },
    AchCrit { id: 3035709, value: 1, zh: "低地荒野" },
    AchCrit { id: 3035710, value: 1, zh: "奥奈罗斯" },
    AchCrit { id: 3035711, value: 1, zh: "伊斯迪尔废墟" },
    AchCrit { id: 3035712, value: 1, zh: "鸦风废墟" },
    AchCrit { id: 3035713, value: 1, zh: "萨尔多岛" },
    AchCrit { id: 3035714, value: 1, zh: "被遗忘的海岸" },
    AchCrit { id: 3035715, value: 1, zh: "双塔山" },
    AchCrit { id: 3035716, value: 1, zh: "痛苦深渊" },
];

static CRIT_30493: &[AchCrit] = &[
    AchCrit { id: 3049301, value: 1, zh: "月神湖" },
];

static CRIT_30215: &[AchCrit] = &[
    AchCrit { id: 3021501, value: 1, zh: "巴尔丹挖掘场" },
    AchCrit { id: 3021502, value: 1, zh: "血蹄村" },
    AchCrit { id: 3021503, value: 1, zh: "白鬃石" },
    AchCrit { id: 3021504, value: 1, zh: "被破坏的货车" },
    AchCrit { id: 3021505, value: 1, zh: "红云台地" },
    AchCrit { id: 3021506, value: 1, zh: "赤色石" },
    AchCrit { id: 3021507, value: 1, zh: "金色平原" },
    AchCrit { id: 3021508, value: 1, zh: "草海平原" },
    AchCrit { id: 3021509, value: 1, zh: "风险投资公司矿洞" },
    AchCrit { id: 3021510, value: 1, zh: "雷霆崖" },
    AchCrit { id: 3021511, value: 1, zh: "雷角水井" },
    AchCrit { id: 3021512, value: 1, zh: "蛮鬃水井" },
    AchCrit { id: 3021513, value: 1, zh: "狂风山" },
    AchCrit { id: 3021514, value: 1, zh: "冰蹄水井" },
];

static CRIT_31377: &[AchCrit] = &[
    AchCrit { id: 3137701, value: 1, zh: "塞纳里奥要塞" },
    AchCrit { id: 3137702, value: 1, zh: "亚什虫巢" },
    AchCrit { id: 3137703, value: 1, zh: "雷戈虫巢" },
    AchCrit { id: 3137704, value: 1, zh: "佐拉虫巢" },
    AchCrit { id: 3137705, value: 1, zh: "南风村" },
    AchCrit { id: 3137706, value: 1, zh: "水晶谷" },
    AchCrit { id: 3137707, value: 1, zh: "甲虫之墙" },
];

static CRIT_30406: &[AchCrit] = &[
    AchCrit { id: 3040601, value: 1, zh: "滚岩峡谷" },
    AchCrit { id: 3040602, value: 1, zh: "阿帕拉耶营地" },
    AchCrit { id: 3040603, value: 1, zh: "恐怖图腾岗哨" },
    AchCrit { id: 3040604, value: 1, zh: "玛拉卡金" },
    AchCrit { id: 3040605, value: 1, zh: "暗色湖" },
    AchCrit { id: 3040606, value: 1, zh: "希塞尔山谷" },
    AchCrit { id: 3040607, value: 1, zh: "石爪峰" },
    AchCrit { id: 3040608, value: 1, zh: "烈日石居" },
    AchCrit { id: 3040609, value: 1, zh: "焦炭谷" },
    AchCrit { id: 3040610, value: 1, zh: "蛛网小径" },
    AchCrit { id: 3040611, value: 1, zh: "狂风峭壁" },
];

static CRIT_30440: &[AchCrit] = &[
    AchCrit { id: 3044001, value: 1, zh: "深沙平原" },
    AchCrit { id: 3044002, value: 1, zh: "破碎石柱" },
    AchCrit { id: 3044003, value: 1, zh: "时光之穴" },
    AchCrit { id: 3044004, value: 1, zh: "砂槌营地" },
    AchCrit { id: 3044005, value: 1, zh: "东月废墟" },
    AchCrit { id: 3044006, value: 1, zh: "加基森" },
    AchCrit { id: 3044007, value: 1, zh: "天涯海滩" },
    AchCrit { id: 3044008, value: 1, zh: "落帆海湾" },
    AchCrit { id: 3044009, value: 1, zh: "热影废墟" },
    AchCrit { id: 3044010, value: 1, zh: "流沙岗哨" },
    AchCrit { id: 3044011, value: 1, zh: "塔纳利斯南海" },
    AchCrit { id: 3044012, value: 1, zh: "南月废墟" },
    AchCrit { id: 3044013, value: 1, zh: "热砂港" },
    AchCrit { id: 3044014, value: 1, zh: "大裂口" },
    AchCrit { id: 3044015, value: 1, zh: "腐化之巢" },
    AchCrit { id: 3044016, value: 1, zh: "灌木谷" },
    AchCrit { id: 3044017, value: 1, zh: "守卫之谷" },
    AchCrit { id: 3044018, value: 1, zh: "清泉平原" },
    AchCrit { id: 3044019, value: 1, zh: "萨拉辛之穴" },
    AchCrit { id: 3044020, value: 1, zh: "祖尔法拉克" },
];

static CRIT_30141: &[AchCrit] = &[
    AchCrit { id: 3014101, value: 1, zh: "班尼希尔山谷" },
    AchCrit { id: 3014102, value: 1, zh: "达纳苏斯" },
    AchCrit { id: 3014103, value: 1, zh: "多兰纳尔" },
    AchCrit { id: 3014104, value: 1, zh: "脊骨堡" },
    AchCrit { id: 3014105, value: 1, zh: "奥拉密斯湖" },
    AchCrit { id: 3014106, value: 1, zh: "阿里斯瑞恩之池" },
    AchCrit { id: 3014107, value: 1, zh: "鲁瑟兰村" },
    AchCrit { id: 3014108, value: 1, zh: "幽影谷" },
    AchCrit { id: 3014109, value: 1, zh: "星风村" },
    AchCrit { id: 3014110, value: 1, zh: "神谕林地" },
    AchCrit { id: 3014111, value: 1, zh: "涌泉湖" },
];

static CRIT_30017: &[AchCrit] = &[
    AchCrit { id: 3001701, value: 1, zh: "阿迦玛戈" },
    AchCrit { id: 3001702, value: 1, zh: "巴尔莫丹" },
    AchCrit { id: 3001703, value: 1, zh: "黑棘山" },
    AchCrit { id: 3001704, value: 1, zh: "石矿洞" },
    AchCrit { id: 3001705, value: 1, zh: "迅猛龙平原" },
    AchCrit { id: 3001706, value: 1, zh: "陶拉祖营地" },
    AchCrit { id: 3001707, value: 1, zh: "鬼雾峰" },
    AchCrit { id: 3001708, value: 1, zh: "前沿哨所" },
    AchCrit { id: 3001709, value: 1, zh: "巨人旷野" },
    AchCrit { id: 3001710, value: 1, zh: "格罗多姆农场" },
    AchCrit { id: 3001711, value: 1, zh: "荣耀岗哨" },
    AchCrit { id: 3001712, value: 1, zh: "甜水绿洲" },
    AchCrit { id: 3001713, value: 1, zh: "北方城堡" },
    AchCrit { id: 3001714, value: 1, zh: "迅猛龙巢穴" },
    AchCrit { id: 3001715, value: 1, zh: "棘齿城" },
    AchCrit { id: 3001716, value: 1, zh: "剃刀高地" },
    AchCrit { id: 3001717, value: 1, zh: "剃刀沼泽" },
    AchCrit { id: 3001718, value: 1, zh: "十字路口" },
    AchCrit { id: 3001719, value: 1, zh: "无水岭" },
    AchCrit { id: 3001720, value: 1, zh: "遗忘之池" },
    AchCrit { id: 3001721, value: 1, zh: "商旅海岸" },
    AchCrit { id: 3001722, value: 1, zh: "摩尔沙农场" },
    AchCrit { id: 3001723, value: 1, zh: "淤泥沼泽" },
    AchCrit { id: 3001724, value: 1, zh: "死水绿洲" },
    AchCrit { id: 3001725, value: 1, zh: "荆棘岭" },
];

static CRIT_30400: &[AchCrit] = &[
    AchCrit { id: 3040001, value: 1, zh: "伊索克营地" },
    AchCrit { id: 3040002, value: 1, zh: "黑云峰" },
    AchCrit { id: 3040003, value: 1, zh: "乱风岗" },
    AchCrit { id: 3040004, value: 1, zh: "风巢" },
    AchCrit { id: 3040005, value: 1, zh: "裂蹄峭壁" },
    AchCrit { id: 3040006, value: 1, zh: "升降梯" },
    AchCrit { id: 3040007, value: 1, zh: "尖啸峡谷" },
    AchCrit { id: 3040008, value: 1, zh: "闪光平原" },
    AchCrit { id: 3040009, value: 1, zh: "风裂峡谷" },
];

static CRIT_30490: &[AchCrit] = &[
    AchCrit { id: 3049001, value: 1, zh: "火羽山" },
    AchCrit { id: 3049002, value: 1, zh: "葛拉卡温泉" },
    AchCrit { id: 3049003, value: 1, zh: "铁石高原" },
    AchCrit { id: 3049004, value: 1, zh: "拉卡利油沼" },
    AchCrit { id: 3049005, value: 1, zh: "恐惧小道" },
    AchCrit { id: 3049006, value: 1, zh: "沼泽地" },
    AchCrit { id: 3049007, value: 1, zh: "巨痕谷" },
];

static CRIT_30618: &[AchCrit] = &[
    AchCrit { id: 3061801, value: 1, zh: "暗语峡谷" },
    AchCrit { id: 3061802, value: 1, zh: "永望镇" },
    AchCrit { id: 3061803, value: 1, zh: "冰火温泉" },
    AchCrit { id: 3061804, value: 1, zh: "霜刀石" },
    AchCrit { id: 3061805, value: 1, zh: "霜语峡谷" },
    AchCrit { id: 3061806, value: 1, zh: "冰蓟岭" },
    AchCrit { id: 3061807, value: 1, zh: "凯斯利尔湖" },
    AchCrit { id: 3061808, value: 1, zh: "麦索瑞尔" },
    AchCrit { id: 3061809, value: 1, zh: "枭翼树丛" },
    AchCrit { id: 3061810, value: 1, zh: "坠星村" },
    AchCrit { id: 3061811, value: 1, zh: "隐秘小林" },
    AchCrit { id: 3061812, value: 1, zh: "木喉岗哨" },
    AchCrit { id: 3061813, value: 1, zh: "寒水村" },
];

static CRIT_1201: &[AchCrit] = &[
    AchCrit { id: 120101, value: 1, zh: "探索奥特兰克山脉" },
    AchCrit { id: 120102, value: 1, zh: "探索阿拉希高地" },
    AchCrit { id: 120103, value: 1, zh: "探索荒芜之地" },
    AchCrit { id: 120104, value: 1, zh: "探索诅咒之地" },
    AchCrit { id: 120105, value: 1, zh: "探索燃烧平原" },
    AchCrit { id: 120106, value: 1, zh: "探索逆风小径" },
    AchCrit { id: 120107, value: 1, zh: "探索丹莫罗" },
    AchCrit { id: 120108, value: 1, zh: "探索暮色森林" },
    AchCrit { id: 120109, value: 1, zh: "探索东瘟疫之地" },
    AchCrit { id: 120110, value: 1, zh: "探索艾尔文森林" },
    AchCrit { id: 120111, value: 1, zh: "探索希尔斯布莱德丘陵" },
    AchCrit { id: 120112, value: 1, zh: "探索洛克莫丹" },
    AchCrit { id: 120113, value: 1, zh: "探索赤脊山" },
    AchCrit { id: 120114, value: 1, zh: "探索灼热峡谷" },
    AchCrit { id: 120115, value: 1, zh: "探索银松森林" },
    AchCrit { id: 120116, value: 1, zh: "探索荆棘谷" },
    AchCrit { id: 120117, value: 1, zh: "探索悲伤沼泽" },
    AchCrit { id: 120118, value: 1, zh: "探索辛特兰" },
    AchCrit { id: 120119, value: 1, zh: "探索提瑞斯法林地" },
    AchCrit { id: 120120, value: 1, zh: "探索西瘟疫之地" },
    AchCrit { id: 120121, value: 1, zh: "探索西部荒野" },
    AchCrit { id: 120122, value: 1, zh: "探索湿地" },
];

static CRIT_1202: &[AchCrit] = &[
    AchCrit { id: 120201, value: 1, zh: "探索灰谷" },
    AchCrit { id: 120202, value: 1, zh: "探索艾萨拉" },
    AchCrit { id: 120203, value: 1, zh: "探索黑海岸" },
    AchCrit { id: 120204, value: 1, zh: "探索凄凉之地" },
    AchCrit { id: 120205, value: 1, zh: "探索杜隆塔尔" },
    AchCrit { id: 120206, value: 1, zh: "探索尘泥沼泽" },
    AchCrit { id: 120207, value: 1, zh: "探索费伍德森林" },
    AchCrit { id: 120208, value: 1, zh: "探索菲拉斯" },
    AchCrit { id: 120209, value: 1, zh: "探索月光林地" },
    AchCrit { id: 120210, value: 1, zh: "探索莫高雷" },
    AchCrit { id: 120211, value: 1, zh: "探索希利苏斯" },
    AchCrit { id: 120212, value: 1, zh: "探索石爪山脉" },
    AchCrit { id: 120213, value: 1, zh: "探索塔纳利斯" },
    AchCrit { id: 120214, value: 1, zh: "探索泰达希尔" },
    AchCrit { id: 120215, value: 1, zh: "探索贫瘠之地" },
    AchCrit { id: 120216, value: 1, zh: "探索千针石林" },
    AchCrit { id: 120217, value: 1, zh: "探索安戈洛环形山" },
    AchCrit { id: 120218, value: 1, zh: "探索冬泉谷" },
];

static CRIT_1203: &[AchCrit] = &[
    AchCrit { id: 120301, value: 1, zh: "探索东部王国" },
    AchCrit { id: 120302, value: 1, zh: "探索卡利姆多" },
];

static CRIT_1301: &[AchCrit] = &[
    AchCrit { id: 130101, value: 1, zh: "饥饿者塔拉加曼" },
];

static CRIT_1302: &[AchCrit] = &[
    AchCrit { id: 130201, value: 1, zh: "吞噬者穆坦努斯" },
];

static CRIT_1303: &[AchCrit] = &[
    AchCrit { id: 130301, value: 1, zh: "艾德温·范克里夫" },
];

static CRIT_1304: &[AchCrit] = &[
    AchCrit { id: 130401, value: 1, zh: "大法师阿鲁高" },
];

static CRIT_1305: &[AchCrit] = &[
    AchCrit { id: 130501, value: 1, zh: "阿库麦尔" },
];

static CRIT_1306: &[AchCrit] = &[
    AchCrit { id: 130601, value: 1, zh: "巴基尔·斯瑞德" },
];

static CRIT_1307: &[AchCrit] = &[
    AchCrit { id: 130701, value: 1, zh: "麦克尼尔·瑟玛普拉格" },
];

static CRIT_1308: &[AchCrit] = &[
    AchCrit { id: 130801, value: 1, zh: "卡尔加·刺肋" },
];

static CRIT_1309: &[AchCrit] = &[
    AchCrit { id: 130901, value: 1, zh: "血法师萨尔诺斯" },
    AchCrit { id: 130902, value: 1, zh: "奥法师杜安" },
    AchCrit { id: 130903, value: 1, zh: "赫洛德" },
    AchCrit { id: 130904, value: 1, zh: "大检察官怀特迈恩" },
];

static CRIT_1310: &[AchCrit] = &[
    AchCrit { id: 131001, value: 1, zh: "寒冰之王亚门纳尔" },
];

static CRIT_1311: &[AchCrit] = &[
    AchCrit { id: 131101, value: 1, zh: "阿扎达斯" },
];

static CRIT_1312: &[AchCrit] = &[
    AchCrit { id: 131201, value: 1, zh: "乌克兹·沙顶" },
];

static CRIT_1313: &[AchCrit] = &[
    AchCrit { id: 131301, value: 1, zh: "瑟莱德丝公主" },
];

static CRIT_1314: &[AchCrit] = &[
    AchCrit { id: 131401, value: 1, zh: "伊兰尼库斯的阴影" },
];

static CRIT_1315: &[AchCrit] = &[
    AchCrit { id: 131501, value: 1, zh: "达格兰·索瑞森大帝" },
];

static CRIT_1316: &[AchCrit] = &[
    AchCrit { id: 131601, value: 1, zh: "维姆萨拉克" },
];

static CRIT_1317: &[AchCrit] = &[
    AchCrit { id: 131701, value: 1, zh: "达基萨斯将军" },
];

static CRIT_1318: &[AchCrit] = &[
    AchCrit { id: 131801, value: 1, zh: "奥兹恩" },
    AchCrit { id: 131802, value: 1, zh: "托塞德林王子" },
    AchCrit { id: 131803, value: 1, zh: "戈多克大王" },
];

static CRIT_1319: &[AchCrit] = &[
    AchCrit { id: 131901, value: 1, zh: "黑暗院长加丁" },
];

static CRIT_1320: &[AchCrit] = &[
    AchCrit { id: 132001, value: 1, zh: "瑞文戴尔男爵" },
];

static CRIT_1401: &[AchCrit] = &[
    AchCrit { id: 140101, value: 1, zh: "奥妮克希亚" },
];

static CRIT_1402: &[AchCrit] = &[
    AchCrit { id: 140201, value: 1, zh: "拉格纳罗斯" },
];

static CRIT_1403: &[AchCrit] = &[
    AchCrit { id: 140301, value: 1, zh: "哈卡" },
];

static CRIT_1404: &[AchCrit] = &[
    AchCrit { id: 140401, value: 1, zh: "奈法利安" },
];

static CRIT_1405: &[AchCrit] = &[
    AchCrit { id: 140501, value: 1, zh: "无疤者奥斯里安" },
];

static CRIT_1406: &[AchCrit] = &[
    AchCrit { id: 140601, value: 1, zh: "克苏恩" },
];

static CRIT_1407: &[AchCrit] = &[
    AchCrit { id: 140701, value: 1, zh: "克尔苏加德" },
];

static CRIT_1399: &[AchCrit] = &[
    AchCrit { id: 139901, value: 1, zh: "怒焰裂谷" },
    AchCrit { id: 139902, value: 1, zh: "哀嚎洞穴" },
    AchCrit { id: 139903, value: 1, zh: "死亡矿井" },
    AchCrit { id: 139904, value: 1, zh: "影牙城堡" },
    AchCrit { id: 139905, value: 1, zh: "黑暗深渊" },
    AchCrit { id: 139906, value: 1, zh: "监狱" },
    AchCrit { id: 139907, value: 1, zh: "诺莫瑞根" },
    AchCrit { id: 139908, value: 1, zh: "剃刀沼泽" },
    AchCrit { id: 139909, value: 1, zh: "血色修道院" },
    AchCrit { id: 139910, value: 1, zh: "剃刀高地" },
    AchCrit { id: 139911, value: 1, zh: "奥达曼" },
    AchCrit { id: 139912, value: 1, zh: "祖尔法拉克" },
    AchCrit { id: 139913, value: 1, zh: "玛拉顿" },
    AchCrit { id: 139914, value: 1, zh: "沉没的神庙" },
    AchCrit { id: 139915, value: 1, zh: "黑石深渊" },
    AchCrit { id: 139916, value: 1, zh: "黑石塔下层" },
    AchCrit { id: 139917, value: 1, zh: "黑石塔上层" },
    AchCrit { id: 139918, value: 1, zh: "厄运之槌" },
    AchCrit { id: 139919, value: 1, zh: "通灵学院" },
    AchCrit { id: 139920, value: 1, zh: "斯坦索姆" },
];

static CRIT_1499: &[AchCrit] = &[
    AchCrit { id: 149901, value: 1, zh: "奥妮克希亚的巢穴" },
    AchCrit { id: 149902, value: 1, zh: "熔火之心" },
    AchCrit { id: 149903, value: 1, zh: "祖尔格拉布" },
    AchCrit { id: 149904, value: 1, zh: "黑翼之巢" },
    AchCrit { id: 149905, value: 1, zh: "安其拉废墟" },
    AchCrit { id: 149906, value: 1, zh: "安其拉神殿" },
    AchCrit { id: 149907, value: 1, zh: "纳克萨玛斯" },
];

static CRIT_1501: &[AchCrit] = &[
    AchCrit { id: 150101, value: 1, zh: "霍格" },
];

static CRIT_1502: &[AchCrit] = &[
    AchCrit { id: 150201, value: 10, zh: "霍格" },
];

static CRIT_1504: &[AchCrit] = &[
    AchCrit { id: 150401, value: 1, zh: "曲奇" },
];

static CRIT_1505: &[AchCrit] = &[
    AchCrit { id: 150501, value: 1, zh: "狮王休玛" },
];

static CRIT_1506: &[AchCrit] = &[
    AchCrit { id: 150601, value: 1, zh: "吞噬者特雷姆斯" },
];

static CRIT_1507: &[AchCrit] = &[
    AchCrit { id: 150701, value: 1, zh: "卡扎克" },
];

static CRIT_1508: &[AchCrit] = &[
    AchCrit { id: 150801, value: 1, zh: "艾索雷葛斯" },
];

static CRIT_1509: &[AchCrit] = &[
    AchCrit { id: 150901, value: 1, zh: "艾莫莉丝" },
];

static CRIT_1510: &[AchCrit] = &[
    AchCrit { id: 151001, value: 1, zh: "莱索恩" },
];

static CRIT_1511: &[AchCrit] = &[
    AchCrit { id: 151101, value: 1, zh: "伊森德雷" },
];

static CRIT_1512: &[AchCrit] = &[
    AchCrit { id: 151201, value: 1, zh: "泰拉尔" },
];

static CRIT_1513: &[AchCrit] = &[
    AchCrit { id: 151301, value: 1, zh: "艾莫莉丝" },
    AchCrit { id: 151302, value: 1, zh: "莱索恩" },
    AchCrit { id: 151303, value: 1, zh: "伊索德雷" },
    AchCrit { id: 151304, value: 1, zh: "泰拉尔" },
];

static CRIT_1514: &[AchCrit] = &[
    AchCrit { id: 151401, value: 1, zh: "卡扎克" },
    AchCrit { id: 151402, value: 1, zh: "艾索雷葛斯" },
    AchCrit { id: 151403, value: 1, zh: "梦魇巨龙" },
];

static CRIT_1515: &[AchCrit] = &[
    AchCrit { id: 151501, value: 1, zh: "高阶祭司耶克里克" },
    AchCrit { id: 151502, value: 1, zh: "高阶祭司温诺希斯" },
    AchCrit { id: 151503, value: 1, zh: "高阶祭司玛尔里" },
    AchCrit { id: 151504, value: 1, zh: "高阶祭司娅尔罗" },
    AchCrit { id: 151505, value: 1, zh: "高阶祭司塞卡尔" },
];

static CRIT_1523: &[AchCrit] = &[
    AchCrit { id: 152301, value: 1, zh: "伊莉莎" },
];

static CRIT_1524: &[AchCrit] = &[
    AchCrit { id: 152401, value: 1, zh: "奈古拉什" },
];

static CRIT_1525: &[AchCrit] = &[
    AchCrit { id: 152501, value: 1, zh: "布莱克拉什" },
];

static CRIT_1526: &[AchCrit] = &[
    AchCrit { id: 152601, value: 1, zh: "赫玛图斯" },
];

static CRIT_1527: &[AchCrit] = &[
    AchCrit { id: 152701, value: 1, zh: "瑟恩纳" },
];

static CRIT_1528: &[AchCrit] = &[
    AchCrit { id: 152801, value: 1, zh: "密斯莱尔" },
];

static CRIT_1529: &[AchCrit] = &[
    AchCrit { id: 152901, value: 1, zh: "贪婪的达古恩" },
];

static CRIT_1530: &[AchCrit] = &[
    AchCrit { id: 153001, value: 1, zh: "沙德拉" },
];

static CRIT_1531: &[AchCrit] = &[
    AchCrit { id: 153101, value: 1, zh: "塞克隆尼亚" },
];

static CRIT_1532: &[AchCrit] = &[
    AchCrit { id: 153201, value: 1, zh: "黑衣拉索里克" },
];

static CRIT_1533: &[AchCrit] = &[
    AchCrit { id: 153301, value: 1, zh: "污染者拉瑟莱克" },
];

static CRIT_1534: &[AchCrit] = &[
    AchCrit { id: 153401, value: 1, zh: "德米提雅" },
];

static CRIT_1535: &[AchCrit] = &[
    AchCrit { id: 153501, value: 1, zh: "阿利卡拉" },
];

static CRIT_1536: &[AchCrit] = &[
    AchCrit { id: 153601, value: 1, zh: "幼年阿利卡拉" },
];

static CRIT_1537: &[AchCrit] = &[
    AchCrit { id: 153701, value: 1, zh: "拉克维" },
];

static CRIT_1538: &[AchCrit] = &[
    AchCrit { id: 153801, value: 1, zh: "艾丹娜·邪爪" },
];

static CRIT_1539: &[AchCrit] = &[
    AchCrit { id: 153901, value: 1, zh: "赫鲁萨可汗" },
];

static CRIT_1540: &[AchCrit] = &[
    AchCrit { id: 154001, value: 1, zh: "萨巴克希斯" },
];

static CRIT_1541: &[AchCrit] = &[
    AchCrit { id: 154101, value: 1, zh: "督军克罗姆扎" },
];

static CRIT_1542: &[AchCrit] = &[
    AchCrit { id: 154201, value: 1, zh: "亚奎门塔斯" },
];

static CRIT_1543: &[AchCrit] = &[
    AchCrit { id: 154301, value: 1, zh: "希洛塔姆" },
];

static CRIT_1544: &[AchCrit] = &[
    AchCrit { id: 154401, value: 1, zh: "沙迪维尔斯" },
];

static CRIT_1545: &[AchCrit] = &[
    AchCrit { id: 154501, value: 1, zh: "桑德兰王子" },
];

static CRIT_1546: &[AchCrit] = &[
    AchCrit { id: 154601, value: 1, zh: "克罗苏斯" },
];

static CRIT_1547: &[AchCrit] = &[
    AchCrit { id: 154701, value: 1, zh: "格林卡·血啸" },
];

static CRIT_1548: &[AchCrit] = &[
    AchCrit { id: 154801, value: 1, zh: "虎王邦加拉什" },
];

static CRIT_1549: &[AchCrit] = &[
    AchCrit { id: 154901, value: 1, zh: "伊莉莎" },
    AchCrit { id: 154902, value: 1, zh: "奈古拉什" },
    AchCrit { id: 154903, value: 1, zh: "布莱克拉什" },
    AchCrit { id: 154904, value: 1, zh: "赫玛图斯" },
    AchCrit { id: 154905, value: 1, zh: "瑟恩纳" },
    AchCrit { id: 154906, value: 1, zh: "密斯莱尔" },
    AchCrit { id: 154907, value: 1, zh: "贪婪的达古恩" },
    AchCrit { id: 154908, value: 1, zh: "沙德拉" },
    AchCrit { id: 154909, value: 1, zh: "塞克隆尼亚" },
    AchCrit { id: 154910, value: 1, zh: "黑衣拉索里克" },
    AchCrit { id: 154911, value: 1, zh: "污染者拉瑟莱克" },
    AchCrit { id: 154912, value: 1, zh: "德米提雅" },
    AchCrit { id: 154913, value: 1, zh: "阿利卡拉" },
    AchCrit { id: 154914, value: 1, zh: "幼年阿利卡拉" },
    AchCrit { id: 154915, value: 1, zh: "拉克维" },
    AchCrit { id: 154916, value: 1, zh: "艾丹娜·邪爪" },
    AchCrit { id: 154917, value: 1, zh: "赫鲁萨可汗" },
    AchCrit { id: 154918, value: 1, zh: "萨巴克希斯" },
    AchCrit { id: 154919, value: 1, zh: "督军克罗姆扎" },
    AchCrit { id: 154920, value: 1, zh: "亚奎门塔斯" },
    AchCrit { id: 154921, value: 1, zh: "希洛塔姆" },
    AchCrit { id: 154922, value: 1, zh: "沙迪维尔斯" },
    AchCrit { id: 154923, value: 1, zh: "桑德兰王子" },
    AchCrit { id: 154924, value: 1, zh: "克罗苏斯" },
    AchCrit { id: 154925, value: 1, zh: "格林卡·血啸" },
    AchCrit { id: 154926, value: 1, zh: "虎王邦加拉什" },
];

static CRIT_1601: &[AchCrit] = &[
    AchCrit { id: 160101, value: 1, zh: "探索艾尔文森林" },
    AchCrit { id: 160102, value: 1, zh: "探索西部荒野" },
    AchCrit { id: 160103, value: 1, zh: "探索赤脊山" },
    AchCrit { id: 160104, value: 1, zh: "探索暮色森林" },
    AchCrit { id: 160105, value: 1, zh: "探索丹莫罗" },
    AchCrit { id: 160106, value: 1, zh: "探索洛克莫丹" },
    AchCrit { id: 160107, value: 1, zh: "探索湿地" },
    AchCrit { id: 160108, value: 1, zh: "探索泰达希尔" },
    AchCrit { id: 160109, value: 1, zh: "探索黑海岸" },
    AchCrit { id: 160110, value: 1, zh: "探索灰谷" },
    AchCrit { id: 160111, value: 1, zh: "探索杜隆塔尔" },
    AchCrit { id: 160112, value: 1, zh: "探索莫高雷" },
    AchCrit { id: 160113, value: 1, zh: "探索贫瘠之地" },
    AchCrit { id: 160114, value: 1, zh: "探索石爪山脉" },
    AchCrit { id: 160115, value: 1, zh: "探索提瑞斯法林地" },
    AchCrit { id: 160116, value: 1, zh: "探索银松森林" },
    AchCrit { id: 160117, value: 1, zh: "死亡矿井" },
    AchCrit { id: 160118, value: 1, zh: "哀嚎洞穴" },
    AchCrit { id: 160119, value: 1, zh: "影牙城堡" },
    AchCrit { id: 160120, value: 1, zh: "黑暗深渊" },
    AchCrit { id: 160121, value: 1, zh: "监狱" },
    AchCrit { id: 160122, value: 1, zh: "诺莫瑞根" },
    AchCrit { id: 160123, value: 1, zh: "剃刀沼泽" },
    AchCrit { id: 160124, value: 1, zh: "剃刀高地" },
];

static CRIT_1603: &[AchCrit] = &[
    AchCrit { id: 160301, value: 1, zh: "探索希尔斯布莱德丘陵" },
    AchCrit { id: 160302, value: 1, zh: "探索奥特兰克山脉" },
    AchCrit { id: 160303, value: 1, zh: "探索阿拉希高地" },
    AchCrit { id: 160304, value: 1, zh: "探索尘泥沼泽" },
    AchCrit { id: 160305, value: 1, zh: "血色修道院" },
];

static CRIT_1605: &[AchCrit] = &[
    AchCrit { id: 160501, value: 1, zh: "探索千针石林" },
    AchCrit { id: 160502, value: 1, zh: "探索荆棘谷" },
    AchCrit { id: 160503, value: 1, zh: "探索荒芜之地" },
    AchCrit { id: 160504, value: 1, zh: "探索凄凉之地" },
    AchCrit { id: 160505, value: 1, zh: "探索塔纳利斯" },
    AchCrit { id: 160506, value: 1, zh: "探索悲伤沼泽" },
    AchCrit { id: 160507, value: 1, zh: "探索辛特兰" },
    AchCrit { id: 160508, value: 1, zh: "探索菲拉斯" },
    AchCrit { id: 160509, value: 1, zh: "奥达曼" },
    AchCrit { id: 160510, value: 1, zh: "玛拉顿" },
    AchCrit { id: 160511, value: 1, zh: "祖尔法拉克" },
    AchCrit { id: 160512, value: 1, zh: "沉没的神庙" },
];

static CRIT_1607: &[AchCrit] = &[
    AchCrit { id: 160701, value: 1, zh: "探索灼热峡谷" },
    AchCrit { id: 160702, value: 1, zh: "探索燃烧平原" },
    AchCrit { id: 160703, value: 1, zh: "探索东瘟疫之地" },
    AchCrit { id: 160704, value: 1, zh: "探索西瘟疫之地" },
    AchCrit { id: 160705, value: 1, zh: "探索诅咒之地" },
    AchCrit { id: 160706, value: 1, zh: "探索艾萨拉" },
    AchCrit { id: 160707, value: 1, zh: "探索安戈洛环形山" },
    AchCrit { id: 160708, value: 1, zh: "探索费伍德森林" },
    AchCrit { id: 160709, value: 1, zh: "探索冬泉谷" },
    AchCrit { id: 160710, value: 1, zh: "探索希利苏斯" },
    AchCrit { id: 160711, value: 1, zh: "黑石深渊" },
    AchCrit { id: 160712, value: 1, zh: "黑石塔下层" },
    AchCrit { id: 160713, value: 1, zh: "黑石塔上层" },
    AchCrit { id: 160714, value: 1, zh: "厄运之槌" },
    AchCrit { id: 160715, value: 1, zh: "通灵学院" },
    AchCrit { id: 160716, value: 1, zh: "斯坦索姆" },
];

static CRIT_1609: &[AchCrit] = &[
    AchCrit { id: 160901, value: 1, zh: "第一章：家园" },
    AchCrit { id: 160902, value: 1, zh: "第二章：七大王国的残影" },
    AchCrit { id: 160903, value: 1, zh: "第三章：神与半神" },
    AchCrit { id: 160904, value: 1, zh: "第四章：旧世界的余烬" },
];

static CRIT_1602: &[AchCrit] = &[
    AchCrit { id: 160201, value: 1, zh: "探索艾尔文森林" },
    AchCrit { id: 160202, value: 1, zh: "探索西部荒野" },
    AchCrit { id: 160203, value: 1, zh: "探索赤脊山" },
    AchCrit { id: 160204, value: 1, zh: "探索暮色森林" },
    AchCrit { id: 160205, value: 1, zh: "探索丹莫罗" },
    AchCrit { id: 160206, value: 1, zh: "探索洛克莫丹" },
    AchCrit { id: 160207, value: 1, zh: "探索湿地" },
    AchCrit { id: 160208, value: 1, zh: "探索泰达希尔" },
    AchCrit { id: 160209, value: 1, zh: "探索黑海岸" },
    AchCrit { id: 160210, value: 1, zh: "探索灰谷" },
    AchCrit { id: 160211, value: 1, zh: "探索杜隆塔尔" },
    AchCrit { id: 160212, value: 1, zh: "探索莫高雷" },
    AchCrit { id: 160213, value: 1, zh: "探索贫瘠之地" },
    AchCrit { id: 160214, value: 1, zh: "探索石爪山脉" },
    AchCrit { id: 160215, value: 1, zh: "探索提瑞斯法林地" },
    AchCrit { id: 160216, value: 1, zh: "探索银松森林" },
    AchCrit { id: 160217, value: 1, zh: "怒焰裂谷" },
    AchCrit { id: 160218, value: 1, zh: "哀嚎洞穴" },
    AchCrit { id: 160219, value: 1, zh: "影牙城堡" },
    AchCrit { id: 160220, value: 1, zh: "黑暗深渊" },
    AchCrit { id: 160221, value: 1, zh: "剃刀沼泽" },
    AchCrit { id: 160222, value: 1, zh: "剃刀高地" },
];

static CRIT_1604: &[AchCrit] = &[
    AchCrit { id: 160401, value: 1, zh: "探索希尔斯布莱德丘陵" },
    AchCrit { id: 160402, value: 1, zh: "探索奥特兰克山脉" },
    AchCrit { id: 160403, value: 1, zh: "探索阿拉希高地" },
    AchCrit { id: 160404, value: 1, zh: "探索尘泥沼泽" },
    AchCrit { id: 160405, value: 1, zh: "血色修道院" },
];

static CRIT_1606: &[AchCrit] = &[
    AchCrit { id: 160601, value: 1, zh: "探索千针石林" },
    AchCrit { id: 160602, value: 1, zh: "探索荆棘谷" },
    AchCrit { id: 160603, value: 1, zh: "探索荒芜之地" },
    AchCrit { id: 160604, value: 1, zh: "探索凄凉之地" },
    AchCrit { id: 160605, value: 1, zh: "探索塔纳利斯" },
    AchCrit { id: 160606, value: 1, zh: "探索悲伤沼泽" },
    AchCrit { id: 160607, value: 1, zh: "探索辛特兰" },
    AchCrit { id: 160608, value: 1, zh: "探索菲拉斯" },
    AchCrit { id: 160609, value: 1, zh: "奥达曼" },
    AchCrit { id: 160610, value: 1, zh: "玛拉顿" },
    AchCrit { id: 160611, value: 1, zh: "祖尔法拉克" },
    AchCrit { id: 160612, value: 1, zh: "沉没的神庙" },
];

static CRIT_1608: &[AchCrit] = &[
    AchCrit { id: 160801, value: 1, zh: "探索灼热峡谷" },
    AchCrit { id: 160802, value: 1, zh: "探索燃烧平原" },
    AchCrit { id: 160803, value: 1, zh: "探索东瘟疫之地" },
    AchCrit { id: 160804, value: 1, zh: "探索西瘟疫之地" },
    AchCrit { id: 160805, value: 1, zh: "探索诅咒之地" },
    AchCrit { id: 160806, value: 1, zh: "探索艾萨拉" },
    AchCrit { id: 160807, value: 1, zh: "探索安戈洛环形山" },
    AchCrit { id: 160808, value: 1, zh: "探索费伍德森林" },
    AchCrit { id: 160809, value: 1, zh: "探索冬泉谷" },
    AchCrit { id: 160810, value: 1, zh: "探索希利苏斯" },
    AchCrit { id: 160811, value: 1, zh: "黑石深渊" },
    AchCrit { id: 160812, value: 1, zh: "黑石塔下层" },
    AchCrit { id: 160813, value: 1, zh: "黑石塔上层" },
    AchCrit { id: 160814, value: 1, zh: "厄运之槌" },
    AchCrit { id: 160815, value: 1, zh: "通灵学院" },
    AchCrit { id: 160816, value: 1, zh: "斯坦索姆" },
];

static CRIT_1610: &[AchCrit] = &[
    AchCrit { id: 161001, value: 1, zh: "第一章：家园" },
    AchCrit { id: 161002, value: 1, zh: "第二章：七大王国的残影" },
    AchCrit { id: 161003, value: 1, zh: "第三章：神与半神" },
    AchCrit { id: 161004, value: 1, zh: "第四章：旧世界的余烬" },
];

pub const ACH_ROWS: &[AchRow] = &[
    AchRow { id: 1001, category: 1, points: 10, zh: "10级", dzh: "达到10级。", icon: "INV_Sword_04", criteria: CRIT_1001 },
    AchRow { id: 1002, category: 1, points: 10, zh: "20级", dzh: "达到20级。", icon: "INV_Shield_06", criteria: CRIT_1002 },
    AchRow { id: 1003, category: 1, points: 10, zh: "30级", dzh: "达到30级。", icon: "INV_Helmet_25", criteria: CRIT_1003 },
    AchRow { id: 1004, category: 1, points: 10, zh: "40级", dzh: "达到40级。", icon: "Ability_Mount_RidingHorse", criteria: CRIT_1004 },
    AchRow { id: 1005, category: 1, points: 10, zh: "50级", dzh: "达到50级。", icon: "INV_Chest_Plate06", criteria: CRIT_1005 },
    AchRow { id: 1006, category: 1, points: 10, zh: "60级", dzh: "达到60级。", icon: "Spell_Holy_SealOfWisdom", criteria: CRIT_1006 },
    AchRow { id: 30036, category: 31, points: 10, zh: "探索奥特兰克山脉", dzh: "探索奥特兰克山脉，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30036 },
    AchRow { id: 30045, category: 31, points: 10, zh: "探索阿拉希高地", dzh: "探索阿拉希高地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30045 },
    AchRow { id: 30003, category: 31, points: 10, zh: "探索荒芜之地", dzh: "探索荒芜之地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30003 },
    AchRow { id: 30004, category: 31, points: 10, zh: "探索诅咒之地", dzh: "探索诅咒之地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30004 },
    AchRow { id: 30046, category: 31, points: 10, zh: "探索燃烧平原", dzh: "探索燃烧平原，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30046 },
    AchRow { id: 30041, category: 31, points: 10, zh: "探索逆风小径", dzh: "探索逆风小径，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30041 },
    AchRow { id: 30001, category: 31, points: 10, zh: "探索丹莫罗", dzh: "探索丹莫罗，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30001 },
    AchRow { id: 30010, category: 31, points: 10, zh: "探索暮色森林", dzh: "探索暮色森林，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30010 },
    AchRow { id: 30139, category: 31, points: 10, zh: "探索东瘟疫之地", dzh: "探索东瘟疫之地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30139 },
    AchRow { id: 30012, category: 31, points: 10, zh: "探索艾尔文森林", dzh: "探索艾尔文森林，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30012 },
    AchRow { id: 30267, category: 31, points: 10, zh: "探索希尔斯布莱德丘陵", dzh: "探索希尔斯布莱德丘陵，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30267 },
    AchRow { id: 30038, category: 31, points: 10, zh: "探索洛克莫丹", dzh: "探索洛克莫丹，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30038 },
    AchRow { id: 30044, category: 31, points: 10, zh: "探索赤脊山", dzh: "探索赤脊山，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30044 },
    AchRow { id: 30051, category: 31, points: 10, zh: "探索灼热峡谷", dzh: "探索灼热峡谷，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30051 },
    AchRow { id: 30130, category: 31, points: 10, zh: "探索银松森林", dzh: "探索银松森林，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30130 },
    AchRow { id: 30033, category: 31, points: 10, zh: "探索荆棘谷", dzh: "探索荆棘谷，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30033 },
    AchRow { id: 30008, category: 31, points: 10, zh: "探索悲伤沼泽", dzh: "探索悲伤沼泽，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30008 },
    AchRow { id: 30047, category: 31, points: 10, zh: "探索辛特兰", dzh: "探索辛特兰，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30047 },
    AchRow { id: 30085, category: 31, points: 10, zh: "探索提瑞斯法林地", dzh: "探索提瑞斯法林地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30085 },
    AchRow { id: 30028, category: 31, points: 10, zh: "探索西瘟疫之地", dzh: "探索西瘟疫之地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30028 },
    AchRow { id: 30040, category: 31, points: 10, zh: "探索西部荒野", dzh: "探索西部荒野，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30040 },
    AchRow { id: 30011, category: 31, points: 10, zh: "探索湿地", dzh: "探索湿地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30011 },
    AchRow { id: 30331, category: 32, points: 10, zh: "探索灰谷", dzh: "探索灰谷，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30331 },
    AchRow { id: 30016, category: 32, points: 10, zh: "探索艾萨拉", dzh: "探索艾萨拉，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30016 },
    AchRow { id: 30148, category: 32, points: 10, zh: "探索黑海岸", dzh: "探索黑海岸，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30148 },
    AchRow { id: 30405, category: 32, points: 10, zh: "探索凄凉之地", dzh: "探索凄凉之地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30405 },
    AchRow { id: 30014, category: 32, points: 10, zh: "探索杜隆塔尔", dzh: "探索杜隆塔尔，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30014 },
    AchRow { id: 30015, category: 32, points: 10, zh: "探索尘泥沼泽", dzh: "探索尘泥沼泽，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30015 },
    AchRow { id: 30361, category: 32, points: 10, zh: "探索费伍德森林", dzh: "探索费伍德森林，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30361 },
    AchRow { id: 30357, category: 32, points: 10, zh: "探索菲拉斯", dzh: "探索菲拉斯，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30357 },
    AchRow { id: 30493, category: 32, points: 10, zh: "探索月光林地", dzh: "探索月光林地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30493 },
    AchRow { id: 30215, category: 32, points: 10, zh: "探索莫高雷", dzh: "探索莫高雷，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30215 },
    AchRow { id: 31377, category: 32, points: 10, zh: "探索希利苏斯", dzh: "探索希利苏斯，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_31377 },
    AchRow { id: 30406, category: 32, points: 10, zh: "探索石爪山脉", dzh: "探索石爪山脉，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30406 },
    AchRow { id: 30440, category: 32, points: 10, zh: "探索塔纳利斯", dzh: "探索塔纳利斯，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30440 },
    AchRow { id: 30141, category: 32, points: 10, zh: "探索泰达希尔", dzh: "探索泰达希尔，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30141 },
    AchRow { id: 30017, category: 32, points: 10, zh: "探索贫瘠之地", dzh: "探索贫瘠之地，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30017 },
    AchRow { id: 30400, category: 32, points: 10, zh: "探索千针石林", dzh: "探索千针石林，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30400 },
    AchRow { id: 30490, category: 32, points: 10, zh: "探索安戈洛环形山", dzh: "探索安戈洛环形山，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30490 },
    AchRow { id: 30618, category: 32, points: 10, zh: "探索冬泉谷", dzh: "探索冬泉谷，揭示世界地图上被覆盖的区域。", icon: "INV_Misc_Map_01", criteria: CRIT_30618 },
    AchRow { id: 1201, category: 3, points: 25, zh: "探索东部王国", dzh: "探索东部王国的所有地区。", icon: "INV_Misc_Spyglass_02", criteria: CRIT_1201 },
    AchRow { id: 1202, category: 3, points: 25, zh: "探索卡利姆多", dzh: "探索卡利姆多的所有地区。", icon: "INV_Misc_Spyglass_02", criteria: CRIT_1202 },
    AchRow { id: 1203, category: 3, points: 50, zh: "世界探索者", dzh: "探索东部王国和卡利姆多。", icon: "INV_Misc_Spyglass_03", criteria: CRIT_1203 },
    AchRow { id: 1301, category: 41, points: 10, zh: "怒焰裂谷", dzh: "击败饥饿者塔拉加曼。", icon: "Spell_Fire_LavaSpawn", criteria: CRIT_1301 },
    AchRow { id: 1302, category: 41, points: 10, zh: "哀嚎洞穴", dzh: "击败吞噬者穆坦努斯。", icon: "Spell_Nature_NullifyDisease", criteria: CRIT_1302 },
    AchRow { id: 1303, category: 41, points: 10, zh: "死亡矿井", dzh: "击败艾德温·范克里夫。", icon: "INV_Pick_02", criteria: CRIT_1303 },
    AchRow { id: 1304, category: 41, points: 10, zh: "影牙城堡", dzh: "击败大法师阿鲁高。", icon: "Spell_Shadow_RaiseDead", criteria: CRIT_1304 },
    AchRow { id: 1305, category: 41, points: 10, zh: "黑暗深渊", dzh: "击败阿库麦尔。", icon: "INV_Misc_Fish_14", criteria: CRIT_1305 },
    AchRow { id: 1306, category: 41, points: 10, zh: "监狱", dzh: "击败巴基尔·斯瑞德。", icon: "INV_Misc_Key_03", criteria: CRIT_1306 },
    AchRow { id: 1307, category: 41, points: 10, zh: "诺莫瑞根", dzh: "击败麦克尼尔·瑟玛普拉格。", icon: "INV_Misc_Gear_01", criteria: CRIT_1307 },
    AchRow { id: 1308, category: 41, points: 10, zh: "剃刀沼泽", dzh: "击败卡尔加·刺肋。", icon: "INV_Misc_Root_02", criteria: CRIT_1308 },
    AchRow { id: 1309, category: 41, points: 10, zh: "血色修道院", dzh: "击败血法师萨尔诺斯、奥法师杜安、赫洛德、大检察官怀特迈恩。", icon: "Spell_Holy_Resurrection", criteria: CRIT_1309 },
    AchRow { id: 1310, category: 41, points: 10, zh: "剃刀高地", dzh: "击败寒冰之王亚门纳尔。", icon: "Spell_Frost_FrostShock", criteria: CRIT_1310 },
    AchRow { id: 1311, category: 41, points: 10, zh: "奥达曼", dzh: "击败阿扎达斯。", icon: "Spell_Nature_Earthquake", criteria: CRIT_1311 },
    AchRow { id: 1312, category: 41, points: 10, zh: "祖尔法拉克", dzh: "击败乌克兹·沙顶。", icon: "INV_Misc_Head_Troll_01", criteria: CRIT_1312 },
    AchRow { id: 1313, category: 41, points: 10, zh: "玛拉顿", dzh: "击败瑟莱德丝公主。", icon: "INV_Misc_Idol_03", criteria: CRIT_1313 },
    AchRow { id: 1314, category: 41, points: 10, zh: "沉没的神庙", dzh: "击败伊兰尼库斯的阴影。", icon: "INV_Misc_Head_Dragon_Bronze", criteria: CRIT_1314 },
    AchRow { id: 1315, category: 41, points: 10, zh: "黑石深渊", dzh: "击败达格兰·索瑞森大帝。", icon: "INV_Hammer_Unique_Sulfuras", criteria: CRIT_1315 },
    AchRow { id: 1316, category: 41, points: 10, zh: "黑石塔下层", dzh: "击败维姆萨拉克。", icon: "INV_Misc_Head_Dragon_Black", criteria: CRIT_1316 },
    AchRow { id: 1317, category: 41, points: 10, zh: "黑石塔上层", dzh: "击败达基萨斯将军。", icon: "INV_Misc_Head_Dragon_01", criteria: CRIT_1317 },
    AchRow { id: 1318, category: 41, points: 10, zh: "厄运之槌", dzh: "击败奥兹恩、托塞德林王子、戈多克大王。", icon: "INV_Misc_Head_Gnoll_01", criteria: CRIT_1318 },
    AchRow { id: 1319, category: 41, points: 10, zh: "通灵学院", dzh: "击败黑暗院长加丁。", icon: "Spell_Shadow_Charm", criteria: CRIT_1319 },
    AchRow { id: 1320, category: 41, points: 10, zh: "斯坦索姆", dzh: "击败瑞文戴尔男爵。", icon: "INV_Misc_Head_Undead_01", criteria: CRIT_1320 },
    AchRow { id: 1401, category: 42, points: 10, zh: "奥妮克希亚的巢穴", dzh: "击败奥妮克希亚。", icon: "INV_Misc_Head_Dragon_Black", criteria: CRIT_1401 },
    AchRow { id: 1402, category: 42, points: 10, zh: "熔火之心", dzh: "击败拉格纳罗斯。", icon: "Spell_Fire_Incinerate", criteria: CRIT_1402 },
    AchRow { id: 1403, category: 42, points: 10, zh: "祖尔格拉布", dzh: "击败哈卡。", icon: "INV_Misc_Monsterclaw_04", criteria: CRIT_1403 },
    AchRow { id: 1404, category: 42, points: 10, zh: "黑翼之巢", dzh: "击败奈法利安。", icon: "INV_Misc_Shadowegg", criteria: CRIT_1404 },
    AchRow { id: 1405, category: 42, points: 10, zh: "安其拉废墟", dzh: "击败无疤者奥斯里安。", icon: "INV_Qiraj_JewelBlessed", criteria: CRIT_1405 },
    AchRow { id: 1406, category: 42, points: 10, zh: "安其拉神殿", dzh: "击败克苏恩。", icon: "INV_Misc_Ahnqirajtrinket_05", criteria: CRIT_1406 },
    AchRow { id: 1407, category: 42, points: 10, zh: "纳克萨玛斯", dzh: "击败克尔苏加德。", icon: "INV_Trinket_Naxxramas06", criteria: CRIT_1407 },
    AchRow { id: 1399, category: 41, points: 25, zh: "经典地下城大师", dzh: "完成所有经典地下城成就。", icon: "INV_Misc_Bone_HumanSkull_01", criteria: CRIT_1399 },
    AchRow { id: 1499, category: 42, points: 25, zh: "经典团队副本攻略者", dzh: "完成所有经典团队副本成就。", icon: "INV_Misc_Bone_ElfSkull_01", criteria: CRIT_1499 },
    AchRow { id: 1501, category: 5, points: 10, zh: "霍格", dzh: "击败霍格。", icon: "Ability_Hunter_Pet_Wolf", criteria: CRIT_1501 },
    AchRow { id: 1502, category: 5, points: 10, zh: "又是你？", dzh: "击败霍格10次。", icon: "INV_Misc_MonsterClaw_03", criteria: CRIT_1502 },
    AchRow { id: 1504, category: 5, points: 10, zh: "厨子的拿手菜", dzh: "在死亡矿井击败曲奇。", icon: "INV_Misc_Food_16", criteria: CRIT_1504 },
    AchRow { id: 1505, category: 5, points: 10, zh: "狮王修玛", dzh: "在贫瘠之地击败狮王修玛。", icon: "Ability_Mount_JungleTiger", criteria: CRIT_1505 },
    AchRow { id: 1506, category: 5, points: 10, zh: "吞噬者特雷姆斯", dzh: "在诅咒之地击败吞噬者特雷姆斯。", icon: "INV_Misc_Head_Dragon_01", criteria: CRIT_1506 },
    AchRow { id: 1507, category: 5, points: 25, zh: "卡扎克", dzh: "击败卡扎克。", icon: "Spell_Shadow_SummonVoidWalker", criteria: CRIT_1507 },
    AchRow { id: 1508, category: 5, points: 25, zh: "艾索雷葛斯", dzh: "击败艾索雷葛斯。", icon: "INV_Misc_Head_Dragon_Blue", criteria: CRIT_1508 },
    AchRow { id: 1509, category: 5, points: 25, zh: "艾莫莉丝", dzh: "击败艾莫莉丝。", icon: "INV_Misc_Head_Dragon_Green", criteria: CRIT_1509 },
    AchRow { id: 1510, category: 5, points: 25, zh: "莱索恩", dzh: "击败莱索恩。", icon: "INV_Misc_Head_Dragon_Green", criteria: CRIT_1510 },
    AchRow { id: 1511, category: 5, points: 25, zh: "伊索德雷", dzh: "击败伊索德雷。", icon: "INV_Misc_Head_Dragon_Green", criteria: CRIT_1511 },
    AchRow { id: 1512, category: 5, points: 25, zh: "泰拉尔", dzh: "击败泰拉尔。", icon: "INV_Misc_Head_Dragon_Green", criteria: CRIT_1512 },
    AchRow { id: 1513, category: 5, points: 25, zh: "梦魇巨龙", dzh: "击败四条梦魇巨龙。", icon: "Spell_Nature_ForceOfNature", criteria: CRIT_1513 },
    AchRow { id: 1514, category: 5, points: 50, zh: "世界首领", dzh: "击败卡扎克、艾索雷葛斯和梦魇巨龙。", icon: "INV_Misc_Head_Dragon_Black", criteria: CRIT_1514 },
    AchRow { id: 1515, category: 5, points: 25, zh: "祖尔格拉布的高阶祭司", dzh: "击败祖尔格拉布的五位高阶祭司。", icon: "INV_Misc_Head_Troll_01", criteria: CRIT_1515 },
    AchRow { id: 1523, category: 5, points: 10, zh: "伊莉莎", dzh: "在暮色森林击败伊莉莎。", icon: "Spell_Shadow_RaiseDead", criteria: CRIT_1523 },
    AchRow { id: 1524, category: 5, points: 10, zh: "奈古拉什", dzh: "在野人海岸击败奈古拉什。", icon: "INV_Misc_Head_Dragon_01", criteria: CRIT_1524 },
    AchRow { id: 1525, category: 5, points: 10, zh: "布莱克拉什", dzh: "在荒芜之地击败布莱克拉什。", icon: "INV_Misc_Head_Dragon_Bronze", criteria: CRIT_1525 },
    AchRow { id: 1526, category: 5, points: 10, zh: "赫玛图斯", dzh: "在荒芜之地击败赫玛图斯。", icon: "INV_Misc_Head_Dragon_Bronze", criteria: CRIT_1526 },
    AchRow { id: 1527, category: 5, points: 10, zh: "瑟恩纳", dzh: "在阿拉希高地击败瑟恩纳。", icon: "INV_Stone_15", criteria: CRIT_1527 },
    AchRow { id: 1528, category: 5, points: 10, zh: "密斯莱尔", dzh: "在阿拉希高地击败密斯莱尔。", icon: "Spell_Nature_Earthquake", criteria: CRIT_1528 },
    AchRow { id: 1529, category: 5, points: 10, zh: "贪婪的达古恩", dzh: "在湿地击败贪婪的达古恩。", icon: "Spell_Frost_SummonWaterElemental", criteria: CRIT_1529 },
    AchRow { id: 1530, category: 5, points: 10, zh: "沙德拉", dzh: "在辛特兰击败沙德拉。", icon: "Ability_PoisonSting", criteria: CRIT_1530 },
    AchRow { id: 1531, category: 5, points: 10, zh: "塞克隆尼亚", dzh: "在奥特兰克山脉击败塞克隆尼亚。", icon: "Spell_Nature_EarthBind", criteria: CRIT_1531 },
    AchRow { id: 1532, category: 5, points: 10, zh: "黑衣拉索里克", dzh: "在灼热峡谷击败黑衣拉索里克。", icon: "Spell_Shadow_SummonVoidWalker", criteria: CRIT_1532 },
    AchRow { id: 1533, category: 5, points: 10, zh: "污染者拉瑟莱克", dzh: "在诅咒之地击败污染者拉瑟莱克。", icon: "Spell_Shadow_Metamorphosis", criteria: CRIT_1533 },
    AchRow { id: 1534, category: 5, points: 10, zh: "德米提雅", dzh: "在东瘟疫之地击败德米提雅。", icon: "Spell_Holy_PrayerOfHealing", criteria: CRIT_1534 },
    AchRow { id: 1535, category: 5, points: 10, zh: "阿利卡拉", dzh: "在千针石林击败阿利卡拉。", icon: "Ability_Hunter_Pet_WindSerpent", criteria: CRIT_1535 },
    AchRow { id: 1536, category: 5, points: 10, zh: "幼年阿利卡拉", dzh: "在千针石林击败幼年阿利卡拉。", icon: "Ability_Hunter_Pet_WindSerpent", criteria: CRIT_1536 },
    AchRow { id: 1537, category: 5, points: 10, zh: "拉克维", dzh: "在安戈洛环形山击败拉克维。", icon: "Ability_Hunter_Pet_Raptor", criteria: CRIT_1537 },
    AchRow { id: 1538, category: 5, points: 10, zh: "艾丹娜·邪爪", dzh: "在菲拉斯击败艾丹娜·邪爪。", icon: "Ability_Hunter_Pet_Owl", criteria: CRIT_1538 },
    AchRow { id: 1539, category: 5, points: 10, zh: "赫鲁萨可汗", dzh: "在凄凉之地击败赫鲁萨可汗。", icon: "INV_Misc_Head_Centaur_01", criteria: CRIT_1539 },
    AchRow { id: 1540, category: 5, points: 10, zh: "萨巴克希斯", dzh: "在灰谷击败萨巴克希斯。", icon: "Spell_Shadow_SummonSuccubus", criteria: CRIT_1540 },
    AchRow { id: 1541, category: 5, points: 10, zh: "督军克罗姆扎", dzh: "在贫瘠之地击败督军克罗姆扎。", icon: "INV_Misc_Head_Centaur_01", criteria: CRIT_1541 },
    AchRow { id: 1542, category: 5, points: 10, zh: "亚奎门塔斯", dzh: "在塔纳利斯击败亚奎门塔斯。", icon: "Spell_Frost_SummonWaterElemental", criteria: CRIT_1542 },
    AchRow { id: 1543, category: 5, points: 10, zh: "希洛塔姆", dzh: "在冬泉谷击败希洛塔姆。", icon: "Ability_Hunter_Pet_Cat", criteria: CRIT_1543 },
    AchRow { id: 1544, category: 5, points: 10, zh: "沙迪维尔斯", dzh: "在冬泉谷击败沙迪维尔斯。", icon: "Spell_Shadow_SummonFelHunter", criteria: CRIT_1544 },
    AchRow { id: 1545, category: 5, points: 25, zh: "桑德兰王子", dzh: "在希利苏斯击败桑德兰王子。", icon: "Spell_Nature_EarthBind", criteria: CRIT_1545 },
    AchRow { id: 1546, category: 5, points: 10, zh: "克罗苏斯", dzh: "在费伍德森林击败克罗苏斯。", icon: "Spell_Fire_Incinerate", criteria: CRIT_1546 },
    AchRow { id: 1547, category: 5, points: 10, zh: "格林卡·血啸", dzh: "在千针石林击败格林卡·血啸。", icon: "Ability_Townwatch", criteria: CRIT_1547 },
    AchRow { id: 1548, category: 5, points: 10, zh: "虎王邦加拉什", dzh: "在荆棘谷击败虎王邦加拉什。", icon: "Ability_Hunter_Pet_Cat", criteria: CRIT_1548 },
    AchRow { id: 1549, category: 5, points: 25, zh: "现身受死", dzh: "击败那些原版只靠任务召唤的野外首领。", icon: "INV_Misc_Horn_01", criteria: CRIT_1549 },
    AchRow { id: 1601, category: 6, points: 25, zh: "第一章：家园", dzh: "探索家园各区域，并打通沿途的副本。", icon: "Ability_Townwatch", criteria: CRIT_1601 },
    AchRow { id: 1603, category: 6, points: 25, zh: "第二章：七大王国的残影", dzh: "探索旧人类王国的土地，并打通血色修道院。", icon: "INV_BannerPVP_01", criteria: CRIT_1603 },
    AchRow { id: 1605, category: 6, points: 25, zh: "第三章：神与半神", dzh: "探索泰坦宝库和巨魔神庙周边，并打通奥达曼、玛拉顿、祖尔法拉克和沉没的神庙。", icon: "INV_Misc_Idol_02", criteria: CRIT_1605 },
    AchRow { id: 1607, category: 6, points: 25, zh: "第四章：旧世界的余烬", dzh: "探索黑石山、瘟疫之地和两块大陆边陲，并打通沿途的副本。", icon: "INV_Misc_Head_Dragon_Black", criteria: CRIT_1607 },
    AchRow { id: 1609, category: 6, points: 50, zh: "旧世界的旅程", dzh: "完成旅程的四个章节。", icon: "INV_Misc_Book_10", criteria: CRIT_1609 },
    AchRow { id: 1602, category: 6, points: 25, zh: "第一章：家园", dzh: "探索家园各区域，并打通沿途的副本。", icon: "Ability_Townwatch", criteria: CRIT_1602 },
    AchRow { id: 1604, category: 6, points: 25, zh: "第二章：七大王国的残影", dzh: "探索旧人类王国的土地，并打通血色修道院。", icon: "INV_BannerPVP_01", criteria: CRIT_1604 },
    AchRow { id: 1606, category: 6, points: 25, zh: "第三章：神与半神", dzh: "探索泰坦宝库和巨魔神庙周边，并打通奥达曼、玛拉顿、祖尔法拉克和沉没的神庙。", icon: "INV_Misc_Idol_02", criteria: CRIT_1606 },
    AchRow { id: 1608, category: 6, points: 25, zh: "第四章：旧世界的余烬", dzh: "探索黑石山、瘟疫之地和两块大陆边陲，并打通沿途的副本。", icon: "INV_Misc_Head_Dragon_Black", criteria: CRIT_1608 },
    AchRow { id: 1610, category: 6, points: 50, zh: "旧世界的旅程", dzh: "完成旅程的四个章节。", icon: "INV_Misc_Book_10", criteria: CRIT_1610 },
];

/// Legacy level-only slice used by older paint paths.
pub const ACH_LEVEL: &[AchRow] = &[
    AchRow { id: 1001, category: 1, points: 10, zh: "10级", dzh: "达到10级。", icon: "INV_Sword_04", criteria: CRIT_1001 },
    AchRow { id: 1002, category: 1, points: 10, zh: "20级", dzh: "达到20级。", icon: "INV_Shield_06", criteria: CRIT_1002 },
    AchRow { id: 1003, category: 1, points: 10, zh: "30级", dzh: "达到30级。", icon: "INV_Helmet_25", criteria: CRIT_1003 },
    AchRow { id: 1004, category: 1, points: 10, zh: "40级", dzh: "达到40级。", icon: "Ability_Mount_RidingHorse", criteria: CRIT_1004 },
    AchRow { id: 1005, category: 1, points: 10, zh: "50级", dzh: "达到50级。", icon: "INV_Chest_Plate06", criteria: CRIT_1005 },
    AchRow { id: 1006, category: 1, points: 10, zh: "60级", dzh: "达到60级。", icon: "Spell_Holy_SealOfWisdom", criteria: CRIT_1006 },
];

