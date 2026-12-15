mod demo;

fn main() -> std::io::Result<()> {
    engine::run(demo::Home)
}
