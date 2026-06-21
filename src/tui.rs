use crate::events::{Event, EventHandler};
use color_eyre::{self, Result, eyre::WrapErr};
use crossterm::{
    self,
    event::{KeyCode, KeyEvent},
    terminal::size,
};
use ratatui::{self, DefaultTerminal, Frame};
use std::time::Duration;

use crate::worm::{Dir, Encounter, Worm, WormInit};

#[derive(Debug)]
pub struct Tui {
    event_handler: EventHandler,
    exit: bool,
    worm: Worm,
    screen: (f64, f64),
    points: u32,
    next_dir: Option<Dir>,
    paused: bool
}

impl Tui {
    pub fn new(worminit: &WormInit) -> Self {
        Self {
            event_handler: EventHandler::new(150),
            exit: false,
            worm: Worm::new(worminit),
            screen: (0.0, 0.0),
            points: 0,
            next_dir: None,
            paused: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let (cols, rows) = size()?;
        self.screen = (f64::from(rows) - 1.0, f64::from(cols) - 1.0);
        self.worm.boundary(self.screen);
        self.worm.add_food();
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
                Encounter::Boundary(_) | Encounter::Segment(_, _)
                    => self.game_over(),
                Encounter::Food(x, y) => {
                    self.points += 1;
                    self.worm.eat_food((x, y));
                    self.worm.add_food();
                    self.worm.display_score(self.points);
                }
            }
        }
    }

    fn game_over(&mut self) {
        unimplemented!("Game over! {} points!", self.points);
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn pause(&mut self) {
        self.paused = !self.paused;
        self.next_dir = None;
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
            },
            KeyCode::Char(' ') => {
                self.pause();
            },
            KeyCode::Up => { self.next_dir = Some(Dir::U); },
            KeyCode::Left => { self.next_dir = Some(Dir::L); },
            KeyCode::Right => { self.next_dir = Some(Dir::R); },
            KeyCode::Down => { self.next_dir = Some(Dir::D); },

            _ => {}
        }
    }

    fn handle_tick_event(&mut self, _elapsed: Duration) {
        if self.paused {
            return
        }
        if let Some(dir) = self.next_dir {
            self.worm.set_dir(dir);
            self.next_dir = None;
        }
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

pub fn run(worminit: &WormInit) -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let tui_result = Tui::new(worminit).run(&mut terminal);
    ratatui::restore();
    tui_result
}
