//! One-way live snapshots. A dead controller cannot serve stale armed state.
use helldeck::{Catalog, platform, ui::Panel};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Write},
    os::unix::{
        fs::FileTypeExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    time::Duration,
};

const SOCKET: &str = "helldeck-status.sock";

#[derive(Default, Serialize, Deserialize)]
struct Status {
    running: bool,
    connected: bool,
    armed: bool,
    focused: bool,
    loadout: [String; 4],
}

pub struct Server {
    listener: UnixListener,
    path: PathBuf,
}

impl Server {
    // Called only by the controller holding helldeck.lock, after the first draw.
    pub fn bind(dir: &Path) -> io::Result<Self> {
        let path = dir.join(SOCKET);
        if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_socket()) {
            fs::remove_file(&path)?;
        }
        let listener = UnixListener::bind(&path)?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener, path })
    }

    // Never read commands, wait on a client, or drain an unbounded queue per frame.
    pub fn poll(&self, p: &Panel, c: &Catalog) {
        let Ok((mut client, _)) = self.listener.accept() else {
            return;
        };
        if client.set_nonblocking(true).is_err() {
            return;
        }
        let status = Status {
            running: true,
            connected: true,
            armed: p.armed,
            focused: p.armed && !p.waiting_focus,
            loadout: p
                .slots
                .map(|id| id.map(|i| c.entries[i].name.clone()).unwrap_or_default()),
        };
        if let Ok(bytes) = serde_json::to_vec(&status) {
            let _ = client.write_all(&bytes);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn snapshot(client: UnixStream) -> io::Result<Status> {
    client.set_read_timeout(Some(Duration::from_millis(750)))?;
    let mut bytes = Vec::new();
    client.take(8192).read_to_end(&mut bytes)?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn print() -> anyhow::Result<()> {
    let mut status = std::env::var_os("XDG_RUNTIME_DIR")
        .and_then(|dir| UnixStream::connect(PathBuf::from(dir).join(SOCKET)).ok())
        .and_then(|client| snapshot(client).ok())
        .unwrap_or_default();
    // Paused controllers do not poll Hyprland. Keep that work off the HID loop.
    if status.running && !status.armed {
        status.focused = platform::game().is_ok();
    }
    println!("{}", serde_json::to_string(&status)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_follow_committed_slots_and_physical_state() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SOCKET);
        drop(UnixListener::bind(&path).unwrap()); // crashed predecessor
        let server = Server::bind(dir.path()).unwrap();
        let catalog = Catalog::load().unwrap();
        let mut panel = Panel::new([Some(0), None, None, None]);
        panel.draft[1] = Some(1);
        for (armed, waiting) in [(false, false), (true, true), (true, false), (false, false)] {
            panel.armed = armed;
            panel.waiting_focus = waiting;
            let client = UnixStream::connect(&path).unwrap();
            server.poll(&panel, &catalog);
            let status = snapshot(client).unwrap();
            assert!(status.running && status.connected);
            assert_eq!(status.armed, armed);
            assert_eq!(status.focused, armed && !waiting);
            assert_eq!(
                status.loadout,
                [catalog.entries[0].name.as_str(), "", "", ""]
            );
        }
        drop(server);
        assert!(!path.exists());
    }
}
