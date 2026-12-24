// rs-cli-lab (stratos-elias): Notes, configs, and quick prototypes.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
