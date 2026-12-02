#[rocket::launch]
fn rocket() -> _ {
    server::http_app(rocket::custom(server::http_config(server::HTTP_PORT)))
}
