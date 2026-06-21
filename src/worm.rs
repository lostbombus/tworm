use rand::RngExt;
use ratatui::{
    self,
    buffer::Buffer,
    layout::{Rect},
    style::Color,
    widgets::Widget,
    widgets::canvas::{Canvas, Rectangle},
};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
pub enum Dir {
    U,
    D,
    L,
    R,
}

#[derive(Debug)]
pub enum Encounter {
    Segment(f64, f64),
    Food(f64, f64),
    Boundary(Dir),
}

#[derive(Debug)]
pub struct Worm {
    dir: Dir,
    segments: VecDeque<(f64, f64)>,
    foods: Vec<(f64, f64)>,
    fed: bool,
    boundary: (f64, f64),
    score_display: Option<u32>,
}

pub struct WormInit {
    pub num_segments: u32,
    pub dir: Dir,
    pub pos: (f64, f64),
}

impl Default for WormInit {
    fn default() -> Self {
        Self {
            num_segments: 1,
            dir: Dir::U,
            pos: (0.0, 0.0)
        }
    }
}

impl WormInit {
    pub fn segments(&self) -> Vec<(f64,f64)> {
        let offset = match self.dir {
            Dir::R => (-1.0, 0.0),
            Dir::L => (1.0, 0.0),
            Dir::D => (0.0, 1.0),
            Dir::U => (0.0, -1.0)
        };

        let mut segments = vec![self.pos];

        for i in 1..self.num_segments {
            let i = f64::from(i);
            let s = (self.pos.0 + i * 2.0 * offset.0, self.pos.1 + i * offset.1);
            segments.push(s);
        }

        segments
    }
}




impl Worm {
    pub fn new(init: &WormInit) -> Self {
        Self {
            dir: init.dir,
            segments: init.segments().into(),
            foods: Vec::new(),
            fed: false,
            boundary: (0.0, 0.0),
            score_display: None,
        }
    }

    pub fn set_dir(&mut self, dir: Dir) {
        match (dir, self.dir) {
            (Dir::U, Dir::D) |
            (Dir::D, Dir::U) |
            (Dir::L, Dir::R) |
            (Dir::R, Dir::L) => { return; }
            _ => {}
        }
        self.dir = dir;
    }

    pub fn boundary(&mut self, b: (f64,f64)) {
        self.boundary = b;
    }

    pub fn add_food(&mut self) {
        let region = (self.boundary.0 - 1.0, self.boundary.1 - 1.0);
        let mut rng = rand::rng();
        let pos = loop {
            let c: f64 = rng.random::<f64>() * (region.1 / 2.0);
            let r: f64 = rng.random::<f64>() * region.0;
            let p = (c.round() * 2.0, r.round());

            if !self.segments.contains(&p) {
                break p;
            }
        };
        self.foods.push(pos);
    }

    pub fn eat_food(&mut self, food: (f64, f64)) {
        self.foods = self
            .foods
            .clone()
            .into_iter()
            .filter(|d| *d != food)
            .collect();
        self.fed = true;
    }

    pub fn display_score(&mut self, score: u32) {
        self.score_display = Some(score);
    }

    pub fn hide_score(&mut self) {
        self.score_display = None;
    }

    pub fn step(&mut self) {
        let d = 1.0;
        let (x0, y0) = self.segments.front().expect("Segments should be non-empty");
        let new = match self.dir {
            Dir::L => (x0 - d - d, *y0),
            Dir::R => (x0 + d + d, *y0),
            Dir::D => (*x0, y0 - d),
            Dir::U => (*x0, y0 + d),
        };
        self.segments.push_front(new);
        if self.fed {
            self.fed = false;
        } else {
            let _ = self.segments.pop_back();
        }
    }

    pub fn check_encounter(&self) -> Option<Encounter> {
        match self.segments.front().expect("Segments should not be empty") {
            (_,y) if *y < 0.0 => { return Some(Encounter::Boundary(Dir::D)); },
            (_,y) if *y >= self.boundary.0 => { return Some(Encounter::Boundary(Dir::U)); },
            (x,_) if *x < 0.0 => { return Some(Encounter::Boundary(Dir::L)); },
            (x,_) if *x >= self.boundary.1 => { return Some(Encounter::Boundary(Dir::R)); },
            _ => {},
        }
        for segment in self.segments.range(1..) {
            if segment == self.segments.front().expect("Segments should not be empty") {
                return Some(Encounter::Segment(segment.0, segment.1));
            }
        }
        for food in &self.foods {
            if food == self.segments.front().expect("Segments should not be empty") {
                return Some(Encounter::Food(food.0, food.1));
            }
        }
        None
    }
}

impl Widget for &Worm {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Canvas::default()
            .x_bounds([0.0, f64::from(area.width)])
            .y_bounds([0.0, f64::from(area.height)])
            .paint(|ctx| {
                ctx.layer();
                ctx.draw(&Rectangle {
                    x: 0.0,
                    y: 0.0,
                    width: self.boundary.1,
                    height: self.boundary.0,
                    color: Color::White,
                });
                for food in &self.foods {
                    ctx.draw(&Rectangle {
                        x: food.0,
                        y: food.1,
                        width: 2.0,
                        height: 1.0,
                        color: Color::Green,
                    });
                }
                for segment in &self.segments {
                    ctx.draw(&Rectangle {
                        x: segment.0,
                        y: segment.1,
                        width: 2.0,
                        height: 1.0,
                        color: Color::Rgb(194, 129, 105),
                    });
                }

                if let Some(score) = self.score_display {
                    ctx.print(5.0, self.boundary.0, format!("Score: {score}"));
                }
            })
            .render(area, buf);
    }
}
