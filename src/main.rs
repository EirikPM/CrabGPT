use std::{fs::File, io::Read, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::open(Path::new("the_verdict.txt"))?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;

    Ok(())
}
