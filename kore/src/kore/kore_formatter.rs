

async fn kore_formatter () {
    let kore_formatter = yaml::new().or_else(Error);
    ok(kore_formatter);
}