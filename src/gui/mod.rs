use egui::{CentralPanel, Context, FontFamily, FontId, TextStyle, TopBottomPanel};
use egui_plot::{Bar, BarChart, Plot};
use egui_tiles::{Behavior, Tiles, Tree, UiResponse};
use spacetimedb_sdk::{Table, Timestamp};

use crate::{
    db,
    module_bindings::{CountEvent, CountEventsTableAccess, ValueEvent, ValueEventsTableAccess},
};

pub struct GameData {
    pub tree: Tree<ChartPane>,
}

impl Default for GameData {
    fn default() -> Self {
        let event_pane = ChartPane {
            title: "Events Count".to_string(),
            pane_type: PaneType::EventCount,
        };
        let session_pane = ChartPane {
            title: "Session View".to_string(),
            pane_type: PaneType::SessionView,
        };

        let mut tiles = Tiles::default();

        let event_pane_id = tiles.insert_pane(event_pane);
        let session_pane_id = tiles.insert_pane(session_pane);
        let root = tiles.insert_tab_tile(vec![event_pane_id, session_pane_id]);

        Self {
            tree: Tree::new("chart_tree", root, tiles),
        }
    }
}

impl eframe::App for GameData {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        set_styles(ctx);
        show_top_bar(ctx);
        CentralPanel::default().show(ctx, |ui| {
            let mut behaviour = TabsBehaviour {};
            self.tree.ui(&mut behaviour, ui);
        });
    }
}

#[derive(Clone)]
pub struct ChartPane {
    title: String,
    pane_type: PaneType,
}

#[derive(Clone)]
enum PaneType {
    EventCount,
    SessionView,
}

struct TabsBehaviour;

impl Behavior<ChartPane> for TabsBehaviour {
    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        tile_id: egui_tiles::TileId,
        pane: &mut ChartPane,
    ) -> egui_tiles::UiResponse {
        match pane.pane_type {
            PaneType::EventCount => render_event_plot(ui),
            PaneType::SessionView => render_session_plot(ui),
        }
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &ChartPane) -> egui::WidgetText {
        format!("Pane {}", pane.title).into()
    }
}

fn set_styles(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(40.0, FontFamily::Monospace)),
        (TextStyle::Body, FontId::new(18.0, FontFamily::Monospace)),
        (TextStyle::Heading, FontId::new(22.0, FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(16.0, FontFamily::Monospace)),
        (TextStyle::Small, FontId::new(14.0, FontFamily::Monospace)),
    ]
    .into();
    ctx.set_style(style);
}

fn show_top_bar(ctx: &Context) {
    TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Exit").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            egui::widgets::global_theme_preference_switch(ui);
        });
    });
}

fn render_event_plot(ui: &mut egui::Ui) {
    let events: Vec<CountEvent> = db().db.count_events().iter().collect();
    let bars: Vec<Bar> = events
        .iter()
        .map(|event| {
            Bar::new(event.index as f64, event.count as f64)
                .width(0.4)
                .fill(egui::Color32::LIGHT_BLUE)
                .name(format!("Index {}", event.index))
        })
        .collect();

    let chart = BarChart::new("Event Count", bars)
        .name("Event Counts")
        .color(egui::Color32::PURPLE);

    // Create and show plot
    Plot::new("events_plot")
        .view_aspect(2.0) // Adjust aspect ratio
        .show_x(true)
        .show_y(true)
        .x_axis_label("Index")
        .y_axis_label("Count")
        .show(ui, |plot_ui| {
            plot_ui.bar_chart(chart);
        });
}

fn render_session_plot(ui: &mut egui::Ui) {
    let sessions: Vec<ValueEvent> = db().db.value_events().iter().collect();
    let bars: Vec<Bar> = sessions
        .iter()
        .map(|session| {
            Bar::new(
                session.session as f64,
                get_session_time_in_secs(session.start_time, session.end_time),
            )
            .width(0.4)
            .fill(egui::Color32::ORANGE)
            .name(format!("Session {}", session.session))
        })
        .collect();
    let chart = BarChart::new("Sessions Count", bars)
        .name("Event Counts")
        .color(egui::Color32::PURPLE);

    Plot::new("events_plot")
        .view_aspect(2.0) // Adjust aspect ratio
        .show_x(true)
        .show_y(true)
        .x_axis_label("Sessions")
        .y_axis_label("Duration")
        .show(ui, |plot_ui| {
            plot_ui.bar_chart(chart);
        });
}

fn get_session_time_in_secs(start_time: Timestamp, end_time: Timestamp) -> f64 {
    if let Some(duration) = end_time.time_duration_since(start_time) {
        duration.to_micros() as f64 / 1_000_000.0
    } else {
        0.0
    }
}
