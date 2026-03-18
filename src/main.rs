use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let word: String = std::env::args().skip(1).take(1).collect();
    let url = format!("https://api.dictionaryapi.dev/api/v2/entries/en/{word}");
    let mut count = 1;

    let response = reqwest::blocking::get(url)?.text()?;
    let v: serde_json::Value = serde_json::from_str(&response)?;

    println!("Defining: {word}");

    if let Some(definitions) = v[0]["meanings"][0]["definitions"].as_array() {
        for definition in definitions {
            println!("Definition {count}: {}", definition["definition"]);
            count += 1;
        }
    }

    Ok(())
}
