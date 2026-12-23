use crate::{
    hud::{BarNumbers, BuffPosition, CrosshairType, Intro, ShortcutNumbers, XpBar},
    ui::ScaleMode,
};
use common::comp::skillset::SkillGroupKind;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// `InterfaceSettings` contains UI, HUD and Map options.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfaceSettings {
    pub use_secure_service: bool,
    pub toggle_debug: bool,
    pub toggle_egui_debug: bool,
    pub toggle_hitboxes: bool,
    pub toggle_chat: bool,
    pub slots_use_prefixes: bool,
    pub slots_prefix_switch_point: u32,
    pub sct: bool,
    pub sct_damage_rounding: bool,
    pub sct_dmg_accum_duration: f32,
    pub sct_inc_dmg: bool,
    pub sct_inc_dmg_accum_duration: f32,
    pub speech_bubble_self: bool,
    pub speech_bubble_dark_mode: bool,
    pub speech_bubble_icon: bool,
    pub crosshair_opacity: f32,
    pub crosshair_type: CrosshairType,
    pub intro_show: Intro,
    pub xp_bar: XpBar,
    pub shortcut_numbers: ShortcutNumbers,
    pub buff_position: BuffPosition,
    pub bar_numbers: BarNumbers,
    pub always_show_bars: bool,
    pub enable_poise_bar: bool,
    pub use_health_prefixes: bool,
    pub ui_scale: ScaleMode,
    pub map_zoom: f64,
    pub map_show_topo_map: bool,
    pub map_show_difficulty: bool,
    pub map_show_towns: bool,
    pub map_show_dungeons: bool,
    pub map_show_castles: bool,
    pub map_show_bridges: bool,
    pub map_show_glider_courses: bool,
    pub loading_tips: bool,
    pub map_show_caves: bool,
    pub map_show_trees: bool,
    pub map_show_peaks: bool,
    pub map_show_biomes: bool,
    pub map_show_voxel_map: bool,
    pub map_show_quests: bool,
    pub map_show_quest_givers: bool,
    /// Villagers who are after the player (ferrumland #51).
    pub map_show_pursuers: bool,
    /// Airship routes and airships on the world map (ferrumland #5).
    pub map_show_airships: bool,
    /// Dungeon types of the map filter tree shown differently from the
    /// "Dungeons" box (ferrumland #7).
    pub map_flipped_dungeon_kinds: HashSet<String>,
    /// Towns and dungeons shown differently from their parent box (#7).
    pub map_flipped_sites: HashSet<u64>,
    /// Towns picked under Airships: only the airship legs from or to them
    /// are drawn; none picked, every route (#5).
    pub map_airship_towns: HashSet<u64>,
    pub minimap_show: bool,
    /// Learned recipes the player unticked in the diary, hidden from the
    /// crafting window (#23). Keys of the recipe book manifest; the same
    /// for every character.
    pub crafting_hidden_recipes: HashSet<String>,
    pub minimap_face_north: bool,
    pub minimap_zoom: f64,
    pub minimap_scale: f64,
    pub minimap_colored_player_marker: bool,
    pub accum_experience: bool,
    pub xp_bar_skillgroup: Option<SkillGroupKind>,
    pub row_background_opacity: f32,
    pub toggle_draggable_windows: bool,
    pub toggle_biome_change_popups: bool,
    pub toggle_compact_item_slots: bool,
    pub toggle_hotkey_hints: bool,
    pub quest_tracker_show: bool,
    pub quest_tracker_rows: u32,
    pub pause_menu_overlay_opacity: f32,
    /// Arrows that help to keep the glider level (#39).
    pub glider_hint: bool,
}

impl Default for InterfaceSettings {
    fn default() -> Self {
        Self {
            use_secure_service: false,
            toggle_debug: false,
            toggle_egui_debug: false,
            toggle_hitboxes: false,
            toggle_chat: true,
            slots_use_prefixes: true,
            slots_prefix_switch_point: 5,
            sct: true,
            sct_damage_rounding: false,
            sct_dmg_accum_duration: 0.45,
            sct_inc_dmg: true,
            sct_inc_dmg_accum_duration: 0.45,
            speech_bubble_self: true,
            speech_bubble_dark_mode: false,
            speech_bubble_icon: true,
            crosshair_opacity: 0.6,
            crosshair_type: CrosshairType::Round,
            intro_show: Intro::Show,
            xp_bar: XpBar::Always,
            shortcut_numbers: ShortcutNumbers::On,
            buff_position: BuffPosition::Bar,
            bar_numbers: BarNumbers::Values,
            always_show_bars: false,
            enable_poise_bar: true,
            use_health_prefixes: true,
            ui_scale: ScaleMode::RelativeToWindow([1920.0, 1080.0].into()),
            map_zoom: 10.0,
            map_show_topo_map: true,
            map_show_difficulty: true,
            map_show_towns: true,
            map_show_dungeons: true,
            map_show_castles: false,
            map_show_bridges: false,
            map_show_glider_courses: false,
            loading_tips: true,
            map_show_caves: true,
            map_show_trees: false,
            map_show_peaks: false,
            map_show_biomes: false,
            map_show_voxel_map: true,
            map_show_quests: true,
            map_show_quest_givers: true,
            map_show_pursuers: true,
            map_show_airships: true,
            map_flipped_dungeon_kinds: HashSet::new(),
            map_flipped_sites: HashSet::new(),
            map_airship_towns: HashSet::new(),
            minimap_show: true,
            crafting_hidden_recipes: HashSet::new(),
            minimap_face_north: true,
            minimap_zoom: 160.0,
            minimap_scale: 1.5,
            minimap_colored_player_marker: false,
            accum_experience: true,
            xp_bar_skillgroup: Some(SkillGroupKind::General),
            row_background_opacity: 0.025,
            pause_menu_overlay_opacity: 0.6,
            toggle_draggable_windows: true,
            toggle_biome_change_popups: true,
            toggle_compact_item_slots: false,
            toggle_hotkey_hints: true,
            quest_tracker_show: true,
            quest_tracker_rows: 5,
            glider_hint: true,
        }
    }
}

#[cfg(feature = "egui-ui")]
impl InterfaceSettings {
    pub fn egui_enabled(&self) -> bool { self.toggle_egui_debug }
}
