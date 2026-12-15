mod login;
mod atlas;
mod world;
mod stars;

fn main() -> std::io::Result<()> {
    engine::run(login::Login::default())
}
