mod events;
mod tui;
mod worm;
use clap::{ Parser, ValueEnum };

use crate::worm::{ Dir, WormInit };

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum DirArg {
    Up, Down, Left, Right

}


#[derive(Parser)]
#[command(name = "Tworm")]
#[command(version, about)]
struct Cli {
    #[arg(long,default_value_t = 1)]
    segments: u32,
    #[arg(long, value_enum, default_value_t = DirArg::Up)]
    direction: DirArg,
    #[arg(long, short, default_value_t = 0.0)]
    x: f64,
    #[arg(long, short, default_value_t = 0.0)]
    y: f64
    
}

fn main() {
    let cli = Cli::parse();
    let init = WormInit {
        num_segments: cli.segments,
        dir: match cli.direction {
            DirArg::Up => Dir::U,
            DirArg::Down => Dir::D,
            DirArg::Left => Dir::L,
            DirArg::Right => Dir::R,
        },
        pos: (cli.x, cli.y),
    };
    let _ = tui::run(&init);
}
