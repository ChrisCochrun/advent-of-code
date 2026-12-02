use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::PathBuf,
    process,
};

use project_root::get_project_root;

use crate::template::Day;

const MODULE_TEMPLATE: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/template.txt"));

const LAST_DAY_MODULE_TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/template_last_day.txt"
));

fn safe_create_file(path: &str, overwrite: bool) -> Result<File, std::io::Error> {
    dbg!(path);
    let mut file = OpenOptions::new();
    if overwrite {
        file.create(true);
    } else {
        file.create_new(true);
    }
    file.truncate(true).write(true).open(path)
}

fn create_file(path: &str) -> Result<File, std::io::Error> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
}

pub fn handle(day: Day, overwrite: bool) {
    let root_dir = get_project_root().unwrap();
    let input_path = root_dir.join(PathBuf::from(format!("data/inputs/{day}.txt")));
    let example_path = root_dir.join(PathBuf::from(format!("data/examples/{day}.txt")));
    let module_path = root_dir.join(PathBuf::from(format!("src/bin/{day}.rs")));
    dbg!(&module_path);
    let mut file = match safe_create_file(&module_path.to_str().unwrap(), overwrite) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to create module file: {e}");
            process::exit(1);
        }
    };

    let template = if day.has_part_two() {
        MODULE_TEMPLATE
    } else {
        LAST_DAY_MODULE_TEMPLATE
    };

    match file.write_all(
        template
            .replace("%DAY_NUMBER%", &day.as_u8().to_string())
            .as_bytes(),
    ) {
        Ok(()) => {
            println!("Created module file \"{:?}\"", module_path);
        }
        Err(e) => {
            eprintln!("Failed to write module contents: {e}");
            process::exit(1);
        }
    }

    match create_file(&input_path.to_str().unwrap()) {
        Ok(_) => {
            println!("Created empty input file \"{:?}\"", input_path);
        }
        Err(e) => {
            eprintln!("Failed to create input file: {e}");
            process::exit(1);
        }
    }

    match create_file(&example_path.to_str().unwrap()) {
        Ok(_) => {
            println!("Created empty example file \"{:?}\"", example_path);
        }
        Err(e) => {
            eprintln!("Failed to create example file: {e}");
            process::exit(1);
        }
    }

    println!("---");
    println!("🎄 Type `cargo solve {day}` to run your solution.");
}
