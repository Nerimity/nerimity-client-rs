use serde::Deserialize;

use crate::api::{ http_client::http_client};


pub struct LoginOptions {
    pub email: String,
    pub password: String,
}



#[derive(Deserialize)]
pub struct  LoginResponse {
    pub token: String,
}

pub async fn login_request(options: LoginOptions) -> Result<LoginResponse, String> {
    let url = format!("https://nerimity.com/api/users/login");
    let client = http_client();

    let payload = serde_json::json!({
        "email": &options.email,
        "password": &options.password,
    });

    let response = client.post(url, &payload).await?;

    match serde_json::from_str::<LoginResponse>(&response) {
        Ok(res) => Ok(res),
        Err(error) => {
            eprintln!("Failed to parse: {error:?}");
            Err(format!("Failed to parse: {error:?}"))
        }
    }
}
