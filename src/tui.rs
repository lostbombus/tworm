use crate::events::{Event, EventHandler};
use color_eyre::{self, Result, eyre::WrapErr};
use crossterm::{
    self,
    event::{KeyCode, KeyEvent},
    terminal::size,
};
use ratatui::{self, DefaultTerminal, Frame};
use std::time::Duration;

use crate::worm::{Dir, Encounter, Worm};

#[derive(Debug)]
pub struct Tui {
    event_handler: EventHandler,
    exit: bool,
    worm: Worm,
    screen: (f64, f64),
    points: u32,
}

impl Tui {
    pub fn new() -> Self {
        Self {
            event_handler: EventHandler::new(150),
            exit: false,
            worm: Worm::default(),
            screen: (0.0, 0.0),
            points: 0,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let (cols, rows) = size()?;
        self.screen = (f64::from(rows), f64::from(cols));
        self.worm.add_food(self.screen);
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events().wrap_err("handle_events failed")?;
            self.worm_update();
        }
        Ok(())
    }

    fn worm_update(&mut self) {
        if let Some(encounter) = self.worm.check_encounter() {
            match encounter {
                Encounter::Segment(_, _) => unimplemented!("Game over! {} points!", self.points),
                Encounter::Food(x, y) => {
                    self.points += 1;
                    self.worm.eat_food((x, y));
                    self.worm.add_food(self.screen);
                }
            }
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(&self.worm, frame.area());
    }

    fn handle_resize_event(&mut self, _resize: (u16, u16)) {
        todo!()
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => {
                self.exit();
            }
            KeyCode::Up => self.worm.set_dir(Dir::U),
            KeyCode::Left => self.worm.set_dir(Dir::L),
            KeyCode::Right => self.worm.set_dir(Dir::R),
            KeyCode::Down => self.worm.set_dir(Dir::D),

            _ => {}
        }
    }

    fn handle_tick_event(&mut self, _elapsed: Duration) {
        self.worm.step();
    }

    fn handle_events(&mut self) -> Result<()> {
        match self.event_handler.next()? {
            Event::Tick(t) => self.handle_tick_event(t),
            Event::Key(k) => self.handle_key_event(k),
            Event::Resize(w, h) => self.handle_resize_event((w, h)),
        }
        Ok(())
    }
}

pub fn run() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let tui_result = Tui::new().run(&mut terminal);
    ratatui::restore();
    tui_result
}
