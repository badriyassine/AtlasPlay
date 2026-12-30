//! Find truck GPS screens from the installed game, including UK and other cab variants.
//! Only actual navigation scripts are eligible. Do not replace instrument clusters,
//! portable accessories, existing per-model layouts or files from the player's mods.

use std::collections::{BTreeMap, BTreeSet};

use westplay_mapdata::{files::GameFiles, sii};
use westplay_shared::{ScreenLayout, TRUCK_GPS, screen_layouts};

use super::{SCREEN_ON_GROUP, STOCK_GPS, blocks, field, patch_gps_script, texture_name};

pub(super) const LIST: &str = "material/ui/westplay/truck_gps.txt";

#[derive(Default)]
pub(super) struct Screens {
    pub scripts: BTreeMap<String, Vec<u8>>,
    pub models: BTreeSet<String>,
    pub stock: BTreeMap<String, BTreeSet<String>>,
    pub skipped: Vec<String>,
}

impl Screens {
    pub fn list(&self) -> Vec<u8> {
        let mut entries = self.scripts.keys().map(|path| format!("{path}\n")).collect::<String>();
        for (id, models) in &self.stock {
            for model in models {
                entries.push_str(&format!("{id} {model}\n"));
            }
        }
        entries.into_bytes()
    }
}

fn script_path(raw: &str) -> Option<&str> {
    let path = raw.strip_prefix('/').unwrap_or(raw);
    (path.starts_with("ui/")
        && path.ends_with(".sii")
        && path.split('/').all(|s| {
            !s.is_empty()
                && !s.starts_with('.')
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        }))
    .then_some(path)
}

/// Unknown layouts are optional. Never write half an overlay if the game's UI format changes.
fn patch(text: &str, texture: &str, rows: u32) -> Option<Vec<u8>> {
    if text.contains("_nameless.westplay.screen") {
        return None;
    }
    let lines: Vec<_> = text.lines().collect();
    let ui = blocks(&lines);
    let mut groups = ui.iter().filter(|b| b.kind == "ui::group" && field(&lines, b, "id") == Some(SCREEN_ON_GROUP));
    let group = groups.next()?;
    if groups.next().is_some() || !ui.iter().any(|b| b.kind == "ui::window") {
        return None;
    }
    let get = |key| field(&lines, group, key);
    let children: usize = get("my_children")?.parse().ok()?;
    if children > lines.len() || (0..children).any(|i| field(&lines, group, &format!("my_children[{i}]")).is_none()) {
        return None;
    }
    let coord = |key| get(key)?.parse::<f64>().ok().filter(|x| x.is_finite());
    if coord("coords_r")? <= coord("coords_l")? || coord("coords_t")? <= coord("coords_b")? {
        return None;
    }
    let script = patch_gps_script(text, texture, None, rows).ok()?;
    (script.matches("_nameless.westplay.screen").count() == 2).then(|| script.into_bytes())
}

pub(super) fn discover(game: &GameFiles, index: usize) -> Screens {
    let mut screens = Screens::default();
    let mut paths: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut instruments = BTreeSet::new();
    for id in game.dirs("def/vehicle/truck").unwrap_or_default() {
        let dir = format!("def/vehicle/truck/{id}/interior");
        for name in game.list(&dir).unwrap_or_default().into_iter().filter(|name| name.ends_with(".sii")) {
            let Ok(units) = sii::read_units(game, &format!("{dir}/{name}")) else { continue };
            for unit in units.iter().filter(|u| u.class == "accessory_interior_data") {
                if let Some(dash) = unit.get("dashboard_path").and_then(script_path) {
                    instruments.insert(dash.to_ascii_lowercase());
                }
                // The stock GPS is also the game's default when gps_path is omitted.
                let Some(path) = script_path(unit.get("gps_path").unwrap_or(STOCK_GPS)) else { continue };
                if path == STOCK_GPS
                    && let Some(model) = unit.get("model")
                {
                    screens.stock.entry(id.clone()).or_default().insert(model.trim_start_matches('/').to_owned());
                }
                paths.entry(path.to_ascii_lowercase()).or_default().insert(id.clone());
            }
        }
    }
    let texture = texture_name(&screen_layouts()[index]);
    let rows = ScreenLayout::texture_height(index);
    for (path, ids) in paths {
        if instruments.contains(&path) {
            continue;
        }
        if let Some(layout) = screen_layouts().iter().find(|l| l.gps_scripts.contains(&path.as_str())) {
            if !matches!(layout.id, "ob-gps" | "man-lions-24" | "scania-touring")
                && game.read(&path).ok().flatten().is_some()
            {
                screens.models.extend(ids);
            }
            continue;
        }
        if path.contains("dlc_toys") || path.contains("/accessory/") {
            continue;
        }
        let script = game
            .read(&path)
            .ok()
            .flatten()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .and_then(|text| patch(&text, &texture, rows));
        match script {
            Some(bytes) => {
                screens.models.extend(ids);
                screens.scripts.insert(path, bytes);
            }
            None => screens.skipped.push(path),
        }
    }
    screens
}

pub(super) fn layout_index() -> usize {
    screen_layouts().iter().position(|layout| layout.id == TRUCK_GPS).expect("truck GPS layout")
}
