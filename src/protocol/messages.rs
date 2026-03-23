use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Outgoing request to a WiZ bulb
#[derive(Debug, Clone, Serialize)]
pub struct WizRequest {
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// Incoming response from a WiZ bulb
#[derive(Debug, Clone, Deserialize)]
pub struct WizResponse {
    pub method: Option<String>,
    pub result: Option<Value>,
    pub error: Option<Value>,
    #[serde(default)]
    pub params: Option<Value>,
}

impl WizRequest {
    pub fn set_pilot(params: Value) -> Self {
        Self {
            method: "setPilot".to_string(),
            params: Some(params),
        }
    }

    pub fn get_pilot() -> Self {
        Self {
            method: "getPilot".to_string(),
            params: None,
        }
    }

    pub fn get_dev_info() -> Self {
        Self {
            method: "getDevInfo".to_string(),
            params: None,
        }
    }

    pub fn registration(phone_ip: &str) -> Self {
        Self {
            method: "registration".to_string(),
            params: Some(serde_json::json!({
                "phoneMac": "AAAAAAAAAAAA",
                "phoneIp": phone_ip,
                "register": false,
                "id": "1",
            })),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("WizRequest should always serialize")
    }
}

impl WizResponse {
    pub fn from_bytes(bytes: &[u8]) -> anyhow::Result<Self> {
        Ok(serde_json::from_slice(bytes)?)
    }

    pub fn is_success(&self) -> bool {
        self.error.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_pilot_serialize() {
        let req = WizRequest::set_pilot(serde_json::json!({
            "state": true,
            "dimming": 200,
        }));
        let json: Value = serde_json::from_slice(&req.to_bytes()).unwrap();
        assert_eq!(json["method"], "setPilot");
        assert_eq!(json["params"]["state"], true);
        assert_eq!(json["params"]["dimming"], 200);
    }

    #[test]
    fn test_get_pilot_serialize() {
        let req = WizRequest::get_pilot();
        let json: Value = serde_json::from_slice(&req.to_bytes()).unwrap();
        assert_eq!(json["method"], "getPilot");
        assert!(json.get("params").is_none());
    }

    #[test]
    fn test_response_parse() {
        let data = br#"{"method":"getPilot","result":{"state":true,"dimming":128}}"#;
        let resp = WizResponse::from_bytes(data).unwrap();
        assert_eq!(resp.method.as_deref(), Some("getPilot"));
        assert!(resp.is_success());
        assert_eq!(resp.result.as_ref().unwrap()["state"], true);
        assert_eq!(resp.result.as_ref().unwrap()["dimming"], 128);
    }

    #[test]
    fn test_response_error() {
        let data = br#"{"method":"setPilot","error":{"code":-1,"message":"bad request"}}"#;
        let resp = WizResponse::from_bytes(data).unwrap();
        assert!(!resp.is_success());
    }
}
