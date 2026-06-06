use std::time::{Instant, Duration};

pub enum XEvent{
    Key(crossterm::event::KeyEvent),
    IpcMessage{source: String, payload: String},
    Sock(String),
    Notif,
    Tick,
    Resize(u16, u16)
}

