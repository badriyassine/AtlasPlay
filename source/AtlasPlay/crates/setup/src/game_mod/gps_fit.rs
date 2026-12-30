//! One shared navigation script can be mapped onto a different rectangle in each cab.
//! Keep the original 7-inch calibration as a fallback. Read the default cab's GPS
//! material during setup and save only its visible rectangle, never its model.
use super::{SHOWN_PARTS, ShownPart};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use westplay_mapdata::{archive::Archive, files::GameFiles, pmd::Pmd, pmg::Pmg};
use westplay_shared::{Glass, PagePlace};

pub(super) const FILE: &str = "material/ui/westplay/stock_displays.json";
type Bounds = [f64; 4];

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Displays(BTreeMap<String, Bounds>);

fn standard() -> ShownPart {
    SHOWN_PARTS.iter().find(|(id, _)| *id == "generic").unwrap().1
}

// Only landscape panels covering most of the stock texture's width. Discard
// wrapping, tiny decorations and malformed UVs rather than hiding controls.
fn valid([l, r, t, b]: Bounds) -> bool {
    l >= 0.0
        && r <= 1.0
        && t >= 0.0
        && b <= 1.0
        && r - l >= 0.70
        && b - t >= 0.36
        && (1.18..=2.4).contains(&((r - l) / (b - t)))
}

fn rectangle(points: impl Iterator<Item = Option<[f32; 2]>>) -> Option<Bounds> {
    let mut area = [1.0f64, 0.0, 1.0, 0.0];
    for vertex in points {
        let [u, v] = vertex?.map(f64::from);
        if !u.is_finite() || !v.is_finite() {
            return None;
        }
        area = [area[0].min(u), area[1].max(u), area[2].min(v), area[3].max(v)];
    }
    valid(area).then_some(area)
}

fn model_bounds(game: &GameFiles, path: &str, materials: &mut BTreeMap<String, bool>) -> Option<Bounds> {
    let model = path.strip_suffix(".pmd")?;
    if !model.starts_with("vehicle/") || model.contains("..") || model.contains(['\\', ':']) {
        return None;
    }
    let descriptor = game.read(path).ok()??;
    let paths = Pmd::read(&descriptor)?.materials(None);
    let mut panels = BTreeSet::new();
    for (n, mat) in paths.iter().enumerate() {
        let mat = mat.trim_start_matches('/');
        if !mat.ends_with(".mat") || mat.contains("..") || mat.contains(['\\', ':']) {
            continue;
        }
        if *materials.entry(mat.to_owned()).or_insert_with(|| {
            game.read(mat).ok().flatten().is_some_and(|data| String::from_utf8_lossy(&data).contains("/gps.tobj"))
        }) {
            panels.insert(n);
        }
    }
    if panels.is_empty() {
        return None;
    }
    let data = game.read(&format!("{model}.pmg")).ok()??;
    let geometry = Pmg::read(&data)?;
    (0..geometry.piece_count()?).find_map(|i| {
        if !panels.contains(&geometry.material(i)?) {
            return None;
        }
        let piece = geometry.piece(i)?;
        if !(4..=4096).contains(&piece.vertices) {
            return None;
        }
        rectangle((0..piece.vertices).map(|v| geometry.coordinate(&piece, v)))
    })
}

impl Displays {
    pub fn measure(game: &GameFiles, models: &BTreeMap<String, BTreeSet<String>>) -> Self {
        let mut materials = BTreeMap::new();
        let mut measured = BTreeMap::new();
        for (truck, paths) in models {
            // These cabs already have a measured factory calibration.
            if matches!(truck.as_str(), "scania.s_2016" | "scania.r_2016" | "scania.s_2024e") {
                continue;
            }
            if let Some(bounds) = paths.iter().find_map(|p| model_bounds(game, p, &mut materials)) {
                measured.insert(truck.clone(), bounds);
            }
        }
        Self(measured)
    }

    pub fn from_data(data: &[u8]) -> Option<Self> {
        let result: Self = serde_json::from_slice(data).ok()?;
        result.0.values().all(|area| valid(*area)).then_some(result)
    }

    // Place the shared image over the union, leaving the original resolution
    // untouched if the installed trucks share the same screen rectangle.
    pub fn area(&self) -> ShownPart {
        self.0.values().fold(standard(), |area, &[l, r, t, b]| ShownPart {
            left: area.left.min(l),
            right: area.right.max(r),
            top: area.top.min(t),
            bottom: area.bottom.max(b),
        })
    }

    fn place(&self, id: &str) -> PagePlace {
        let model = id.strip_prefix("vehicle.").unwrap_or(id);
        let base = standard();
        let [l, r, t, b] = self.0.get(model).copied().unwrap_or([base.left, base.right, base.top, base.bottom]);
        let area = self.area();
        let (w, h) = (area.right - area.left, area.bottom - area.top);
        // Stock GPS is square. Its UV aspect ratio is the visible panel's shape.
        Glass {
            left: (l - area.left) / w,
            right: (r - area.left) / w,
            top: (t - area.top) / h,
            bottom: (b - area.top) / h,
            width_cm: r - l,
            height_cm: b - t,
        }
        .place()
    }
}

/// Read on a truck or layout change only. An old integration retains its original placement.
pub fn stock_page(mod_path: &Path, id: &str) -> Option<PagePlace> {
    let bytes = Archive::open(mod_path).ok()?.read(FILE).ok()??;
    Some(Displays::from_data(&bytes)?.place(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fits_different_panels_and_retains_the_original_defaults() {
        let default = Displays::default();
        let scania = default.place("vehicle.scania.s_2016");
        assert_eq!(scania, westplay_shared::page_place(0, "vehicle.scania.s_2016"));
        let area = rectangle([[0.0, 0.2], [1.0, 0.2], [1.0, 0.7625], [0.0, 0.7625]].into_iter().map(Some)).unwrap();
        let displays = Displays(BTreeMap::from([("man.tgx_2020".into(), area)]));
        let fitted = displays.place("vehicle.man.tgx_2020");
        assert_eq!(fitted.height, 720);
        assert!(fitted.top > 0 && fitted.top + fitted.rows == 720);
        assert_eq!(fitted.width, 1280);
        assert_eq!(displays.place("unknown"), displays.place("scania.r_2016"));
        assert_ne!(displays.place("unknown"), fitted);
        assert!(Displays::from_data(br#"{"bad":[0,0,0,0]}"#).is_none());
        assert!(rectangle([Some([0.1, f32::NAN])].into_iter()).is_none());
    }

    #[test]
    fn measures_the_cab_gps_material_and_round_trips_its_placement() {
        use crate::game_mod::{build, game_screens_current, install};
        use crate::tablet::{self, Slot, Spot};
        use westplay_mapdata::files::Mount;

        let root = std::env::temp_dir().join(format!("atlas-fit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Use the project's own mesh generator as a stand-in for a vehicle. Mapping
        // its 720 screen rows to a 1280-row surface makes a 16:9 panel in a square.
        let accessories = tablet::files(
            &[Spot::new("man.tgx", Slot::DashboardSet)],
            &BTreeMap::new(),
            "/vehicle/truck/gps.tobj",
            1280,
        )
        .unwrap();
        let write = |path: &str, data: &[u8]| {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, data).unwrap();
        };
        for (path, bytes) in accessories {
            if path.ends_with(".mat") || path.ends_with(".pmd") || path.ends_with(".pmg") {
                write(&path, &bytes);
            }
        }
        let path = "vehicle/truck/upgrade/westplay_tablet/westplay_tablet.pmd";
        write("def/vehicle/truck/man.tgx/interior/cab.sii",format!(
            "SiiNunit\n{{\naccessory_interior_data : test.man.tgx\n{{\n model: \"/{path}\"\n gps_path: \"/ui/gps.sii\"\n}}\n}}\n"
        ).as_bytes());
        let game = GameFiles::new(vec![Mount::Folder(root.clone())]);
        let bounds = model_bounds(&game, path, &mut BTreeMap::new()).unwrap();
        assert!((bounds[3] - bounds[2] - 0.5625).abs() < 0.0001);
        write("ui/gps.sii",b"SiiNunit\n{\nui::window : _nameless.1 {\n my_children: 1\n my_children[0]: _nameless.2\n}\nui::group : _nameless.2 {\n coords_l: 0\n coords_r: 255\n coords_t: 255\n coords_b: 0\n id: 100\n my_children: 0\n my_parent: _nameless.1\n}\n}\n");
        let (bytes, _) = build(&game, &[], &crate::cab_mark::Marks::default()).unwrap();
        let file = install(&bytes, &root, crate::game::Kind::Ets2).unwrap();
        let fitted = stock_page(&file, "vehicle.man.tgx").unwrap();
        assert_eq!(fitted.height, 720);
        assert!(fitted.rows < 720);
        assert_ne!(stock_page(&file, "vehicle.scania.r_2016").unwrap(), fitted);
        assert!(game_screens_current(&game, &file));
        let _ = std::fs::remove_dir_all(&root);
    }
}
