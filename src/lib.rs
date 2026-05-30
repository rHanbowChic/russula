use std::{io, thread};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use md5::{Digest, Md5};
use ratatui::{DefaultTerminal, Frame};
use ratatui::layout::Flex;
use ratatui::prelude::*;
use ratatui::symbols::border;
use ratatui::widgets::{Block, Paragraph};
use ratatui_textarea::TextArea;
use regex::Regex;
use identitycard::codes::REGION_CODES;
use identitycard::{SIGN_CODES, VERIFY_CODES};

pub struct RussulaApp<'a> {
    exit: bool,
    text_area: TextArea<'a>,
    para: String,
    given: Vec<String>,
    name0: Vec<String>,
    name1: Vec<String>,
    name2: Vec<String>

}

impl<'a> RussulaApp<'a> {
    pub fn new() -> RussulaApp<'a> {
        RussulaApp {
            exit: false,
            text_area: TextArea::default(),
            para: "".to_string(),
            given: Vec::new(),
            name0: Vec::new(),
            name1: Vec::new(),
            name2: Vec::new()
        }
    }
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let raw = include_str!("given");
        self.given = raw.lines().map(|l| l.to_string()).collect();
        let raw = include_str!("name-0-24");
        self.name0 = raw.lines().map(|l| l.to_string()).collect();
        let raw = include_str!("name-25-39");
        self.name1 = raw.lines().map(|l| l.to_string()).collect();
        let raw = include_str!("name-40");
        self.name2 = raw.lines().map(|l| l.to_string()).collect();

        let title = Line::from(" Phone number or QQ number ".bold());
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);
        self.text_area.set_block(block);

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            // it's important to check that the event is a key press event as
            // crossterm also emits key release and repeat events on Windows.
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if key_event.code.is_esc() {
            self.exit = true;
        }
        if key_event.code.is_enter() {
            self.generate();
            return;
        }
        self.text_area.input(key_event);
    }

    fn generate(&mut self) {
        let phone = &(self.text_area.lines()[0]);
        let re = Regex::new(r"^\d{8,11}$").unwrap();
        if !re.is_match(phone) {
            self.para = "Invalid phone number!".to_string();
            return;
        }
        if !Self::is_connected_to_internet() {
            self.para = "No Internet connection!".to_string();
            return;
        }

        let mut hasher = Md5::new();
        hasher.update(phone.as_bytes());
        let digest = hasher.finalize().0;

        let mut rd_name = "".to_string();

        // 确定姓氏

        let rd_g = u32::from_le_bytes(digest[0..4].try_into().unwrap());
        rd_name.push_str(self.given[(rd_g % 10742) as usize].as_str());

        // 确定年龄，为确保“真实性”，比例接近网民比例
        // 根据年龄分配合理的名字

        let rd_a = digest[15] % 10;
        let rd_n = u32::from_le_bytes(digest[1..5].try_into().unwrap());
        if rd_a > 4 {
            rd_name.push_str(self.name0[(rd_n % 451) as usize].as_str());
        }
        else if rd_a > 0 {
            rd_name.push_str(self.name1[(rd_n % 500) as usize].as_str());
        }
        else {
            rd_name.push_str(self.name2[(rd_n % 500) as usize].as_str());
        }

        let mut rd_id = "".to_string();

        // 区号
        let rd_r = u32::from_le_bytes(digest[2..6].try_into().unwrap());
        rd_id.push_str(REGION_CODES[(rd_r % 2750) as usize]);

        // 出生年月日
        let mut year= 0;
        let code_y = digest[14] as i32;
        if rd_a > 4 {
            year = 2001 + code_y % 11;
        }
        else if rd_a > 0 {
            year = 1986 + code_y % 15;
        }
        else {
            year = 1971 + code_y % 15;
        }
        rd_id.push_str(year.to_string().as_str());
        let month = digest[13] % 12 + 1;
        let day = digest[12] % 28 + 1;  // 省事！
        rd_id.push_str(format!("{:02}", month).as_str());
        rd_id.push_str(format!("{:02}", day).as_str());

        // 序列号
        let rd_s = u32::from_le_bytes(digest[4..8].try_into().unwrap());
        rd_id.push_str(format!("{:03}", rd_s % 1000).as_str());
        let verify_code = Self::compute_verify_code(&rd_id);
        rd_id.push(verify_code);




        thread::sleep(Duration::from_millis(350));

        self.para = format!(r#"Success
        NAME: {}
        CITIZEN ID NUMBER: {}"#, &rd_name, &rd_id)



    }

    fn compute_verify_code(precode: &String) -> char {
        let mut sum: i32 = 0;
        let mut i = 0;
        for c in precode.chars() {
            let n: i32 = c.to_string().parse().unwrap();
            sum = sum + SIGN_CODES[i] * n;
            i = i + 1;
        }
        VERIFY_CODES[(sum % 11) as usize]
    }

    fn is_connected_to_internet() -> bool {
        let address = "1.1.1.1:53".parse::<SocketAddr>().unwrap();
        match TcpStream::connect_timeout(&address, std::time::Duration::from_secs(3)) {
            Ok(_) => true,
            Err(_) => false
        }
    }
}

impl<'a> Widget for &RussulaApp<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Fill(1)
            ]);
        let [top_area, bottom_area] = area.layout(&layout);


        self.text_area.render(top_area, buf);

        let title = Line::from(" Result ".bold());
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);
        let para = Paragraph::new(self.para.as_str())
            .centered()
            .block(block)
            .render(bottom_area, buf);

    }
}