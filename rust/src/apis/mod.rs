use std::error;
use std::fmt;

#[derive(Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    pub content: String,
    pub entity: Option<T>,
}

impl<T: fmt::Debug> fmt::Debug for ResponseContent<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("ResponseContent");
        debug.field("status", &self.status);
        // The body of a redirect repeats the URL, and a path parameter can be a secret.
        if self.status.is_redirection() {
            return debug.finish_non_exhaustive();
        }
        debug.field("content", &self.content).field("entity", &self.entity).finish()
    }
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl <T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl <T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl <T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        // Its text names the URL, and a path parameter can be a secret.
        Error::Reqwest(e.without_url())
    }
}

impl <T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl <T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

/// Encodes a path parameter. "." and ".." are refused: URL parsers remove such a segment, so the
/// request would reach another route.
pub fn encode_path_parameter<T: AsRef<str>>(name: &str, value: T) -> Result<String, std::io::Error> {
    match value.as_ref() {
        "." | ".." => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("path parameter `{name}` must not be \".\" or \"..\""),
        )),
        value => Ok(urlencode(value)),
    }
}

pub fn parse_deep_object(prefix: &str, value: &serde_json::Value) -> Vec<(String, String)> {
    if let serde_json::Value::Object(object) = value {
        let mut params = vec![];

        for (key, value) in object {
            match value {
                serde_json::Value::Object(_) => params.append(&mut parse_deep_object(
                    &format!("{}[{}]", prefix, key),
                    value,
                )),
                serde_json::Value::Array(array) => {
                    for (i, value) in array.iter().enumerate() {
                        params.append(&mut parse_deep_object(
                            &format!("{}[{}][{}]", prefix, key, i),
                            value,
                        ));
                    }
                },
                serde_json::Value::String(s) => params.push((format!("{}[{}]", prefix, key), s.clone())),
                _ => params.push((format!("{}[{}]", prefix, key), value.to_string())),
            }
        }

        return params;
    }

    unimplemented!("Only objects are supported with style=deepObject")
}

/// Internal use only
/// A content type supported by this client.
#[allow(dead_code)]
enum ContentType {
    Json,
    Text,
    Unsupported(String)
}

impl From<&str> for ContentType {
    fn from(content_type: &str) -> Self {
        if content_type.starts_with("application") && content_type.contains("json") {
            return Self::Json;
        } else if content_type.starts_with("text/plain") {
            return Self::Text;
        } else {
            return Self::Unsupported(content_type.to_string());
        }
    }
}

pub mod a_auth_api;
pub mod admin_abac_api;
pub mod admin_action_records_api;
pub mod admin_agent_stops_api;
pub mod admin_agents_api;
pub mod admin_audit_logs_api;
pub mod admin_cross_app_access_api;
pub mod admin_email_api;
pub mod admin_groups_api;
pub mod admin_guidance_api;
pub mod admin_identity_providers_api;
pub mod admin_lumo_tether_api;
pub mod admin_mcp_api;
pub mod admin_mfa_api;
pub mod admin_o_auth_clients_api;
pub mod admin_organizations_api;
pub mod admin_permissions_api;
pub mod admin_personal_agent_protocol_api;
pub mod admin_roles_api;
pub mod admin_sandbox_api;
pub mod admin_sessions_api;
pub mod admin_settings_api;
pub mod admin_users_api;
pub mod admin_webhooks_api;
pub mod agents_api;
pub mod authorization_api;
pub mod identity_api;
pub mod jit_api;
pub mod mcp_api;
pub mod mfa_api;
pub mod o_auth_api;
pub mod oidc_api;
pub mod personal_agent_protocol_api;
pub mod ssf_api;
pub mod token_vault_api;
pub mod well_known_api;

pub mod configuration;
