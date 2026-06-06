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
        let block = Block::bordered()
            .title(" Palette Editor ")
            .border_type(BorderType::Rounded);
        frame.render_widget(Paragraph::new("Enter colors...").block(block), area);
    }
}
