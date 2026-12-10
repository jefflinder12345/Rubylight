//! Shows the PC's "wants to join" card without a host or a second device, to check how it looks
//! and answers: mouse, Ctrl+Alt+Y / Ctrl+Alt+N, and controller chords held with View/Back.
//!
//! ```text
//! python tools/dev.py cargo -- run -p butterpollo-win-io --example guest_join_popup_demo -- [cards] [seconds] [cap] [kind]
//! ```
//!
//! `cards` (default 1) opens that many cards at once to check stacking; `seconds` (default 45)
//! is the countdown; `cap` is `view`, `controller` or `all` (default `all`), the most an invited
//! device may get; `kind` is `join` (default) or `connect`, the card asked before a device opens
//! Desktop. Prints each card's outcome and exits when all are answered. Press Enter in the
//! console to dismiss every open card, as an answer from the console or Nightjar would.
//!
//! Fork addition: not part of upstream Rubylight (RamazanKara/Rubylight).

use butterpollo_session::guest_join_popup::JoinKind;
use butterpollo_session::multiclient::Permission;
use butterpollo_win_io::guest_join_popup::{self, JoinRequest};
use std::{sync::mpsc, thread, time::Duration};

fn main() {
    let mut args = std::env::args().skip(1);
    let cards: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(1).max(1);
    let seconds: u64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(45);
    let cap = match args.next().as_deref() {
        Some("view") => Permission::View,
        Some("controller") => Permission::Controller,
        _ => Permission::ControllerKeyboardMouse,
    };
    let kind = match args.next().as_deref() {
        Some("connect") => JoinKind::Connect,
        _ => JoinKind::Join,
    };
    let names = [
        "Alex's Pixel",
        "Living room TV",
        "Sam's Steam Deck",
        "Office laptop",
    ];

    let (sender, outcomes) = mpsc::channel();
    let mut ids = Vec::new();
    for n in 0..cards {
        let id = 900_000 + n;
        let sender = sender.clone();
        let shown = guest_join_popup::show(
            JoinRequest {
                request_id: id,
                device_name: names[n as usize % names.len()].to_owned(),
                kind,
                default_permission: Permission::Controller,
                max_permission: cap,
                timeout: Duration::from_secs(seconds),
            },
            move |outcome| {
                let _ = sender.send((id, outcome));
            },
        );
        if shown {
            ids.push(id);
        } else {
            eprintln!("card {id} was not shown (no interactive desktop?)");
        }
    }
    drop(sender);
    if ids.is_empty() {
        std::process::exit(1);
    }
    println!(
        "{} card(s) open. Answer them, or press Enter here to dismiss them all.",
        ids.len()
    );

    let to_dismiss = ids.clone();
    thread::spawn(move || {
        let mut line = String::new();
        if std::io::stdin()
            .read_line(&mut line)
            .is_ok_and(|read| read > 0)
        {
            for id in to_dismiss {
                guest_join_popup::dismiss(id);
            }
        }
    });

    for (id, outcome) in outcomes.iter().take(ids.len()) {
        println!("request {id}: {outcome:?}");
    }
}
