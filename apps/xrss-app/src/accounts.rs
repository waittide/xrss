use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{Aead, KeyInit};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::RwLock;
use uuid::Uuid;

pub const LOCAL_ACCOUNT_ID: &str = "local";
pub const MAX_ACCOUNT_NAME_CHARS: usize = 60;

#[derive(Debug)]
pub enum AccountStoreError {
    Validation(String),
    DuplicateName(String),
    NotFound(String),
    Internal(anyhow::Error),
}

impl std::fmt::Display for AccountStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(msg) | Self::DuplicateName(msg) | Self::NotFound(msg) => {
                f.write_str(msg)
            }
            Self::Internal(err) => std::fmt::Display::fmt(err, f),
        }
    }
}

impl std::error::Error for AccountStoreError {}

fn normalize_account_name(raw: &str) -> Result<String, AccountStoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AccountStoreError::Validation(
            "账户名称不能为空".to_string(),
        ));
    }
    if trimmed.chars().count() > MAX_ACCOUNT_NAME_CHARS {
        return Err(AccountStoreError::Validation(format!(
            "账户名称不能超过 {MAX_ACCOUNT_NAME_CHARS} 个字符"
        )));
    }
    Ok(trimmed.to_string())
}

fn has_duplicate_name(list: &[AccountRecord], candidate: &str, exclude_id: Option<&str>) -> bool {
    let needle = candidate.trim().to_lowercase();
    list.iter()
        .any(|a| exclude_id.is_none_or(|id| a.id != id) && a.name.trim().to_lowercase() == needle)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    Local,
    Miniflux,
    Fever,
    GoogleReader,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountCredentials {
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountRecord {
    pub id: String,
    pub name: String,
    pub kind: AccountKind,
    pub base_url: String,
    pub allow_insecure_tls: bool,
    pub credentials: AccountCredentials,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicAccount {
    pub id: String,
    pub name: String,
    pub kind: AccountKind,
    pub base_url: String,
    pub username: String,
    pub has_api_key: bool,
    pub allow_insecure_tls: bool,
}

impl From<&AccountRecord> for PublicAccount {
    fn from(r: &AccountRecord) -> Self {
        Self {
            id: r.id.clone(),
            name: r.name.clone(),
            kind: r.kind,
            base_url: r.base_url.clone(),
            username: r.credentials.username.clone(),
            has_api_key: !r.credentials.api_key.is_empty(),
            allow_insecure_tls: r.allow_insecure_tls,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedAccount {
    id: String,
    name: String,
    kind: AccountKind,
    base_url: String,
    #[serde(default)]
    allow_insecure_tls: bool,
    credentials_enc: String,
}

#[derive(Clone)]
pub struct AccountStore {
    data_dir: PathBuf,
    cipher_key: [u8; 32],
    accounts: Arc<RwLock<Vec<AccountRecord>>>,
}

impl AccountStore {
    pub fn load(data_dir: &Path) -> anyhow::Result<Self> {
        std::fs::create_dir_all(data_dir)
            .with_context(|| format!("failed to create client data dir {}", data_dir.display()))?;
        let master_secret = load_or_create_key(data_dir)?;
        let mut sha = Sha256::new();
        sha.update(b"xrss-app:accounts:v1:");
        sha.update(master_secret.as_bytes());
        let digest = sha.finalize();
        let mut cipher_key = [0u8; 32];
        cipher_key.copy_from_slice(&digest);

        let mut store = Self {
            data_dir: data_dir.to_path_buf(),
            cipher_key,
            accounts: Arc::new(RwLock::new(Vec::new())),
        };

        let mut loaded = store.read_disk_accounts().unwrap_or_default();
        if !loaded.iter().any(|a| a.id == LOCAL_ACCOUNT_ID) {
            loaded.insert(0, default_local_account());
        }
        store.accounts = Arc::new(RwLock::new(loaded));
        Ok(store)
    }

    pub async fn list_public(&self) -> Vec<PublicAccount> {
        self.accounts
            .read()
            .await
            .iter()
            .map(PublicAccount::from)
            .collect()
    }

    pub async fn get(&self, id: &str) -> Option<AccountRecord> {
        self.accounts
            .read()
            .await
            .iter()
            .find(|a| a.id == id)
            .cloned()
    }

    pub async fn add(
        &self,
        name: String,
        kind: AccountKind,
        base_url: String,
        allow_insecure_tls: bool,
        credentials: AccountCredentials,
    ) -> Result<PublicAccount, AccountStoreError> {
        if kind == AccountKind::Local {
            return Err(AccountStoreError::Validation(
                "内置本地账户已存在".to_string(),
            ));
        }
        let clean_name = normalize_account_name(&name)?;
        let clean_url = base_url.trim().trim_end_matches('/').to_string();
        if clean_url.is_empty() {
            return Err(AccountStoreError::Validation(
                "服务器地址不能为空".to_string(),
            ));
        }
        let record = AccountRecord {
            id: Uuid::new_v4().to_string(),
            name: clean_name,
            kind,
            base_url: clean_url,
            allow_insecure_tls,
            credentials,
        };
        let public = PublicAccount::from(&record);
        {
            let mut guard = self.accounts.write().await;
            if has_duplicate_name(&guard, &record.name, None) {
                return Err(AccountStoreError::DuplicateName(format!(
                    "账户名称「{}」已存在",
                    record.name
                )));
            }
            guard.push(record);
            self.write_disk_accounts(&guard)
                .map_err(AccountStoreError::Internal)?;
        }
        Ok(public)
    }

    pub async fn rename(&self, id: &str, name: String) -> Result<PublicAccount, AccountStoreError> {
        let clean_name = normalize_account_name(&name)?;
        let mut guard = self.accounts.write().await;
        let Some(idx) = guard.iter().position(|a| a.id == id) else {
            return Err(AccountStoreError::NotFound("账户不存在".to_string()));
        };
        if has_duplicate_name(&guard, &clean_name, Some(id)) {
            return Err(AccountStoreError::DuplicateName(format!(
                "账户名称「{clean_name}」已存在"
            )));
        }
        guard[idx].name = clean_name;
        let public = PublicAccount::from(&guard[idx]);
        self.write_disk_accounts(&guard)
            .map_err(AccountStoreError::Internal)?;
        Ok(public)
    }

    pub async fn remove(&self, id: &str) -> anyhow::Result<bool> {
        if id == LOCAL_ACCOUNT_ID {
            anyhow::bail!("cannot remove built-in local account");
        }
        let mut guard = self.accounts.write().await;
        let before = guard.len();
        guard.retain(|a| a.id != id);
        if guard.len() == before {
            return Ok(false);
        }
        self.write_disk_accounts(&guard)?;
        Ok(true)
    }

    fn accounts_path(&self) -> PathBuf {
        self.data_dir.join("accounts.json")
    }

    fn read_disk_accounts(&self) -> anyhow::Result<Vec<AccountRecord>> {
        let path = self.accounts_path();
        if !path.is_file() {
            return Ok(vec![default_local_account()]);
        }
        let raw = std::fs::read_to_string(&path)?;
        let persisted: Vec<PersistedAccount> = serde_json::from_str(&raw)?;
        let mut out = Vec::with_capacity(persisted.len());
        for item in persisted {
            let credentials = if item.credentials_enc.is_empty() {
                AccountCredentials::default()
            } else {
                self.decrypt_creds(&item.credentials_enc)
                    .unwrap_or_default()
            };
            out.push(AccountRecord {
                id: item.id,
                name: item.name,
                kind: item.kind,
                base_url: item.base_url,
                allow_insecure_tls: item.allow_insecure_tls,
                credentials,
            });
        }
        Ok(out)
    }

    fn write_disk_accounts(&self, list: &[AccountRecord]) -> anyhow::Result<()> {
        let persisted: Vec<PersistedAccount> = list
            .iter()
            .map(|r| {
                let enc = if r.kind == AccountKind::Local {
                    String::new()
                } else {
                    self.encrypt_creds(&r.credentials)?
                };
                Ok(PersistedAccount {
                    id: r.id.clone(),
                    name: r.name.clone(),
                    kind: r.kind,
                    base_url: r.base_url.clone(),
                    allow_insecure_tls: r.allow_insecure_tls,
                    credentials_enc: enc,
                })
            })
            .collect::<anyhow::Result<_>>()?;

        let json = serde_json::to_string_pretty(&persisted)?;
        let path = self.accounts_path();
        let tmp = self
            .data_dir
            .join(format!("accounts.{}.tmp", std::process::id()));
        {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(json.as_bytes())?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    fn encrypt_creds(&self, creds: &AccountCredentials) -> anyhow::Result<String> {
        let plain = serde_json::to_vec(creds)?;
        let cipher = Aes256Gcm::new_from_slice(&self.cipher_key)
            .map_err(|e| anyhow::anyhow!("cipher init: {e}"))?;
        let mut nonce_bytes = [0u8; 12];
        getrandom::fill(&mut nonce_bytes).map_err(|e| anyhow::anyhow!("rng: {e}"))?;
        let nonce = nonce_bytes.into();
        let ct = cipher
            .encrypt(&nonce, plain.as_slice())
            .map_err(|e| anyhow::anyhow!("encrypt failed: {e}"))?;
        Ok(format!("{}:{}", hex::encode(nonce_bytes), hex::encode(ct)))
    }

    fn decrypt_creds(&self, encoded: &str) -> anyhow::Result<AccountCredentials> {
        let (nonce_hex, ct_hex) = encoded
            .split_once(':')
            .ok_or_else(|| anyhow::anyhow!("corrupted credential envelope"))?;
        let nonce_vec = hex::decode(nonce_hex)?;
        let nonce_arr: [u8; 12] = nonce_vec
            .try_into()
            .map_err(|_| anyhow::anyhow!("invalid nonce length"))?;
        let ct_bytes = hex::decode(ct_hex)?;
        let cipher = Aes256Gcm::new_from_slice(&self.cipher_key)
            .map_err(|e| anyhow::anyhow!("cipher init: {e}"))?;
        let plain = cipher
            .decrypt(&nonce_arr.into(), ct_bytes.as_slice())
            .map_err(|e| anyhow::anyhow!("decrypt failed: {e}"))?;
        Ok(serde_json::from_slice(&plain)?)
    }
}

fn default_local_account() -> AccountRecord {
    AccountRecord {
        id: LOCAL_ACCOUNT_ID.to_string(),
        name: "Local".to_string(),
        kind: AccountKind::Local,
        base_url: String::new(),
        allow_insecure_tls: false,
        credentials: AccountCredentials::default(),
    }
}

fn load_or_create_key(data_dir: &Path) -> anyhow::Result<String> {
    let path = data_dir.join(".client-key");
    if path.is_file() {
        let existing = std::fs::read_to_string(&path)?;
        if existing.trim().len() >= 32 {
            return Ok(existing.trim().to_string());
        }
    }
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("rng unavailable: {e}"))?;
    let hex_key = hex::encode(bytes);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&path)?;
    f.write_all(hex_key.as_bytes())?;
    f.sync_all()?;
    Ok(hex_key)
}
