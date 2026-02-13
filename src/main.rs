// A grep application built in rust

// Grep stands for Global Regular Expression Print, and it's basically a cli tool
// that we're building to search for "regular expressions" in a piece of text.

use std::{env, error::Error, fs, process};
use minigrep::{search, search_case_insensitive};


fn main() {

    let args:Vec<String> = env::args().collect();
    
    let config = Config::build(&args).unwrap_or_else(|err|{
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config){
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}


fn run(config: Config)-> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case{
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }
    Ok(())
}


struct Config {
    query: String,
    file_path: String,
    ignore_case: bool
}


impl Config{

    // this implementation will create a struct with the user query, file path
    // and the bool value of ignore_case so long as the args vector contains
    // three arguments, two of which are specified in the cli: 'query' and 'file_path'

    // the first argument will usually be the the binary currently running the program

    fn build(args: &[String]) -> Result<Config , &'static str>{

        if args.len() < 3 {
            return Err("Not enough arguments"); 
        }

        let query: String = args[1].clone();
        let file_path: String = args[2].clone();
        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {query, file_path, ignore_case})
    }
}

