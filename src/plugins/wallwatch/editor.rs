use super::*;
#[derive(Debug)]
pub struct PaletteEditor{
    pub is_open: bool,
    pub input_buffer: String
}

impl PaletteEditor{
    pub fn new() ->Self{
        Self{is_open: false, input_buffer: String::new()}
    }

    pub fn render_editor(&mut self, frame: &mut Frame, area:Rect, ctx: &mut XAllContext){
        if !self.is_open {return;}
        frame.render_widget(Clear, area);
        frame.render_widget(Block::new().bg(ctx.theme.theme_manager.theme.surface), area);
        let [left, right] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(55),
                Constraint::Percentage(45)
            ]).areas(area);
        self.palette_editor(frame, left, ctx);
        self.live_preview(frame, right, ctx);
    }

    fn palette_editor(&mut self, frame: &mut Frame, area: Rect, ctx: &mut XAllContext){
        let theme = ctx.theme.current();
        let title = Line::from("Palette Editor").alignment(Alignment::Center).bg(theme.secondary).fg(theme.surface);
        let [p_area, c_area]= Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Percentage(20)
            ]).areas(area);

        let block = Block::bordered()
            .title(title)
            .border_style(Style::default().fg(theme.border_active))
            .border_type(BorderType::Rounded);
        frame.render_widget(block, p_area);

        let c_block = Block::bordered()
            .border_style(Style::default().fg(theme.border_inactive.adjust_tone(0.45)))
            .border_type(BorderType::Rounded);
        frame.render_widget(c_block, c_area)
    }

    fn live_preview(&mut self, frame: &mut Frame, area: Rect, ctx: &mut XAllContext){  //NOTE: different views [code, color blocks/shapes]
        let theme = ctx.theme.current();
        let title = Line::from("Live Preview").alignment(Alignment::Center).bg(theme.secondary).fg(theme.surface);
        let bottom_title = Line::from("[Tab] to cycle views").alignment(Alignment::Right).fg(theme.dim.adjust_tone(0.3));
        let preview_block = Block::bordered()
            .title(title)
            .title_bottom(bottom_title)
            .border_style(Style::default().fg(theme.border_inactive.adjust_tone(0.45)))
            .border_type(BorderType::Rounded);
        frame.render_widget(preview_block, area);
    }
}
