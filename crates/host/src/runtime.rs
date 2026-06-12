use std::collections::{BTreeMap, BTreeSet};

use wasmtime::component::{Component, HasSelf, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::error::{ExtensionError, Result};
use crate::manifest::ExtensionManifest;

mod bindings {
    wasmtime::component::bindgen!({
        path: "../../wit/v0.0.1",
        world: "extension",
    });
}

#[derive(Debug, Clone)]
pub struct WasmRuntime {
    engine: Engine,
    policy: HostPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostPolicy {
    pub max_fuel: u64,
    pub allow_http: bool,
    pub http_allowed_hosts: BTreeSet<String>,
}

struct HostState {
    extension_id: String,
    config: BTreeMap<String, String>,
    cache: BTreeMap<String, String>,
    policy: HostPolicy,
    table: ResourceTable,
    wasi: WasiCtx,
}

impl WasmRuntime {
    pub fn new() -> Result<Self> {
        Self::with_policy(HostPolicy::default())
    }

    pub fn with_policy(policy: HostPolicy) -> Result<Self> {
        let mut config = Config::new();
        config.wasm_component_model(true);
        config.consume_fuel(true);

        Ok(Self {
            engine: Engine::new(&config)?,
            policy,
        })
    }

    pub fn invoke(&self, manifest: &ExtensionManifest, request: Vec<u8>) -> Result<Vec<u8>> {
        let component = Component::from_file(&self.engine, manifest.component_path()?)?;
        let mut linker = Linker::new(&self.engine);
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;
        bindings::Extension::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;

        let mut state = HostState {
            extension_id: manifest.id.clone(),
            config: manifest.config.clone(),
            cache: BTreeMap::new(),
            policy: self.policy.for_manifest(manifest),
            table: ResourceTable::new(),
            wasi: WasiCtx::builder().build(),
        };
        state.policy.http_allowed_hosts.extend(
            manifest
                .permissions
                .http_allowed_hosts
                .iter()
                .map(ToString::to_string),
        );

        let mut store = Store::new(&self.engine, state);
        store.set_fuel(self.policy.max_fuel)?;

        let instance = bindings::Extension::instantiate(&mut store, &component, &linker)?;
        let response = instance.call_invoke(&mut store, &request)?;
        response.map_err(|message| ExtensionError::ExtensionFailed {
            extension_id: manifest.id.clone(),
            message,
        })
    }
}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl Default for HostPolicy {
    fn default() -> Self {
        Self {
            max_fuel: 10_000_000,
            allow_http: false,
            http_allowed_hosts: BTreeSet::new(),
        }
    }
}

impl HostPolicy {
    fn for_manifest(&self, manifest: &ExtensionManifest) -> Self {
        let mut policy = self.clone();
        policy
            .http_allowed_hosts
            .extend(manifest.permissions.http_allowed_hosts.iter().cloned());
        policy
    }
}

impl bindings::jixiangup::extension::host::Host for HostState {
    fn log(&mut self, level: String, message: String) {
        eprintln!("[extension:{}][{}] {}", self.extension_id, level, message);
    }

    fn get_config(&mut self, key: String) -> Option<String> {
        self.config.get(&key).cloned()
    }

    fn cache_get(&mut self, key: String) -> Option<String> {
        self.cache.get(&key).cloned()
    }

    fn cache_set(&mut self, key: String, value: String) {
        self.cache.insert(key, value);
    }

    fn http_get(&mut self, url: String) -> std::result::Result<String, String> {
        if !self.policy.allow_http {
            return Err("http access is disabled by host policy".to_string());
        }

        let host = url_host(&url).ok_or_else(|| "invalid url".to_string())?;
        if !self.policy.http_allowed_hosts.contains(host) {
            return Err(format!("http host `{host}` is not allowed"));
        }

        Err("http transport is intentionally not wired in this demo".to_string())
    }
}

fn url_host(url: &str) -> Option<&str> {
    let without_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    without_scheme
        .split('/')
        .next()
        .filter(|host| !host.is_empty())
}
