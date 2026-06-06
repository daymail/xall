use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color},
    text::Span,
};
use std::time::{Duration, Instant};
use crate::core::theme::Theme;

#[derive(Clone)]
pub enum NotifScope{
    Exclusive(u16), //plugin id
    Entire
}

#[derive(Clone)]
pub enum StatusLevel{
    Info,
    Success,
    Warning,
    Error,
    Debug
}

impl StatusLevel{
    pub fn identity(&self, theme: &Theme) -> (&'static str, Color){
        match self{
            StatusLevel::Info => ("Info", theme.dim.into()),
            StatusLevel::Success => ("Success", theme.success.into()),
            StatusLevel::Warning => ("Warning", theme.secondary.into()),
            StatusLevel::Error => ("Error", theme.error.into()),
            StatusLevel::Debug => ("Debug", theme.primary.into())
        }
    }
}

#[derive(Clone)]
pub struct Toast{
    pub level: StatusLevel,
    pub message: String,
    pub status: String,
    pub scope: NotifScope,
    pub expiry: Instant
}

#[derive(Clone)]
pub struct NotifyApi{
    pub queue: Vec<Toast>,
    pub force: bool //true for force redraws
}

impl NotifyApi{
    pub fn new()-> Self{
        Self{queue: Vec::new(), force: false}
    }

    pub fn send(&mut self, level: StatusLevel, status: &str, msg: &str, scope: NotifScope, ms: u64){
        let now = Instant::now();
        let is_duplicate = self.queue.iter().any(|toast|{
            toast.message == msg && toast.status == status && toast.expiry > now
        });
        if is_duplicate{return;}
        self.queue.push(Toast{
            level,
            status: status.to_string(),
            message: msg.to_string(),
            scope,
            expiry: Instant::now() + Duration::from_millis(ms)
        });
        self.force = true;
    }

    pub fn prune_expired(&mut self, now: Instant) -> bool{
        let init_count = self.queue.len();
        self.queue.retain(|toast| now < toast.expiry);
        self.queue.len() != init_count
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect, theme: &Theme, p_id: u16){
        if self.queue.is_empty(){return;}
        let mut vertical_offset = 2;
        let buff = frame.buffer_mut();

        for toast in self.queue.iter().rev(){
            match toast.scope{
                NotifScope::Exclusive(target_id)=>{
                    if target_id != p_id{continue;}
                }
                NotifScope::Entire =>{}
            }

            let (_, lvl_color) = toast.level.identity(theme);
            let status_span = Span::styled(format!("{} ", toast.status), Style::default().fg(theme.dim));
            let msg_span = Span::styled(&toast.message, Style::default().fg(lvl_color));

            let total_len = (status_span.width() + msg_span.width()) as u16;
            let x_pos = area.x + area.width.saturating_sub(total_len + 2);
            let y_pos = area.y + area.height.saturating_sub(vertical_offset);
            if y_pos <= area.y {break;}

            buff.set_span(x_pos, y_pos, &status_span, status_span.width() as u16);
            buff.set_span(x_pos + status_span.width() as u16, y_pos, &msg_span, msg_span.width() as u16);
            vertical_offset += 1;
        }
    }
}

