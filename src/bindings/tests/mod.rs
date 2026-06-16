pub(crate) fn all_test() -> Result<(), Box<dyn std::error::Error>> {
    //test_meta_schemas()?;
    test_schemas()?;
    test_linux()?;
    test_other()?;
    test_zephyr()?;
    Ok(())
}

use std::path::{Path, PathBuf};

pub(crate) fn test_other() -> Result<(), Box<dyn std::error::Error>> {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("src/bindings/tests/other");
    let mut str = String::new();
    test_directory_recurse(&p, &mut str)?;
    Ok(())
}

pub(crate) fn test_zephyr() -> Result<(), Box<dyn std::error::Error>> {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("src/bindings/tests/zephyr");
    let mut str = String::new();
    test_directory_recurse(&p, &mut str)?;
    Ok(())
}

pub(crate) fn test_meta_schemas() -> Result<(), Box<dyn std::error::Error>> {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("src/bindings/tests/meta-schemas");
    let mut str = String::new();
    test_directory_recurse(&p, &mut str)?;
    Ok(())
}

pub(crate) fn test_schemas() -> Result<(), Box<dyn std::error::Error>> {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("src/bindings/tests/schemas");
    let mut str = String::new();
    test_directory_recurse(&p, &mut str)?;
    Ok(())
}


pub(crate) fn test_linux() -> Result<(), Box<dyn std::error::Error>> {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("src/bindings/tests/linux");
    let mut str = String::new();
    test_directory_recurse(&p, &mut str)?;
    Ok(())
}

const PRINT_BINDING: bool = false;
const PRINT_FILEPATH: bool = false;

fn test_directory_recurse(path: &Path, contents: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::fs::read_dir(path)?;
    for entry in dir {
        let entry = entry?;
        let metadata = entry.metadata()?;

        let path = entry.path();
        if metadata.is_dir() {
            test_directory_recurse(&path, contents)?;
            continue;
        } else if !metadata.is_file() || !matches!(path.extension().map(|str| str.to_str()).unwrap_or(None), Some("yaml")) {
            continue;
        }


        let mut file = std::fs::File::open(&path)?;
        use std::io::Read;

        contents.clear();
        file.read_to_string(contents)?;


        if PRINT_FILEPATH {
            println!("\nchecking file: {path:?}\n\n");
        }


        let mut lex = crate::bindings::lexer::Lexer::from_str(contents);
        let bump = bumpalo::Bump::new();
        let mut n = crate::bindings::noder::Noder::from_lex(lex, &bump);


        //n.print_tokens().unwrap();

        let binding = n.node_binding().unwrap();

        if n.lex.skipped_any_token {
            println!("\nskipped token(s) while checking file: {path:?}\n\n");
        }

        if PRINT_BINDING {
            println!("{binding:?}");
        }
    }
    Ok(())
}

//TODO: get the linux stuff in here.
