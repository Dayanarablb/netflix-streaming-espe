use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use jsonwebtoken::jwk::{AlgorithmParameters, JwkSet};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use tokio::sync::RwLock;

use crate::errors::AppError;
use crate::models::audit::{Principal, Role};

#[derive(Debug, Deserialize)]
struct Claims {
    #[serde(default)]
    sub: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default, rename = "https://netflix-espe.com/email")]
    namespaced_email: Option<String>,
    #[serde(default, rename = "https://netflix-espe.com/roles")]
    namespaced_roles: Vec<String>,
    #[serde(default)]
    roles: Vec<String>,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone)]
pub struct AuthService {
    client: reqwest::Client,
    issuer: String,
    audience: String,
    jwks_url: String,
    admin_emails: HashSet<String>,
    admin_subs: HashSet<String>,
    cache: Arc<RwLock<JwksCache>>,
}

struct JwksCache {
    keys: HashMap<String, DecodingKey>,
    fetched_at: Option<Instant>,
}

impl AuthService {
    pub fn new(domain: &str, audience: String, admin_emails: Vec<String>, admin_subs: Vec<String>) -> Self {
        let domain = domain.trim_end_matches('/');
        let issuer = format!("https://{}/", domain);
        let jwks_url = format!("https://{}/.well-known/jwks.json", domain);
        Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            issuer,
            audience,
            jwks_url,
            admin_emails: admin_emails.into_iter().collect(),
            admin_subs: admin_subs.into_iter().collect(),
            cache: Arc::new(RwLock::new(JwksCache {
                keys: HashMap::new(),
                fetched_at: None,
            })),
        }
    }

    pub async fn authenticate(&self, authorization: Option<&str>) -> Result<Principal, AppError> {
        let token = authorization
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or_else(|| AppError::Unauthorized("Missing bearer token".to_string()))?;

        let header = decode_header(token)
            .map_err(|_| AppError::Unauthorized("Invalid token header".to_string()))?;
        let kid = header
            .kid
            .ok_or_else(|| AppError::Unauthorized("Token kid is missing".to_string()))?;

        let key = self.get_key(&kid).await?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&[self.audience.as_str()]);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.validate_exp = true;

        let data = decode::<Claims>(token, &key, &validation)
            .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))?;

        let email = data
            .claims
            .email
            .clone()
            .or(data.claims.namespaced_email.clone())
            .map(|value| value.trim().to_lowercase());
        let sub = data.claims.sub.clone().map(|value| value.trim().to_string()).filter(|v| !v.is_empty());
        let admin_by_claim = data.claims.namespaced_roles.iter().any(|r| r.eq_ignore_ascii_case("admin"))
            || data.claims.roles.iter().any(|r| r.eq_ignore_ascii_case("admin"))
            || data.claims.permissions.iter().any(|p| p.to_lowercase().contains("admin"));
        let admin_by_email = email
            .as_ref()
            .map(|value| self.admin_emails.contains(value))
            .unwrap_or(false);
        let admin_by_sub = sub
            .as_ref()
            .map(|value| self.admin_emails.contains(&value.to_lowercase()) || self.admin_subs.contains(value))
            .unwrap_or(false);
        let role = if admin_by_claim || admin_by_email || admin_by_sub { Role::Admin } else { Role::Reader };

        let user = email
            .or(data.claims.name)
            .or(sub)
            .unwrap_or_else(|| "unknown-user".to_string());

        Ok(Principal { user, role })
    }

    async fn get_key(&self, kid: &str) -> Result<DecodingKey, AppError> {
        {
            let cache = self.cache.read().await;
            let fresh = cache
                .fetched_at
                .map(|t| t.elapsed() < Duration::from_secs(600))
                .unwrap_or(false);
            if fresh {
                if let Some(key) = cache.keys.get(kid) {
                    return Ok(key.clone());
                }
            }
        }

        self.refresh_jwks().await?;

        let cache = self.cache.read().await;
        cache
            .keys
            .get(kid)
            .cloned()
            .ok_or_else(|| AppError::Unauthorized("Token signing key not found".to_string()))
    }

    async fn refresh_jwks(&self) -> Result<(), AppError> {
        let jwks: JwkSet = self
            .client
            .get(&self.jwks_url)
            .send()
            .await
            .map_err(|_| AppError::Unauthorized("Unable to fetch JWKS".to_string()))?
            .json()
            .await
            .map_err(|_| AppError::Unauthorized("Invalid JWKS response".to_string()))?;

        let mut keys = HashMap::new();
        for jwk in jwks.keys {
            if let (Some(kid), AlgorithmParameters::RSA(rsa)) = (jwk.common.key_id, jwk.algorithm) {
                if let Ok(key) = DecodingKey::from_rsa_components(&rsa.n, &rsa.e) {
                    keys.insert(kid, key);
                }
            }
        }

        let mut cache = self.cache.write().await;
        cache.keys = keys;
        cache.fetched_at = Some(Instant::now());
        Ok(())
    }
}
