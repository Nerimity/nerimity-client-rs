use std::sync::Arc;
use std::sync::OnceLock;

use fetch::HttpClient;

pub fn http_client() -> Arc<HttpClient> {
    static CLIENT: OnceLock<Arc<HttpClient>> = OnceLock::new();

    CLIENT
        .get_or_init(|| Arc::new(HttpClient::new_tokio()))
        .clone()
}
