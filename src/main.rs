mod urls;

#[cfg(feature = "asura")]
mod asura;

fn main() {
    urls::run();
}