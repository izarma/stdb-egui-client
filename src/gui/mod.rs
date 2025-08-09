use egui::{CentralPanel, Context, FontFamily, FontId, TextStyle, TopBottomPanel};
use egui_plot::{Bar, BarChart, Plot};
use spacetimedb_sdk::Table;

use crate::{
    db,
    module_bindings::{EventCount, EventscounterTableAccess},
};

#[derive(Default)]
pub struct GameData {
    event_name: Vec<EventCount>,
}

pub struct GameEvents {}

impl eframe::App for GameData {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        set_styles(ctx);
        show_top_bar(ctx);
        render_event_plot(ctx);
    }
}

fn set_styles(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(40.0, FontFamily::Monospace)),
        (TextStyle::Body, FontId::new(18.0, FontFamily::Monospace)),
        (TextStyle::Heading, FontId::new(22.0, FontFamily::Monospace)),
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

fn render_event_plot(ctx: &Context) {
    CentralPanel::default().show(ctx, |ui| {
        let events: Vec<EventCount> = db().db.eventscounter().iter().collect();
        let bars: Vec<Bar> = events
            .iter()
            .map(|event| {
                Bar::new(event.index as f64, event.count as f64)
                    .width(0.6)
                    .fill(egui::Color32::LIGHT_BLUE)
                    .name(format!("Index {}", event.index))
            })
            .collect();

        let chart = BarChart::new("Event Count", bars)
            .name("Event Counts")
            .color(egui::Color32::LIGHT_BLUE); // Customize color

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
    });
}
