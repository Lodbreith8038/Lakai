use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Servicio de energía que evita la suspensión de Windows mientras lakai está descargando.
#[derive(Clone, Default)]
pub struct PowerService {
    active: Arc<AtomicBool>,
}

impl PowerService {
    pub fn new() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_inhibited(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }

    pub fn inhibit_sleep(&self) {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::System::Power::{
                SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
            };
            SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
        }
        self.active.store(true, Ordering::SeqCst);
    }

    pub fn release_sleep(&self) {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS};
            SetThreadExecutionState(ES_CONTINUOUS);
        }
        self.active.store(false, Ordering::SeqCst);
    }
}
