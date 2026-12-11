//! Baked item_template catalog for `.additem` search (en / zh / pinyin / id).

use std::sync::OnceLock;

/// One searchable item row.
#[derive(Clone, Debug)]
pub struct CatalogItem {
    pub entry: u32,
    pub quality: u8,
    pub req_level: u8,
    /// `item_template.class` (weapon = 2, armor = 4, …).
    pub class: u8,
    pub subclass: u8,
    /// `item_template.inventory_type` (head = 1, chest = 5, …).
    pub inventory_type: u8,
    /// Armor/weapon kind letter from the old Items addon (`a` cloth … `d` plate, `s` shield, …).
    pub kind: u8,
    pub class_mask: u16,
    pub race_mask: u8,
    pub en: String,
    pub zh: String,
    /// `"initials fullpinyin"` (lower ASCII), empty when no Chinese name.
    pub py: String,
    /// Extensionless `Interface\Icons\…` leaf (`INV_Misc_Rune_01`); empty when unknown.
    pub icon: String,
    en_lower: String,
}

impl CatalogItem {
    /// Display name: Chinese when present.
    pub fn label(&self) -> &str {
        if self.zh.is_empty() {
            &self.en
        } else {
            &self.zh
        }
    }
}

/// Auction-house-style filters; `None` means all values in that dimension.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ItemFilter {
    pub quality: Option<u8>,
    pub class: Option<u8>,
    pub subclass: Option<u8>,
    pub slot: Option<u8>,
}

impl ItemFilter {
    pub fn is_active(self) -> bool {
        self.quality.is_some()
            || self.class.is_some()
            || self.subclass.is_some()
            || self.slot.is_some()
    }

    fn matches(self, it: &CatalogItem) -> bool {
        self.quality.is_none_or(|v| it.quality == v)
            && self.class.is_none_or(|v| it.class == v)
            && self.subclass.is_none_or(|v| it.subclass == v)
            && self.slot.is_none_or(|v| it.inventory_type == v)
    }
}

/// One dropdown row; `None` is the「全部」row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterOption {
    pub id: Option<u8>,
    pub label: &'static str,
}

pub const QUALITY_OPTIONS: [FilterOption; 8] = [
    FilterOption {
        id: None,
        label: "全部品质",
    },
    FilterOption {
        id: Some(0),
        label: "粗糙",
    },
    FilterOption {
        id: Some(1),
        label: "普通",
    },
    FilterOption {
        id: Some(2),
        label: "优秀",
    },
    FilterOption {
        id: Some(3),
        label: "精良",
    },
    FilterOption {
        id: Some(4),
        label: "史诗",
    },
    FilterOption {
        id: Some(5),
        label: "传说",
    },
    FilterOption {
        id: Some(6),
        label: "神器",
    },
];

/// All live 1.12 template classes, with obsolete DBC-only classes omitted.
pub const CLASS_OPTIONS: [FilterOption; 13] = [
    FilterOption {
        id: None,
        label: "全部类型",
    },
    FilterOption {
        id: Some(0),
        label: "消耗品",
    },
    FilterOption {
        id: Some(1),
        label: "容器",
    },
    FilterOption {
        id: Some(2),
        label: "武器",
    },
    FilterOption {
        id: Some(4),
        label: "护甲",
    },
    FilterOption {
        id: Some(5),
        label: "材料",
    },
    FilterOption {
        id: Some(6),
        label: "弹药",
    },
    FilterOption {
        id: Some(7),
        label: "商品",
    },
    FilterOption {
        id: Some(9),
        label: "配方",
    },
    FilterOption {
        id: Some(11),
        label: "箭袋",
    },
    FilterOption {
        id: Some(12),
        label: "任务物品",
    },
    FilterOption {
        id: Some(13),
        label: "钥匙",
    },
    FilterOption {
        id: Some(15),
        label: "杂项",
    },
];

/// The reference auction inventory-slot rows (`0x8070b0`), in the same order.
pub const SLOT_OPTIONS: [FilterOption; 15] = [
    FilterOption {
        id: None,
        label: "全部部位",
    },
    FilterOption {
        id: Some(1),
        label: "头部",
    },
    FilterOption {
        id: Some(2),
        label: "颈部",
    },
    FilterOption {
        id: Some(3),
        label: "肩部",
    },
    FilterOption {
        id: Some(4),
        label: "衬衣",
    },
    FilterOption {
        id: Some(5),
        label: "胸部",
    },
    FilterOption {
        id: Some(6),
        label: "腰部",
    },
    FilterOption {
        id: Some(7),
        label: "腿部",
    },
    FilterOption {
        id: Some(8),
        label: "脚部",
    },
    FilterOption {
        id: Some(9),
        label: "手腕",
    },
    FilterOption {
        id: Some(10),
        label: "手部",
    },
    FilterOption {
        id: Some(11),
        label: "手指",
    },
    FilterOption {
        id: Some(12),
        label: "饰品",
    },
    FilterOption {
        id: Some(16),
        label: "背部",
    },
    FilterOption {
        id: Some(23),
        label: "副手物品",
    },
];

/// Subclasses offered for the selected type; only those present in 1.12 templates are listed.
pub fn subclass_options(class: Option<u8>) -> Vec<FilterOption> {
    let names: &[(u8, &str)] = match class {
        Some(0) => &[(0, "消耗品")],
        Some(1) => &[(0, "背包"), (1, "灵魂袋"), (2, "草药袋"), (3, "附魔袋")],
        Some(2) => &[
            (0, "单手斧"),
            (1, "双手斧"),
            (2, "弓"),
            (3, "枪"),
            (4, "单手锤"),
            (5, "双手锤"),
            (6, "长柄武器"),
            (7, "单手剑"),
            (8, "双手剑"),
            (10, "法杖"),
            (11, "单手异界武器"),
            (13, "拳套"),
            (14, "其他"),
            (15, "匕首"),
            (16, "投掷武器"),
            (17, "矛"),
            (18, "弩"),
            (19, "魔杖"),
            (20, "鱼竿"),
        ],
        Some(4) => &[
            (0, "其他"),
            (1, "布甲"),
            (2, "皮甲"),
            (3, "锁甲"),
            (4, "板甲"),
            (6, "盾牌"),
            (7, "圣契"),
            (8, "神像"),
            (9, "图腾"),
        ],
        Some(5) => &[(0, "材料")],
        Some(6) => &[(2, "箭"), (3, "子弹")],
        Some(7) => &[(0, "商品"), (1, "零件"), (2, "爆炸物"), (3, "装置")],
        Some(9) => &[
            (0, "书籍"),
            (1, "制皮"),
            (2, "裁缝"),
            (3, "工程学"),
            (4, "锻造"),
            (5, "烹饪"),
            (6, "炼金术"),
            (7, "急救"),
            (8, "附魔"),
            (9, "钓鱼"),
        ],
        Some(11) => &[(2, "箭袋"), (3, "弹药包")],
        Some(12) => &[(0, "任务物品")],
        Some(13) => &[(0, "钥匙"), (1, "开锁工具")],
        Some(15) => &[(0, "杂项")],
        None => {
            return vec![FilterOption {
                id: None,
                label: "全部子类",
            }]
        }
        _ => &[],
    };
    std::iter::once(FilterOption {
        id: None,
        label: "全部子类",
    })
    .chain(names.iter().map(|&(id, label)| FilterOption {
        id: Some(id),
        label,
    }))
    .collect()
}

/// Player facts for the「我能用」filter (1.12 class/race ids).
#[derive(Clone, Copy, Debug)]
pub struct UsableMe {
    pub level: u8,
    pub class_id: u8,
    pub race_id: u8,
}

impl UsableMe {
    fn class_bit(self) -> u16 {
        1u16 << (self.class_id.saturating_sub(1).min(15))
    }

    fn race_bit(self) -> u8 {
        1u8 << (self.race_id.saturating_sub(1).min(7))
    }

    fn armor_rank(self) -> u8 {
        let heavy = self.level >= 40;
        match self.class_id {
            1 | 2 => {
                if heavy {
                    4
                } else {
                    3
                }
            } // warrior / paladin
            3 | 7 => {
                if heavy {
                    3
                } else {
                    2
                }
            } // hunter / shaman
            4 | 11 => 2, // rogue / druid
            _ => 1,      // cloth
        }
    }

    fn uses_shield(self) -> bool {
        matches!(self.class_id, 1 | 2 | 7)
    }
}

const MAX_HITS: usize = 400;
const BIN: &[u8] = include_bytes!("../../data/items.bin");

static CATALOG: OnceLock<Vec<CatalogItem>> = OnceLock::new();
static BY_ENTRY: OnceLock<std::collections::HashMap<u32, usize>> = OnceLock::new();

fn load() -> &'static [CatalogItem] {
    CATALOG.get_or_init(|| {
        let items = parse_bin(BIN).expect("items.bin");
        let mut map = std::collections::HashMap::with_capacity(items.len());
        for (i, it) in items.iter().enumerate() {
            map.insert(it.entry, i);
        }
        let _ = BY_ENTRY.set(map);
        items
    })
}

fn by_entry() -> &'static std::collections::HashMap<u32, usize> {
    let _ = load();
    BY_ENTRY.get().expect("by_entry after load")
}

fn parse_bin(mut data: &[u8]) -> Result<Vec<CatalogItem>, &'static str> {
    // SIT1 = names; SIT2 adds an icon; SIT3 adds class/subclass/inventory_type after the icon.
    let (with_icon, with_filters) = match data.get(..4) {
        Some(b"SIT1") => (false, false),
        Some(b"SIT2") => (true, false),
        Some(b"SIT3") => (true, true),
        _ => return Err("bad magic"),
    };
    if data.len() < 8 {
        return Err("bad magic");
    }
    let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    data = &data[8..];
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if data.len() < 10 {
            return Err("truncated header");
        }
        let entry = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let quality = data[4];
        let req_level = data[5];
        let kind = data[6];
        let class_mask = u16::from_le_bytes(data[7..9].try_into().unwrap());
        let race_mask = data[9];
        data = &data[10..];
        let (en, rest) = read_str(data)?;
        let (zh, rest) = read_str(rest)?;
        let (py, rest) = read_str(rest)?;
        let (icon, rest) = if with_icon {
            read_str(rest)?
        } else {
            (String::new(), rest)
        };
        let (class, subclass, inventory_type, rest) = if with_filters {
            if rest.len() < 3 {
                return Err("truncated filter fields");
            }
            (rest[0], rest[1], rest[2], &rest[3..])
        } else {
            (0, 0, 0, rest)
        };
        data = rest;
        let en_lower = en.to_ascii_lowercase();
        out.push(CatalogItem {
            entry,
            quality,
            req_level,
            class,
            subclass,
            inventory_type,
            kind,
            class_mask,
            race_mask,
            en,
            zh,
            py,
            icon,
            en_lower,
        });
    }
    Ok(out)
}

fn read_str(data: &[u8]) -> Result<(String, &[u8]), &'static str> {
    if data.len() < 2 {
        return Err("truncated len");
    }
    let n = u16::from_le_bytes(data[0..2].try_into().unwrap()) as usize;
    if data.len() < 2 + n {
        return Err("truncated str");
    }
    let s = std::str::from_utf8(&data[2..2 + n])
        .map_err(|_| "utf8")?
        .to_string();
    Ok((s, &data[2 + n..]))
}

/// Look up by entry id.
pub fn get(entry: u32) -> Option<&'static CatalogItem> {
    by_entry().get(&entry).map(|&i| &load()[i])
}

fn item_usable(it: &CatalogItem, me: UsableMe) -> bool {
    if it.req_level > me.level {
        return false;
    }
    if it.class_mask & me.class_bit() == 0 {
        return false;
    }
    if it.race_mask & me.race_bit() == 0 {
        return false;
    }
    match it.kind {
        b's' => me.uses_shield(),
        b'a' | b'b' | b'c' | b'd' => {
            let rank = match it.kind {
                b'a' => 1,
                b'b' => 2,
                b'c' => 3,
                b'd' => 4,
                _ => 0,
            };
            rank <= me.armor_rank()
        }
        _ => true,
    }
}

/// Substring search over English (lower), Chinese, and pinyin, with optional catalog filters.
/// An empty query browses a category when at least one filter is selected.
pub fn search(
    query: &str,
    usable: Option<UsableMe>,
    filter: ItemFilter,
    limit: usize,
) -> Vec<&'static CatalogItem> {
    let q = query.trim();
    if q.is_empty() && !filter.is_active() {
        return Vec::new();
    }
    let limit = limit.clamp(1, MAX_HITS);
    let catalog = load();

    if let Ok(id) = q.parse::<u32>() {
        if let Some(it) = get(id) {
            if usable.is_none_or(|me| item_usable(it, me)) && filter.matches(it) {
                return vec![it];
            }
        }
    }

    let q_lower = q.to_ascii_lowercase();
    let mut ranked: Vec<(u32, usize)> = Vec::new();
    for (i, it) in catalog.iter().enumerate() {
        if let Some(me) = usable {
            if !item_usable(it, me) {
                continue;
            }
        }
        if !filter.matches(it) {
            continue;
        }
        let at = if q.is_empty() {
            Some(0)
        } else {
            find_at(it, &q_lower, q)
        };
        if let Some(at) = at {
            let key = if q.is_empty() {
                it.entry
            } else {
                (at as u32) * 1000 + it.en_lower.len().min(999) as u32
            };
            ranked.push((key, i));
            if ranked.len() >= limit * 4 && ranked.len() >= 2000 {
                // Soft cap while scanning; still sort/truncate below.
                break;
            }
        }
    }
    ranked.sort_by_key(|(k, _)| *k);
    ranked
        .into_iter()
        .take(limit)
        .map(|(_, i)| &catalog[i])
        .collect()
}

fn find_at(it: &CatalogItem, q_lower: &str, q_raw: &str) -> Option<usize> {
    if let Some(at) = it.en_lower.find(q_lower) {
        return Some(at);
    }
    if !it.zh.is_empty() {
        if let Some(at) = it.zh.find(q_raw) {
            return Some(at);
        }
    }
    if !it.py.is_empty() {
        if let Some(at) = it.py.find(q_lower) {
            return Some(at);
        }
    }
    None
}

/// Build the empty-query list: favourites then recent (skipping missing ids).
pub fn base_list(fav: &[u32], recent: &[u32]) -> Vec<&'static CatalogItem> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for &e in fav.iter().chain(recent.iter()) {
        if seen.insert(e) {
            if let Some(it) = get(e) {
                out.push(it);
            }
        }
    }
    out
}

/// Exact one-hit resolve for `/gi name [count]`.
pub fn resolve_one(query: &str) -> Option<&'static CatalogItem> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    if let Ok(id) = q.parse::<u32>() {
        return get(id);
    }
    let hits = search(q, None, ItemFilter::default(), MAX_HITS);
    if hits.is_empty() {
        return None;
    }
    let top = hits[0];
    let exact = top.en.eq_ignore_ascii_case(q) || top.zh == q;
    if hits.len() == 1 || exact {
        Some(top)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_hearthstone() {
        let it = get(6948).expect("hearthstone");
        assert_eq!(it.en, "Hearthstone");
        assert_eq!(it.zh, "炉石");
        assert!(it.py.contains("lushi"));
        assert_eq!(it.icon, "INV_Misc_Rune_01");
        assert_eq!((it.class, it.subclass, it.inventory_type), (15, 0, 0));
        let sword = get(25).expect("Worn Shortsword");
        assert_eq!(
            (sword.class, sword.subclass, sword.inventory_type),
            (2, 7, 21)
        );
    }

    #[test]
    fn filters_browse_empty_queries_and_combine() {
        let arrows = search(
            "",
            None,
            ItemFilter {
                class: Some(6),
                subclass: Some(2),
                ..Default::default()
            },
            20,
        );
        assert!(!arrows.is_empty());
        assert!(arrows.iter().all(|i| i.class == 6 && i.subclass == 2));

        let rare_heads = search(
            "",
            None,
            ItemFilter {
                quality: Some(3),
                class: Some(4),
                slot: Some(1),
                ..Default::default()
            },
            20,
        );
        assert!(!rare_heads.is_empty());
        assert!(rare_heads
            .iter()
            .all(|i| i.quality == 3 && i.class == 4 && i.inventory_type == 1));

        let sword_filter = ItemFilter {
            class: Some(2),
            subclass: Some(7),
            slot: Some(21),
            ..Default::default()
        };
        assert!(search("Worn Shortsword", None, sword_filter, 20)
            .iter()
            .any(|i| i.entry == 25));
        assert!(search(
            "25",
            None,
            ItemFilter {
                quality: Some(4),
                ..sword_filter
            },
            20,
        )
        .is_empty());
    }

    #[test]
    fn search_pinyin_and_zh() {
        let a = search("lushi", None, ItemFilter::default(), 10);
        assert!(a.iter().any(|i| i.entry == 6948));
        let b = search("炉石", None, ItemFilter::default(), 10);
        assert!(b.iter().any(|i| i.entry == 6948));
        let c = search("hearth", None, ItemFilter::default(), 10);
        assert!(c.iter().any(|i| i.entry == 6948));
    }

    #[test]
    fn resolve_id() {
        assert_eq!(resolve_one("6948").map(|i| i.entry), Some(6948));
    }
}
