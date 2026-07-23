#[cfg(target_family = "unix")]
use tokio::signal::unix::*;

pub struct Sighup {
    #[cfg(target_family = "unix")]
    sig: Signal,
}

impl Sighup {
    #[cfg(target_family = "unix")]
    pub(crate) fn new() -> std::io::Result<Self> {
        let sig = signal(SignalKind::hangup())?;
        Ok(Self { sig })
    }

    #[cfg(not(target_family = "unix"))]
    pub(crate) fn new() -> std::io::Result<Self> {
        Ok(Self {})
    }

    pub(crate) async fn listen(&mut self) {
        #[cfg(target_family = "unix")]
        self.sig.recv().await;

        #[cfg(not(target_family = "unix"))]
        loop {
            use std::time::Duration;
            use tokio::time::sleep;

            sleep(Duration::MAX).await;
        }
    }
}

/// SIGTERM handler.
///
/// Process managers such as systemd, Kubernetes and `kill(1)` send SIGTERM to
/// ask a process to terminate. Without an explicit handler the default
/// disposition kills the process immediately, skipping our graceful drain
/// (in-flight transactions, 2PC WAL flush, client notification). We install a
/// handler so SIGTERM triggers the same shutdown path as SIGINT (Ctrl-C).
pub struct Sigterm {
    #[cfg(target_family = "unix")]
    sig: Signal,
}

impl Sigterm {
    #[cfg(target_family = "unix")]
    pub(crate) fn new() -> std::io::Result<Self> {
        let sig = signal(SignalKind::terminate())?;
        Ok(Self { sig })
    }

    #[cfg(not(target_family = "unix"))]
    pub(crate) fn new() -> std::io::Result<Self> {
        Ok(Self {})
    }

    pub(crate) async fn listen(&mut self) {
        #[cfg(target_family = "unix")]
        self.sig.recv().await;

        #[cfg(not(target_family = "unix"))]
        loop {
            use std::time::Duration;
            use tokio::time::sleep;

            sleep(Duration::MAX).await;
        }
    }
}

#[cfg(all(test, target_family = "unix"))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn signals_install() {
        // Both handlers must install cleanly inside the Tokio runtime.
        Sighup::new().expect("SIGHUP handler installs");
        Sigterm::new().expect("SIGTERM handler installs");
    }
}
