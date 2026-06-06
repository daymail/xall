use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::{core::context::XAllContext, traits::InputMode};

pub struct Header;

impl Header{
    pub fn render(frame: &mut Frame, area: Rect, ctx: &XAllContext){
        let theme = ctx.theme.current();
        let mode = match ctx.input_mode{
            InputMode::Normal => " NORMAL ",
            InputMode::Interface => " INSERT "
        };
        let plugin_name = ctx.id.registry.get(&ctx.active_plugin_id).map(|m| m.name).unwrap_or_else(|| "XALL");
        let left = Span::styled(mode, Style::default().bg(theme.primary).fg(theme.bg));
        let right = Span::styled(format!(" {} ", plugin_name), Style::default().bg(theme.brand).fg(theme.bg));

        let layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(right.width() as u16)]).split(area);
            frame.render_widget(Paragraph::new(left).bg(theme.surface), layout[0]);
            frame.render_widget(Paragraph::new(right).bg(theme.surface), layout[1]);
    }
}
