use super::{
    MapMarkers, QUALITY_COMMON, QUALITY_EPIC, QUALITY_HIGH, QUALITY_LOW, QUALITY_MODERATE, TEXT_BG,
    TEXT_BLUE_COLOR, TEXT_COLOR, TEXT_GRAY_COLOR, TEXT_VELORITE, UI_HIGHLIGHT_0, UI_MAIN,
    img_ids::{Imgs, ImgsRot},
    quest_log::{self, QuestUi},
    quest_log_panel::{self, QuestLogPanel},
};
use crate::{
    GlobalState,
    game_input::GameInput,
    session::settings_change::{Interface as InterfaceChange, Interface::*},
    ui::{ImageFrame, Tooltip, TooltipManager, Tooltipable, fonts::Fonts, img_ids},
    window::KeyMouse,
};
use client::{self, Client, SiteMarker};
use common::{
    comp,
    comp::group::Role,
    map::{Marker, MarkerFlags, MarkerKind},
    map_airships::DockRamp,
    terrain::{CoordinateConversions, TerrainChunkSize},
    trade::Good,
    vol::RectVolSize,
};
use common_net::msg::world_msg::{PoiKind, SiteId};
use conrod_core::{
    Color, Colorable, Labelable, Positionable, Sizeable, UiCell, Widget, WidgetCommon, color,
    input::MouseButton as ConrodMouseButton,
    position,
    widget::{self, Button, Image, Line, Rectangle, Text},
    widget_ids,
};
use i18n::Localization;
use specs::WorldExt;
use std::borrow::Cow;
use vek::*;
use winit::event::MouseButton;

mod airships;
mod filters;
mod filters_panel;

use filters::{Check, Group, Node};
use std::collections::HashSet;

widget_ids! {
    struct Ids {
        frame,
        bg,
        icon,
        close,
        map_align,
        qlog_align,
        //location_name,
        indicator,
        map_layers[],
        map_title,
        qlog_title,
        quest_log_panel,
        mmap_site_icons[],
        mmap_poi_icons[],
        mmap_poi_title_bgs[],
        mmap_poi_titles[],
        peaks_txt,
        peaks_txt_bg,
        site_difs[],
        member_indicators[],
        location_marker,
        location_marker_group[],
        map_settings_align,
        show_towns_img,
        show_towns_box,
        show_towns_text,
        show_castles_img,
        show_castles_box,
        show_castles_text,
        show_bridges_img,
        show_bridges_box,
        show_bridges_text,
        show_dungeons_img,
        show_dungeons_box,
        show_dungeons_text,
        show_caves_img,
        show_caves_box,
        show_caves_text,
        show_trees_img,
        show_trees_box,
        show_trees_text,
        show_peaks_img,
        show_peaks_box,
        show_peaks_text,
        show_biomes_img,
        show_biomes_box,
        show_biomes_text,
        show_glider_courses_img,
        show_glider_courses_box,
        show_glider_courses_text,
        show_quests_img,
        show_quests_box,
        show_quests_text,
        show_quest_givers_img,
        show_quest_givers_box,
        show_quest_givers_text,
        show_pursuers_img,
        show_pursuers_box,
        show_pursuers_text,
        show_airships_img,
        show_airships_box,
        show_airships_text,
        towns_fold,
        dungeons_fold,
        airships_fold,
        filters_panel,
        airship_legs[],
        airship_icons[],
        airship_pick_halo,
        airship_etas[],
        airship_eta_bgs[],
        show_voxel_map_img,
        show_voxel_map_box,
        show_voxel_map_text,
        show_difficulty_img,
        show_difficulty_box,
        show_difficulty_text,
        recenter_button,
        drag_txt,
        drag_ico,
        zoom_txt,
        zoom_ico,
        waypoint_binding_txt,
        waypoint_txt,
        map_mode_btn,
        map_mode_overlay,
        minimap_mode_btn,
        minimap_mode_overlay,

    }
}

const SHOW_ECONOMY: bool = false; // turn this display off (for 0.9) until we have an improved look

pub struct ExtraMarker {
    pub recv_pos: Vec2<f32>,
    pub marker: Marker,
}

#[derive(WidgetCommon)]
pub struct Map<'a> {
    client: &'a Client,
    world_map: &'a (Vec<img_ids::Rotations>, Vec2<u32>),
    imgs: &'a Imgs,
    fonts: &'a Fonts,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
    pulse: f32,
    localized_strings: &'a Localization,
    global_state: &'a GlobalState,
    rot_imgs: &'a ImgsRot,
    tooltip_manager: &'a mut TooltipManager,
    location_markers: &'a MapMarkers,
    map_drag: Vec2<f64>,
    extra_markers: &'a [ExtraMarker],
    quest: QuestUi<'a>,
}
impl<'a> Map<'a> {
    pub fn new(
        client: &'a Client,
        imgs: &'a Imgs,
        rot_imgs: &'a ImgsRot,
        world_map: &'a (Vec<img_ids::Rotations>, Vec2<u32>),
        fonts: &'a Fonts,
        pulse: f32,
        localized_strings: &'a Localization,
        global_state: &'a GlobalState,
        tooltip_manager: &'a mut TooltipManager,
        location_markers: &'a MapMarkers,
        map_drag: Vec2<f64>,
        extra_markers: &'a [ExtraMarker],
        quest: QuestUi<'a>,
    ) -> Self {
        Self {
            imgs,
            rot_imgs,
            world_map,
            client,
            fonts,
            common: widget::CommonBuilder::default(),
            pulse,
            localized_strings,
            global_state,
            tooltip_manager,
            location_markers,
            map_drag,
            extra_markers,
            quest,
        }
    }
}

pub struct State {
    ids: Ids,
    /// Open branches of the map filter tree (ferrumland #7).
    filter_open: HashSet<Node>,
    /// The search over the towns and dungeons (#8).
    filter_query: String,
    /// Where the left button went down on a quest icon.
    quest_press: Option<[f64; 2]>,
    /// The airship picked with a click, and where the left button went
    /// down on an airship (ferrumland #5).
    airship_pick: Option<u64>,
    airship_press: Option<[f64; 2]>,
}

pub enum Event {
    SettingsChange(InterfaceChange),
    Close,
    RequestSiteInfo(SiteId),
    SetLocationMarker(Vec2<i32>),
    MapDrag(Vec2<f64>),
    RemoveMarker,
    QuestPanel(super::quest_view::Change),
}

fn get_site_economy(site: &SiteMarker) -> String {
    if SHOW_ECONOMY {
        if let Some(economy) = &site.economy {
            use common::trade::Good::{Armor, Coin, Food, Ingredients, Potions, Tools};
            let mut result = format!("\n\nPopulation {:?}", economy.population);
            result += "\nStock";
            for i in [Food, Potions, Ingredients, Coin, Tools, Armor].iter() {
                result += &format!("\n  {:?}={:.3}", *i, *economy.stock.get(i).unwrap_or(&0.0));
            }
            result += "\nPrice";
            for i in [Food, Potions, Ingredients, Coin, Tools, Armor].iter() {
                result += &format!("\n  {:?}={:.3}", *i, *economy.values.get(i).unwrap_or(&0.0));
            }

            let mut trade_sorted: Vec<(&Good, &f32)> = economy.last_exports.iter().collect();
            trade_sorted.sort_unstable_by(|a, b| a.1.partial_cmp(b.1).unwrap());
            if !trade_sorted.is_empty() {
                result += &format!("\nTrade {:.1} ", *(trade_sorted.first().unwrap().1));
                for i in trade_sorted.iter().filter(|x| *x.1 != 0.0) {
                    result += &format!("{:?} ", i.0);
                }
                result += &format!("{:.3}", *(trade_sorted.last().unwrap().1));
            }
            result
        } else {
            format!("\nloading economy for\n{:?}", site.marker.site)
        }
    } else {
        "".into()
    }
}

impl From<&KeyMouse> for ConrodMouseButton {
    fn from(key: &KeyMouse) -> Self {
        match key {
            KeyMouse::Mouse(MouseButton::Left) => ConrodMouseButton::Left,
            KeyMouse::Mouse(MouseButton::Right) => ConrodMouseButton::Right,
            KeyMouse::Mouse(MouseButton::Middle) => ConrodMouseButton::Middle,
            KeyMouse::Mouse(MouseButton::Other(0)) => ConrodMouseButton::X1,
            KeyMouse::Mouse(MouseButton::Other(1)) => ConrodMouseButton::X2,
            KeyMouse::Mouse(MouseButton::Other(2)) => ConrodMouseButton::Button6,
            KeyMouse::Mouse(MouseButton::Other(3)) => ConrodMouseButton::Button7,
            KeyMouse::Mouse(MouseButton::Other(4)) => ConrodMouseButton::Button8,
            _ => conrod_core::input::MouseButton::Unknown,
        }
    }
}

impl Widget for Map<'_> {
    type Event = Vec<Event>;
    type State = State;
    type Style = ();

    fn init_state(&self, id_gen: widget::id::Generator) -> Self::State {
        State {
            ids: Ids::new(id_gen),
            quest_press: None,
            airship_pick: None,
            airship_press: None,
            filter_open: HashSet::new(),
            filter_query: String::new(),
        }
    }

    fn style(&self) -> Self::Style {}

    #[expect(clippy::neg_multiply)]
    fn update(self, args: widget::UpdateArgs<Self>) -> Self::Event {
        common_base::prof_span!("Map::update");
        let widget::UpdateArgs { state, ui, .. } = args;
        let colored_player_marker = self
            .global_state
            .settings
            .interface
            .minimap_colored_player_marker;
        let zoom = self.global_state.settings.interface.map_zoom;
        let show_difficulty = self.global_state.settings.interface.map_show_difficulty;
        let show_towns = self.global_state.settings.interface.map_show_towns;
        let show_dungeons = self.global_state.settings.interface.map_show_dungeons;
        let show_castles = self.global_state.settings.interface.map_show_castles;
        let show_bridges = self.global_state.settings.interface.map_show_bridges;
        let show_caves = self.global_state.settings.interface.map_show_caves;
        let show_trees = self.global_state.settings.interface.map_show_trees;
        let show_peaks = self.global_state.settings.interface.map_show_peaks;
        let show_biomes = self.global_state.settings.interface.map_show_biomes;
        let show_glider_courses = self.global_state.settings.interface.map_show_glider_courses;
        let show_quests = self.global_state.settings.interface.map_show_quests;
        let show_quest_givers = self.global_state.settings.interface.map_show_quest_givers;
        let show_pursuers = self.global_state.settings.interface.map_show_pursuers;
        let show_airships = self.global_state.settings.interface.map_show_airships;
        // The towns and dungeons boxes are a tree (ferrumland #7)
        let filters = filters::Filters {
            towns: show_towns,
            dungeons: show_dungeons,
            kinds: (self.global_state.settings.interface)
                .map_flipped_dungeon_kinds
                .clone(),
            sites: self
                .global_state
                .settings
                .interface
                .map_flipped_sites
                .clone(),
            airships: show_airships,
            docks: (self.global_state.settings.interface)
                .map_airship_towns
                .clone(),
        };
        let filter_toggle = |node: Node, places: &[filters::Place]| {
            let mut f = filters.clone();
            f.toggle(node, places);
            Event::SettingsChange(MapFilterTree {
                towns: f.towns,
                dungeons: f.dungeons,
                kinds: f.kinds,
                sites: f.sites,
                airships: f.airships,
                docks: f.docks,
            })
        };
        let show_voxel_map = self.global_state.settings.interface.map_show_voxel_map;
        let show_topo_map = self.global_state.settings.interface.map_show_topo_map;
        let location_marker_binding = self
            .global_state
            .settings
            .controls
            .keybindings
            .get(&GameInput::MapSetMarker)
            .cloned()
            .flatten()
            .unwrap_or(KeyMouse::Mouse(MouseButton::Middle));
        let mut events = Vec::new();
        let i18n = &self.localized_strings;
        let marker_name = |m: &Marker| {
            m.label
                .as_ref()
                .map(|l| i18n.get_content(l))
                .unwrap_or_default()
        };
        let mut places = filters::places(self.client.markers(), marker_name);
        // The towns with a dock, under Airships (#5)
        let towns = (self.client.markers())
            .filter(|m| m.kind == MarkerKind::Town)
            .collect::<Vec<_>>();
        let dock_sites = airships::dock_sites(self.client.airships(), towns.iter().copied());
        places.extend(airships::dock_places(
            &dock_sites,
            self.client.markers(),
            marker_name,
        ));
        let shown_legs = airships::shown_legs(&dock_sites, filters.picked_docks(&places).as_ref());
        let leg_towns = airships::leg_towns(&dock_sites, &shown_legs);
        // Tooltips
        let site_tooltip = Tooltip::new({
            // Edge images [t, b, r, l]
            // Corner images [tr, tl, br, bl]
            let edge = &self.rot_imgs.tt_side;
            let corner = &self.rot_imgs.tt_corner;
            ImageFrame::new(
                [edge.cw180, edge.none, edge.cw270, edge.cw90],
                [corner.none, corner.cw270, corner.cw90, corner.cw180],
                Color::Rgba(0.08, 0.07, 0.04, 1.0),
                5.0,
            )
        })
        .title_font_size(self.fonts.cyri.scale(15))
        .parent(ui.window)
        .desc_font_size(self.fonts.cyri.scale(12))
        .font_id(self.fonts.cyri.conrod_id)
        .desc_text_color(TEXT_COLOR);
        // Frame
        Image::new(self.imgs.map_bg)
            .w_h(1202.0, 886.0)
            .mid_top_with_margin_on(ui.window, 5.0)
            .color(Some(UI_MAIN))
            .set(state.ids.bg, ui);

        Image::new(self.imgs.map_frame)
            .w_h(1202.0, 886.0)
            .middle_of(state.ids.bg)
            .color(Some(UI_HIGHLIGHT_0))
            .set(state.ids.frame, ui);

        // Map Content Alignment
        Rectangle::fill_with([814.0, 834.0], color::TRANSPARENT)
            .top_left_with_margins_on(state.ids.frame, 46.0, 240.0)
            .set(state.ids.map_align, ui);

        // Questlog Content Alignment
        Rectangle::fill_with([232.0, 814.0], color::TRANSPARENT)
            .top_left_with_margins_on(state.ids.frame, 44.0, 2.0)
            .set(state.ids.qlog_align, ui);

        // Icon
        Image::new(self.imgs.map_icon)
            .w_h(30.0, 30.0)
            .top_left_with_margins_on(state.ids.frame, 6.0, 8.0)
            .set(state.ids.icon, ui);

        // Map Title
        Text::new(&i18n.get_msg("hud-map-map_title"))
            .mid_top_with_margin_on(state.ids.frame, 3.0)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(29))
            .color(TEXT_COLOR)
            .set(state.ids.map_title, ui);

        // Questlog Title
        Text::new(&i18n.get_msg("hud-map-qlog_title"))
            .mid_top_with_margin_on(state.ids.qlog_align, 6.0)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(21))
            .color(TEXT_COLOR)
            .set(state.ids.qlog_title, ui);

        // Location Name
        /*match self.client.current_chunk() {
            Some(chunk) => Text::new(chunk.meta().name())
                .mid_top_with_margin_on(state.ids.bg, 55.0)
                .font_size(self.fonts.alkhemi.scale(60))
                .color(TEXT_COLOR)
                .font_id(self.fonts.alkhemi.conrod_id)
                .parent(state.ids.frame)
                .set(state.ids.location_name, ui),
            None => Text::new(" ")
                .mid_top_with_margin_on(state.ids.bg, 3.0)
                .font_size(self.fonts.alkhemi.scale(40))
                .font_id(self.fonts.alkhemi.conrod_id)
                .color(TEXT_COLOR)
                .set(state.ids.location_name, ui),
        }*/
        // Map Layers
        // It is assumed that there is at least one layer
        if state.ids.map_layers.len() < self.world_map.0.len() {
            state.update(|state| {
                state
                    .ids
                    .map_layers
                    .resize(self.world_map.0.len(), &mut ui.widget_id_generator())
            });
        }

        // Map Size
        let worldsize = self.world_map.1;

        // Coordinates
        let player_pos = self
            .client
            .state()
            .ecs()
            .read_storage::<comp::Pos>()
            .get(self.client.entity())
            .map_or(Vec3::zero(), |pos| pos.0);

        let map_size = Vec2::new(760.0, 760.0);

        let player_pos_chunks =
            player_pos.xy().map(|x| x as f64) / TerrainChunkSize::RECT_SIZE.map(|x| x as f64);
        let min_drag = player_pos_chunks - worldsize.map(|x| x as f64);
        let max_drag = player_pos_chunks;
        let drag = self.map_drag.clamped(min_drag, max_drag);

        for event in QuestLogPanel::new(self.client, self.imgs, self.fonts, i18n, self.quest)
            .top_left_with_margins_on(state.ids.qlog_align, 64.0, 4.0)
            .w_h(224.0, 754.0)
            .set(state.ids.quest_log_panel, ui)
        {
            match event {
                quest_log_panel::Event::View(change) => events.push(Event::QuestPanel(change)),
                quest_log_panel::Event::CenterOn(wpos) => events.push(Event::MapDrag(
                    quest_log::drag_to_center(player_pos.xy(), wpos),
                )),
            }
        }

        enum MarkerChange {
            Pos(Vec2<f32>),
            ClickPos,
            Remove,
        }

        let handle_widget_mouse_events =
            |widget, marker: MarkerChange, ui: &mut UiCell, events: &mut Vec<Event>, map_widget| {
                // Handle Location Marking
                if let Some(click) = ui
                    .widget_input(widget)
                    .clicks()
                    .button(ConrodMouseButton::from(&location_marker_binding))
                    .next()
                {
                    match marker {
                        MarkerChange::Pos(ref wpos) => {
                            events.push(Event::SetLocationMarker(wpos.as_()))
                        },
                        MarkerChange::ClickPos => {
                            let tmp: Vec2<f64> = Vec2::<f64>::from(click.xy) / zoom - drag;
                            let wpos = tmp.as_::<f32>().cpos_to_wpos() + player_pos;
                            events.push(Event::SetLocationMarker(wpos.as_()));
                        },
                        MarkerChange::Remove => events.push(Event::RemoveMarker),
                    }
                }

                // Handle zooming with the mouse wheel
                let scrolled: f64 = ui
                    .widget_input(widget)
                    .scrolls()
                    .map(|scroll| scroll.y)
                    .sum();
                if scrolled != 0.0 {
                    let max_zoom = 16.0;
                    let min_zoom = map_size.x / worldsize.reduce_partial_max() as f64 / 2.0;
                    let new_zoom_lvl: f64 = (f64::log2(zoom) - scrolled * 0.03)
                        .exp2()
                        .clamp(min_zoom.min(max_zoom), max_zoom); // min_zoom can > 16 for small maps
                    events.push(Event::SettingsChange(MapZoom(new_zoom_lvl)));
                    let cursor_mouse_pos = ui
                        .widget_input(map_widget)
                        .mouse()
                        .map(|mouse| mouse.rel_xy());
                    if let Some(cursor_pos) = cursor_mouse_pos {
                        let mouse_pos = Vec2::from_slice(&cursor_pos);
                        let drag_new = drag + mouse_pos * (1.0 / new_zoom_lvl - 1.0 / zoom);
                        if drag_new != drag {
                            events.push(Event::MapDrag(drag_new));
                        }
                    }
                }

                // Handle dragging
                let dragged: Vec2<f64> = ui
                    .widget_input(widget)
                    .drags()
                    .left()
                    .map(|drag| Vec2::<f64>::from(drag.delta_xy))
                    .sum();
                // Drag represents offset of view from the player_pos in chunk coords
                let drag_new = drag + dragged / zoom;
                if drag_new != drag {
                    events.push(Event::MapDrag(drag_new));
                }
            };

        handle_widget_mouse_events(
            state.ids.map_layers[0],
            MarkerChange::ClickPos,
            ui,
            &mut events,
            state.ids.map_layers[0],
        );

        let rect_src = position::Rect::from_xy_dim(
            [
                (player_pos.x as f64 / TerrainChunkSize::RECT_SIZE.x as f64) - drag.x,
                (worldsize.y as f64 - (player_pos.y as f64 / TerrainChunkSize::RECT_SIZE.y as f64))
                    + drag.y,
            ],
            [map_size.x / zoom, map_size.y / zoom],
        );

        // X-Button
        if Button::image(self.imgs.close_btn)
            .w_h(24.0, 25.0)
            .hover_image(self.imgs.close_btn_hover)
            .press_image(self.imgs.close_btn_press)
            .top_right_with_margins_on(state.ids.frame, 0.0, 0.0)
            .set(state.ids.close, ui)
            .was_clicked()
        {
            events.push(Event::Close);
        }

        // Map Layer Images
        for (index, layer) in self.world_map.0.iter().enumerate() {
            if index == 0 {
                Button::image(layer.none)
                    .mid_top_with_margin_on(state.ids.map_align, 10.0)
                    .w_h(map_size.x, map_size.y)
                    .parent(state.ids.bg)
                    .source_rectangle(rect_src)
                    .set(state.ids.map_layers[index], ui);
            } else if show_topo_map {
                Button::image(layer.none)
                    .mid_top_with_margin_on(state.ids.map_align, 10.0)
                    .w_h(map_size.x, map_size.y)
                    .parent(state.ids.bg)
                    .source_rectangle(rect_src)
                    .graphics_for(state.ids.map_layers[0])
                    .set(state.ids.map_layers[index], ui);
            }
        }

        // Icon settings
        // Alignment
        Rectangle::fill_with([150.0, 200.0], color::TRANSPARENT)
            .top_right_with_margins_on(state.ids.frame, 55.0, 10.0)
            .set(state.ids.map_settings_align, ui);
        // Checkboxes
        // Show difficulties
        Image::new(self.imgs.map_dif_icon)
            .top_left_with_margins_on(state.ids.map_settings_align, 5.0, 5.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_difficulty_img, ui);
        if Button::image(if show_difficulty {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_difficulty {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_difficulty {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_difficulty_img, 10.0)
        .set(state.ids.show_difficulty_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowDifficulty(!show_difficulty)));
        }
        Text::new(&i18n.get_msg("hud-map-difficulty"))
            .right_from(state.ids.show_difficulty_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_difficulty_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_difficulty_text, ui);
        // Towns
        Image::new(self.imgs.mmap_site_town)
            .down_from(state.ids.show_difficulty_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_towns_img, ui);
        let towns_check = filters.check(Node::Group(Group::Towns), &places);
        let towns_on = towns_check != Check::Off;
        let towns_color = filters_panel::check_color(towns_check);
        if Button::image(if towns_on {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if towns_on {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if towns_on {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .image_color(towns_color)
        .right_from(state.ids.show_towns_img, 10.0)
        .set(state.ids.show_towns_box, ui)
        .was_clicked()
        {
            events.push(filter_toggle(Node::Group(Group::Towns), &places));
        }
        Text::new(&i18n.get_msg("hud-map-towns"))
            .right_from(state.ids.show_towns_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_towns_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_towns_text, ui);
        let towns_open = state.filter_open.contains(&Node::Group(Group::Towns));
        if Button::image(self.imgs.nothing)
            .w_h(14.0, 14.0)
            .right_from(state.ids.show_towns_img, 115.0)
            .label(if towns_open { "-" } else { "+" })
            .label_font_id(self.fonts.cyri.conrod_id)
            .label_font_size(self.fonts.cyri.scale(14))
            .label_color(TEXT_COLOR)
            .set(state.ids.towns_fold, ui)
            .was_clicked()
        {
            state.update(|s| {
                filters_panel::flip_open(&mut s.filter_open, Node::Group(Group::Towns))
            });
        }
        // Castles
        Image::new(self.imgs.mmap_site_castle)
            .down_from(state.ids.show_towns_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_castles_img, ui);
        if Button::image(if show_castles {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_castles {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_castles {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_castles_img, 10.0)
        .set(state.ids.show_castles_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowCastles(!show_castles)));
        }
        Text::new(&i18n.get_msg("hud-map-towers"))
            .right_from(state.ids.show_castles_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_castles_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_castles_text, ui);
        // Bridges
        Image::new(self.imgs.mmap_site_bridge)
            .down_from(state.ids.show_castles_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_bridges_img, ui);
        if Button::image(if show_bridges {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_bridges {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_bridges {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_bridges_img, 10.0)
        .set(state.ids.show_bridges_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowBridges(!show_bridges)));
        }
        Text::new(&i18n.get_msg("hud-map-bridges"))
            .right_from(state.ids.show_bridges_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_bridges_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_bridges_text, ui);
        // Dungeons
        Image::new(self.imgs.mmap_site_dungeon)
            .down_from(state.ids.show_bridges_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_dungeons_img, ui);
        let dungeons_check = filters.check(Node::Group(Group::Dungeons), &places);
        let dungeons_on = dungeons_check != Check::Off;
        let dungeons_color = filters_panel::check_color(dungeons_check);
        if Button::image(if dungeons_on {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if dungeons_on {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if dungeons_on {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .image_color(dungeons_color)
        .right_from(state.ids.show_dungeons_img, 10.0)
        .set(state.ids.show_dungeons_box, ui)
        .was_clicked()
        {
            events.push(filter_toggle(Node::Group(Group::Dungeons), &places));
        }
        Text::new(&i18n.get_msg("hud-map-dungeons"))
            .right_from(state.ids.show_dungeons_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_dungeons_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_dungeons_text, ui);
        let dungeons_open = state.filter_open.contains(&Node::Group(Group::Dungeons));
        if Button::image(self.imgs.nothing)
            .w_h(14.0, 14.0)
            .right_from(state.ids.show_dungeons_img, 115.0)
            .label(if dungeons_open { "-" } else { "+" })
            .label_font_id(self.fonts.cyri.conrod_id)
            .label_font_size(self.fonts.cyri.scale(14))
            .label_color(TEXT_COLOR)
            .set(state.ids.dungeons_fold, ui)
            .was_clicked()
        {
            state.update(|s| {
                filters_panel::flip_open(&mut s.filter_open, Node::Group(Group::Dungeons))
            });
        }
        // Caves
        Image::new(self.imgs.mmap_site_cave)
            .down_from(state.ids.show_dungeons_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_caves_img, ui);
        if Button::image(if show_caves {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_caves {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_caves {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_caves_img, 10.0)
        .set(state.ids.show_caves_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowCaves(!show_caves)));
        }
        Text::new(&i18n.get_msg("hud-map-caves"))
            .right_from(state.ids.show_caves_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_caves_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_caves_text, ui);
        // Trees
        Image::new(self.imgs.mmap_site_tree)
            .down_from(state.ids.show_caves_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_trees_img, ui);
        if Button::image(if show_trees {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_trees {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_trees {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_trees_img, 10.0)
        .set(state.ids.show_trees_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowTrees(!show_trees)));
        }
        Text::new(&i18n.get_msg("hud-map-trees"))
            .right_from(state.ids.show_trees_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_trees_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_trees_text, ui);
        // Biomes
        Image::new(self.imgs.mmap_poi_biome)
            .down_from(state.ids.show_trees_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_biomes_img, ui);
        if Button::image(if show_biomes {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_biomes {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_biomes {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_biomes_img, 10.0)
        .set(state.ids.show_biomes_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowBiomes(!show_biomes)));
        }
        Text::new(&i18n.get_msg("hud-map-biomes"))
            .right_from(state.ids.show_biomes_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_biomes_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_biomes_text, ui);
        // Peaks
        Image::new(self.imgs.mmap_poi_peak)
            .down_from(state.ids.show_biomes_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_peaks_img, ui);
        if Button::image(if show_peaks {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_peaks {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_peaks {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_peaks_img, 10.0)
        .set(state.ids.show_peaks_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowPeaks(!show_peaks)));
        }
        Text::new(&i18n.get_msg("hud-map-peaks"))
            .right_from(state.ids.show_peaks_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_peaks_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_peaks_text, ui);
        Text::new(&i18n.get_msg("hud-map-peaks"))
            .right_from(state.ids.show_peaks_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_peaks_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_peaks_text, ui);
        // Glider Courses
        Image::new(self.imgs.mmap_site_glider_course)
            .down_from(state.ids.show_peaks_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_glider_courses_img, ui);
        if Button::image(if show_glider_courses {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_glider_courses {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_glider_courses {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_glider_courses_img, 10.0)
        .set(state.ids.show_glider_courses_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowGliderCourses(
                !show_glider_courses,
            )));
        }
        Text::new(&i18n.get_msg("hud-map-glider_courses"))
            .right_from(state.ids.show_glider_courses_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_glider_courses_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_glider_courses_text, ui);
        // Quests
        Image::new(self.imgs.mmap_unknown)
            .down_from(state.ids.show_glider_courses_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_quests_img, ui);
        if Button::image(if show_quests {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_quests {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_quests {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_quests_img, 10.0)
        .set(state.ids.show_quests_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowQuests(!show_quests)));
        }
        Text::new(&i18n.get_msg("hud-map-quests"))
            .right_from(state.ids.show_quests_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_quests_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_quests_text, ui);
        // Quest givers (#9)
        Image::new(self.imgs.mmap_unknown)
            .down_from(state.ids.show_quests_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_quest_givers_img, ui);
        if Button::image(if show_quest_givers {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_quest_givers {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_quest_givers {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_quest_givers_img, 10.0)
        .set(state.ids.show_quest_givers_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowQuestGivers(
                !show_quest_givers,
            )));
        }
        Text::new(&i18n.get_msg("hud-map-quest_givers"))
            .right_from(state.ids.show_quest_givers_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_quest_givers_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_quest_givers_text, ui);
        // Villagers who are after the player (#51)
        Image::new(self.imgs.debuff_angry_0)
            .down_from(state.ids.show_quest_givers_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_pursuers_img, ui);
        if Button::image(if show_pursuers {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_pursuers {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_pursuers {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .right_from(state.ids.show_pursuers_img, 10.0)
        .set(state.ids.show_pursuers_box, ui)
        .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowPursuers(!show_pursuers)));
        }
        Text::new(&i18n.get_msg("hud-map-pursuers"))
            .right_from(state.ids.show_pursuers_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_pursuers_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_pursuers_text, ui);
        // Airships (ferrumland #5)
        Image::new(self.imgs.mmap_airship)
            .down_from(state.ids.show_pursuers_img, 10.0)
            .w_h(20.0, 20.0)
            .set(state.ids.show_airships_img, ui);
        let airships_check = filters.check(Node::Group(Group::Airships), &places);
        if Button::image(if show_airships {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox
        })
        .w_h(18.0, 18.0)
        .hover_image(if show_airships {
            self.imgs.checkbox_checked_mo
        } else {
            self.imgs.checkbox_mo
        })
        .press_image(if show_airships {
            self.imgs.checkbox_checked
        } else {
            self.imgs.checkbox_press
        })
        .image_color(filters_panel::check_color(airships_check))
        .right_from(state.ids.show_airships_img, 10.0)
        .set(state.ids.show_airships_box, ui)
        .was_clicked()
        {
            events.push(filter_toggle(Node::Group(Group::Airships), &places));
        }
        Text::new(&i18n.get_msg("hud-map-airships"))
            .right_from(state.ids.show_airships_box, 10.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.show_airships_box)
            .color(TEXT_COLOR)
            .set(state.ids.show_airships_text, ui);
        let airships_open = state.filter_open.contains(&Node::Group(Group::Airships));
        if Button::image(self.imgs.nothing)
            .w_h(14.0, 14.0)
            .right_from(state.ids.show_airships_img, 115.0)
            .label(if airships_open { "-" } else { "+" })
            .label_font_id(self.fonts.cyri.conrod_id)
            .label_font_size(self.fonts.cyri.scale(14))
            .label_color(TEXT_COLOR)
            .set(state.ids.airships_fold, ui)
            .was_clicked()
        {
            state.update(|s| {
                filters_panel::flip_open(&mut s.filter_open, Node::Group(Group::Airships))
            });
        }
        // Open branches of the filter tree (ferrumland #7)
        for event in filters_panel::FiltersPanel::new(
            self.imgs,
            self.fonts,
            i18n,
            &places,
            &filters,
            &state.filter_open,
            &state.filter_query,
        )
        .w_h(150.0, 360.0)
        .top_left_with_margins_on(state.ids.map_settings_align, 425.0, 0.0)
        .set(state.ids.filters_panel, ui)
        {
            match event {
                filters_panel::Event::Toggle(node) => events.push(filter_toggle(node, &places)),
                filters_panel::Event::Open(node) => {
                    state.update(|s| filters_panel::flip_open(&mut s.filter_open, node))
                },
                filters_panel::Event::Search(query) => state.update(|s| s.filter_query = query),
                filters_panel::Event::Focus(site) => {
                    if let Some(marker) = self.client.markers().find(|m| m.site == Some(site)) {
                        events.push(Event::MapDrag(quest_log::drag_to_center(
                            player_pos.xy(),
                            marker.wpos.as_(),
                        )));
                    }
                    // A hidden place gets its box ticked, saved like any click
                    let mut shown = filters.clone();
                    shown.reveal(site, &places);
                    if shown != filters {
                        events.push(filter_toggle(Node::Site(site), &places));
                    }
                },
            }
        }

        const EXPOSE_VOXEL_MAP_TOGGLE_IN_UI: bool = false;
        if EXPOSE_VOXEL_MAP_TOGGLE_IN_UI {
            Image::new(self.imgs.mmap_poi_peak)
                .down_from(state.ids.show_peaks_img, 10.0)
                .w_h(20.0, 20.0)
                .set(state.ids.show_voxel_map_img, ui);
            if Button::image(if show_voxel_map {
                self.imgs.checkbox_checked
            } else {
                self.imgs.checkbox
            })
            .w_h(18.0, 18.0)
            .hover_image(if show_voxel_map {
                self.imgs.checkbox_checked_mo
            } else {
                self.imgs.checkbox_mo
            })
            .press_image(if show_voxel_map {
                self.imgs.checkbox_checked
            } else {
                self.imgs.checkbox_press
            })
            .right_from(state.ids.show_voxel_map_img, 10.0)
            .set(state.ids.show_voxel_map_box, ui)
            .was_clicked()
            {
                events.push(Event::SettingsChange(MapShowVoxelMap(!show_voxel_map)));
            }
            Text::new(&i18n.get_msg("hud-map-voxel_map"))
                .right_from(state.ids.show_voxel_map_box, 10.0)
                .font_size(self.fonts.cyri.scale(14))
                .font_id(self.fonts.cyri.conrod_id)
                .graphics_for(state.ids.show_voxel_map_box)
                .color(TEXT_COLOR)
                .set(state.ids.show_voxel_map_text, ui);
        }
        // Map icons
        if state.ids.mmap_poi_icons.len() < self.client.pois().len() {
            state.update(|state| {
                state
                    .ids
                    .mmap_poi_icons
                    .resize(self.client.pois().len(), &mut ui.widget_id_generator())
            });
            state.update(|state| {
                state
                    .ids
                    .mmap_poi_titles
                    .resize(self.client.pois().len(), &mut ui.widget_id_generator())
            });
            state.update(|state| {
                state
                    .ids
                    .mmap_poi_title_bgs
                    .resize(self.client.pois().len(), &mut ui.widget_id_generator())
            });
        }

        let quest_markers = self.quest.markers(self.client);
        let pursuers = self.client.pursuers();
        let markers = self
            .client
            .markers()
            .chain(self.extra_markers.iter().map(|em| &em.marker))
            .chain(self.client.quest_givers())
            .map(|m| (m, None))
            .chain(
                quest_markers
                    .iter()
                    .map(|(m, icon, id)| (m, Some((*icon, *id)))),
            )
            .chain(pursuers.iter().map(|m| (m, None)))
            .collect::<Vec<_>>();

        if state.ids.mmap_site_icons.len() < markers.len() {
            state.update(|state| {
                state
                    .ids
                    .mmap_site_icons
                    .resize(markers.len(), &mut ui.widget_id_generator())
            });
        }
        if state.ids.site_difs.len() < markers.len() {
            state.update(|state| {
                state
                    .ids
                    .site_difs
                    .resize(markers.len(), &mut ui.widget_id_generator())
            });
        }

        let wpos_to_rpos_fade =
            |wpos: Vec2<f32>, bounding_rect_size: Vec2<f32>, fade_start: f32| {
                // Site pos in world coordinates relative to the player
                let rwpos = wpos - player_pos;
                // Convert to chunk coordinates
                let rcpos = rwpos.wpos_to_cpos()
                // Add map dragging
                + drag.map(|e| e as f32);
                // Convert to relative pixel coordinates from the center of the map
                // Accounting for zooming
                let rpos = rcpos.map(|e| e * zoom as f32);

                let dist_to_closest_map_edge =
                    (rpos.map2(map_size, |e, sz| sz as f32 / 2.0 - e.abs()) - bounding_rect_size)
                        .reduce_partial_min();
                match dist_to_closest_map_edge {
                    x if x <= 0.0 => None,
                    x if x < fade_start => Some((
                        rpos,
                        // Easing function
                        1.0 - 2.0_f32.powf(-10.0 * x / fade_start),
                    )),
                    _ => Some((rpos, 1.0)),
                }
            };

        // Airship routes, under the site icons (ferrumland #5)
        if show_airships {
            let to_rpos = |wpos: Vec2<f32>| {
                ((wpos - player_pos.xy()).wpos_to_cpos() + drag.map(|e| e as f32)) * zoom as f32
            };
            // The icons come later; the mouse is read from the last frame.
            let airship_map = self.client.airships();
            let picked = airships::keep(state.airship_pick, airship_map);
            if picked != state.airship_pick {
                state.update(|s| s.airship_pick = picked);
            }
            let hovered = airship_map
                .ships
                .iter()
                .zip(state.ids.airship_icons.iter())
                .find(|(_, id)| ui.widget_input(**id).mouse().is_some_and(|m| m.is_over()))
                .map(|(ship, _)| ship.id);
            let pieces = airships::route_pieces(
                airship_map,
                to_rpos,
                map_size.map(|e| e as f32 / 2.0),
                &airships::solid_legs(airship_map, picked, hovered),
                &shown_legs,
            );
            if state.ids.airship_legs.len() < pieces.len() {
                state.update(|s| {
                    s.ids
                        .airship_legs
                        .resize(pieces.len(), &mut ui.widget_id_generator())
                });
            }
            for (piece, id) in pieces.iter().zip(state.ids.airship_legs.iter()) {
                let mid = (piece.from + piece.to) / 2.0;
                let [r, g, b] = airships::route_color(piece.route);
                Line::centred(
                    [(piece.from.x - mid.x) as f64, (piece.from.y - mid.y) as f64],
                    [(piece.to.x - mid.x) as f64, (piece.to.y - mid.y) as f64],
                )
                .thickness(if piece.solid { 3.0 } else { 2.0 })
                .color(Color::Rgba(r, g, b, if piece.solid { 1.0 } else { 0.8 }))
                .x_y_position_relative_to(
                    state.ids.map_layers[0],
                    position::Relative::Scalar(mid.x as f64),
                    position::Relative::Scalar(mid.y as f64),
                )
                .graphics_for(state.ids.map_layers[0])
                .set(*id, ui);
            }
        }

        for (i, &(marker, quest)) in markers.iter().enumerate() {
            let quest_icon = quest.map(|(icon, _)| icon);
            let quest_img = quest_icon
                .map(|icon| self.quest.img(icon, self.imgs))
                .or_else(|| pursuer_img(marker, self.imgs));
            let rside = quest_log::map_icon_size(marker, zoom);

            let (rpos, fade) =
                match wpos_to_rpos_fade(marker.wpos, Vec2::from(rside / 2.0), rside / 2.0) {
                    Some(rpos) => rpos,
                    None => continue,
                };

            let title = marker
                .label
                .as_ref()
                .map(|name| i18n.get_content(name))
                .map(Cow::Owned)
                .unwrap_or_else(|| match &marker.kind {
                    MarkerKind::Unknown => i18n.get_msg("hud-map-unknown"),
                    MarkerKind::Town => i18n.get_msg("hud-map-town"),
                    MarkerKind::Castle => i18n.get_msg("hud-map-castle"),
                    MarkerKind::Cave => i18n.get_msg("hud-map-cave"),
                    MarkerKind::Tree => i18n.get_msg("hud-map-tree"),
                    MarkerKind::Gnarling => i18n.get_msg("hud-map-gnarling"),
                    MarkerKind::ChapelSite => i18n.get_msg("hud-map-chapel_site"),
                    MarkerKind::Terracotta => i18n.get_msg("hud-map-terracotta"),
                    MarkerKind::Bridge => i18n.get_msg("hud-map-bridge"),
                    MarkerKind::GliderCourse => i18n.get_msg("hud-map-glider_course"),
                    MarkerKind::Adlet => i18n.get_msg("hud-map-adlet"),
                    MarkerKind::Haniwa => i18n.get_msg("hud-map-haniwa"),
                    MarkerKind::Cultist => i18n.get_msg("hud-map-cultist"),
                    MarkerKind::Sahagin => i18n.get_msg("hud-map-sahagin"),
                    MarkerKind::Myrmidon => i18n.get_msg("hud-map-myrmidon"),
                    MarkerKind::DwarvenMine => i18n.get_msg("hud-map-df_mine"),
                    MarkerKind::VampireCastle => i18n.get_msg("hud-map-vampire_castle"),
                    MarkerKind::Character => i18n.get_msg("hud-map-character"),
                });
            let (difficulty, desc) = match &marker.kind {
                _ if marker.flags.contains(MarkerFlags::IS_QUEST_GIVER) => {
                    (None, i18n.get_msg("hud-map-quest_giver"))
                },
                _ if marker.flags.contains(MarkerFlags::IS_PURSUER) => {
                    (None, i18n.get_msg("hud-map-pursuer"))
                },
                MarkerKind::Unknown => (None, i18n.get_msg("hud-map-unknown")),
                MarkerKind::Town => (None, i18n.get_msg("hud-map-town")),
                MarkerKind::Castle => (None, i18n.get_msg("hud-map-tower")),
                MarkerKind::Cave => (None, i18n.get_msg("hud-map-cave")),
                MarkerKind::Tree => (None, i18n.get_msg("hud-map-tree")),
                MarkerKind::Gnarling => (Some(0), i18n.get_msg("hud-map-gnarling")),
                MarkerKind::Terracotta => (Some(5), i18n.get_msg("hud-map-terracotta")),
                MarkerKind::ChapelSite => (Some(4), i18n.get_msg("hud-map-chapel_site")),
                MarkerKind::Bridge => (None, i18n.get_msg("hud-map-bridge")),
                MarkerKind::GliderCourse => (None, i18n.get_msg("hud-map-glider_course")),
                MarkerKind::Adlet => (Some(1), i18n.get_msg("hud-map-adlet")),
                MarkerKind::Haniwa => (Some(3), i18n.get_msg("hud-map-haniwa")),
                MarkerKind::Cultist => (Some(5), i18n.get_msg("hud-map-cultist")),
                MarkerKind::Sahagin => (Some(2), i18n.get_msg("hud-map-sahagin")),
                MarkerKind::Myrmidon => (Some(4), i18n.get_msg("hud-map-myrmidon")),
                MarkerKind::DwarvenMine => (Some(5), i18n.get_msg("hud-map-df_mine")),
                MarkerKind::VampireCastle => (Some(3), i18n.get_msg("hud-map-vampire_castle")),
                MarkerKind::Character => (None, i18n.get_msg("hud-map-character")),
            };
            let desc = if let Some(site_id) = marker.site
                && let Some(site) = self.client.sites().get(&site_id)
            {
                desc.into_owned() + &get_site_economy(site)
            } else {
                desc.into_owned()
            };
            let site_btn = Button::image(quest_img.unwrap_or(match &marker.kind {
                MarkerKind::Unknown => self.imgs.mmap_unknown,
                MarkerKind::Town => self.imgs.mmap_site_town,
                MarkerKind::ChapelSite => self.imgs.mmap_site_sea_chapel,
                MarkerKind::Terracotta => self.imgs.mmap_site_terracotta,
                MarkerKind::Castle => self.imgs.mmap_site_castle,
                MarkerKind::Cave => self.imgs.mmap_site_cave,
                MarkerKind::Tree => self.imgs.mmap_site_tree,
                MarkerKind::Gnarling => self.imgs.mmap_site_gnarling,
                MarkerKind::Adlet => self.imgs.mmap_site_adlet,
                MarkerKind::Haniwa => self.imgs.mmap_site_haniwa,
                MarkerKind::Cultist => self.imgs.mmap_site_cultist,
                MarkerKind::Sahagin => self.imgs.mmap_site_sahagin,
                MarkerKind::Myrmidon => self.imgs.mmap_site_myrmidon,
                MarkerKind::DwarvenMine => self.imgs.mmap_site_mine,
                MarkerKind::VampireCastle => self.imgs.mmap_site_vampire_castle,

                MarkerKind::Bridge => self.imgs.mmap_site_bridge,
                MarkerKind::GliderCourse => self.imgs.mmap_site_glider_course,
                MarkerKind::Character => self.imgs.mmap_character,
            }))
            .x_y_position_relative_to(
                state.ids.map_layers[0],
                position::Relative::Scalar(rpos.x as f64),
                position::Relative::Scalar(rpos.y as f64),
            )
            .w_h(rside as f64, rside as f64)
            .hover_image(quest_img.unwrap_or(match &marker.kind {
                MarkerKind::Unknown => self.imgs.mmap_unknown_hover,
                MarkerKind::Town => self.imgs.mmap_site_town_hover,
                MarkerKind::ChapelSite => self.imgs.mmap_site_sea_chapel_hover,
                MarkerKind::Terracotta => self.imgs.mmap_site_terracotta_hover,
                MarkerKind::Castle => self.imgs.mmap_site_castle_hover,
                MarkerKind::Cave => self.imgs.mmap_site_cave_hover,
                MarkerKind::Tree => self.imgs.mmap_site_tree_hover,
                MarkerKind::Gnarling => self.imgs.mmap_site_gnarling_hover,
                MarkerKind::Adlet => self.imgs.mmap_site_adlet_hover,
                MarkerKind::Haniwa => self.imgs.mmap_site_haniwa_hover,
                MarkerKind::Cultist => self.imgs.mmap_site_cultist_hover,
                MarkerKind::Sahagin => self.imgs.mmap_site_sahagin_hover,
                MarkerKind::Myrmidon => self.imgs.mmap_site_myrmidon_hover,
                MarkerKind::DwarvenMine => self.imgs.mmap_site_mine_hover,
                MarkerKind::VampireCastle => self.imgs.mmap_site_vampire_castle_hover,
                MarkerKind::Bridge => self.imgs.mmap_site_bridge_hover,
                MarkerKind::GliderCourse => self.imgs.mmap_site_glider_course_hover,
                MarkerKind::Character => self.imgs.mmap_character_hover,
            }));
            let site_btn = if let Some(color) = marker_color(marker, self.pulse) {
                site_btn.image_color(color.alpha(fade))
            } else {
                site_btn.image_color(UI_HIGHLIGHT_0.alpha(fade))
            };
            let site_btn = site_btn.with_tooltip(
                self.tooltip_manager,
                &title,
                &desc,
                &site_tooltip,
                match &marker.kind {
                    MarkerKind::Gnarling
                    | MarkerKind::ChapelSite
                    | MarkerKind::Terracotta
                    | MarkerKind::Adlet
                    | MarkerKind::VampireCastle
                    | MarkerKind::Haniwa
                    | MarkerKind::Cultist
                    | MarkerKind::Sahagin
                    | MarkerKind::Myrmidon
                    | MarkerKind::DwarvenMine => match difficulty {
                        Some(0) => QUALITY_LOW,
                        Some(1) => QUALITY_COMMON,
                        Some(2) => QUALITY_MODERATE,
                        Some(3) => QUALITY_HIGH,
                        Some(4 | 5) => QUALITY_EPIC,
                        _ => TEXT_COLOR,
                    },
                    _ => TEXT_COLOR,
                },
            );

            handle_widget_mouse_events(
                state.ids.mmap_site_icons[i],
                MarkerChange::Pos(marker.wpos),
                ui,
                &mut events,
                state.ids.map_layers[0],
            );

            // Only display sites that are toggled on
            let show_site = match &marker.kind {
                _ if marker.flags.contains(MarkerFlags::IS_QUEST) => show_quests,
                _ if marker.flags.contains(MarkerFlags::IS_QUEST_GIVER) => show_quest_givers,
                _ if marker.flags.contains(MarkerFlags::IS_PURSUER) => show_pursuers,
                MarkerKind::Unknown => true,
                // The towns at the ends of the airship legs drawn (#5)
                MarkerKind::Town if marker.site.is_some_and(|s| leg_towns.contains(&s)) => true,
                MarkerKind::Town
                | MarkerKind::Gnarling
                | MarkerKind::ChapelSite
                | MarkerKind::DwarvenMine
                | MarkerKind::Haniwa
                | MarkerKind::Cultist
                | MarkerKind::Sahagin
                | MarkerKind::Myrmidon
                | MarkerKind::Terracotta
                | MarkerKind::Adlet
                | MarkerKind::VampireCastle => filters.marker(marker).unwrap_or(true),
                MarkerKind::Castle => show_castles,
                MarkerKind::Cave => show_caves,
                MarkerKind::Tree => show_trees,
                MarkerKind::Bridge => show_bridges,
                MarkerKind::GliderCourse => show_glider_courses,
                MarkerKind::Character => true, // TODO: Toggle for quest markers?
            };
            if show_site {
                let tooltip_visible = site_btn.set_ext(state.ids.mmap_site_icons[i], ui).1;

                if let Some((_, quest_id)) = quest {
                    let mut press = state.quest_press;
                    if let Some(focus) = self.quest.clicked(
                        self.client,
                        quest_id,
                        ui,
                        state.ids.mmap_site_icons[i],
                        &mut press,
                    ) {
                        events.push(Event::QuestPanel(focus));
                    }
                    if press != state.quest_press {
                        state.update(|s| s.quest_press = press);
                    }
                }

                if SHOW_ECONOMY
                    && tooltip_visible
                    && let Some(site_id) = marker.site
                    && let Some(site) = self.client.sites().get(&site_id)
                    && site.economy.is_none()
                {
                    events.push(Event::RequestSiteInfo(site_id));
                }
            }

            // Difficulty from 0-6
            // 0 = towns and places without a difficulty level
            if show_difficulty {
                let rsize = zoom * 2.4; // Size factor for difficulty indicators
                let dif_img = Image::new(match difficulty {
                    Some(0) => self.imgs.map_dif_1,
                    Some(1) => self.imgs.map_dif_2,
                    Some(2) => self.imgs.map_dif_3,
                    Some(3) => self.imgs.map_dif_4,
                    Some(4 | 5) => self.imgs.map_dif_5,
                    Some(_) => self.imgs.map_dif_unknown,
                    None => self.imgs.nothing,
                })
                .mid_top_with_margin_on(state.ids.mmap_site_icons[i], match difficulty {
                    Some(0 | 1) => -1.0 * rsize,
                    Some(_) => -2.0 * rsize,
                    _ => -1.0 * rsize,
                })
                .w(match difficulty {
                    Some(0) => 1.0 * rsize,
                    Some(1 | 2) => 2.0 * rsize,
                    Some(_) => 3.0 * rsize,
                    _ => 1.0 * rsize,
                })
                .h(match difficulty {
                    Some(0 | 1) => 1.0 * rsize,
                    Some(_) => 2.0 * rsize,
                    _ => 1.0 * rsize,
                })
                .color(Some(match difficulty {
                    Some(0) => QUALITY_LOW,
                    Some(1) => QUALITY_COMMON,
                    Some(2) => QUALITY_MODERATE,
                    Some(3) => QUALITY_HIGH,
                    Some(4 | 5) => QUALITY_EPIC, // Change this whenever difficulty is fixed
                    _ => TEXT_COLOR,
                }));
                match &marker.kind {
                    MarkerKind::Unknown | MarkerKind::Character => {
                        dif_img.set(state.ids.site_difs[i], ui)
                    },
                    MarkerKind::Town => {
                        if filters.marker(marker).unwrap_or(true)
                            || marker.site.is_some_and(|s| leg_towns.contains(&s))
                        {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::Gnarling
                    | MarkerKind::ChapelSite
                    | MarkerKind::Haniwa
                    | MarkerKind::Cultist
                    | MarkerKind::Sahagin
                    | MarkerKind::Myrmidon
                    | MarkerKind::Terracotta
                    | MarkerKind::Adlet
                    | MarkerKind::VampireCastle => {
                        if filters.marker(marker).unwrap_or(true) {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::DwarvenMine => {
                        if filters.marker(marker).unwrap_or(true) {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::Castle => {
                        if show_castles {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::Cave => {
                        if show_caves {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::Tree => {
                        if show_trees {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::Bridge => {
                        if show_bridges {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                    MarkerKind::GliderCourse => {
                        if show_glider_courses {
                            dif_img.set(state.ids.site_difs[i], ui)
                        }
                    },
                }

                handle_widget_mouse_events(
                    state.ids.site_difs[i],
                    MarkerChange::Pos(marker.wpos),
                    ui,
                    &mut events,
                    state.ids.map_layers[0],
                );
            }
        }
        // Airships, over the site icons (ferrumland #5)
        if show_airships {
            let airship_map = self.client.airships();
            if state.ids.airship_icons.len() < airship_map.ships.len() {
                let n = airship_map.ships.len();
                state.update(|s| {
                    s.ids.airship_icons.resize(n, &mut ui.widget_id_generator());
                    s.ids.airship_etas.resize(n, &mut ui.widget_id_generator());
                    s.ids
                        .airship_eta_bgs
                        .resize(n, &mut ui.widget_id_generator());
                });
            }
            let rside = quest_log::marker_size(zoom);
            for (i, ship) in airship_map.ships.iter().enumerate() {
                if !airships::ship_shown(ship, airship_map, &shown_legs) {
                    continue;
                }
                let Some((rpos, fade)) =
                    wpos_to_rpos_fade(ship.wpos, Vec2::from(rside / 2.0), rside / 2.0)
                else {
                    continue;
                };
                let route = airship_map.routes.get(ship.route as usize);
                // Docked, it already says where it goes next
                let town = route
                    .and_then(|route| {
                        route
                            .docks
                            .get(airships::heading_leg(ship, route.docks.len()) as usize)
                    })
                    .and_then(|dock| airships::dock_town(*dock, self.client.markers()))
                    .and_then(|town| town.label.as_ref())
                    .map(|name| i18n.get_content(name));
                // Arrival time under the icon, ramp in the tooltip (#6)
                let eta =
                    airships::label(ship.docked, ship.eta_secs, ship.depart_secs).map(|label| {
                        match label {
                            airships::Label::Docked => i18n.get_msg("hud-map-airship-docked"),
                            airships::Label::Departs { minutes, seconds } => {
                                i18n.get_msg_ctx("hud-map-airship-departs", &i18n::fluent_args! {
                                    "time" => format!("{minutes}:{seconds:02}")
                                })
                            },
                            airships::Label::Minutes(minutes) => {
                                i18n.get_msg_ctx("hud-map-airship-eta", &i18n::fluent_args! {
                                    "minutes" => minutes
                                })
                            },
                        }
                    });
                let ramp = i18n.get_msg(match ship.ramp {
                    DockRamp::North => "hud-map-ramp-north",
                    DockRamp::East => "hud-map-ramp-east",
                    DockRamp::South => "hud-map-ramp-south",
                    DockRamp::West => "hud-map-ramp-west",
                });
                let desc = town
                    .map(|town| {
                        i18n.get_msg_ctx("hud-map-airship-to", &i18n::fluent_args! {
                            "town" => town
                        })
                        .into_owned()
                    })
                    .into_iter()
                    .chain(eta.as_ref().map(|eta| eta.to_string()))
                    .chain(std::iter::once(
                        i18n.get_msg_ctx("hud-map-airship-ramp", &i18n::fluent_args! {
                            "ramp" => ramp
                        })
                        .into_owned(),
                    ))
                    .collect::<Vec<_>>()
                    .join("\n");
                let [r, g, b] = airships::route_color(ship.route as usize);
                // The picked airship sits on a halo of its route colour
                if state.airship_pick == Some(ship.id) {
                    let halo = rside * 1.4;
                    Image::new(self.imgs.mmap_airship)
                        .x_y_position_relative_to(
                            state.ids.map_layers[0],
                            position::Relative::Scalar(rpos.x as f64),
                            position::Relative::Scalar(rpos.y as f64),
                        )
                        .w_h(halo as f64, halo as f64)
                        .color(Some(Color::Rgba(r, g, b, fade)))
                        .graphics_for(state.ids.map_layers[0])
                        .set(state.ids.airship_pick_halo, ui);
                }
                Button::image(self.imgs.mmap_airship)
                    .x_y_position_relative_to(
                        state.ids.map_layers[0],
                        position::Relative::Scalar(rpos.x as f64),
                        position::Relative::Scalar(rpos.y as f64),
                    )
                    .w_h(rside as f64, rside as f64)
                    .image_color(Color::Rgba(1.0, 1.0, 1.0, fade))
                    .with_tooltip(
                        self.tooltip_manager,
                        &i18n.get_msg("hud-map-airship"),
                        &desc,
                        &site_tooltip,
                        Color::Rgba(r, g, b, 1.0),
                    )
                    .set(state.ids.airship_icons[i], ui);
                // A click, not a drag of the map, picks it
                let input = ui.widget_input(state.ids.airship_icons[i]);
                let mouse = ui.global_input().current.mouse.xy;
                if input.presses().mouse().left().next().is_some() {
                    state.update(|s| s.airship_press = Some(mouse));
                }
                if input.clicks().left().next().is_some()
                    && state
                        .airship_press
                        .is_some_and(|press| quest_log::is_click(press, mouse))
                {
                    let pick = airships::click(state.airship_pick, ship.id);
                    state.update(|s| s.airship_pick = pick);
                }
                handle_widget_mouse_events(
                    state.ids.airship_icons[i],
                    MarkerChange::Pos(ship.wpos),
                    ui,
                    &mut events,
                    state.ids.map_layers[0],
                );
                if let Some(eta) = eta {
                    Text::new(&eta)
                        .mid_bottom_with_margin_on(state.ids.airship_icons[i], -13.0)
                        .font_size(self.fonts.cyri.scale(12))
                        .font_id(self.fonts.cyri.conrod_id)
                        .graphics_for(state.ids.map_layers[0])
                        .color(TEXT_BG.alpha(fade))
                        .set(state.ids.airship_eta_bgs[i], ui);
                    Text::new(&eta)
                        .bottom_left_with_margins_on(state.ids.airship_eta_bgs[i], 1.0, 1.0)
                        .font_size(self.fonts.cyri.scale(12))
                        .font_id(self.fonts.cyri.conrod_id)
                        .graphics_for(state.ids.map_layers[0])
                        .color(TEXT_COLOR.alpha(fade))
                        .set(state.ids.airship_etas[i], ui);
                }
            }
        }

        for (i, poi) in self.client.pois().iter().enumerate() {
            // TODO: computation of text size to pass to wpos_to_rpos_fade, so it can
            // determine when it's going past the edge of the map screen
            let (rpos, fade) = match wpos_to_rpos_fade(
                poi.wpos.map(|e| e as f32),
                Vec2::from(zoom as f32 * 3.0),
                zoom as f32 * 5.0,
            ) {
                Some(rpos) => rpos,
                None => continue,
            };
            let title = &poi.name;
            match poi.kind {
                PoiKind::Peak(alt) => {
                    let height = format!("{} m", alt);
                    if show_peaks && zoom > 2.0 {
                        Text::new(title)
                            .x_y_position_relative_to(
                                state.ids.map_layers[0],
                                position::Relative::Scalar(rpos.x as f64),
                                position::Relative::Scalar(rpos.y as f64 + zoom * 4.0),
                            )
                            .font_size(self.fonts.cyri.scale((zoom * 3.0) as u32))
                            .font_id(self.fonts.cyri.conrod_id)
                            .graphics_for(state.ids.map_layers[0])
                            .color(TEXT_BG.alpha(fade))
                            .set(state.ids.mmap_poi_title_bgs[i], ui);
                        Text::new(title)
                                .bottom_left_with_margins_on(state.ids.mmap_poi_title_bgs[i], 1.0, 1.0)
                                .font_size(self.fonts.cyri.scale((zoom * 3.0) as u32))
                                .font_id(self.fonts.cyri.conrod_id)
                                //.graphics_for(state.ids.map_layers[0])
                                .color(TEXT_COLOR.alpha(fade))
                                .set(state.ids.mmap_poi_titles[i], ui);

                        handle_widget_mouse_events(
                            state.ids.mmap_poi_titles[i],
                            MarkerChange::Pos(poi.wpos.map(|e| e as f32)),
                            ui,
                            &mut events,
                            state.ids.map_layers[0],
                        );

                        // Show peak altitude
                        if ui
                            .widget_input(state.ids.mmap_poi_titles[i])
                            .mouse()
                            .is_some_and(|m| m.is_over())
                        {
                            Text::new(&height)
                                .mid_bottom_with_margin_on(
                                    state.ids.mmap_poi_title_bgs[i],
                                    zoom * 3.5,
                                )
                                .font_size(self.fonts.cyri.scale((zoom * 3.0) as u32))
                                .font_id(self.fonts.cyri.conrod_id)
                                .graphics_for(state.ids.map_layers[0])
                                .color(TEXT_BG.alpha(fade))
                                .set(state.ids.peaks_txt_bg, ui);
                            Text::new(&height)
                                .bottom_left_with_margins_on(state.ids.peaks_txt_bg, 1.0, 1.0)
                                .font_size(self.fonts.cyri.scale((zoom * 3.0) as u32))
                                .font_id(self.fonts.cyri.conrod_id)
                                .graphics_for(state.ids.map_layers[0])
                                .color(TEXT_COLOR.alpha(fade))
                                .set(state.ids.peaks_txt, ui);
                        }
                    }
                },
                PoiKind::Lake(size) => {
                    if show_biomes && zoom > 2.0 && zoom.powi(2) * size as f64 > 30.0 {
                        let font_scale_factor = if size > 20 {
                            size as f64 / 25.0
                        } else if size > 10 {
                            size as f64 / 10.0
                        } else if size > 5 {
                            size as f64 / 6.0
                        } else {
                            size as f64 / 2.5
                        };
                        Text::new(title)
                            .x_y_position_relative_to(
                                state.ids.map_layers[0],
                                position::Relative::Scalar(rpos.x as f64),
                                position::Relative::Scalar(rpos.y as f64),
                            )
                            .font_size(
                                self.fonts.cyri.scale(
                                    (2.0 + font_scale_factor * zoom).clamp(10.0, 18.0) as u32,
                                ),
                            )
                            .font_id(self.fonts.cyri.conrod_id)
                            .graphics_for(state.ids.map_layers[0])
                            .color(TEXT_BLUE_COLOR.alpha(fade))
                            .set(state.ids.mmap_poi_icons[i], ui);
                    }
                },
            }
        }
        // Group member indicators
        let client_state = self.client.state();
        let stats = client_state.ecs().read_storage::<comp::Stats>();
        let member_pos = client_state.ecs().read_storage::<comp::Pos>();
        let group_members = self
            .client
            .group_members()
            .iter()
            .filter_map(|(u, r)| match r {
                Role::Member => Some(u),
                Role::Pet => None,
            })
            .collect::<Vec<_>>();
        let group_size = group_members.len();
        //let in_group = !group_members.is_empty();
        let id_maps = client_state
            .ecs()
            .read_resource::<common_net::sync::IdMaps>();
        if state.ids.member_indicators.len() < group_size {
            state.update(|s| {
                s.ids
                    .member_indicators
                    .resize(group_size, &mut ui.widget_id_generator())
            })
        };
        for (i, &uid) in group_members.iter().copied().enumerate() {
            let entity = id_maps.uid_entity(uid);
            let member_pos = entity.and_then(|entity| member_pos.get(entity));
            let stats = entity.and_then(|entity| stats.get(entity));
            let name = if let Some(stats) = stats {
                i18n.get_content(&stats.name)
            } else {
                "".to_string()
            };

            if let Some(member_pos) = member_pos {
                let factor = 1.2;
                let side_length = 20.0 * factor;

                let (rpos, fade) = match wpos_to_rpos_fade(
                    member_pos.0.xy(),
                    Vec2::from(side_length / 2.0),
                    side_length / 2.0,
                ) {
                    Some(x) => x,
                    None => continue,
                };

                let z_comparison = (member_pos.0.z - player_pos.z) as i32;

                Button::image(match z_comparison {
                    10..=i32::MAX => self.imgs.indicator_group_up,
                    i32::MIN..=-10 => self.imgs.indicator_group_down,
                    _ => self.imgs.indicator_group,
                })
                .x_y_position_relative_to(
                    state.ids.map_layers[0],
                    position::Relative::Scalar(rpos.x as f64),
                    position::Relative::Scalar(rpos.y as f64),
                )
                .w_h(side_length as f64, side_length as f64)
                .image_color(Color::Rgba(1.0, 1.0, 1.0, fade))
                .floating(true)
                .with_tooltip(self.tooltip_manager, &name, "", &site_tooltip, TEXT_COLOR)
                .set(state.ids.member_indicators[i], ui);

                handle_widget_mouse_events(
                    state.ids.member_indicators[i],
                    MarkerChange::Pos(member_pos.0.xy()),
                    ui,
                    &mut events,
                    state.ids.map_layers[0],
                );
            }
        }

        let factor = 1.4;
        let side_length = 20.0 * factor;
        // Groups location markers
        if state.ids.location_marker_group.len() < self.location_markers.group.len() {
            state.update(|s| {
                s.ids.location_marker_group.resize(
                    self.location_markers.group.len(),
                    &mut ui.widget_id_generator(),
                )
            })
        };
        for (i, (&uid, &rpos)) in self.location_markers.group.iter().enumerate() {
            let lm = rpos.as_();
            if let Some((rpos, fade)) =
                wpos_to_rpos_fade(lm, Vec2::from(side_length / 2.0), side_length / 2.0)
            {
                let name = self
                    .client
                    .player_list()
                    .get(&uid)
                    .map(|info| info.player_alias.clone())
                    .or_else(|| {
                        id_maps
                            .uid_entity(uid)
                            .and_then(|entity| stats.get(entity))
                            .map(|stats| i18n.get_content(&stats.name))
                    })
                    .unwrap_or(String::new());

                let image_id = match self.client.group_info().map(|info| info.1) {
                    Some(leader) if leader == uid => self.imgs.location_marker_group_leader,
                    _ => self.imgs.location_marker_group,
                };

                Button::image(image_id)
                    .x_y_position_relative_to(
                        state.ids.map_layers[0],
                        position::Relative::Scalar(rpos.x as f64),
                        position::Relative::Scalar(rpos.y as f64 + 10.0 * factor as f64),
                    )
                    .w_h(side_length as f64, side_length as f64)
                    .image_color(Color::Rgba(1.0, 1.0, 1.0, fade))
                    .floating(true)
                    .with_tooltip(
                        self.tooltip_manager,
                        &i18n.get_msg("hud-map-marked_location"),
                        &format!(
                            "X: {}, Y: {}\n\n{}",
                            lm.x as i32,
                            lm.y as i32,
                            i18n.get_msg_ctx("hud-map-placed_by", &i18n::fluent_args! {
                                "name" => name
                            }),
                        ),
                        &site_tooltip,
                        TEXT_VELORITE,
                    )
                    .set(state.ids.location_marker_group[i], ui);
                handle_widget_mouse_events(
                    state.ids.location_marker_group[i],
                    MarkerChange::Pos(lm),
                    ui,
                    &mut events,
                    state.ids.map_layers[0],
                );
            }
        }
        // Location marker
        if let Some((lm, (rpos, fade))) = self.location_markers.owned.and_then(|lm| {
            let lm = lm.as_();
            Some(lm).zip(wpos_to_rpos_fade(
                lm,
                Vec2::from(side_length / 2.0),
                side_length / 2.0,
            ))
        }) {
            if Button::image(self.imgs.location_marker)
                .x_y_position_relative_to(
                    state.ids.map_layers[0],
                    position::Relative::Scalar(rpos.x as f64),
                    position::Relative::Scalar(rpos.y as f64 + 10.0 * factor as f64),
                )
                .w_h(side_length as f64, side_length as f64)
                .image_color(Color::Rgba(1.0, 1.0, 1.0, fade))
                .floating(true)
                .with_tooltip(
                    self.tooltip_manager,
                    &i18n.get_msg("hud-map-marked_location"),
                    &format!(
                        "X: {}, Y: {}\n\n{}",
                        lm.x as i32,
                        lm.y as i32,
                        i18n.get_msg("hud-map-marked_location_remove")
                    ),
                    &site_tooltip,
                    TEXT_VELORITE,
                )
                .set(state.ids.location_marker, ui)
                .was_clicked()
            {
                events.push(Event::RemoveMarker);
            }

            handle_widget_mouse_events(
                state.ids.location_marker,
                MarkerChange::Remove,
                ui,
                &mut events,
                state.ids.map_layers[0],
            );
        }

        // Cursor pos relative to playerpos and widget size
        // Cursor stops moving on an axis as soon as it's position exceeds the maximum
        // // size of the widget

        // Don't show if outside or near the edge of the map
        let arrow_sz = {
            let scale = 0.5;
            Vec2::new(36.0, 37.0) * scale
        };
        // Hide if icon could go off of the edge of the map
        if let Some((rpos, fade)) =
            wpos_to_rpos_fade(player_pos.xy(), arrow_sz, arrow_sz.reduce_partial_min())
        {
            let ind = {
                if colored_player_marker {
                    self.rot_imgs.indicator_mmap_colored.target_north
                } else {
                    self.rot_imgs.indicator_mmap.target_north
                }
            };
            Image::new(ind)
                .x_y_position_relative_to(
                    state.ids.map_layers[0],
                    position::Relative::Scalar(rpos.x as f64),
                    position::Relative::Scalar(rpos.y as f64),
                )
                .w_h(arrow_sz.x as f64, arrow_sz.y as f64)
                .color(Some(UI_HIGHLIGHT_0.alpha(fade)))
                .set(state.ids.indicator, ui);

            handle_widget_mouse_events(
                state.ids.indicator,
                MarkerChange::Pos(player_pos.xy()),
                ui,
                &mut events,
                state.ids.map_layers[0],
            );
        }

        // Info about controls
        let icon_size = Vec2::new(25.6, 28.8);
        let recenter: bool = drag.x != 0.0 || drag.y != 0.0;
        if Button::image(self.imgs.button)
            .w_h(92.0, icon_size.y)
            .mid_bottom_with_margin_on(state.ids.map_layers[0], -36.0)
            .hover_image(if recenter {
                self.imgs.button_hover
            } else {
                self.imgs.button
            })
            .press_image(if recenter {
                self.imgs.button_press
            } else {
                self.imgs.button
            })
            .label(&i18n.get_msg("hud-map-recenter"))
            .label_y(position::Relative::Scalar(1.0))
            .label_color(if recenter {
                TEXT_COLOR
            } else {
                TEXT_GRAY_COLOR
            })
            .image_color(if recenter {
                TEXT_COLOR
            } else {
                TEXT_GRAY_COLOR
            })
            .label_font_size(self.fonts.cyri.scale(12))
            .label_font_id(self.fonts.cyri.conrod_id)
            .set(state.ids.recenter_button, ui)
            .was_clicked()
        {
            events.push(Event::MapDrag(Vec2::zero()));
        };

        Image::new(self.imgs.m_move_ico)
            .bottom_left_with_margins_on(state.ids.map_layers[0], -36.0, 0.0)
            .w_h(icon_size.x, icon_size.y)
            .color(Some(UI_HIGHLIGHT_0))
            .set(state.ids.drag_ico, ui);
        Text::new(&i18n.get_msg("hud-map-drag"))
            .right_from(state.ids.drag_ico, 5.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.map_layers[0])
            .color(TEXT_COLOR)
            .set(state.ids.drag_txt, ui);
        Image::new(self.imgs.m_scroll_ico)
            .right_from(state.ids.drag_txt, 5.0)
            .w_h(icon_size.x, icon_size.y)
            .color(Some(UI_HIGHLIGHT_0))
            .set(state.ids.zoom_ico, ui);
        Text::new(&i18n.get_msg("hud-map-zoom"))
            .right_from(state.ids.zoom_ico, 5.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.map_layers[0])
            .color(TEXT_COLOR)
            .set(state.ids.zoom_txt, ui);

        Text::new(&location_marker_binding.display_shortest())
            .right_from(state.ids.zoom_txt, 15.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.map_layers[0])
            .color(TEXT_COLOR)
            .set(state.ids.waypoint_binding_txt, ui);

        Text::new(&i18n.get_msg("hud-map-mid_click"))
            .right_from(state.ids.waypoint_binding_txt, 5.0)
            .font_size(self.fonts.cyri.scale(14))
            .font_id(self.fonts.cyri.conrod_id)
            .graphics_for(state.ids.map_layers[0])
            .color(TEXT_COLOR)
            .set(state.ids.waypoint_txt, ui);

        // Show topographic map
        if Button::image(self.imgs.button)
            .w_h(92.0, icon_size.y)
            .hover_image(self.imgs.button_hover)
            .press_image(self.imgs.button_press)
            .bottom_right_with_margins_on(state.ids.map_layers[0], -36.0, 0.0)
            .with_tooltip(
                self.tooltip_manager,
                &i18n.get_msg("hud-map-change_map_mode"),
                "",
                &site_tooltip,
                TEXT_COLOR,
            )
            .set(state.ids.map_mode_btn, ui)
            .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowTopoMap(!show_topo_map)));
        };
        Button::image(self.imgs.map_mode_overlay)
            .w_h(92.0, icon_size.y)
            .graphics_for(state.ids.map_mode_btn)
            .middle_of(state.ids.map_mode_btn)
            .set(state.ids.map_mode_overlay, ui);

        // Render voxel view on minimap
        if Button::image(self.imgs.button)
            .w_h(92.0, icon_size.y)
            .hover_image(self.imgs.button_hover)
            .press_image(self.imgs.button_press)
            .left_from(state.ids.map_mode_btn, 5.0)
            .with_tooltip(
                self.tooltip_manager,
                &i18n.get_msg("hud-map-toggle_minimap_voxel"),
                &i18n.get_msg("hud-map-zoom_minimap_explanation"),
                &site_tooltip,
                TEXT_COLOR,
            )
            .set(state.ids.minimap_mode_btn, ui)
            .was_clicked()
        {
            events.push(Event::SettingsChange(MapShowVoxelMap(!show_voxel_map)));
        };
        Button::image(self.imgs.minimap_mode_overlay)
            .w_h(92.0, icon_size.y)
            .graphics_for(state.ids.minimap_mode_btn)
            .middle_of(state.ids.minimap_mode_btn)
            .set(state.ids.minimap_mode_overlay, ui);

        events
    }
}

/// The angry face of a villager who is after the player (#51).
pub fn pursuer_img(marker: &Marker, imgs: &Imgs) -> Option<conrod_core::image::Id> {
    marker
        .flags
        .contains(MarkerFlags::IS_PURSUER)
        .then_some(imgs.debuff_angry_0)
}

pub fn marker_color(marker: &Marker, pulse: f32) -> Option<Color> {
    if marker.flags.contains(MarkerFlags::IS_QUEST) {
        Some(Color::Rgba(
            1.0,
            1.0,
            1.0,
            0.75 + (pulse * 4.0).sin() * 0.25,
        ))
    } else if marker.flags.contains(MarkerFlags::IS_PURSUER) {
        Some(Color::Rgba(1.0, 1.0, 1.0, 1.0))
    } else {
        None
    }
}
