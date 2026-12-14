use reqwest::{RequestBuilder, StatusCode};
use std::sync::{Arc, OnceLock, RwLock};

pub struct HttpClient {
    client: reqwest::Client,
    token: RwLock<String>,
}

impl HttpClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            token: RwLock::new(String::new()),
        }
    }

    pub fn set_token(&self, token: String) {
        *self.token.write().expect("token lock poisoned") = token;
    }

    fn authorization(&self) -> String {
        self.token.read().expect("token lock poisoned").clone()
    }

    async fn execute(&self, request: RequestBuilder) -> Result<String, String> {
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                eprintln!("HTTP request failed: {error:?}");

                return Err(if error.is_timeout() {
                    "The server took too long to respond".to_string()
                } else {
                    "Cant connect to server".to_string()
                });
            }
        };

        let status = response.status();

        let body = match response.text().await {
            Ok(body) => body,
            Err(error) => {
                eprintln!("Failed to read HTTP response body: {error:?}");
                return Err("Cant connect to server".to_string());
            }
        };

        if status.is_success() {
            Ok(body)
        } else if body.trim().is_empty() {
            Err(status_error(status))
        } else {
            Err(body)
        }
    }

    pub async fn get<U>(&self, url: U) -> Result<String, String>
    where
        U: reqwest::IntoUrl,
    {
        let request = self
            .client
            .get(url)
            .header("authorization", self.authorization());

        self.execute(request).await
    }

    pub async fn post<U, T>(&self, url: U, body: &T) -> Result<String, String>
    where
        U: reqwest::IntoUrl,
        T: serde::Serialize + ?Sized,
    {
        let request = self
            .client
            .post(url)
            .header("authorization", self.authorization())
            .json(body);

        self.execute(request).await
    }

    pub async fn put<U, T>(&self, url: U, body: &T) -> Result<String, String>
    where
        U: reqwest::IntoUrl,
        T: serde::Serialize + ?Sized,
    {
        let request = self
            .client
            .put(url)
            .header("authorization", self.authorization())
            .json(body);

        self.execute(request).await
    }

    pub async fn delete<U>(&self, url: U) -> Result<String, String>
    where
        U: reqwest::IntoUrl,
    {
        let request = self
            .client
            .delete(url)
            .header("authorization", self.authorization());

        self.execute(request).await
    }
}

fn status_error(status: StatusCode) -> String {
    status
        .canonical_reason()
        .unwrap_or("Request failed")
        .to_string()
}

pub fn http_client() -> Arc<HttpClient> {
    static CLIENT: OnceLock<Arc<HttpClient>> = OnceLock::new();
    CLIENT.get_or_init(|| Arc::new(HttpClient::new())).clone()
}
