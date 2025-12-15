use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::path::Path;
use csv::ReaderBuilder;
use rand::seq::SliceRandom;
use clap::Parser;
use colored::Colorize;

type Record = HashMap<String, String>;

#[derive(Parser, Debug)]
#[command(name = "lucky_draw")]
#[command(about = "A lucky draw program for CSV participants")]
struct Args {
    /// CSV file path
    #[arg(short, long, default_value = "eatDiary_app_survey.csv")]
    file: String,

    /// Number of winners to draw
    #[arg(short, long, default_value_t = 1)]
    num_winners: usize,

    /// Columns to display (comma-separated, e.g., "email,name,occupation")
    #[arg(short, long)]
    columns: Option<String>,

    /// Columns to mask with *** for privacy (comma-separated, e.g., "email,facebook_name")
    #[arg(short, long)]
    privacy: Option<String>,

    /// List all available columns from the CSV
    #[arg(long, default_value_t = false)]
    list_columns: bool,
}

/// Mask a string for privacy with dynamic * length
/// e.g., "John" -> "J**n", "Jonathan" -> "J******n"
fn mask_string(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    if len <= 1 {
        return "*".to_string();
    }
    if len == 2 {
        return format!("{}*", chars[0]);
    }
    let first = chars[0];
    let last = chars[len - 1];
    let mask_len = len - 2; // number of * equals hidden chars
    format!("{}{}{}", first, "*".repeat(mask_len), last)
}

/// Mask an email address with dynamic * length
/// e.g., "test@example.com" -> "t**t@example.com"
fn mask_email(email: &str) -> String {
    if let Some(at_pos) = email.find('@') {
        let local = &email[..at_pos];
        let domain = &email[at_pos..];
        format!("{}{}", mask_string(local), domain)
    } else {
        mask_string(email)
    }
}

fn mask_value(column_name: &str, value: &str) -> String {
    let lower = column_name.to_lowercase();
    if lower.contains("email") {
        mask_email(value)
    } else {
        mask_string(value)
    }
}

fn parse_columns(input: &str) -> Vec<String> {
    input.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let file_path = &args.file;

    if !Path::new(file_path).exists() {
        println!("{} File not found: {}", "[ERR]".red().bold(), file_path.yellow());
        return Ok(());
    }

    let file = File::open(file_path)?;
    let mut rdr = ReaderBuilder::new().from_reader(file);

    // Get headers
    let headers: Vec<String> = rdr.headers()?
        .iter()
        .map(|s| s.to_string())
        .collect();

    // Show available columns and exit
    if args.list_columns {
        println!("{} '{}':", "Available columns in".cyan(), file_path.yellow());
        for (i, col) in headers.iter().enumerate() {
            println!("  {}. {}", format!("{:>2}", i + 1).dimmed(), col.green());
        }
        return Ok(());
    }

    // Read all records
    let mut participants: Vec<Record> = Vec::new();
    for result in rdr.records() {
        let record = result?;
        let mut map: Record = HashMap::new();
        for (i, value) in record.iter().enumerate() {
            if let Some(header) = headers.get(i) {
                map.insert(header.clone(), value.to_string());
            }
        }
        participants.push(map);
    }

    if participants.is_empty() {
        println!("{} {}", "[ERR]".red().bold(), "No participants found!".red());
        return Ok(());
    }

    // Determine which columns to display
    let display_columns: Vec<String> = match &args.columns {
        Some(cols) => {
            let requested = parse_columns(cols);
            // Validate columns exist
            for col in &requested {
                if !headers.contains(col) {
                    println!("{} Column '{}' not found in CSV", "[WARN]".yellow().bold(), col.red());
                    println!("{} {}", "Available columns:".dimmed(), headers.join(", ").green());
                    return Ok(());
                }
            }
            requested
        }
        None => headers.clone(), // Show all columns by default
    };

    // Determine which columns to mask
    let privacy_columns: Vec<String> = match &args.privacy {
        Some(cols) => parse_columns(cols),
        None => Vec::new(),
    };

    println!("{} {} participants", "[OK]".green().bold(), format!("Successfully loaded {}", participants.len()).cyan());
    println!("{} {} winner(s)...", "[..]".blue().bold(), format!("Drawing {}", args.num_winners).cyan());
    if !privacy_columns.is_empty() {
        println!("{} {}", "[**]".yellow(), format!("Privacy columns: {}", privacy_columns.join(", ")).dimmed());
    }
    println!();

    let mut rng = rand::thread_rng();
    let num_winners = args.num_winners.min(participants.len());
    let winners: Vec<_> = participants.choose_multiple(&mut rng, num_winners).collect();

    for (i, winner) in winners.iter().enumerate() {
        println!("{}", format!(">>> Winner #{} <<<", i + 1).yellow().bold());
        println!("{}", "=".repeat(50).dimmed());
        for col in &display_columns {
            if let Some(value) = winner.get(col) {
                let (display_value, suffix) = if privacy_columns.contains(col) {
                    (mask_value(col, value).magenta().to_string(), " [masked]".dimmed().to_string())
                } else {
                    (value.white().bold().to_string(), String::new())
                };
                println!("  {} {} {}{}", "│".dimmed(), format!("{:>20}:", col).cyan(), display_value, suffix);
            }
        }
        println!("{}", "=".repeat(50).dimmed());
        println!();
    }

    Ok(())
}
