use rocket::{
    Build, Config, Rocket,
    figment::{
        Figment, Profile,
        providers::{Env, Format, Toml},
    },
    get, routes,
};

pub const HTTP_PORT: u16 = 8000;
pub const TCP_PORT: u16 = 8001;
pub const TLS_TCP_PORT: u16 = 8002;
pub const HTTPS_PORT: u16 = 8443;

pub const SAMPLE_CERTIFICATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../sample.pem");
pub const SAMPLE_PRIVATE_KEY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../sample.rsa");

#[get("/<name>/<age>")]
fn hello(name: &str, age: u8) -> String {
    format!("Hello, {} year old named {}!", age, name)
}

pub fn http_app(app: Rocket<Build>) -> Rocket<Build> {
    app.mount("/hello", routes![hello])
}

pub fn http_config(default_port: u16) -> Figment {
    Figment::from(Config::default())
        .merge(("port", default_port))
        .merge(Toml::file(Env::var_or("ROCKET_CONFIG", "Rocket.toml")).nested())
        .merge(Env::prefixed("ROCKET_").ignore(&["PROFILE"]).global())
        .select(Profile::from_env_or(
            "ROCKET_PROFILE",
            Config::DEFAULT_PROFILE,
        ))
}
