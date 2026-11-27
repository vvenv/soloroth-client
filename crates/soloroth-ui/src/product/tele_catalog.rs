//! Baked `game_tele` catalog for `.tele` search (en / zh / pinyin).

use std::sync::OnceLock;

/// One searchable teleport row.
#[derive(Clone, Debug)]
pub struct CatalogTele {
    pub name: String,
    pub zh: String,
    pub py: String,
    pub map: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    name_lower: String,
}

impl CatalogTele {
    pub fn label(&self) -> String {
        if self.zh.is_empty() {
            self.name.clone()
        } else {
            format!("{}  {}", self.zh, self.name)
        }
    }
}

fn load() -> &'static [CatalogTele] {
    static CAT: OnceLock<Vec<CatalogTele>> = OnceLock::new();
    CAT.get_or_init(|| {
        parse_bin(include_bytes!("../../data/tele.bin")).unwrap_or_else(|e| {
            eprintln!("soloroth-ui: tele.bin: {e}");
            Vec::new()
        })
    })
}

fn parse_bin(mut data: &[u8]) -> Result<Vec<CatalogTele>, &'static str> {
    if data.len() < 8 || &data[..4] != b"STE1" {
        return Err("bad magic");
    }
    let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    data = &data[8..];
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (name, rest) = read_str(data)?;
        let (zh, rest) = read_str(rest)?;
        let (py, rest) = read_str(rest)?;
        if rest.len() < 16 {
            return Err("truncated coords");
        }
        let map = u32::from_le_bytes(rest[0..4].try_into().unwrap());
        let x = f32::from_le_bytes(rest[4..8].try_into().unwrap());
        let y = f32::from_le_bytes(rest[8..12].try_into().unwrap());
        let z = f32::from_le_bytes(rest[12..16].try_into().unwrap());
        data = &rest[16..];
        let name_lower = name.to_ascii_lowercase();
        out.push(CatalogTele {
            name,
            zh,
            py,
            map,
            x,
            y,
            z,
            name_lower,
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

/// Look up by exact `.tele` name (case-insensitive).
pub fn by_name(name: &str) -> Option<&'static CatalogTele> {
    let q = name.to_ascii_lowercase();
    load().iter().find(|t| t.name_lower == q)
}

pub fn get(index: usize) -> Option<&'static CatalogTele> {
    load().get(index)
}

pub fn len() -> usize {
    load().len()
}

/// Favourites / recent names as catalog indices (order preserved, missing dropped).
pub fn base_list(fav: &[String], recent: &[String]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for name in fav.iter().chain(recent.iter()) {
        if let Some(i) = load().iter().position(|t| t.name.eq_ignore_ascii_case(name)) {
            if seen.insert(i) {
                out.push(i);
            }
        }
    }
    out
}

/// Substring search over English, Chinese, and pinyin.
pub fn search(query: &str, limit: usize) -> Vec<usize> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let ql = q.to_ascii_lowercase();
    let mut scored: Vec<(u32, usize)> = Vec::new();
    for (i, t) in load().iter().enumerate() {
        let score = if t.name_lower == ql {
            0
        } else if t.zh == q {
            1
        } else if t.name_lower.starts_with(&ql) || t.zh.starts_with(q) {
            2
        } else if t.name_lower.contains(&ql) || t.zh.contains(q) || t.py.contains(&ql) {
            3
        } else {
            continue;
        };
        scored.push((score, i));
    }
    scored.sort_by_key(|(s, _)| *s);
    scored.into_iter().take(limit).map(|(_, i)| i).collect()
}

pub fn resolve_one(query: &str) -> Option<&'static CatalogTele> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    if let Some(t) = by_name(q) {
        return Some(t);
    }
    let hits = search(q, 8);
    if hits.len() == 1 {
        return get(hits[0]);
    }
    // Exact zh unique.
    let zh: Vec<_> = load().iter().filter(|t| t.zh == q).collect();
    if zh.len() == 1 {
        return Some(zh[0]);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads() {
        assert!(len() > 900);
        assert!(by_name("Orgrimmar").is_some());
        let hits = search("奥格", 10);
        assert!(!hits.is_empty());
    }

    #[test]
    fn capital_districts_have_zh() {
        let honor = by_name("ValleyOfHonor").expect("ValleyOfHonor");
        assert_eq!(honor.zh, "荣誉谷");
        assert!(honor.py.contains("rongyugu"));
        assert_eq!(by_name("TheDrag").expect("TheDrag").zh, "暗巷区");
        assert!(!search("荣誉", 5).is_empty());
    }
}
