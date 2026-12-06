use crate::services::{
    BrowserService, DependencyService, DownloadService, PowerService, StateService, StorageService,
};

/// Contenedor central de servicios inyectados en Tauri State (patrón Singleton / IoC).
pub struct AppState {
    pub dependencies: DependencyService,
    pub browser: BrowserService,
    pub storage: StorageService,
    pub power: PowerService,
    pub state_repo: StateService,
    pub download: DownloadService,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        let dependencies = DependencyService::new();
        let browser = BrowserService::new(dependencies.clone());
        let storage = StorageService::new();
        let power = PowerService::new();
        let state_repo = StateService::new();
        let download = DownloadService::new(
            dependencies.clone(),
            power.clone(),
            state_repo.clone(),
        );

        Self {
            dependencies,
            browser,
            storage,
            power,
            state_repo,
            download,
        }
    }
}
