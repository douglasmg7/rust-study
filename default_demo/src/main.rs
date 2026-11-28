#[derive(Default, Debug)]
struct Config {
    retries: u32,         // defaults to 0
    enabled: bool,        // defaults to false
    name: Option<String>, // defaults to None
}

fn main() {
    let cfg = Config::default();
    println!("cfg: {:?}", cfg);
}
