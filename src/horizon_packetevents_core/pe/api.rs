//! `PacketEventsApi`, `PacketEvents.setAPI/getAPI` and `SpigotPacketEventsBuilder`: the bootstrap
//! HuskSync (and other plugins) run: build the API with settings, `load`, `init`, `terminate`.

use super::codec::BasicRegistry;
use super::manager::{PacketEvents, PacketEventsSettings};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// One packet events instance: its settings, listener manager and lifecycle state.
pub struct PacketEventsApi {
    plugin: String,
    settings: Mutex<PacketEventsSettings>,
    events: PacketEvents,
    loaded: AtomicBool,
    initialized: AtomicBool,
    terminated: AtomicBool,
}

impl PacketEventsApi {
    pub fn new(plugin: &str, settings: PacketEventsSettings) -> PacketEventsApi {
        PacketEventsApi {
            plugin: plugin.to_string(),
            settings: Mutex::new(settings),
            events: PacketEvents::new(Box::new(BasicRegistry)),
            loaded: AtomicBool::new(false),
            initialized: AtomicBool::new(false),
            terminated: AtomicBool::new(false),
        }
    }
    /// The plugin that built it.
    pub fn plugin_name(&self) -> &str {
        &self.plugin
    }
    pub fn settings(&self) -> PacketEventsSettings {
        self.settings.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn event_manager(&self) -> &PacketEvents {
        &self.events
    }
    pub fn load(&self) {
        self.loaded.store(true, Ordering::Relaxed);
    }
    /// `init` loads first when `load` was not called, as the original does.
    pub fn init(&self) {
        self.load();
        self.initialized.store(true, Ordering::Relaxed);
        self.terminated.store(false, Ordering::Relaxed);
    }
    pub fn terminate(&self) {
        self.initialized.store(false, Ordering::Relaxed);
        self.terminated.store(true, Ordering::Relaxed);
    }
    pub fn is_loaded(&self) -> bool {
        self.loaded.load(Ordering::Relaxed)
    }
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Relaxed)
    }
    pub fn is_terminated(&self) -> bool {
        self.terminated.load(Ordering::Relaxed)
    }
}

static GLOBAL: Mutex<Option<Arc<PacketEventsApi>>> = Mutex::new(None);

/// `PacketEvents.setAPI`.
pub fn set_api(api: Arc<PacketEventsApi>) {
    *GLOBAL.lock().unwrap_or_else(|e| e.into_inner()) = Some(api);
}

/// `PacketEvents.getAPI`.
pub fn get_api() -> Option<Arc<PacketEventsApi>> {
    GLOBAL.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// `SpigotPacketEventsBuilder`: `build(plugin)` and `build(plugin, settings)`.
pub struct SpigotPacketEventsBuilder;

impl SpigotPacketEventsBuilder {
    pub fn build(plugin: &str) -> Arc<PacketEventsApi> {
        Self::build_with_settings(plugin, PacketEventsSettings::default())
    }
    pub fn build_with_settings(plugin: &str, settings: PacketEventsSettings) -> Arc<PacketEventsApi> {
        Arc::new(PacketEventsApi::new(plugin, settings))
    }
}
