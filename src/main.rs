use egui::CentralPanel;
use module_bindings::*;
use once_cell::sync::OnceCell;
use spacetimedb_sdk::{DbContext, Error, Identity, Table};
use std::{default, time::Duration};

use crate::gui::GameData;

mod gui;
mod module_bindings;

// Global connection accessible from anywhere
static DB_CONNECTION: OnceCell<DbConnection> = OnceCell::new();

fn main() -> eframe::Result {
    let ctx = connect_to_db();
    ctx.run_threaded();
    DB_CONNECTION.set(ctx).ok().unwrap();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Game Data Viewer")
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native(
        "Game Data Viewer",
        native_options,
        Box::new(|cc| Ok(Box::<GameData>::default())),
    )
}

// Accessor function for the database connection
pub fn db() -> &'static DbConnection {
    DB_CONNECTION.get().expect("Database not connected")
}

const HOST: &str = "https://game-server.izaforge.com";
const DB_NAME: &str = "daeguitest";

fn connect_to_db() -> DbConnection {
    DbConnection::builder()
        .on_connect(on_connected)
        .on_connect_error(on_connect_error)
        .with_module_name(DB_NAME)
        .with_uri(HOST)
        .build()
        .expect("Failed to connect")
}

fn subscribe_to_tables(ctx: &DbConnection) {
    ctx.subscription_builder()
        .on_applied(on_sub_applied)
        .on_error(on_sub_error)
        .subscribe(["select * from eventscounter"]);
}

fn on_sub_applied(ctx: &SubscriptionEventContext) {
    let mut event_counts = ctx.db.eventscounter().iter().collect::<Vec<_>>();
    event_counts.sort_by_key(|ec| ec.index);
    for ec in event_counts {
        println!("Index: {}, Count: {}", ec.index, ec.count);
    }
}

fn on_sub_error(_ctx: &ErrorContext, err: Error) {
    eprintln!("Subscription failed: {}", err);
    std::process::exit(1);
}

fn on_connected(ctx: &DbConnection, _identity: Identity, _token: &str) {
    println!("Connected to SpacetimeDB.");
    subscribe_to_tables(&ctx);
}

fn on_connect_error(_ctx: &ErrorContext, err: Error) {
    eprintln!("Connection error: {:?}", err);
    std::process::exit(1);
}
