use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "solanium")]
#[command(about = "A local, telemetry-free Pomodoro timer")]
pub struct Cli {
    #[arg(long)]
    pub new: bool,
    #[arg(long)]
    pub toggle: bool,
    #[arg(long)]
    pub stop: bool,
    #[arg(short = 'b', long = "break")]
    pub break_session: bool,
    #[arg(long)]
    pub history: bool,
    #[arg(long)]
    pub stats: bool,
}

pub enum RunMode {
    Daemon,
    Client(String),
}

impl Cli {
    pub fn get_mode() -> RunMode {
        let cli = Cli::parse();
        if cli.new {
            RunMode::Client("NEW".to_string())
        } else if cli.toggle {
            RunMode::Client("TOGGLE".to_string())
        } else if cli.stop {
            RunMode::Client("STOP".to_string())
        } else if cli.break_session {
            RunMode::Client("BREAK".to_string())
        } else if cli.history {
            RunMode::Client("HISTORY".to_string())
        } else if cli.stats {
            RunMode::Client("STATS".to_string())
        } else {
            RunMode::Daemon
        }
    }
}
