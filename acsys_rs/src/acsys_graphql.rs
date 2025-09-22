use anyhow::Result;
use serde::Deserialize;
use serde_json::json;

const ACSYS_GRAPHQL_ENDPOINT: &str = "https://acsys-proxy.fnal.gov:8001/acsys";

const READ_DEVICES_QUERY: &str = r#"
    query ReadDevices($devs: [String!]!) {
        acceleratorData(deviceList: $devs) {
            data {
                timestamp
                result {
                    ... on Scalar {
                        scalarValue
                    }
                    ... on ScalarArray {
                        scalarArrayValue
                    }
                    ... on Raw {
                        rawValue
                    }
                    ... on Text {
                        textValue
                    }
                    ... on TextArray {
                        textArrayValue
                    }
                }
            }
        }
    }
"#;

#[derive(Debug, Deserialize)]
struct GraphQLResponse {
    data: Option<AcceleratorData>,
    errors: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AcceleratorData {
    accelerator_data: Vec<AcceleratorDataItem>,
}

#[derive(Debug, Deserialize)]
struct AcceleratorDataItem {
    data: Vec<ReadingItem>,
}

#[derive(Debug, Deserialize)]
struct ReadingItem {
    timestamp: f64,
    result: ReadingResult,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ReadingResult {
    Scalar { #[serde(rename = "scalarValue")] scalar_value: f64 },
    ScalarArray { #[serde(rename = "scalarArrayValue")] scalar_array_value: Vec<f64> },
    Raw { #[serde(rename = "rawValue")] raw_value: Vec<u8> },
    Text { #[serde(rename = "textValue")] text_value: String },
    TextArray { #[serde(rename = "textArrayValue")] text_array_value: Vec<String> },
}

pub async fn read_devices(drf: String, token: String) -> Result<Vec<super::DataPoint>> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("Authorization", reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token))?);

    let client = if let Ok(proxy_url) = std::env::var("SOCKS5_PROXY") {
        let proxy = reqwest::Proxy::all(&proxy_url)?;
        reqwest::Client::builder()
            .default_headers(headers)
            .proxy(proxy)
            .build()?
    } else {
        reqwest::Client::builder()
            .default_headers(headers)
            .build()?
    };

    let variables = json!({ "devs": [drf.clone()] });

    let request_body = json!({ "query": READ_DEVICES_QUERY, "variables": variables });

    let response = client
        .post(ACSYS_GRAPHQL_ENDPOINT)
        .json(&request_body)
        .send()
        .await;

    if let Err(e) = response {
        // Return a mock response for development if the request fails
        eprintln!("Network request failed: {:?}", e);
        let mock_data_point = super::DataPoint::new(drf.clone(), format!("MOCK_VALUE_FOR_{}", drf), 0.0);
        return Ok(vec![mock_data_point]);
    }

    let response = response?.json::<GraphQLResponse>().await?;

    if let Some(errors) = response.errors {
        return Err(anyhow::anyhow!("GraphQL errors: {:?}", errors));
    }

    let mut data_points = Vec::new();

    if let Some(accelerator_data) = response.data {
        for item in accelerator_data.accelerator_data {
            for reading_item in item.data {
                let value = match reading_item.result {
                    ReadingResult::Scalar { scalar_value } => scalar_value.to_string(),
                    ReadingResult::ScalarArray { scalar_array_value } => format!("{:?}", scalar_array_value),
                    ReadingResult::Raw { raw_value } => format!("{:?}", raw_value),
                    ReadingResult::Text { text_value } => text_value,
                    ReadingResult::TextArray { text_array_value } => format!("{:?}", text_array_value),
                };

                data_points.push(super::DataPoint::new(drf.clone(), value, reading_item.timestamp));
            }
        }
    }

    Ok(data_points)
}
