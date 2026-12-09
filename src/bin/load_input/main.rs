use std::error::Error;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

const YEAR: u32 = 2026;
const USER_AGENT: &str = "github.com/your-username/aoc2026 via ureq";

fn get_session() -> Result<String, Box<dyn Error>> {
    let cookies = rookie::load(Some(vec!["adventofcode.com".to_string()]))?;
    let session = cookies
        .into_iter()
        .find(|c| c.name == "session")
        .map(|c| c.value)
        .ok_or("Log into adventofcode.com in your browser first!")?;
    Ok(session)
}

fn main() -> Result<(), Box<dyn Error>> {
    let session = get_session()?;
    let bin_dir = Path::new("./src/bin");

    let mut entries: Vec<_> = fs::read_dir(bin_dir)?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .collect();

    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let dir_name = entry.file_name();
        let Some(name) = dir_name.to_str() else {
            continue;
        };

        // Match directories starting with "day" (e.g., "day01", "day1", "day12")
        let Some(day_str) = name.strip_prefix("day") else {
            continue;
        };
        let Ok(day) = day_str.parse::<u32>() else {
            continue;
        };

        let day_path = entry.path();

        let input_path = day_path.join("input.txt");
        if input_path.exists() && fs::metadata(&input_path)?.len() > 0 {
            println!("{name}: already exists, skipping");
            continue;
        }

        let url = format!("https://adventofcode.com/{YEAR}/day/{day}/input");
        let resp = ureq::get(&url)
            .header("Cookie", format!("session={session}"))
            .header("User-Agent", USER_AGENT)
            .call();

        match resp {
            Ok(mut response) => {
                let body = response.body_mut().read_to_string()?;
                fs::write(&input_path, body)?;
                println!("{name}: downloaded -> {}", input_path.display());
                thread::sleep(Duration::from_millis(500));
            }
            Err(e) => {
                eprintln!("{name}: failed ({e})");
            }
        }
    }

    Ok(())
}
