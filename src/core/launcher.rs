use std::collections::HashMap;
use std::io::{self, Write};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{enable_raw_mode, disable_raw_mode},
    execute, cursor, style::{Print, Stylize},
};
use crate::core::generated_plugins;
use crate::traits::XAllPlugin;

pub fn xall_menu() -> Option<String> {
    let mut raw_plugins: HashMap<String, Box<dyn XAllPlugin>> = HashMap::new();
    generated_plugins::load_all_plugins(&mut raw_plugins);

    if raw_plugins.is_empty() {
        println!("{}", "No compiled plugins in plugins/ directory!".yellow());
        return None;
    }

    let mut plugin_list: Vec<(String, String)> = raw_plugins.iter().map(|(_, p)| {
        let meta = p.identity();
        (meta.name.to_string(), meta.desc.to_string())
    }).collect();
    plugin_list.sort_by(|a, b| a.0.cmp(&b.0));

    let mut selected_idx = 0;
    let total = plugin_list.len();
    let mut stdout = io::stdout();

    let header = format!(" XAll v{}", env!("CARGO_PKG_VERSION"));
    println!("{}", header.bold());

    if enable_raw_mode().is_err() {
        eprintln!("Failed to initialize terminal raw-mode context");
        return None;
    }

    loop {
        for (idx, (name, desc)) in plugin_list.iter().enumerate() {
            let display_name = name.to_uppercase();
            print!("\x1B[2K");
            if idx == selected_idx {
                execute!(
                    stdout,
                    Print(" ▸ ".bold().yellow()),
                    Print(format!("{:<12}", display_name).white().bold()), 
                    Print(format!("   {}\r\n", desc))
                ).unwrap();
            } else {
                execute!(
                    stdout,
                    Print("   "),
                    Print(format!("{:<12}", display_name).dark_grey()), 
                    Print(format!("   {}\r\n", desc))
                ).unwrap();
            }
        }

        print!("\x1B[2K");
        execute!(stdout, Print("     ── ↑/↓ navigate  •  enter launch  •  esc quit " .dark_grey())).unwrap(); 
        stdout.flush().unwrap();

        if let Ok(Event::Key(key)) = event::read() {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        selected_idx = (selected_idx + total - 1) % total;
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        selected_idx = (selected_idx + 1) % total;
                    }
                    KeyCode::Enter => {
                        let _ = disable_raw_mode();
                        execute!(stdout, cursor::MoveUp(total as u16), cursor::MoveToColumn(0)).unwrap();
                        print!("\x1B[J");
                        let _ = stdout.flush();
                        return Some(plugin_list[selected_idx].0.clone());
                    }
                    KeyCode::Esc | KeyCode::Char('q') => {
                        let _ = disable_raw_mode();
                        execute!(stdout, cursor::MoveUp(total as u16), cursor::MoveToColumn(0)).unwrap();
                        print!("\x1B[J");
                        let _ = stdout.flush();
                        return None;
                    }
                    _ => {}
                }
            }
        }
        execute!(stdout, cursor::MoveUp(total as u16), cursor::MoveToColumn(0)).unwrap();
    }
}
