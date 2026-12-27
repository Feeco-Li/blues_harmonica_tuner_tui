use super::App;
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Stylize},
    symbols::border,
    text::{Line, Span, Text},
    widgets::{Block, List, ListItem, Paragraph, Widget},
};

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ".bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".blue().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.counter.to_string().yellow(),
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);

        let items: Vec<ListItem> = self
            .voice
            .devices
            .iter()
            .filter_map(|d| {
                let dbg = format!("{d:?}");
                let text = dbg
                    .split("desc: Some(\"")
                    .nth(1)
                    .and_then(|s| s.split('"').next())
                    .unwrap_or(&dbg)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                (!text.is_empty()).then(|| ListItem::new(Line::from(text)))
            })
            .collect();

        ///Device { pcm_id: "hw:CARD=0,DEV=8", desc: Some("HDA Intel PCH, HDMI 2\┃┃irect hardware device without any conversions"), direction: Output, _context: AlsaContext },
        let list = List::new(items)
            .style(Color::White)
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ");

        list.render(
            Rect {
                x: 5,
                y: 5,
                width: buf.area.width,
                height: buf.area.height,
            },
            buf,
        );
    }
}

impl App {
    ///UI
    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
