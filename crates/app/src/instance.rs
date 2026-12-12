use interprocess::local_socket::{Listener, ListenerOptions, Stream, prelude::*};
use std::{
    io::{self, Read, Write},
    path::Path,
};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};

pub fn acquire(dir: &Path) -> io::Result<Option<Listener>> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.recursive(true).create(dir)?;
    #[cfg(unix)]
    let path = dir.join("de.sock");
    #[cfg(unix)]
    let name = {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
        path.as_path()
            .to_fs_name::<interprocess::local_socket::GenericFilePath>()?
    };
    #[cfg(windows)]
    let name = {
        let user = std::env::var("USERNAME").map_err(io::Error::other)?;
        format!("de-{user}").to_ns_name::<interprocess::local_socket::GenericNamespaced>()?
    };

    match Stream::connect(name.clone()) {
        Ok(mut peer) => {
            peer.write_all(b"show")?;
            return Ok(None);
        }
        #[cfg(unix)]
        Err(e)
            if e.kind() == io::ErrorKind::ConnectionRefused
                && std::fs::symlink_metadata(&path)?.file_type().is_socket() =>
        {
            std::fs::remove_file(&path)?;
        }
        _ => {}
    }
    match ListenerOptions::new().name(name.clone()).create_sync() {
        Ok(listener) => {
            #[cfg(unix)]
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
            Ok(Some(listener))
        }
        Err(bind_error) => {
            let mut peer = Stream::connect(name).map_err(|_| bind_error)?;
            peer.write_all(b"show")?;
            Ok(None)
        }
    }
}

pub fn listen(listener: Listener, ctx: eframe::egui::Context, show: std::sync::mpsc::Sender<()>) {
    use eframe::egui::ViewportCommand;
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            #[cfg(unix)]
            let _ = stream.set_recv_timeout(Some(std::time::Duration::from_secs(1)));
            let mut cmd = [0; 4];
            if stream.read_exact(&mut cmd).is_ok() && &cmd == b"show" {
                let _ = show.send(());
                ctx.send_viewport_cmd_to(
                    eframe::egui::ViewportId::ROOT,
                    ViewportCommand::Visible(true),
                );
                ctx.send_viewport_cmd_to(
                    eframe::egui::ViewportId::ROOT,
                    ViewportCommand::Minimized(false),
                );
                ctx.send_viewport_cmd_to(eframe::egui::ViewportId::ROOT, ViewportCommand::Focus);
                ctx.request_repaint_of(eframe::egui::ViewportId::ROOT);
            }
        }
    });
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn stale_socket_and_second_launch() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("de.sock");
        drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
        let listener = acquire(dir.path()).unwrap().unwrap();
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        assert!(acquire(dir.path()).unwrap().is_none());
        let mut cmd = [0; 4];
        listener.accept().unwrap().read_exact(&mut cmd).unwrap();
        assert_eq!(&cmd, b"show");
    }
}
