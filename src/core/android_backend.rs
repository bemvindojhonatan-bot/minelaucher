//! Backend-neutral contract for an on-demand Android runtime.
//!
//! This module intentionally contains no Waydroid/Emulator commands. A concrete
//! adapter must implement the trait only after its platform requirements are
//! validated. Sessions attached to an already-running backend are never stopped
//! by MineLaucher.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendState {
    Stopped,
    Starting,
    Running,
    Unavailable,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionOwnership {
    /// MineLaucher started this backend and owns its lifecycle.
    StartedByLauncher,
    /// The backend was already running; MineLaucher only attached to it.
    AlreadyRunning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameProcessState {
    Running,
    Exited,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendDiagnostics {
    pub backend_id: &'static str,
    pub state: BackendState,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSession {
    pub backend_id: &'static str,
    pub ownership: SessionOwnership,
    pub game_pid: Option<u32>,
}

impl RuntimeSession {
    /// Only a backend process started by this launcher may be stopped by it.
    pub fn launcher_may_stop_backend(&self) -> bool {
        self.ownership == SessionOwnership::StartedByLauncher
    }
}

/// Contract for a future Android backend adapter.
///
/// Implementations must use bounded waits, report whether a backend was already
/// active before attachment, and track only processes created by that session.
pub trait AndroidBackend {
    fn id(&self) -> &'static str;
    fn inspect(&self) -> BackendDiagnostics;
    fn start_or_attach(&mut self) -> Result<RuntimeSession, String>;
    fn game_process_state(&mut self, session: &RuntimeSession)
        -> Result<GameProcessState, String>;
    fn stop_session(&mut self, session: &RuntimeSession) -> Result<(), String>;
}

/// Lifecycle wrapper that prevents MineLaucher from stopping a pre-existing backend.
pub struct AndroidRuntimeController<B: AndroidBackend> {
    backend: B,
}

impl<B: AndroidBackend> AndroidRuntimeController<B> {
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    pub fn inspect(&self) -> BackendDiagnostics {
        self.backend.inspect()
    }

    pub fn start_or_attach(&mut self) -> Result<RuntimeSession, String> {
        let session = self.backend.start_or_attach()?;
        if session.backend_id != self.backend.id() {
            return Err("O backend retornou uma sessão de outra implementação.".to_string());
        }
        Ok(session)
    }

    pub fn game_process_state(
        &mut self,
        session: &RuntimeSession,
    ) -> Result<GameProcessState, String> {
        self.validate_session(session)?;
        self.backend.game_process_state(session)
    }

    /// Returns false when the backend predated this launcher and was left untouched.
    pub fn stop_session(&mut self, session: &RuntimeSession) -> Result<bool, String> {
        self.validate_session(session)?;
        if !session.launcher_may_stop_backend() {
            return Ok(false);
        }
        match self.backend.game_process_state(session)? {
            GameProcessState::Exited => {}
            GameProcessState::Running => {
                return Err("O Minecraft ainda está em execução; o runtime foi preservado.".to_string());
            }
            GameProcessState::Unknown => {
                return Err("Não foi possível confirmar que o Minecraft encerrou; o runtime foi preservado.".to_string());
            }
        }
        self.backend.stop_session(session)?;
        Ok(true)
    }

    fn validate_session(&self, session: &RuntimeSession) -> Result<(), String> {
        if session.backend_id != self.backend.id() {
            return Err("A sessão não pertence ao backend ativo.".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockBackend {
        ownership: SessionOwnership,
        stop_calls: usize,
        game_state: GameProcessState,
    }

    impl AndroidBackend for MockBackend {
        fn id(&self) -> &'static str { "mock-android" }

        fn inspect(&self) -> BackendDiagnostics {
            BackendDiagnostics {
                backend_id: self.id(),
                state: BackendState::Stopped,
                detail: "Backend simulado para testes.".to_string(),
            }
        }

        fn start_or_attach(&mut self) -> Result<RuntimeSession, String> {
            Ok(RuntimeSession {
                backend_id: self.id(),
                ownership: self.ownership,
                game_pid: Some(42),
            })
        }

        fn game_process_state(
            &mut self,
            session: &RuntimeSession,
        ) -> Result<GameProcessState, String> {
            if session.backend_id != self.id() {
                return Err("sessão inválida".to_string());
            }
            Ok(self.game_state)
        }

        fn stop_session(&mut self, _session: &RuntimeSession) -> Result<(), String> {
            self.stop_calls += 1;
            Ok(())
        }
    }

    #[test]
    fn launcher_stops_only_a_backend_it_started() {
        let backend = MockBackend {
            ownership: SessionOwnership::StartedByLauncher,
            stop_calls: 0,
            game_state: GameProcessState::Exited,
        };
        let mut controller = AndroidRuntimeController::new(backend);
        let session = controller.start_or_attach().unwrap();

        assert!(controller.stop_session(&session).unwrap());
        assert_eq!(controller.backend.stop_calls, 1);
    }

    #[test]
    fn pre_existing_backend_is_never_stopped() {
        let backend = MockBackend {
            ownership: SessionOwnership::AlreadyRunning,
            stop_calls: 0,
            game_state: GameProcessState::Exited,
        };
        let mut controller = AndroidRuntimeController::new(backend);
        let session = controller.start_or_attach().unwrap();

        assert!(!controller.stop_session(&session).unwrap());
        assert_eq!(controller.backend.stop_calls, 0);
    }

    #[test]
    fn controller_rejects_sessions_from_another_backend() {
        let backend = MockBackend {
            ownership: SessionOwnership::StartedByLauncher,
            stop_calls: 0,
            game_state: GameProcessState::Exited,
        };
        let mut controller = AndroidRuntimeController::new(backend);
        let foreign = RuntimeSession {
            backend_id: "different-backend",
            ownership: SessionOwnership::StartedByLauncher,
            game_pid: Some(99),
        };

        assert!(controller.stop_session(&foreign).is_err());
        assert_eq!(controller.backend.stop_calls, 0);
    }

    #[test]
    fn runtime_is_not_stopped_while_game_is_running_or_unknown() {
        for game_state in [GameProcessState::Running, GameProcessState::Unknown] {
            let backend = MockBackend {
                ownership: SessionOwnership::StartedByLauncher,
                stop_calls: 0,
                game_state,
            };
            let mut controller = AndroidRuntimeController::new(backend);
            let session = controller.start_or_attach().unwrap();

            assert!(controller.stop_session(&session).is_err());
            assert_eq!(controller.backend.stop_calls, 0);
        }
    }

    #[test]
    fn game_process_state_is_delegated_to_backend() {
        let backend = MockBackend {
            ownership: SessionOwnership::StartedByLauncher,
            stop_calls: 0,
            game_state: GameProcessState::Running,
        };
        let mut controller = AndroidRuntimeController::new(backend);
        let session = controller.start_or_attach().unwrap();

        assert_eq!(
            controller.game_process_state(&session).unwrap(),
            GameProcessState::Running
        );
    }
}
