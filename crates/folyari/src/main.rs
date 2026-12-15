mod login;
mod session;
mod stars;

fn main() -> std::io::Result<()> {
    engine::run(login::Login::default())
}
