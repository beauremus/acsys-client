use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const KEYCLOAK_URL: &str = "https://your-keycloak-server/auth/realms/your-realm/protocol/openid-connect"; // REPLACE
const CLIENT_ID: &str = "your-client-id"; // REPLACE

#[derive(Serialize, Deserialize, Debug)]
struct TokenData {
    access_token: String,
    expires_in: i64,
    refresh_token: String,
    refresh_expires_in: i64,
    #[serde(default = "Utc::now")]
    created_at: DateTime<Utc>,
}

impl TokenData {
    fn is_expired(&self) -> bool {
        Utc::now() > self.created_at + chrono::Duration::seconds(self.expires_in)
    }
}

fn get_token_cache_file() -> PathBuf {
    let mut path = dirs::home_dir().unwrap();
    path.push(".acsys_token_cache.json");
    path
}

fn read_token_from_cache() -> Result<TokenData> {
    let cache_file = get_token_cache_file();
    let content = fs::read_to_string(cache_file)?;
    let token_data: TokenData = serde_json::from_str(&content)?;
    Ok(token_data)
}

fn write_token_to_cache(token_data: &TokenData) -> Result<()> {
    let cache_file = get_token_cache_file();
    let content = serde_json::to_string_pretty(token_data)?;
    fs::write(cache_file, content)?;
    Ok(())
}

pub fn get_token() -> Result<String> {
    // 1. Check environment variable
    if let Ok(token) = std::env::var("ACSYS_JWT") {
        return Ok(token);
    }

    // 2. Check cache
    if let Ok(token_data) = read_token_from_cache() {
        if !token_data.is_expired() {
            return Ok(token_data.access_token);
        }
    }

    // 3. Interactive login
    interactive_login()
}

fn interactive_login() -> Result<String> {
    let redirect_uri = "http://localhost:8000/callback";
    let auth_url = format!(
        "{}/auth?client_id={}&response_type=code&redirect_uri={}",
        KEYCLOAK_URL, CLIENT_ID, redirect_uri
    );

    println!("Opening browser for login: {}", auth_url);
    webbrowser::open(&auth_url)?;

    let server = tiny_http::Server::http("localhost:8000").unwrap();
    let request = server.recv()?;
    let url = request.url();
    let query_params: HashMap<_, _> = url.split('?').nth(1).unwrap_or("")
        .split('&').map(|s| s.split('=').collect::<Vec<_>>())
        .map(|v| (v[0], v[1]))
        .collect();

    if let Some(code) = query_params.get("code") {
        let token_data = exchange_auth_code(code)?;
        write_token_to_cache(&token_data)?;
        let response = tiny_http::Response::from_string("Authentication successful! You may close this window.");
        request.respond(response)?;
        Ok(token_data.access_token)
    } else {
        let response = tiny_http::Response::from_string("Authentication failed. No authorization code received.");
        request.respond(response)?;
        Err(anyhow::anyhow!("Authentication failed"))
    }
}

fn exchange_auth_code(auth_code: &str) -> Result<TokenData> {
    let token_url = format!("{}/token", KEYCLOAK_URL);
    let mut params = HashMap::new();
    params.insert("grant_type", "authorization_code");
    params.insert("client_id", CLIENT_ID);
    params.insert("code", auth_code);
    params.insert("redirect_uri", "http://localhost:8000/callback");

    let client = reqwest::blocking::Client::new();
    let response = client.post(&token_url).form(&params).send()?;

    if response.status().is_success() {
        let token_data: TokenData = response.json()?;
        Ok(token_data)
    } else {
        Err(anyhow::anyhow!("Failed to exchange auth code"))
    }
}
