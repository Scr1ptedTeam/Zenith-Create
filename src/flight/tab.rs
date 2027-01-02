//! Вкладка творческого режима: разделы Simulated, Aeronautics и Offroad, каждый под своим баннером.
//! Вид — как у `SimulatedCreativeTab` Create Simulated (MIT), `THIRD_PARTY_NOTICES.md`; сами
//! картинки берутся из официальных jar.

use mod_api::{ClientHost, CreativeTabEdit, Identifier, ItemStack};
use std::sync::{Mutex, MutexGuard};

pub const ID: &str = "physblock_aeronautics:aeronautics";
const ROW: usize = 9;

struct Section {
    title: &'static str,
    banner: &'static str,
    color: u32,
    shade: u32,
    back: u32,
    /// Порядок — как в оригинале; чего в игре ещё нет, то пропускается.
    items: &'static [&'static str],
}

static SECTIONS: [Section; 3] = [
    Section {
        title: "simulated.simulated_section.simulated",
        banner: "simulated:gui/sprites/banner",
        color: 0xFFFF_EB8C,
        shade: 0xFFCE_A05A,
        back: 0xAA39_231C,
        items: &[
            "simulated:physics_assembler",
            "simulated:swivel_bearing",
            "simulated:rope_winch",
            "simulated:rope_connector",
            "simulated:iron_handle",
            "simulated:copper_handle",
            "simulated:directional_gearshift",
            "simulated:torsion_spring",
            "simulated:auger_shaft",
            "simulated:auger_cog",
            "simulated:red_portable_engine",
            "simulated:laser_pointer",
            "simulated:laser_sensor",
            "simulated:velocity_sensor",
            "simulated:altitude_sensor",
            "simulated:gimbal_sensor",
            "simulated:navigation_table",
            "simulated:optical_sensor",
            "simulated:docking_connector",
            "simulated:analog_transmission",
            "simulated:steering_wheel",
            "simulated:throttle_lever",
            "simulated:linked_typewriter",
            "simulated:directional_linked_receiver",
            "simulated:modulating_linked_receiver",
            "simulated:redstone_accumulator",
            "simulated:redstone_inductor",
            "simulated:redstone_magnet",
            "simulated:white_symmetric_sail",
            "simulated:white_nameplate",
            "simulated:contraption_diagram",
            "simulated:spring",
            "simulated:rope_coupling",
            "simulated:gyroscopic_mechanism",
            "simulated:engine_assembly",
            "minecraft:slime_ball",
            "simulated:honey_glue",
            "simulated:creative_physics_staff",
            "simulated:plunger_launcher",
        ],
    },
    Section {
        title: "aeronautics.simulated_section.aeronautics",
        banner: "aeronautics:gui/sprites/banner",
        color: 0xFFFF_FFFF,
        shade: 0xFFCC_CCCC,
        back: 0xBB00_1E3C,
        items: &[
            "aeronautics:white_envelope",
            "aeronautics:adjustable_burner",
            "aeronautics:steam_vent",
            "aeronautics:propeller_bearing",
            "aeronautics:gyroscopic_propeller_bearing",
            "aeronautics:smart_propeller",
            "aeronautics:andesite_propeller",
            "aeronautics:wooden_propeller",
            "aeronautics:mounted_potato_cannon",
            "aeronautics:levitite",
            "aeronautics:pearlescent_levitite",
            "aeronautics:levitite_blend_bucket",
            "aeronautics:aviators_goggles",
            "aeronautics:music_disc_cloud_skipper",
            "aeronautics:end_stone_powder",
        ],
    },
    Section {
        title: "offroad.simulated_section.offroad",
        banner: "offroad:gui/sprites/banner",
        color: 0xFFE5_DCD0,
        shade: 0xFFC0_B9AE,
        back: 0xAA32_4136,
        items: &[
            "offroad:borehead_bearing",
            "offroad:rockcutting_wheel",
            "offroad:wheel_mount",
            "offroad:small_tire",
            "offroad:tire",
            "offroad:large_tire",
            "offroad:monstrous_tire",
        ],
    },
];

/// Все цвета оболочек; во вкладке — только белая, остальные игра сама кладёт в поиск.
const COLORS: [&str; 16] = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"];

fn section_of(item: &str) -> Option<usize> {
    SECTIONS.iter().position(|s| s.items.contains(&item))
        .or_else(|| (item.starts_with("simulated:") || item.starts_with("aeronautics:")).then(|| if item.ends_with("_envelope") { Some(1) } else { item.ends_with("_symmetric_sail").then_some(0) })?)
}

/// Ключ названия раздела, к которому относится предмет.
pub fn title_of(item: &str) -> Option<&'static str> {
    section_of(item).map(|i| SECTIONS[i].title)
}

/// Что лежит в ячейках с пустыми рядами под баннеры и в каком ряду баннер раздела.
fn layout<'a>(items: impl Iterator<Item = &'a str>) -> (Vec<Option<usize>>, [Option<usize>; 3]) {
    let mut cells: Vec<Option<usize>> = Vec::new();
    let mut rows = [None; 3];
    let mut last = None;
    for (i, item) in items.enumerate() {
        // Чужие предметы, дописанные во вкладку, остаются в текущем разделе.
        let section = section_of(item).or(last).unwrap_or(0);
        if last != Some(section) && rows[section].is_none() {
            cells.resize(cells.len().next_multiple_of(ROW), None);
            rows[section] = Some(cells.len() / ROW);
            cells.resize(cells.len() + ROW, None);
            last = Some(section);
        }
        cells.push(Some(i));
    }
    (cells, rows)
}

struct Screen {
    rows: [Option<usize>; 3],
    /// Первый видимый ряд, если в этом кадре показана наша вкладка.
    first: Option<usize>,
}

static SCREEN: Mutex<Screen> = Mutex::new(Screen { rows: [None; 3], first: None });

fn screen() -> MutexGuard<'static, Screen> {
    SCREEN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Для миксина: разложить предметы вкладки.
pub fn arrange<'a>(items: impl Iterator<Item = &'a str>) -> Vec<Option<usize>> {
    let (cells, rows) = layout(items);
    screen().rows = rows;
    cells
}

/// Для миксина: вкладка на экране, всего `cells` ячеек, ползунок на `scroll`.
pub fn shown(cells: usize, scroll: f32) {
    let hidden = cells.div_ceil(ROW) as i32 - 5;
    screen().first = Some(((scroll * hidden as f32 + 0.5) as i32).max(0) as usize);
}

pub fn render(host: &dyn ClientHost, e: &mut mod_api::ScreenRenderForegroundEvent<'_>) {
    if e.screen.id != "creative" {
        return;
    }
    let mut s = screen();
    let Some(first) = s.first.take() else { return };
    let [left, top, ..] = e.screen.rect;
    for (i, section) in SECTIONS.iter().enumerate() {
        let Some(row) = s.rows[i].and_then(|r| r.checked_sub(first)).filter(|r| *r < 5) else { continue };
        let (x, y, w, h) = (left + 8.0, top + 17.0 + row as f32 * 18.0, 162.0, 18.0);
        // Кадры меняет сама игра: в атласе лежит текущий, а размер назван по всей картинке.
        if let Some(sprite) = Identifier::parse(section.banner).ok().and_then(|id| host.gui_sprite(&id)) {
            let [w0, h0] = sprite.size.map(|v| v as f32);
            e.draw.sprite(section.banner, [0.0, 0.0, w0, h0], [x, y, w, h], None);
        }
        let text = host.translate(section.title).unwrap_or_default();
        let width = e.draw.text_width(&text);
        e.draw.fill([x + 2.0, y + 2.0, width + 6.0, h - 4.0], section.back);
        let at = [x + 5.0, y + 5.0];
        e.draw.text(&text, at, section.shade, true);
        // Верх букв светлее низа.
        let _ = e.draw.push_clip([at[0], at[1], width, 5.0]);
        e.draw.text(&text, at, section.color, false);
        let _ = e.draw.pop_clip();
    }
}

/// Чего в оригинале нет и в поиске: валы в оболочке и незаконченный механизм.
pub fn edit(host: &dyn mod_api::Host, e: &mut mod_api::EditCreativeModeTabContentsEvent<'_>) {
    if e.tab.to_string() != "minecraft:search" {
        return;
    }
    let hidden = COLORS.iter().map(|c| format!("{c}_envelope_encased_shaft")).chain(["incomplete_gyroscopic_mechanism".to_owned(), "incomplete_engine_assembly".to_owned()]);
    for name in hidden {
        let ns=if name.ends_with("_envelope_encased_shaft"){"aeronautics"}else{"simulated"};
          let id = Identifier::parse(&format!("{ns}:{name}")).ok();
        if let Some(stack) = id.and_then(|id| host.item_key(&id)).and_then(|k| ItemStack::new(k, 1)) {
            e.edits.push(CreativeTabEdit::Remove { stack });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_file_lists_the_same_items() {
        let file = include_str!("../../data/physblock_aeronautics/horizon/creative_tab/aeronautics.json");
        let listed: Vec<&str> = file.split("\"items\"").nth(1).unwrap().split('"').filter(|s| s.contains(':') && !s.contains(' ') && s.len() > 3).collect();
        let ours: Vec<&str> = SECTIONS.iter().flat_map(|s| s.items.iter().copied()).collect();
        assert_eq!(listed, ours);
    }

    #[test]
    fn every_section_starts_after_an_empty_row() {
        let items = [vec!["simulated:rope_winch"; 10], vec!["aeronautics:wooden_propeller"; 9], vec!["offroad:tire"]].concat();
        let (cells, rows) = layout(items.into_iter());
        assert_eq!(rows, [Some(0), Some(3), Some(5)]);
        assert!(cells[..9].iter().all(Option::is_none));
        assert_eq!((cells[9], cells[18], cells[19]), (Some(0), Some(9), None));
        assert!(cells[19..36].iter().all(Option::is_none));
        assert_eq!((cells[36], cells[54], cells.len()), (Some(10), Some(19), 55));
    }

    #[test]
    fn missing_section_leaves_no_banner() {
        let (cells, rows) = layout(["simulated:rope_winch", "offroad:tire", "other:thing"].into_iter());
        assert_eq!(rows, [Some(0), None, Some(2)]);
        assert_eq!(cells[27..], [Some(1), Some(2)]);
    }
}
