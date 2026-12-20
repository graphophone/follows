#[tokio::main]
async fn main() {
    let conf: follows::config::Config = follows::config::Config::build("config/config.local.yaml")
        .expect("failed to read config");
    follows::run(conf)
        .await
        .expect("fail during running follows service");
}
