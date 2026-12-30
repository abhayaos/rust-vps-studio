#[derive(Clone)]
pub struct Server {
    pub host: String,
    pub port: String,
    pub user: String,
    pub password: String,
    pub fingerprint: String,
}
impl Default for Server {
    fn default() -> Self { Self { host: String::new(), port: "22".into(), user: "root".into(), password: String::new(), fingerprint: String::new() } }
}
