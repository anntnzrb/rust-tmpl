use app_core::{format_messages_json, generate_messages};
use clap::Parser;
use color_eyre::Result;

#[derive(Debug, Parser, PartialEq, Eq)]
#[command(author, version, about = "Generate JSON messages")]
struct Cli {
    /// Number of messages to generate.
    #[arg(short, long, default_value_t = 3)]
    count: u32,
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();
    let items = generate_messages(cli.count);
    let json = format_messages_json(&items)?;
    println!("{json}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_count() {
        let cli = Cli::try_parse_from(["cli", "--count", "2"]).expect("valid args");
        assert_eq!(cli, Cli { count: 2 });
    }

    #[test]
    fn defaults_count() {
        let cli = Cli::try_parse_from(["cli"]).expect("valid args");
        assert_eq!(cli.count, 3);
    }
}
