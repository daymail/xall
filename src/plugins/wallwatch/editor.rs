use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Margin;

use crate::traits::InputMode;

use super::*;
#[derive(Debug)]
pub struct PaletteEditor{
    pub is_open: bool,
    pub input_buffer: String,
    pub insert_mode: bool,
    pub has_error: bool
}

impl PaletteEditor{
    pub fn new() ->Self{
        Self{
            is_open: false,
            input_buffer: String::new(),
            insert_mode: false,
            has_error: false,
        }
    }

    pub fn render_editor(&mut self, frame: &mut Frame, area:Rect, ctx: &mut XAllContext, mgr: &WallwatchMgr){
        if !self.is_open {return;}
        frame.render_widget(Clear, area);
        frame.render_widget(Block::new().bg(ctx.theme.theme_manager.theme.surface), area);
        let [left, right] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(55),
                Constraint::Percentage(45)
            ]).areas(area);
        self.palette_editor(frame, left, ctx, mgr);
        self.live_preview(frame, right, ctx);
    }

    fn palette_editor(&mut self, frame: &mut Frame, area: Rect, ctx: &mut XAllContext, mgr: &WallwatchMgr){
        let theme = ctx.theme.current();
        let state = mgr.get_state();
        let schemes = mgr.load_schemes();

        let title = Line::from("Palette Editor").alignment(Alignment::Center).bg(theme.secondary).fg(theme.surface);
        let border_style = if self.has_error{
            Style::default().fg(theme.error)
        }else{
            Style::default().fg(theme.border_active)
        };

        let [editor_area, bottom] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(5)
            ]).areas(area);

        let block = Block::bordered()
            .title(title)
            .border_style(border_style)
            .border_type(BorderType::Rounded);
        frame.render_widget(block, editor_area);

        let p_inner = area.inner(Margin{vertical: 1, horizontal: 1});
        let [top_row, _main_workspace] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(7),
                Constraint::Fill(1)
            ]).areas(p_inner);
        let [left_side, top_right_corner, _padd] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(16), // multiply top_row by two
                Constraint::Length(1)
            ]).areas(top_row);

        //NOTE: INPUT AREA
        let [input_row, _left_space] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3),Constraint::Fill(1)]).areas(left_side);
        let[input_area, _input_spacer] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(30), Constraint::Fill(1)]).areas(input_row);

        let input_title = self.determine_title();
        let input_border_color = if self.has_error{
            theme.error
        }else if self.insert_mode{
            theme.primary
        }else{
            theme.border_inactive
        };

        let input_block = Block::bordered()
            .title(format!(" {} ", input_title))
            .border_style(Style::default().fg(input_border_color))
            .border_type(BorderType::Rounded);

        if self.input_buffer.is_empty(){
            let placeholder = Paragraph::new("#99D682").fg(theme.dim.adjust_tone(0.4));
            frame.render_widget(placeholder.block(input_block), input_area);
        }else{
            let input_text = Paragraph::new(self.input_buffer.as_str()).fg(theme.text);
            frame.render_widget(input_text.block(input_block), input_area);
        }

        if self.insert_mode{
            let cursor_x = input_area.x + 1 + (self.input_buffer.len() as u16).min(input_area.width - 3);
            frame.set_cursor(cursor_x, input_area.y + 1);
        }

        let mut seed_color = theme.primary;
        if let Some((live_color, _)) = Self::parse_color_string(&self.input_buffer){
            seed_color = live_color;
        }else if let Some(wall) = state.items.get(&state.current_hash){
            seed_color = WallwatchMgr::parse_hex(&wall.seed_hex);
        }else if let Some(active_scheme) = schemes.first(){
            if let Some(hex) = active_scheme.colors.get("primary"){
                seed_color = WallwatchMgr::parse_hex(hex);
            }
        }

        let seed_color_cube = Block::new().bg(seed_color);
        frame.render_widget(seed_color_cube, top_right_corner);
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

    fn determine_title(&self) -> &'static str{
        let trimmed = self.input_buffer.trim();
        if trimmed.is_empty(){return "Hex (Default)";}
        if trimmed.starts_with('#'){return "Hex";}

        let lower = trimmed.to_lowercase();
        if lower.starts_with("hsl"){return "HSL";}
        if lower.starts_with("rgb"){return "RGB";}
        if let Some(first_char) = trimmed.chars().next(){
            if first_char.is_ascii_digit(){
                if lower.contains(',') && (lower.contains('h') || lower.split(',').count() == 3 && lower.len() > 7){
                    return "RGB";
                }
                return "RGB";
            }
        }
        if trimmed.len() <= 6 && trimmed.chars().all(|c| c.is_ascii_hexdigit()){
            return "Hex";
        }
        "Color"
    }

    fn parse_color_string(input: &str) -> Option<(Color, String)>{
        let trimmed = input.trim();
        if trimmed.is_empty() {return None;}

        if trimmed.starts_with('#') || (!trimmed.contains(',') && trimmed.chars().all(|c| c.is_ascii_hexdigit())){
            let hex = trimmed.trim_start_matches('#');
            if hex.len() == 6{
                if let Ok(rgb) = u32::from_str_radix(hex, 16){
                    return Some((Color::Rgb(((rgb >> 16) & 0xFF) as u8, ((rgb >> 8) & 0xFF) as u8, (rgb & 0xFF) as u8), hex.to_string()));
                }
            }else if hex.len() == 3{
                let chars: Vec<char> = hex.chars().collect();
                let expanded = format!("{}{}{}{}{}{}", chars[0], chars[0], chars[1], chars[1], chars[2], chars[2]);
                if let Ok(rgb) = u32::from_str_radix(&expanded, 16){
                    return Some((Color::Rgb(((rgb >> 16) & 0xFF) as u8, ((rgb >> 8) & 0xFF) as u8, (rgb & 0xFF) as u8), expanded));
                }
            }
        }

        let lower = trimmed.to_lowercase();
        if lower.starts_with("rgb(") && lower.ends_with(')'){
            let content = &lower[4..lower.len() - 1];
            if let Some((r,g,b)) = Self::parse_comma_seq(content){
                return Some((Color::Rgb(r, g, b), format!("{:02x}{:02x}{:02x}", r, g, b)));
            }
        }else if !lower.contains('h') && lower.contains(','){
            if let Some((r,g,b)) = Self::parse_comma_seq(&lower){
                return Some((Color::Rgb(r, g, b), format!("{:02x}{:02x}{:02x}", r, g, b)));
            }
        }

        if lower.starts_with("hsl(") && lower.ends_with(')'){
            let content = &lower[4..lower.len() - 1];
            if let Some((r,g,b)) = Self::parse_hsl_seq(&lower){
                return Some((Color::Rgb(r, g, b), format!("{:02x}{:02x}{:02x}", r, g, b)));
            }
        }else if lower.contains(',') && lower.contains('h'){
            if let Some((r,g,b)) = Self::parse_hsl_seq(&lower){
                return Some((Color::Rgb(r, g, b), format!("{:02x}{:02x}{:02x}", r, g, b)));
            }
        }
        None
    }

    fn parse_comma_seq(s: &str) -> Option<(u8,u8,u8)>{
        let parts: Vec<&str> = s.split(',').map(|p| p.trim()).collect();
        if parts.len() == 3{
            let r = parts[0].parse::<u8>().ok()?;
            let g = parts[1].parse::<u8>().ok()?;
            let b = parts[2].parse::<u8>().ok()?;
            return Some((r,g,b,));
        }
        None
    }

    fn parse_hsl_seq(s: &str) -> Option<(u8,u8,u8)>{
        let clean = s.replace("hsl","").replace('(', "").replace(')', "");
        let parts: Vec<&str> = clean.split(',').map(|p| p.trim()).collect();
        if parts.len() == 3{
            let h = parts[0].parse::<f32>().ok()?;
            let s_pct = parts[1].parse::<f32>().ok()? / 100.0;
            let l_pct = parts[2].parse::<f32>().ok()? / 100.0;

            let c = (1.0 - (2.0 * l_pct - 1.0).abs()) * s_pct;
            let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
            let m = l_pct - c / 2.0;

            let (r_, g_, b_) = if h < 60.0 { (c, x, 0.0) }
            else if h < 120.0 { (x, c, 0.0) }
            else if h < 180.0 { (0.0, c, x) }
            else if h < 240.0 { (0.0, x, c) }
            else if h < 300.0 { (x, 0.0, c) }
            else { (c, 0.0, x) };

            return Some((
                ((r_ + m) * 255.0).round() as u8,
                ((g_ + m) * 255.0).round() as u8,
                ((b_ + m) * 255.0).round() as u8,
            ));
        }
        None
    }


    pub fn handle_editor_key_events(&mut self, key: KeyEvent, ctx: &mut XAllContext) -> bool{
        if !self.is_open {return false;}
        if ctx.input_mode == InputMode::Interface && !ctx.input_buffer.is_empty(){
            return false;
        }
        if !self.insert_mode{
            if ctx.input_mode == InputMode::Normal{
                if let KeyCode::Char('i') | KeyCode::Char('#')= key.code{
                    self.insert_mode = true;
                    self.has_error = false;
                    ctx.input_mode = InputMode::Interface;
                    let _ = crossterm::execute!(std::io::stdout(), crossterm::cursor::SetCursorStyle::BlinkingBar);
                    return true;
                }
            }
            return false;
        }

        match key.code{
            KeyCode::Esc =>{
                self.insert_mode = false;
                self.has_error = false;
                ctx.input_mode = InputMode::Normal;
                let _ = crossterm::execute!(std::io::stdout(), crossterm::cursor::SetCursorStyle::SteadyBlock);
                return true;
            }
            KeyCode::Char(c) =>{
                self.input_buffer.push(c);
                self.has_error = false;
                if let Some((_, hex_str)) = Self::parse_color_string(&self.input_buffer){
                    let bin = "/usr/bin/wallwatch";
                    let args = vec!["-c".to_string(), hex_str];
                    tokio::spawn(async move{
                        let _ = tokio::process::Command::new(bin).args(args).status().await;
                    });
                }
                return true;
            }
            KeyCode::Enter =>{
                if let Some((_, hex_str)) = Self::parse_color_string(&self.input_buffer){
                    self.has_error = false;
                    self.insert_mode = false;
                    ctx.input_mode = InputMode::Normal;
                    let _ = crossterm::execute!(std::io::stdout(), crossterm::cursor::SetCursorStyle::SteadyBlock);
                    let bin = "/usr/bin/wallwatch";
                    let args = vec!["-c".to_string(), hex_str];
                    tokio::spawn(async move{
                        let _ = tokio::process::Command::new(bin).args(args).status().await;
                    });
                    self.input_buffer.clear();
                }else{
                    self.has_error = true;
                    ctx.notify.send(StatusLevel::Error, "Parse", "Invalid submission format", NotifScope::Exclusive(ctx.active_plugin_id), 2500);
                }
            return true;
            }
            KeyCode::Backspace =>{
                self.input_buffer.pop();
                self.has_error = false;
                if let Some((_, hex_str)) = Self::parse_color_string(&self.input_buffer){
                    let bin = "/usr/bin/wallwatch";
                    let args = vec!["-c".to_string(), hex_str];
                    tokio::spawn(async move{
                        let _ = tokio::process::Command::new(bin).args(args).status().await;
                    });
                }
                return true;
            }
            _ => {}
        }
        false
    }
}
