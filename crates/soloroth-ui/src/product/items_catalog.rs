//! Baked item_template catalog for `.additem` search (en / zh / pinyin / id).

use std::sync::OnceLock;

/// One searchable item row.
#[derive(Clone, Debug)]
pub struct CatalogItem {
    pub entry: u32,
    pub quality: u8,
    pub req_level: u8,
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
    // SIT1 = names only; SIT2 adds an icon leaf after py (tools/items/bake-item-icons.py).
    let with_icon = match data.get(..4) {
        Some(b"SIT1") => false,
        Some(b"SIT2") => true,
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
        data = rest;
        let en_lower = en.to_ascii_lowercase();
        out.push(CatalogItem {
            entry,
            quality,
            req_level,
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
    let s = std::str::from_utf8(&data[2..2 + n]).map_err(|_| "utf8")?.to_string();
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

/// Substring search over English (lower), Chinese, and pinyin. Ranks earlier matches first.
pub fn search(query: &str, usable: Option<UsableMe>, limit: usize) -> Vec<&'static CatalogItem> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let limit = limit.clamp(1, MAX_HITS);
    let catalog = load();

    if let Ok(id) = q.parse::<u32>() {
        if let Some(it) = get(id) {
            if usable.is_none_or(|me| item_usable(it, me)) {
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
        let at = find_at(it, &q_lower, q);
        if let Some(at) = at {
            let key = (at as u32) * 1000 + it.en_lower.len().min(999) as u32;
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
    let hits = search(q, None, MAX_HITS);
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
    }

    #[test]
    fn search_pinyin_and_zh() {
        let a = search("lushi", None, 10);
        assert!(a.iter().any(|i| i.entry == 6948));
        let b = search("炉石", None, 10);
        assert!(b.iter().any(|i| i.entry == 6948));
        let c = search("hearth", None, 10);
        assert!(c.iter().any(|i| i.entry == 6948));
    }

    #[test]
    fn resolve_id() {
        assert_eq!(resolve_one("6948").map(|i| i.entry), Some(6948));
    }
}
