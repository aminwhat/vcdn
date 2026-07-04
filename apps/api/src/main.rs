use vcdn_config::Config;

fn main() {
    let cfg = Config::load().unwrap();

    println!("{:#?}", cfg);
}
