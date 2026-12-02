use rocket::tls::TlsConfig;
use server::{HTTPS_PORT, SAMPLE_CERTIFICATE, SAMPLE_PRIVATE_KEY, http_app, http_config};

#[rocket::launch]
fn rocket() -> _ {
    let config = http_config(HTTPS_PORT).merge((
        "tls",
        TlsConfig::from_paths(SAMPLE_CERTIFICATE, SAMPLE_PRIVATE_KEY),
    ));

    http_app(rocket::custom(config))
}
